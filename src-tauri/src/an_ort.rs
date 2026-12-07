//! Fotos „an Ort und Stelle“ – für das Handy (Entscheidung des Nutzers, 7.12.2026).
//!
//! Die Fotos bleiben, wo sie sind (Kamera-Ordner, WhatsApp …) und sind weiter in der Galerie zu sehen.
//! Die Fotothek liest sie nur und merkt sich in `fotos.datei` den absoluten Pfad – kein doppelter Platz.
//! Sie verändert, verschiebt oder löscht eine solche Datei NIE:
//!   - „Papierkorb leeren“ entfernt das Foto nur aus der Fotothek und blendet es aus (Tabelle `ausgeblendet`),
//!     damit es beim nächsten Durchsehen nicht wiederkommt.
//!   - Umzug und Sicherung lassen solche Dateien, wo sie sind.
//!
//! Durchsehen (`abgleichen`) der gewählten Ordner:
//!   - Jede gefundene Datei steht in `fundstellen` (Pfad, Fingerabdruck, Größe, Änderungszeit). Unveränderte Dateien
//!     werden beim nächsten Mal nicht erneut gelesen – das hält den Start schnell.
//!   - Neue Datei → neues Foto (doppelte am Inhalt erkannt wie beim PC).
//!   - Foto verschoben (alter Ort fehlt, gleicher Inhalt an neuem Ort) → neuer Ort wird gemerkt; Alben usw. bleiben.
//!   - Inhalt an gleicher Stelle geändert (z. B. in der Galerie bearbeitet) → Foto wird aufgefrischt, Alben usw. bleiben.
//!   - Datei gelöscht → das Foto bleibt mit Alben usw. in der Fotothek; gezählt als „fehlt“.
//!   - Versteckte Dateien (Name beginnt mit „.“) zählen nicht: So legt Android Fotos in seinen Papierkorb
//!     (`.trashed-…`) und halb gespeicherte Fotos ab (`.pending-…`).
//!
//! Welche Ordner durchgesehen werden, steht in der Einstellung `handy_ordner` (Liste der Pfade).
//!
//! Ordner als Album (Wunsch des Nutzers, 7.12.2026): Wird ein gewählter Ordner zum Album, merkt sich die Fotothek
//! die Verbindung (Einstellung `handy_ordner_alben`). Neue oder hierher verschobene Fotos kommen beim Durchsehen
//! von selbst in dieses Album (und seine Unteralben). Von Hand aus dem Album genommene Fotos kommen nicht zurück.
//! Ordner abgewählt oder Album endgültig gelöscht → Verbindung weg.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::bibliothek::Bibliothek;
use crate::fehler::Ergebnis;
use crate::hinzufuegen::{self, Ablage, Ausgang, Phase};
use crate::protokoll;
use crate::ordner::{OrdnerAlben, OrdnerAlbenErgebnis, OrdnerZiel};

/// Einstellung: die gewählten Ordner (JSON-Liste der Pfade)
pub const ORDNER: &str = "handy_ordner";

/// Einstellung: welcher Ordner zu welchem Album gehört (JSON-Liste von `OrdnerAlbum`)
pub const ORDNER_ALBEN: &str = "handy_ordner_alben";

/// Ein Handy-Ordner, dessen neue Fotos von selbst in ein Album kommen.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OrdnerAlbum {
    pub ordner: String,
    pub album: i64,
    /// Anlegezeit des Albums – schützt davor, dass nach dem endgültigen Löschen ein anderes Album
    /// mit derselben Nummer gemeint ist
    pub erstellt_am: String,
    pub unteralben: bool,
}

/// Einstellung: mit welchem Stand der Leser die Ordner zuletzt durchgesehen wurden.
pub const LESER: &str = "handy_leser";
/// Erhöhen, wenn die Fotothek neue Formate lesen kann (2 = HEIC und Video-Standbilder auf dem Handy, Etappe A5):
/// Dateien, die bisher nicht aufgenommen werden konnten, werden dann einmal neu gelesen.
pub const LESER_STAND: &str = "2";

/// Liegt das Foto an Ort und Stelle (absoluter Pfad) statt in `library/…`?
pub fn ist_an_ort(datei: &str) -> bool {
    Path::new(datei).is_absolute()
}

#[derive(Debug, Default, Clone, Serialize, PartialEq, Eq)]
pub struct Abgleich {
    /// Neu aufgenommen
    pub neu: usize,
    /// Verschoben und am neuen Ort wiedergefunden
    pub wiedergefunden: usize,
    /// An gleicher Stelle verändert (z. B. in der Galerie bearbeitet) und aufgefrischt
    pub aufgefrischt: usize,
    /// Nummern der aufgefrischten Fotos (die Oberfläche lädt ihre Bilder neu)
    pub aufgefrischte: Vec<i64>,
    /// Fotos, deren Datei es nicht mehr gibt (bleiben mit Alben usw. in der Fotothek)
    pub fehlen: usize,
    pub beschaedigt: usize,
    pub nicht_lesbar: usize,
    /// Fotos, die von selbst in das Album ihres Ordners gekommen sind
    pub in_alben: usize,
}

/// Größe und Änderungszeit – ändert sich eins davon, wird die Datei neu gelesen.
fn kennung(pfad: &Path) -> Option<(u64, String)> {
    let m = fs::metadata(pfad).ok()?;
    let zeit = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((m.len(), format!("{}.{:09}", zeit.as_secs(), zeit.subsec_nanos())))
}

/// Die gewählten Ordner durchsehen und die Fotothek auf den Stand bringen (siehe Modulbeschreibung).
/// `melden(phase, erledigt, gesamt)` und `neu_eingetragen()` wie beim Hinzufügen.
pub fn abgleichen(
    bib: &Bibliothek,
    ordner: &[PathBuf],
    mut melden: impl FnMut(Phase, usize, usize),
    mut neu_eingetragen: impl FnMut(),
) -> Ergebnis<Abgleich> {
    melden(Phase::Suchen, 0, 0);
    bib.uebergangene_vergessen()?;
    let dateien = hinzufuegen::dateien_sammeln(ordner, bib.wurzel());
    let bekannt = bib.fundstellen()?;
    let mut gefunden = HashSet::new();
    // Nur neue oder veränderte Dateien werden gelesen
    let mut offen = Vec::new();
    for d in dateien {
        if d.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
            continue; // Androids Papierkorb (.trashed-…) und halb gespeicherte Fotos (.pending-…)
        }
        let Some((groesse, geaendert)) = kennung(&d) else { continue };
        let schluessel = d.to_string_lossy().into_owned();
        let alt = bekannt.get(&schluessel);
        let unveraendert = alt.is_some_and(|(_, g, z)| *g == groesse && *z == geaendert);
        gefunden.insert(schluessel.clone());
        if !unveraendert {
            offen.push((d, schluessel, geaendert, alt.map(|(sha, _, _)| sha.clone())));
        }
    }

    let mut erg = Abgleich::default();
    // Neue und verschobene Fotos (mit altem Ort) – für die Alben ihrer Ordner
    let mut dazu: Vec<(PathBuf, i64, Option<String>)> = Vec::new();
    let gesamt = offen.len();
    for (i, (datei, schluessel, geaendert, alter_sha)) in offen.into_iter().enumerate() {
        melden(Phase::Kopieren, i, gesamt);
        let (sha, groesse) = match hinzufuegen::sha256_datei(&datei) {
            Ok(x) => x,
            Err(e) => {
                protokoll::schreiben(&format!("Nicht lesbar {}: {e}", datei.display()));
                erg.nicht_lesbar += 1;
                continue;
            }
        };
        bib.fundstelle_setzen(&schluessel, &sha, groesse, &geaendert)?;

        // Inhalt an gleicher Stelle verändert → das Foto dort auffrischen
        if let Some(alt) = alter_sha.filter(|a| *a != sha) {
            if let Some(id) = bib.an_ort_auffrischen(&schluessel, &alt, &sha, groesse)? {
                erg.aufgefrischt += 1;
                erg.aufgefrischte.push(id);
                neu_eingetragen();
                continue;
            }
        }
        if bib.ist_ausgeblendet(&sha)? {
            continue;
        }
        if let Some(id) = bib.id_von_sha(&sha)? {
            // Schon in der Fotothek. War es an Ort und Stelle und liegt dort nicht mehr? → verschoben
            if let Some(alt) = bib.an_ort_wiedergefunden(id, &schluessel)? {
                erg.wiedergefunden += 1;
                dazu.push((datei.clone(), id, Some(alt)));
            }
            continue;
        }
        match hinzufuegen::eine_datei(bib, &datei, Ablage::AnOrt, Some((sha, groesse))) {
            Ausgang::Neu(id) => {
                erg.neu += 1;
                dazu.push((datei.clone(), id, None));
                neu_eingetragen();
            }
            Ausgang::SchonDa(_) | Ausgang::NichtUnterstuetzt | Ausgang::LiveFoto => {}
            Ausgang::Beschaedigt => erg.beschaedigt += 1,
            Ausgang::NichtLesbar | Ausgang::PlatteVoll | Ausgang::ErweiterungFehlt => erg.nicht_lesbar += 1,
        }
    }
    melden(Phase::Kopieren, gesamt, gesamt);
    erg.in_alben = mitwachsen(bib, &dazu)?;

    // Fundstellen von Dateien, die es nicht mehr gibt, vergessen (Dateien in abgewählten Ordnern bleiben gemerkt)
    for schluessel in bekannt.keys().filter(|k| !gefunden.contains(*k)) {
        if !Path::new(schluessel).exists() {
            bib.fundstelle_entfernen(schluessel)?;
        }
    }
    erg.fehlen = bib.an_ort_fehlend()?;
    protokoll::schreiben(&format!("Handy-Fotos abgeglichen: {erg:?}"));
    Ok(erg)
}

/// Gewählte Handy-Ordner wie am PC in Alben einsortieren (nach dem Durchsehen aufrufen, damit alle Fotos da sind).
/// Nur Verweise in der Datenbank – die Dateien bleiben, wo sie sind. Fotos im Papierkorb bleiben draußen.
pub fn in_alben(bib: &Bibliothek, ordner: &[PathBuf], plan: &OrdnerAlben) -> Ergebnis<OrdnerAlbenErgebnis> {
    let alle: Vec<(PathBuf, i64)> = {
        let db = bib.db();
        let mut st = db.prepare(
            "SELECT datei, id FROM fotos WHERE im_papierkorb_seit IS NULL ORDER BY aufnahme_zeit, id",
        )?;
        let z = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        z.collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|(d, _)| ist_an_ort(d))
            .map(|(d, id)| (PathBuf::from(d), id))
            .collect()
    };
    let mut erg = OrdnerAlbenErgebnis::default();
    let mut verbunden = bib.ordner_alben()?;
    for o in ordner.iter().filter(|o| o.is_dir()) {
        // Bei mehreren Ordnern heißt jedes neue Album wie sein Ordner
        let p = match &plan.ziel {
            OrdnerZiel::Neu { .. } if ordner.len() > 1 => OrdnerAlben { ziel: OrdnerZiel::Neu { name: None }, ..plan.clone() },
            _ => plan.clone(),
        };
        let zuordnung: Vec<(PathBuf, i64)> = alle.iter().filter(|(d, _)| d.starts_with(o)).cloned().collect();
        let e = crate::ordner::einsortieren(bib, std::slice::from_ref(o), &zuordnung, &p)?;
        erg.alben_neu += e.alben_neu;
        erg.fotos += e.fotos;
        erg.album = erg.album.or(e.album);
        // Ab jetzt wächst das Album mit dem Ordner mit
        if let Some(album) = e.album {
            if let Some(erstellt_am) = bib.album_erstellt(album)? {
                let ordner = o.to_string_lossy().into_owned();
                verbunden.retain(|v| v.ordner != ordner);
                verbunden.push(OrdnerAlbum { ordner, album, erstellt_am, unteralben: plan.unteralben });
            }
        }
    }
    bib.ordner_alben_setzen(&verbunden)?;
    protokoll::schreiben(&format!("Handy-Ordner in Alben: {erg:?}"));
    Ok(erg)
}

/// Neue und verschobene Fotos in die Alben ihrer Ordner legen. Rückgabe: wie viele Fotos in ein Album kamen.
fn mitwachsen(bib: &Bibliothek, dazu: &[(PathBuf, i64, Option<String>)]) -> Ergebnis<usize> {
    if dazu.is_empty() {
        return Ok(0);
    }
    let verbunden = bib.ordner_alben()?;
    let mut bleiben = Vec::new();
    let mut fotos: HashSet<i64> = HashSet::new();
    for v in verbunden.iter().cloned() {
        match bib.album_erstellt_inkl_geloescht(v.album)? {
            // Album endgültig weg (oder die Nummer gehört inzwischen einem anderen Album) → Verbindung vergessen
            None => continue,
            Some((erstellt, _)) if erstellt != v.erstellt_am => continue,
            // Gerade gelöscht (noch rückgängig zu machen) → nichts einsortieren, Verbindung aber behalten
            Some((_, true)) => {
                bleiben.push(v);
                continue;
            }
            Some((_, false)) => {}
        }
        let wurzel = PathBuf::from(&v.ordner);
        // Innerhalb desselben Ordners verschoben: war schon dran – nicht erneut einsortieren
        // (sonst käme ein von Hand herausgenommenes Foto zurück)
        let zuordnung: Vec<(PathBuf, i64)> = dazu
            .iter()
            .filter(|(d, _, alt)| d.starts_with(&wurzel) && !alt.as_ref().is_some_and(|a| Path::new(a).starts_with(&wurzel)))
            .map(|(d, id, _)| (d.clone(), *id))
            .collect();
        if !zuordnung.is_empty() {
            let plan = OrdnerAlben { ziel: OrdnerZiel::Vorhanden { album: v.album }, unteralben: v.unteralben };
            crate::ordner::einsortieren(bib, std::slice::from_ref(&wurzel), &zuordnung, &plan)?;
            fotos.extend(zuordnung.iter().map(|(_, id)| *id));
        }
        bleiben.push(v);
    }
    if bleiben.len() != verbunden.len() {
        bib.ordner_alben_setzen(&bleiben)?;
    }
    Ok(fotos.len())
}

impl Bibliothek {
    /// Die gewählten Ordner; `None`, solange noch nie gewählt wurde (dann schlägt die Oberfläche „Kamera“ vor).
    pub fn an_ort_ordner(&self) -> Ergebnis<Option<Vec<PathBuf>>> {
        Ok(self.einstellung(ORDNER)?.map(|w| {
            serde_json::from_str::<Vec<String>>(&w).unwrap_or_default().into_iter().map(PathBuf::from).collect()
        }))
    }

    pub fn an_ort_ordner_setzen(&self, ordner: &[String]) -> Ergebnis<()> {
        let mut liste: Vec<&String> = ordner.iter().filter(|o| Path::new(o).is_absolute()).collect();
        liste.sort();
        liste.dedup();
        let wert = serde_json::to_string(&liste).map_err(|e| crate::fehler::Fehler::Sonstiges(e.to_string()))?;
        self.einstellung_setzen(ORDNER, &wert)?;
        // Abgewählte Ordner wachsen nicht mehr mit ihrem Album mit
        let mut verbunden = self.ordner_alben()?;
        let vorher = verbunden.len();
        verbunden.retain(|v| liste.contains(&&v.ordner));
        if verbunden.len() != vorher {
            self.ordner_alben_setzen(&verbunden)?;
        }
        protokoll::schreiben(&format!("Handy-Ordner gewählt: {}", liste.len()));
        Ok(())
    }

    /// Ordner, deren neue Fotos von selbst in ein Album kommen
    pub fn ordner_alben(&self) -> Ergebnis<Vec<OrdnerAlbum>> {
        Ok(self.einstellung(ORDNER_ALBEN)?.and_then(|w| serde_json::from_str(&w).ok()).unwrap_or_default())
    }

    /// Verbindungen zu Alben vergessen, die es nicht mehr gibt (nach dem endgültigen Löschen)
    pub(crate) fn ordner_alben_aufraeumen(&self) -> Ergebnis<()> {
        let verbunden = self.ordner_alben()?;
        let mut bleiben = Vec::new();
        for v in &verbunden {
            if self.album_erstellt_inkl_geloescht(v.album)?.is_some_and(|(e, _)| e == v.erstellt_am) {
                bleiben.push(v.clone());
            }
        }
        if bleiben.len() != verbunden.len() {
            self.ordner_alben_setzen(&bleiben)?;
        }
        Ok(())
    }

    fn ordner_alben_setzen(&self, liste: &[OrdnerAlbum]) -> Ergebnis<()> {
        let wert = serde_json::to_string(liste).map_err(|e| crate::fehler::Fehler::Sonstiges(e.to_string()))?;
        self.einstellung_setzen(ORDNER_ALBEN, &wert)
    }

    /// Anlegezeit eines (nicht gelöschten) Albums
    fn album_erstellt(&self, album: i64) -> Ergebnis<Option<String>> {
        Ok(self
            .db()
            .query_row("SELECT erstellt_am FROM alben WHERE id = ?1 AND geloescht_am IS NULL", [album], |r| r.get(0))
            .optional()?)
    }

    /// Anlegezeit und „gerade gelöscht?“ eines Albums; `None`, wenn es das Album nicht (mehr) gibt
    fn album_erstellt_inkl_geloescht(&self, album: i64) -> Ergebnis<Option<(String, bool)>> {
        Ok(self
            .db()
            .query_row("SELECT erstellt_am, geloescht_am IS NOT NULL FROM alben WHERE id = ?1", [album], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?)
    }

    /// Alle Fundstellen: Pfad → (Fingerabdruck, Größe, Änderungszeit)
    pub fn fundstellen(&self) -> Ergebnis<HashMap<String, (String, u64, String)>> {
        let db = self.db();
        let mut st = db.prepare("SELECT datei, sha256, groesse, geaendert FROM fundstellen")?;
        let z = st.query_map([], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get::<_, i64>(2)? as u64, r.get(3)?))))?;
        Ok(z.collect::<Result<_, _>>()?)
    }

    fn fundstelle_setzen(&self, datei: &str, sha256: &str, groesse: u64, geaendert: &str) -> Ergebnis<()> {
        self.db().execute(
            "INSERT INTO fundstellen (datei, sha256, groesse, geaendert) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(datei) DO UPDATE SET sha256 = excluded.sha256, groesse = excluded.groesse, geaendert = excluded.geaendert",
            params![datei, sha256, groesse as i64, geaendert],
        )?;
        Ok(())
    }

    fn fundstelle_entfernen(&self, datei: &str) -> Ergebnis<()> {
        self.db().execute("DELETE FROM fundstellen WHERE datei = ?1", [datei])?;
        Ok(())
    }

    /// Neuer Leser-Stand: Fundstellen von Dateien vergessen, die nicht in der Fotothek sind (und nicht ausgeblendet),
    /// damit sie beim Durchsehen noch einmal gelesen werden – einmal je Stand.
    fn uebergangene_vergessen(&self) -> Ergebnis<()> {
        if self.einstellung(LESER)?.as_deref() == Some(LESER_STAND) {
            return Ok(());
        }
        let n = self.db().execute(
            "DELETE FROM fundstellen
             WHERE sha256 NOT IN (SELECT sha256 FROM fotos) AND sha256 NOT IN (SELECT sha256 FROM ausgeblendet)",
            [],
        )?;
        self.einstellung_setzen(LESER, LESER_STAND)?;
        protokoll::schreiben(&format!("Handy-Leser Stand {LESER_STAND}: {n} übergangene Dateien werden neu gelesen"));
        Ok(())
    }

    pub fn ist_ausgeblendet(&self, sha256: &str) -> Ergebnis<bool> {
        let db = self.db();
        Ok(db.query_row("SELECT 1 FROM ausgeblendet WHERE sha256 = ?1", [sha256], |_| Ok(())).optional()?.is_some())
    }

    /// Foto an Ort und Stelle aus der Fotothek entfernt (Papierkorb geleert): beim Durchsehen nicht wieder aufnehmen.
    pub(crate) fn ausblenden(tx: &rusqlite::Transaction, sha256: &str) -> Ergebnis<()> {
        tx.execute(
            "INSERT OR IGNORE INTO ausgeblendet (sha256, seit) VALUES (?1, ?2)",
            params![sha256, crate::alben::jetzt_genau()],
        )?;
        Ok(())
    }

    /// Liegt das Foto an Ort und Stelle und fehlt seine Datei, wird `neuer_ort` gemerkt. Rückgabe: der alte Ort, falls umgemerkt
    fn an_ort_wiedergefunden(&self, id: i64, neuer_ort: &str) -> Ergebnis<Option<String>> {
        let db = self.db();
        let datei: String = db.query_row("SELECT datei FROM fotos WHERE id = ?1", [id], |r| r.get(0))?;
        if !ist_an_ort(&datei) || datei == neuer_ort || Path::new(&datei).exists() {
            return Ok(None);
        }
        db.execute("UPDATE fotos SET datei = ?2 WHERE id = ?1", params![id, neuer_ort])?;
        protokoll::schreiben(&format!("Foto {id} wiedergefunden"));
        Ok(Some(datei))
    }

    /// Die Datei an `datei` hat jetzt anderen Inhalt (in der Galerie bearbeitet o. Ä.): Das Foto dort übernimmt
    /// den neuen Inhalt, Alben, Herz, Schlagwörter usw. bleiben. Rückgabe: Nummer des aufgefrischten Fotos
    fn an_ort_auffrischen(&self, datei: &str, alter_sha: &str, neuer_sha: &str, groesse: u64) -> Ergebnis<Option<i64>> {
        let id: Option<i64> = {
            let db = self.db();
            db.query_row("SELECT id FROM fotos WHERE datei = ?1 AND sha256 = ?2", params![datei, alter_sha], |r| r.get(0))
                .optional()?
        };
        let Some(id) = id else { return Ok(None) };
        // Gibt es den neuen Inhalt schon als eigenes Foto, bleibt alles, wie es ist
        if self.id_von_sha(neuer_sha)?.is_some() {
            return Ok(None);
        }
        let info = crate::bildinfo::lesen(Path::new(datei)).ok();
        let mut db = self.db();
        let tx = db.transaction()?;
        tx.execute(
            "UPDATE fotos SET sha256 = ?2, groesse = ?3, vorschau = 0 WHERE id = ?1",
            params![id, neuer_sha, groesse as i64],
        )?;
        if let Some(i) = info {
            tx.execute(
                "UPDATE fotos SET breite = ?2, hoehe = ?3, ausrichtung = ?4 WHERE id = ?1",
                params![id, i.breite, i.hoehe, i.ausrichtung],
            )?;
        }
        // Kameradaten werden im Hintergrund neu gelesen
        tx.execute("DELETE FROM foto_kameradaten WHERE foto_id = ?1", [id])?;
        tx.commit()?;
        protokoll::schreiben(&format!("Foto {id} an Ort und Stelle verändert – aufgefrischt"));
        Ok(Some(id))
    }

    /// Wie viele Fotos an Ort und Stelle (nicht im Papierkorb) haben keine Datei mehr?
    pub fn an_ort_fehlend(&self) -> Ergebnis<usize> {
        let dateien: Vec<String> = {
            let db = self.db();
            let mut st = db.prepare("SELECT datei FROM fotos WHERE im_papierkorb_seit IS NULL")?;
            let z = st.query_map([], |r| r.get(0))?;
            z.collect::<Result<_, _>>()?
        };
        Ok(dateien.iter().filter(|d| ist_an_ort(d) && !Path::new(d).exists()).count())
    }
}
