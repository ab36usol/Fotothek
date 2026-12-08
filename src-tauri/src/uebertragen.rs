//! Etappe Ü: Angaben zwischen zwei Fototheken übertragen – nur die Angaben, nie Fotos.
//!
//! „Angaben weitergeben“ schreibt eine kleine Datei (`*.fotothek`, innen JSON mit Formatversion):
//! je Foto der Fingerabdruck des Inhalts (SHA-256) und seine Angaben – Herz, eigene Schlagwörter,
//! Beschreibung, Datum und Ort von Hand, Bearbeitung –, dazu die Alben (mit Unteralben und Reihenfolge)
//! und der Schlagwort-Baum. Keine Fotos, keine Dateipfade, keine Vorschaubilder, nichts aus dem Papierkorb.
//!
//! „Angaben übernehmen“ führt zusammen und überschreibt nie blind:
//! - Fotos werden am Fingerabdruck erkannt, egal wo und unter welchem Namen sie liegen. Angaben zu Fotos,
//!   die es hier nicht gibt (oder die hier im Papierkorb liegen), werden übersprungen.
//! - Alben mit gleichem Namen am gleichen Platz werden zusammengelegt (fehlende Fotos kommen hinten dazu),
//!   neue angelegt. Herzen und Schlagwörter kommen dazu – entfernt wird nie etwas.
//! - Beschreibung, Datum/Ort von Hand, Bearbeitung: Steht hier nichts, wird übernommen; sind beide
//!   verschieden, gewinnt die jüngere Änderung (ohne Zeitpunkt = älter; gleich alt = hier bleibt).
//! - Alles in einer Transaktion. Die Vorschau rechnet dieselbe Zusammenführung und verwirft sie wieder –
//!   sie zeigt also genau, was passieren würde. Zweimal dieselbe Datei ändert beim zweiten Mal nichts.
//! - Für „Rückgängig“ wird der Stand vorher gemerkt (`UebernahmeVorher`).

use rusqlite::{params, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::Path;

use crate::alben::name_bereinigen;
use crate::bearbeitung::Bearbeitung;
use crate::bibliothek::Bibliothek;
use crate::bildinfo::Format;
use crate::erinnerungen::BESCHREIBUNG_MAX;
use crate::fehler::{Ergebnis, Fehler};
use crate::schlagwoerter::schluessel;
use crate::sortierung::Sortierung;

/// Formatversion der Datei. Neuere Dateien werden freundlich abgelehnt.
pub const FORMAT: u32 = 1;
/// Dateiendung („Fotothek-Angaben-2026-12-08.fotothek“)
pub const ENDUNG: &str = "fotothek";
/// Größer wird eine Angaben-Datei auch bei sehr großen Sammlungen nicht.
const GROESSE_MAX: u64 = 256 * 1024 * 1024;

/// Zeitpunkt einer Änderung (Ortszeit, sekundengenau)
pub fn jetzt() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Vorgeschlagener Dateiname, z. B. „Fotothek-Angaben-2026-12-08.fotothek“
pub fn dateiname() -> String {
    format!("Fotothek-Angaben-{}.{ENDUNG}", chrono::Local::now().format("%Y-%m-%d"))
}

fn nein(b: &bool) -> bool {
    !*b
}

/// Inhalt einer Angaben-Datei.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Angaben {
    /// Formatversion (fehlt sie, ist es keine Angaben-Datei)
    pub fotothek_angaben: u32,
    #[serde(default)]
    pub erstellt: String,
    #[serde(default)]
    pub schlagwoerter: Vec<WortAngabe>,
    #[serde(default)]
    pub alben: Vec<AlbumAngabe>,
    #[serde(default)]
    pub fotos: Vec<FotoAngabe>,
}

/// Ein Schlagwort mit seinem Platz im Baum.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WortAngabe {
    pub name: String,
    /// Übergeordnetes Schlagwort
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ober: Option<String>,
    /// Selbst angelegt (bleibt auch ohne Fotos)
    #[serde(default, skip_serializing_if = "nein")]
    pub angelegt: bool,
}

/// Ein Album mit seinem Weg („Urlaub“ › „Italien“) und den Fotos in eigener Reihenfolge.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AlbumAngabe {
    pub weg: Vec<String>,
    #[serde(default)]
    pub erstellt: String,
    #[serde(default)]
    pub sortiert_nach: String,
    #[serde(default, skip_serializing_if = "nein")]
    pub umgekehrt: bool,
    #[serde(default, skip_serializing_if = "nein")]
    pub unteralben_zeigen: bool,
    /// Selbst gewähltes Titelbild (Fingerabdruck)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub titelfoto: Option<String>,
    /// Fingerabdrücke der Fotos in eigener Reihenfolge
    #[serde(default)]
    pub fotos: Vec<String>,
}

/// Angaben zu einem Foto (erkannt am Fingerabdruck des Inhalts).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct FotoAngabe {
    pub sha: String,
    #[serde(default, skip_serializing_if = "nein")]
    pub herz: bool,
    /// Selbst vergebene Schlagwörter (automatische kommen ohnehin aus der Datei)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schlagwoerter: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beschreibung: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beschreibung_am: Option<String>,
    /// Nur wenn von Hand geändert: „JJJJ-MM-TTTHH:MM:SS“
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datum_am: Option<String>,
    /// Ort von Hand (Breite, Länge)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ort: Option<(f64, f64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ort_am: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearbeitung: Option<Bearbeitung>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearbeitung_am: Option<String>,
}

impl FotoAngabe {
    fn hat_angaben(&self) -> bool {
        self.herz
            || !self.schlagwoerter.is_empty()
            || self.beschreibung.is_some()
            || self.datum.is_some()
            || self.ort.is_some()
            || self.bearbeitung.is_some()
    }
}

/// Was die Weitergabe enthält (für die Meldung).
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct Weitergegeben {
    /// Fotos mit Angaben (auch nur „ist in einem Album“)
    pub fotos: usize,
    pub alben: usize,
}

/// Ergebnis (bzw. Vorschau) einer Übernahme.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Uebernahme {
    /// Fotos, zu denen die Datei Angaben enthält
    pub fotos_in_datei: usize,
    /// … davon hier vorhanden (nicht im Papierkorb)
    pub fotos_gefunden: usize,
    pub alben_neu: usize,
    /// Schon vorhandene Alben, die Fotos dazubekommen
    pub alben_ergaenzt: usize,
    /// Neue Verweise Foto × Album
    pub album_fotos: usize,
    pub herzen: usize,
    pub schlagwoerter_neu: usize,
    /// Neue Verbindungen Foto × Schlagwort
    pub schlagwort_vergaben: usize,
    /// Fotos, die dabei Schlagwörter dazubekommen
    pub schlagwort_fotos: usize,
    pub beschreibungen: usize,
    pub daten: usize,
    pub orte: usize,
    pub bearbeitungen: usize,
    /// Schlagwörter einsortiert oder als „selbst angelegt“ markiert
    pub sonstiges: usize,
}

impl Uebernahme {
    pub fn nichts_neues(&self) -> bool {
        self.alben_neu
            + self.album_fotos
            + self.herzen
            + self.schlagwoerter_neu
            + self.schlagwort_vergaben
            + self.beschreibungen
            + self.daten
            + self.orte
            + self.bearbeitungen
            + self.sonstiges
            == 0
    }
}

type Ort = (f64, f64, String);

/// Stand vor einer Übernahme – damit „Rückgängig“ alles genau so wiederherstellt.
#[derive(Debug, Clone, Default)]
pub struct UebernahmeVorher {
    alben_neu: Vec<i64>,
    /// In schon vorhandene Alben gelegt (Album, Foto)
    album_fotos: Vec<(i64, i64)>,
    woerter_neu: Vec<i64>,
    wort_eltern: Vec<(i64, Option<i64>)>,
    wort_angelegt: Vec<i64>,
    vergaben: Vec<(i64, i64)>,
    abgewaehlt: Vec<(i64, String)>,
    herzen: Vec<i64>,
    beschreibungen: Vec<(i64, Option<String>, Option<String>)>,
    daten: Vec<(i64, String, Option<String>, Option<String>)>,
    orte: Vec<(i64, Option<Ort>)>,
    bearbeitungen: Vec<(i64, Option<(Bearbeitung, String)>)>,
}

fn ungueltig() -> Fehler {
    Fehler::Sonstiges("angaben_ungueltig".into())
}

/// Angaben-Datei lesen und prüfen. Fremde oder kaputte Dateien → `angaben_ungueltig`,
/// Dateien aus einer neueren Fotothek → `NeuereVersion`.
pub fn lesen(datei: &Path) -> Ergebnis<Angaben> {
    if fs::metadata(datei)?.len() > GROESSE_MAX {
        return Err(ungueltig());
    }
    let roh = fs::read(datei)?;
    #[derive(Deserialize)]
    struct Kopf {
        fotothek_angaben: Option<u32>,
    }
    let kopf: Kopf = serde_json::from_slice(&roh).map_err(|_| ungueltig())?;
    match kopf.fotothek_angaben {
        None | Some(0) => Err(ungueltig()),
        Some(v) if v > FORMAT => Err(Fehler::NeuereVersion),
        Some(_) => serde_json::from_slice(&roh).map_err(|e| {
            crate::protokoll::schreiben(&format!("Angaben-Datei: {e}"));
            ungueltig()
        }),
    }
}

/// Ist `neu` jünger als `hier`? Ohne Zeitpunkt gilt eine Änderung als älter als jede mit Zeitpunkt.
fn juenger(neu: &Option<String>, hier: &Option<String>) -> bool {
    match (neu, hier) {
        (Some(n), Some(h)) => n > h,
        (Some(_), None) => true,
        (None, _) => false,
    }
}

fn zeit_gueltig(z: &str) -> bool {
    z.len() == 19 && chrono::NaiveDateTime::parse_from_str(z, "%Y-%m-%dT%H:%M:%S").is_ok()
}

/// Zeitpunkt aus der Datei, falls brauchbar
fn zeitpunkt(z: &Option<String>) -> Option<String> {
    z.as_deref().filter(|z| zeit_gueltig(z)).map(str::to_string)
}

fn bearbeitung_lesen(tx: &Transaction, id: i64) -> Ergebnis<Option<(Bearbeitung, String)>> {
    Ok(tx
        .prepare_cached(
            "SELECT drehung, ausschnitt_x, ausschnitt_y, ausschnitt_b, ausschnitt_h, helligkeit, kontrast, farbe, waerme, winkel,
                    geaendert_am
             FROM foto_bearbeitung WHERE foto_id = ?1",
        )?
        .query_row([id], |r| {
            Ok((
                Bearbeitung {
                    drehung: r.get(0)?,
                    ausschnitt: [r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?],
                    helligkeit: r.get(5)?,
                    kontrast: r.get(6)?,
                    farbe: r.get(7)?,
                    waerme: r.get(8)?,
                    winkel: r.get(9)?,
                },
                r.get(10)?,
            ))
        })
        .optional()?)
}

fn bearbeitung_schreiben(tx: &Transaction, id: i64, b: Option<&(Bearbeitung, String)>) -> Ergebnis<()> {
    match b {
        None => {
            tx.execute("DELETE FROM foto_bearbeitung WHERE foto_id = ?1", [id])?;
        }
        Some((b, am)) => {
            tx.prepare_cached(
                "INSERT INTO foto_bearbeitung (foto_id, drehung, ausschnitt_x, ausschnitt_y, ausschnitt_b, ausschnitt_h,
                                               helligkeit, kontrast, farbe, waerme, geaendert_am, winkel)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT(foto_id) DO UPDATE SET drehung = excluded.drehung,
                     ausschnitt_x = excluded.ausschnitt_x, ausschnitt_y = excluded.ausschnitt_y,
                     ausschnitt_b = excluded.ausschnitt_b, ausschnitt_h = excluded.ausschnitt_h,
                     helligkeit = excluded.helligkeit, kontrast = excluded.kontrast, farbe = excluded.farbe,
                     waerme = excluded.waerme, geaendert_am = excluded.geaendert_am, winkel = excluded.winkel",
            )?
            .execute(params![
                id,
                b.drehung,
                b.ausschnitt[0],
                b.ausschnitt[1],
                b.ausschnitt[2],
                b.ausschnitt[3],
                b.helligkeit,
                b.kontrast,
                b.farbe,
                b.waerme,
                am,
                b.winkel
            ])?;
        }
    }
    Ok(())
}

fn ort_schreiben(tx: &Transaction, id: i64, o: Option<&Ort>) -> Ergebnis<()> {
    match o {
        None => {
            tx.execute("DELETE FROM foto_ort_von_hand WHERE foto_id = ?1", [id])?;
        }
        Some((b, l, am)) => {
            tx.prepare_cached(
                "INSERT INTO foto_ort_von_hand (foto_id, breite, laenge, gesetzt_am) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(foto_id) DO UPDATE SET breite = excluded.breite, laenge = excluded.laenge, gesetzt_am = excluded.gesetzt_am",
            )?
            .execute(params![id, b, l, am])?;
        }
    }
    Ok(())
}

/// Liegt `unten` im Schlagwort-Baum unter `oben` (oder ist es)? Dann darf `oben` nicht unter `unten`.
fn im_baum_unter(eltern: &HashMap<i64, Option<i64>>, unten: i64, oben: i64) -> bool {
    let mut x = Some(unten);
    for _ in 0..1000 {
        match x {
            Some(id) if id == oben => return true,
            Some(id) => x = eltern.get(&id).copied().flatten(),
            None => return false,
        }
    }
    true
}

/// Die eigentliche Zusammenführung (für Vorschau und Übernahme dieselbe).
fn zusammenfuehren(tx: &Transaction, a: &Angaben) -> Ergebnis<(Uebernahme, UebernahmeVorher)> {
    let mut e = Uebernahme::default();
    let mut v = UebernahmeVorher::default();

    // Fotos hier: Fingerabdruck → Nummer (Papierkorb zählt als „nicht da“)
    let hier: HashMap<String, i64> = {
        let mut st = tx.prepare("SELECT sha256, id FROM fotos WHERE im_papierkorb_seit IS NULL")?;
        let z = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        z.collect::<Result<_, _>>()?
    };
    let finden = |sha: &str| hier.get(&sha.to_ascii_lowercase()).copied();
    {
        let mut in_datei: HashSet<String> = a.fotos.iter().map(|f| f.sha.to_ascii_lowercase()).collect();
        for al in &a.alben {
            in_datei.extend(al.fotos.iter().map(|s| s.to_ascii_lowercase()));
        }
        e.fotos_in_datei = in_datei.len();
        e.fotos_gefunden = in_datei.iter().filter(|s| hier.contains_key(*s)).count();
    }

    // ---- Schlagwörter: fehlende anlegen, Baum ergänzen ----
    let mut woerter: HashMap<String, (i64, bool)> = HashMap::new();
    let mut eltern_von: HashMap<i64, Option<i64>> = HashMap::new();
    {
        let mut st = tx.prepare("SELECT id, name, eltern_id, angelegt FROM schlagwoerter")?;
        let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?, r.get::<_, bool>(3)?)))?;
        for x in z {
            let (id, name, eltern, angelegt) = x?;
            woerter.insert(schluessel(&name), (id, angelegt));
            eltern_von.insert(id, eltern);
        }
    }
    // Gebraucht werden: Schlagwörter gefundener Fotos, selbst angelegte und alle im Baum
    let mut gebraucht: Vec<String> = Vec::new();
    {
        let mut gesehen = HashSet::new();
        let mut merken = |name: &str| {
            if let Ok(n) = name_bereinigen(name) {
                if gesehen.insert(schluessel(&n)) {
                    gebraucht.push(n);
                }
            }
        };
        for w in &a.schlagwoerter {
            if w.angelegt || w.ober.is_some() {
                merken(&w.name);
            }
            if let Some(o) = &w.ober {
                merken(o);
            }
        }
        for f in a.fotos.iter().filter(|f| finden(&f.sha).is_some()) {
            for w in &f.schlagwoerter {
                merken(w);
            }
        }
    }
    for name in &gebraucht {
        if let std::collections::hash_map::Entry::Vacant(platz) = woerter.entry(schluessel(name)) {
            tx.execute("INSERT INTO schlagwoerter (name) VALUES (?1)", [name])?;
            let id = tx.last_insert_rowid();
            platz.insert((id, false));
            eltern_von.insert(id, None);
            v.woerter_neu.push(id);
            e.schlagwoerter_neu += 1;
        }
    }
    for w in &a.schlagwoerter {
        let Ok(name) = name_bereinigen(&w.name) else { continue };
        let Some(&(id, angelegt)) = woerter.get(&schluessel(&name)) else { continue };
        if w.angelegt && !angelegt {
            tx.execute("UPDATE schlagwoerter SET angelegt = 1 WHERE id = ?1", [id])?;
            woerter.insert(schluessel(&name), (id, true));
            v.wort_angelegt.push(id);
            e.sonstiges += 1;
        }
        // Nur einsortieren, was hier noch ganz oben steht – ein hier gewählter Platz bleibt
        let ober = w.ober.as_deref().and_then(|o| name_bereinigen(o).ok()).and_then(|o| woerter.get(&schluessel(&o)).map(|x| x.0));
        if let Some(oid) = ober {
            if eltern_von.get(&id).copied().flatten().is_none() && !im_baum_unter(&eltern_von, oid, id) {
                tx.execute("UPDATE schlagwoerter SET eltern_id = ?2 WHERE id = ?1", params![id, oid])?;
                eltern_von.insert(id, Some(oid));
                v.wort_eltern.push((id, None));
                e.sonstiges += 1;
            }
        }
    }

    // ---- Angaben je Foto ----
    let mut mit_wort: HashSet<i64> = HashSet::new();
    for f in &a.fotos {
        let Some(id) = finden(&f.sha) else { continue };
        #[allow(clippy::type_complexity)]
        let (favorit, beschreibung, beschreibung_am, zeit, zeit_vorher, datum_am, endung): (
            bool,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
            String,
        ) = tx
            .prepare_cached(
                "SELECT favorit, beschreibung, beschreibung_am, aufnahme_zeit, zeit_vorher, datum_am, endung FROM fotos WHERE id = ?1",
            )?
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))?;

        if f.herz && !favorit {
            tx.execute("UPDATE fotos SET favorit = 1 WHERE id = ?1", [id])?;
            v.herzen.push(id);
            e.herzen += 1;
        }

        for w in &f.schlagwoerter {
            let Ok(name) = name_bereinigen(w) else { continue };
            let k = schluessel(&name);
            let Some(&(wid, _)) = woerter.get(&k) else { continue };
            let n = tx
                .prepare_cached("INSERT OR IGNORE INTO foto_schlagwoerter (foto_id, schlagwort_id, automatisch) VALUES (?1, ?2, 0)")?
                .execute(params![id, wid])?;
            if n == 1 {
                v.vergaben.push((id, wid));
                e.schlagwort_vergaben += 1;
                mit_wort.insert(id);
                let weg = tx
                    .prepare_cached("DELETE FROM schlagwoerter_abgewaehlt WHERE foto_id = ?1 AND name = ?2")?
                    .execute(params![id, k])?;
                if weg > 0 {
                    v.abgewaehlt.push((id, k));
                }
            }
        }

        if let Some(text) = f.beschreibung.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            let text: String = text.chars().take(BESCHREIBUNG_MAX).collect();
            let am = zeitpunkt(&f.beschreibung_am);
            if beschreibung.as_deref() != Some(text.as_str()) && (beschreibung.is_none() || juenger(&am, &beschreibung_am)) {
                tx.execute(
                    "UPDATE fotos SET beschreibung = ?2, beschreibung_am = ?3 WHERE id = ?1",
                    params![id, text, am],
                )?;
                v.beschreibungen.push((id, beschreibung, beschreibung_am));
                e.beschreibungen += 1;
            }
        }

        if let Some(neu) = f.datum.as_deref().filter(|z| zeit_gueltig(z)) {
            let am = zeitpunkt(&f.datum_am);
            if zeit != neu && (zeit_vorher.is_none() || juenger(&am, &datum_am)) {
                // Das ursprüngliche Datum bleibt aufgehoben (wie beim Ändern von Hand)
                let ursprung = zeit_vorher.clone().unwrap_or_else(|| zeit.clone());
                let vorher_neu = (ursprung != neu).then_some(ursprung);
                tx.execute(
                    "UPDATE fotos SET aufnahme_zeit = ?2, zeit_vorher = ?3, datum_am = ?4 WHERE id = ?1",
                    params![id, neu, vorher_neu, am],
                )?;
                v.daten.push((id, zeit, zeit_vorher, datum_am));
                e.daten += 1;
            }
        }

        if let Some((b, l)) = f.ort.filter(|(b, l)| (-90.0..=90.0).contains(b) && (-180.0..=180.0).contains(l)) {
            let alt: Option<Ort> = tx
                .prepare_cached("SELECT breite, laenge, gesetzt_am FROM foto_ort_von_hand WHERE foto_id = ?1")?
                .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()?;
            let am = zeitpunkt(&f.ort_am);
            let gleich = alt.as_ref().is_some_and(|(ab, al, _)| (ab - b).abs() < 1e-9 && (al - l).abs() < 1e-9);
            if !gleich && alt.as_ref().is_none_or(|(_, _, h)| juenger(&am, &Some(h.clone()))) {
                ort_schreiben(tx, id, Some(&(b, l, am.unwrap_or_else(jetzt))))?;
                v.orte.push((id, alt));
                e.orte += 1;
            }
        }

        let ist_foto = Format::aus_endung(&endung).is_some_and(|x| !x.ist_video());
        if let Some(b) = f.bearbeitung.clone().filter(|_| ist_foto).and_then(|b| b.geprueft().ok()).filter(|b| !b.ist_leer()) {
            let alt = bearbeitung_lesen(tx, id)?;
            let am = zeitpunkt(&f.bearbeitung_am);
            let gleich = alt.as_ref().is_some_and(|(ab, _)| *ab == b);
            if !gleich && alt.as_ref().is_none_or(|(_, h)| juenger(&am, &Some(h.clone()))) {
                bearbeitung_schreiben(tx, id, Some(&(b, am.unwrap_or_else(jetzt))))?;
                v.bearbeitungen.push((id, alt));
                e.bearbeitungen += 1;
            }
        }
    }

    e.schlagwort_fotos = mit_wort.len();

    // ---- Alben: gleicher Name am gleichen Platz = dasselbe Album ----
    let mut alben_hier: HashMap<(Option<i64>, String), i64> = HashMap::new();
    {
        let mut st = tx.prepare("SELECT id, name, eltern_id FROM alben WHERE geloescht_am IS NULL ORDER BY id")?;
        let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?)))?;
        for x in z {
            let (id, name, eltern) = x?;
            alben_hier.entry((eltern, name.to_lowercase())).or_insert(id);
        }
    }
    let mut liste: Vec<&AlbumAngabe> = a.alben.iter().collect();
    liste.sort_by_key(|al| al.weg.len()); // Oberalben zuerst (stabil: sonst Reihenfolge der Datei)
    let mut neu_hier: HashSet<i64> = HashSet::new();
    let mut ergaenzt: HashSet<i64> = HashSet::new();
    let stempel = jetzt();
    for al in liste {
        let weg: Vec<String> = al.weg.iter().filter_map(|n| name_bereinigen(n).ok()).collect();
        if weg.is_empty() {
            continue;
        }
        let mut eltern: Option<i64> = None;
        for (i, name) in weg.iter().enumerate() {
            let schl = (eltern, name.to_lowercase());
            let id = match alben_hier.get(&schl) {
                Some(&id) => id,
                None => {
                    let selbst = i == weg.len() - 1;
                    let erstellt = if selbst && zeit_gueltig(&al.erstellt) { al.erstellt.clone() } else { stempel.clone() };
                    let sortiert = if selbst { Sortierung::aus_text(&al.sortiert_nach) } else { Sortierung::default() };
                    tx.execute(
                        "INSERT INTO alben (name, erstellt_am, eltern_id, sortiert_nach, sortierung_umgekehrt, unteralben_zeigen)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![
                            name,
                            erstellt,
                            eltern,
                            sortiert.als_text(),
                            selbst && al.umgekehrt,
                            selbst && al.unteralben_zeigen
                        ],
                    )?;
                    let id = tx.last_insert_rowid();
                    alben_hier.insert(schl, id);
                    neu_hier.insert(id);
                    v.alben_neu.push(id);
                    e.alben_neu += 1;
                    id
                }
            };
            eltern = Some(id);
        }
        let album = eltern.expect("Weg ist nicht leer");
        let neu = neu_hier.contains(&album);
        let mut pos: i64 =
            tx.query_row("SELECT COALESCE(MAX(position), -1) FROM album_fotos WHERE album_id = ?1", [album], |r| r.get(0))?;
        let mut st = tx.prepare_cached(
            "INSERT OR IGNORE INTO album_fotos (album_id, foto_id, position, hinzugefuegt_am) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for sha in &al.fotos {
            let Some(fid) = finden(sha) else { continue };
            if st.execute(params![album, fid, pos + 1, stempel])? == 1 {
                pos += 1;
                e.album_fotos += 1;
                if !neu {
                    v.album_fotos.push((album, fid));
                    ergaenzt.insert(album);
                }
            }
        }
        // Titelbild nur bei hier neuen Alben – ein hier gewähltes bleibt
        if neu {
            if let Some(t) = al.titelfoto.as_deref().and_then(finden) {
                tx.execute("UPDATE alben SET titelfoto_id = ?2 WHERE id = ?1", params![album, t])?;
            }
        }
    }
    e.alben_ergaenzt = ergaenzt.len();
    Ok((e, v))
}

impl Bibliothek {
    /// Alle Angaben dieser Fotothek sammeln (ohne Papierkorb).
    pub fn angaben_sammeln(&self) -> Ergebnis<Angaben> {
        let db = self.db();
        let mut fotos: Vec<FotoAngabe> = Vec::new();
        let mut stelle: HashMap<i64, usize> = HashMap::new();
        {
            let mut st = db.prepare(
                "SELECT id, sha256, favorit, beschreibung, beschreibung_am, aufnahme_zeit, zeit_vorher, datum_am
                 FROM fotos WHERE im_papierkorb_seit IS NULL ORDER BY id",
            )?;
            let z = st.query_map([], |r| {
                let beschreibung: Option<String> = r.get(3)?;
                let von_hand = r.get::<_, Option<String>>(6)?.is_some();
                Ok((
                    r.get::<_, i64>(0)?,
                    FotoAngabe {
                        sha: r.get(1)?,
                        herz: r.get(2)?,
                        beschreibung_am: if beschreibung.is_some() { r.get(4)? } else { None },
                        beschreibung,
                        datum: if von_hand { Some(r.get(5)?) } else { None },
                        datum_am: if von_hand { r.get(7)? } else { None },
                        ..Default::default()
                    },
                ))
            })?;
            for x in z {
                let (id, f) = x?;
                stelle.insert(id, fotos.len());
                fotos.push(f);
            }
        }
        {
            let mut st = db.prepare(
                "SELECT fs.foto_id, s.name FROM foto_schlagwoerter fs JOIN schlagwoerter s ON s.id = fs.schlagwort_id
                 WHERE fs.automatisch = 0 ORDER BY fs.foto_id, s.name",
            )?;
            let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for x in z {
                let (id, name) = x?;
                if let Some(&i) = stelle.get(&id) {
                    fotos[i].schlagwoerter.push(name);
                }
            }
        }
        {
            let mut st = db.prepare("SELECT foto_id, breite, laenge, gesetzt_am FROM foto_ort_von_hand")?;
            let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?, r.get::<_, f64>(2)?, r.get::<_, String>(3)?)))?;
            for x in z {
                let (id, b, l, am) = x?;
                if let Some(&i) = stelle.get(&id) {
                    fotos[i].ort = Some((b, l));
                    fotos[i].ort_am = Some(am);
                }
            }
        }
        {
            let mut st = db.prepare(
                "SELECT foto_id, drehung, ausschnitt_x, ausschnitt_y, ausschnitt_b, ausschnitt_h, helligkeit, kontrast, farbe,
                        waerme, winkel, geaendert_am
                 FROM foto_bearbeitung",
            )?;
            let z = st.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    Bearbeitung {
                        drehung: r.get(1)?,
                        ausschnitt: [r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?],
                        helligkeit: r.get(6)?,
                        kontrast: r.get(7)?,
                        farbe: r.get(8)?,
                        waerme: r.get(9)?,
                        winkel: r.get(10)?,
                    },
                    r.get::<_, String>(11)?,
                ))
            })?;
            for x in z {
                let (id, b, am) = x?;
                if let Some(&i) = stelle.get(&id) {
                    fotos[i].bearbeitung = Some(b);
                    fotos[i].bearbeitung_am = Some(am);
                }
            }
        }

        // Schlagwort-Baum: selbst angelegte, einsortierte und alle, die ein Foto hier selbst bekommen hat
        let roh: Vec<(i64, String, Option<i64>, bool)> = {
            let mut st = db.prepare("SELECT id, name, eltern_id, angelegt FROM schlagwoerter ORDER BY name")?;
            let z = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let namen: HashMap<i64, &str> = roh.iter().map(|(id, n, _, _)| (*id, n.as_str())).collect();
        let obere: HashSet<i64> = roh.iter().filter_map(|(_, _, e, _)| *e).collect();
        let benutzt: HashSet<String> = fotos.iter().flat_map(|f| f.schlagwoerter.iter().map(|w| schluessel(w))).collect();
        let schlagwoerter: Vec<WortAngabe> = roh
            .iter()
            .filter(|(id, n, e, angelegt)| *angelegt || e.is_some() || obere.contains(id) || benutzt.contains(&schluessel(n)))
            .map(|(_, n, e, angelegt)| WortAngabe {
                name: n.clone(),
                ober: e.and_then(|e| namen.get(&e)).map(|s| s.to_string()),
                angelegt: *angelegt,
            })
            .collect();

        // Alben mit ihrem Weg und den Fotos in eigener Reihenfolge
        let sha_von: HashMap<i64, &str> = stelle.iter().map(|(id, &i)| (*id, fotos[i].sha.as_str())).collect();
        #[allow(clippy::type_complexity)]
        let alben_roh: Vec<(i64, String, Option<i64>, String, String, bool, bool, Option<i64>)> = {
            let mut st = db.prepare(
                "SELECT id, name, eltern_id, erstellt_am, sortiert_nach, sortierung_umgekehrt, unteralben_zeigen, titelfoto_id
                 FROM alben WHERE geloescht_am IS NULL ORDER BY id",
            )?;
            let z = st.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?))
            })?;
            z.collect::<Result<_, _>>()?
        };
        let album_info: HashMap<i64, (&str, Option<i64>)> = alben_roh.iter().map(|a| (a.0, (a.1.as_str(), a.2))).collect();
        let mut alben = Vec::with_capacity(alben_roh.len());
        let mut st = db.prepare("SELECT foto_id FROM album_fotos WHERE album_id = ?1 ORDER BY position, foto_id")?;
        for (id, _, _, erstellt, sortiert_nach, umgekehrt, unteralben_zeigen, titel) in &alben_roh {
            let mut weg = Vec::new();
            let mut x = Some(*id);
            while let Some(a) = x {
                let Some(&(name, eltern)) = album_info.get(&a) else { break };
                weg.push(name.to_string());
                x = eltern;
                if weg.len() > 100 {
                    break;
                }
            }
            weg.reverse();
            let z = st.query_map([id], |r| r.get::<_, i64>(0))?;
            let mut album_fotos = Vec::new();
            for f in z {
                if let Some(sha) = sha_von.get(&f?) {
                    album_fotos.push(sha.to_string());
                }
            }
            alben.push(AlbumAngabe {
                weg,
                erstellt: erstellt.clone(),
                sortiert_nach: sortiert_nach.clone(),
                umgekehrt: *umgekehrt,
                unteralben_zeigen: *unteralben_zeigen,
                titelfoto: titel.and_then(|t| sha_von.get(&t)).map(|s| s.to_string()),
                fotos: album_fotos,
            });
        }
        alben.sort_by_key(|a| a.weg.len());

        fotos.retain(FotoAngabe::hat_angaben);
        Ok(Angaben { fotothek_angaben: FORMAT, erstellt: jetzt(), schlagwoerter, alben, fotos })
    }

    /// Angaben in eine Datei schreiben (erst daneben vollständig schreiben, dann umbenennen).
    pub fn angaben_speichern(&self, ziel: &Path) -> Ergebnis<Weitergegeben> {
        let a = self.angaben_sammeln()?;
        let mut in_alben: HashSet<&str> = a.fotos.iter().map(|f| f.sha.as_str()).collect();
        for al in &a.alben {
            in_alben.extend(al.fotos.iter().map(String::as_str));
        }
        let zahlen = Weitergegeben { fotos: in_alben.len(), alben: a.alben.len() };
        let text = serde_json::to_vec(&a).map_err(|e| Fehler::Sonstiges(e.to_string()))?;
        let mut name = ziel.file_name().map(|n| n.to_os_string()).unwrap_or_default();
        name.push(".neu");
        let temp = ziel.with_file_name(name);
        // Nie eine fremde Datei überschreiben: erst löschen, dann neu anlegen
        let _ = fs::remove_file(&temp);
        {
            let mut d = fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
            d.write_all(&text)?;
            d.sync_all()?;
        }
        if let Err(e) = fs::rename(&temp, ziel) {
            let _ = fs::remove_file(&temp);
            return Err(e.into());
        }
        Ok(zahlen)
    }

    /// Vorschau: Was würde die Übernahme ändern? (rechnet alles und verwirft es wieder)
    pub fn angaben_pruefen(&self, a: &Angaben) -> Ergebnis<Uebernahme> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let (e, _) = zusammenfuehren(&tx, a)?;
        tx.rollback()?;
        Ok(e)
    }

    /// Angaben übernehmen (eine Transaktion). Liefert die Zusammenfassung und den Stand vorher.
    pub fn angaben_uebernehmen(&self, a: &Angaben) -> Ergebnis<(Uebernahme, UebernahmeVorher)> {
        let (e, v) = {
            let mut db = self.db();
            let tx = db.transaction()?;
            let r = zusammenfuehren(&tx, a)?;
            tx.commit()?;
            r
        };
        self.nach_uebernahme(&v);
        Ok((e, v))
    }

    /// „Rückgängig“: alles genau wie vor der Übernahme (rückwärts, falls ein Foto mehrfach geändert wurde).
    pub fn angaben_rueckgaengig(&self, v: &UebernahmeVorher) -> Ergebnis<()> {
        {
            let mut db = self.db();
            let tx = db.transaction()?;
            for (a, f) in v.album_fotos.iter().rev() {
                tx.execute("DELETE FROM album_fotos WHERE album_id = ?1 AND foto_id = ?2", params![a, f])?;
            }
            for a in v.alben_neu.iter().rev() {
                tx.execute("DELETE FROM alben WHERE id = ?1", [a])?;
            }
            for (f, w) in v.vergaben.iter().rev() {
                tx.execute("DELETE FROM foto_schlagwoerter WHERE foto_id = ?1 AND schlagwort_id = ?2", params![f, w])?;
            }
            for (f, n) in v.abgewaehlt.iter().rev() {
                tx.execute("INSERT OR IGNORE INTO schlagwoerter_abgewaehlt (foto_id, name) VALUES (?1, ?2)", params![f, n])?;
            }
            for (w, e) in v.wort_eltern.iter().rev() {
                tx.execute("UPDATE schlagwoerter SET eltern_id = ?2 WHERE id = ?1", params![w, e])?;
            }
            for w in v.wort_angelegt.iter().rev() {
                tx.execute("UPDATE schlagwoerter SET angelegt = 0 WHERE id = ?1", [w])?;
            }
            for w in v.woerter_neu.iter().rev() {
                tx.execute("DELETE FROM schlagwoerter WHERE id = ?1", [w])?;
            }
            for f in v.herzen.iter().rev() {
                tx.execute("UPDATE fotos SET favorit = 0 WHERE id = ?1", [f])?;
            }
            for (id, text, am) in v.beschreibungen.iter().rev() {
                tx.execute("UPDATE fotos SET beschreibung = ?2, beschreibung_am = ?3 WHERE id = ?1", params![id, text, am])?;
            }
            for (id, zeit, vorher, am) in v.daten.iter().rev() {
                tx.execute(
                    "UPDATE fotos SET aufnahme_zeit = ?2, zeit_vorher = ?3, datum_am = ?4 WHERE id = ?1",
                    params![id, zeit, vorher, am],
                )?;
            }
            for (id, o) in v.orte.iter().rev() {
                ort_schreiben(&tx, *id, o.as_ref())?;
            }
            for (id, b) in v.bearbeitungen.iter().rev() {
                bearbeitung_schreiben(&tx, *id, b.as_ref())?;
            }
            tx.commit()?;
        }
        self.nach_uebernahme(v);
        Ok(())
    }

    /// Nach Übernahme oder „Rückgängig“: Vorschaubilder bearbeiteter Fotos neu (im Hintergrund),
    /// Ortsnamen neu bestimmen.
    fn nach_uebernahme(&self, v: &UebernahmeVorher) {
        for (id, _) in &v.bearbeitungen {
            if let Ok(f) = self.foto_datei(*id) {
                self.bearbeitete_bilder_loeschen(&f.sha256);
            }
            let _ = self.db().execute("UPDATE fotos SET vorschau = 0 WHERE id = ?1", [id]);
        }
        if !v.orte.is_empty() {
            if let Err(e) = self.orte_nachtragen() {
                crate::protokoll::schreiben(&format!("Orte nach dem Übernehmen von Angaben: {e}"));
            }
        }
    }
}

impl UebernahmeVorher {
    /// Wurden Vorschaubilder ungültig (Bearbeitung übernommen)?
    pub fn vorschauen_neu(&self) -> bool {
        !self.bearbeitungen.is_empty()
    }
}
