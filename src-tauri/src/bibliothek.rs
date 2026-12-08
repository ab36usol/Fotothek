//! Die Bibliothek: ein Ordner mit allen Fotos (je Foto genau eine Datei),
//! den Vorschaubildern und der Datenbank.
//!
//! Aufbau:
//!   <wurzel>/fotothek.db               Datenbank (Alben, Schlagwörter … nur Verweise)
//!   <wurzel>/library/JJJJ/MM/<sha256>.<endung>
//!   <wurzel>/library/.unfertig/        halbfertige Kopien (werden beim Start gelöscht)
//!   <wurzel>/vorschau/<ab>/<sha256>.jpg Vorschaubilder (jederzeit neu erzeugbar)

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use crate::bildinfo::Format;
use crate::db;
use crate::metadaten::{self, Feld, Gelesen, Kameradaten};
use crate::fehler::{Ergebnis, Fehler};

pub const DATENBANK_NAME: &str = "fotothek.db";
pub const FOTO_ORDNER: &str = "library";
pub const UNFERTIG_ORDNER: &str = ".unfertig";
pub const VORSCHAU_ORDNER: &str = "vorschau";

pub struct Bibliothek {
    wurzel: PathBuf,
    db: Mutex<Connection>,
    /// Auf derselben Festplatte verknüpfen (Hardlink) statt kopieren – spart Platz.
    /// Entscheidung des Nutzers vom 3.12.2026; abschaltbar für Tests und spätere Einstellungen.
    verknuepfen: AtomicBool,
}

/// Kurzinfo für das Raster.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FotoKurz {
    pub id: i64,
    pub zeit: String,
    pub v: u8,
    /// Favorit (Herz)
    pub fav: bool,
    /// Nur bei Videos: Länge in Millisekunden
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dauer: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FotoDetails {
    pub id: i64,
    pub zeit: String,
    pub zeit_aus_aufnahme: bool,
    pub breite: u32,
    pub hoehe: u32,
    pub original_name: String,
    pub groesse: u64,
    pub endung: String,
    pub hinzugefuegt_am: String,
    pub kamera: Option<Kameradaten>,
    /// Alben, in denen das Foto ist
    pub alben: Vec<crate::alben::AlbumKurz>,
    pub favorit: bool,
    pub schlagwoerter: Vec<crate::schlagwoerter::SchlagwortKurz>,
    /// „Lucca, Toskana, Italien“ – falls das Foto Koordinaten hat
    pub ort: Option<crate::orte::OrtName>,
    /// Breite und Länge (von Hand gesetzt oder von der Kamera)
    pub lage: Option<(f64, f64)>,
    /// Ursprüngliches Datum, falls das Datum von Hand geändert wurde
    pub zeit_vorher: Option<String>,
    /// Ort von Hand gesetzt
    pub ort_von_hand: bool,
    /// Bearbeitet (gedreht, zugeschnitten, Farben) – das Original bleibt unverändert
    pub bearbeitet: bool,
    /// Eigene Beschreibung
    pub beschreibung: Option<String>,
    /// Nur bei Videos: Länge in Millisekunden
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dauer: Option<i64>,
}

/// Was man braucht, um eine Bilddatei zu finden.
#[derive(Debug, Clone)]
pub struct FotoDatei {
    pub id: i64,
    pub sha256: String,
    pub datei: PathBuf,
    pub format: Format,
    pub ausrichtung: u16,
}

/// Neuer Eintrag beim Hinzufügen.
pub struct NeuesFoto<'a> {
    pub sha256: &'a str,
    pub datei_relativ: &'a str,
    pub endung: &'a str,
    pub groesse: u64,
    pub breite: u32,
    pub hoehe: u32,
    pub ausrichtung: u16,
    pub aufnahme_zeit: &'a str,
    pub zeit_aus_aufnahme: bool,
    pub original_name: &'a str,
    pub original_pfad: &'a str,
    pub meta: &'a Gelesen,
    pub datei_geaendert: Option<String>,
    /// Nur bei Videos: Länge in Millisekunden
    pub dauer_ms: Option<u64>,
}

const KAMERA_SPALTEN: &[&str] = &[
    "foto_id", "version", "hersteller", "modell", "seriennummer", "objektiv", "objektiv_hersteller",
    "objektiv_seriennummer", "brennweite", "brennweite_kb", "blende", "belichtungszeit", "iso",
    "belichtungskorrektur", "blitz", "belichtungsprogramm", "messmethode", "weissabgleich", "farbraum",
    "software", "fotograf", "copyright", "titel", "beschreibung", "bewertung", "farbmarkierung", "stichwoerter",
    "gps_breite", "gps_laenge", "gps_hoehe", "zeitzone", "datei_geaendert", "alle_felder", "xmp",
];

/// Speichert (oder ersetzt) die Kameradaten eines Fotos. Ein bekanntes Datei-Änderungsdatum bleibt erhalten.
fn kameradaten_schreiben(db: &Connection, foto_id: i64, g: &Gelesen, datei_geaendert: Option<&str>) -> Ergebnis<()> {
    let platzhalter: Vec<String> = (1..=KAMERA_SPALTEN.len()).map(|i| format!("?{i}")).collect();
    let aktualisieren: Vec<String> = KAMERA_SPALTEN[1..]
        .iter()
        .map(|s| {
            if *s == "datei_geaendert" {
                "datei_geaendert = COALESCE(excluded.datei_geaendert, datei_geaendert)".to_string()
            } else {
                format!("{s} = excluded.{s}")
            }
        })
        .collect();
    let sql = format!(
        "INSERT INTO foto_kameradaten ({}) VALUES ({}) ON CONFLICT(foto_id) DO UPDATE SET {}",
        KAMERA_SPALTEN.join(", "),
        platzhalter.join(", "),
        aktualisieren.join(", ")
    );
    let k = &g.kamera;
    let stichwoerter = (!k.stichwoerter.is_empty()).then(|| serde_json::to_string(&k.stichwoerter).unwrap_or_default());
    let alle = serde_json::to_string(&g.alle_felder).unwrap_or_else(|_| "[]".into());
    db.prepare_cached(&sql)?.execute(params![
        foto_id,
        metadaten::VERSION,
        k.hersteller,
        k.modell,
        k.seriennummer,
        k.objektiv,
        k.objektiv_hersteller,
        k.objektiv_seriennummer,
        k.brennweite,
        k.brennweite_kb,
        k.blende,
        k.belichtungszeit,
        k.iso,
        k.belichtungskorrektur,
        k.blitz,
        k.belichtungsprogramm,
        k.messmethode,
        k.weissabgleich,
        k.farbraum,
        k.software,
        k.fotograf,
        k.copyright,
        k.titel,
        k.beschreibung,
        k.bewertung,
        k.farbmarkierung,
        stichwoerter,
        k.gps_breite,
        k.gps_laenge,
        k.gps_hoehe,
        k.zeitzone,
        datei_geaendert,
        alle,
        g.xmp,
    ])?;
    crate::schlagwoerter::automatisch_vergeben(db, foto_id, &k.stichwoerter)?;
    Ok(())
}

fn kameradaten_aus_zeile(r: &rusqlite::Row) -> rusqlite::Result<Kameradaten> {
    let stichwoerter: Option<String> = r.get("stichwoerter")?;
    Ok(Kameradaten {
        hersteller: r.get("hersteller")?,
        modell: r.get("modell")?,
        seriennummer: r.get("seriennummer")?,
        objektiv: r.get("objektiv")?,
        objektiv_hersteller: r.get("objektiv_hersteller")?,
        objektiv_seriennummer: r.get("objektiv_seriennummer")?,
        brennweite: r.get("brennweite")?,
        brennweite_kb: r.get("brennweite_kb")?,
        blende: r.get("blende")?,
        belichtungszeit: r.get("belichtungszeit")?,
        iso: r.get("iso")?,
        belichtungskorrektur: r.get("belichtungskorrektur")?,
        blitz: r.get("blitz")?,
        belichtungsprogramm: r.get("belichtungsprogramm")?,
        messmethode: r.get("messmethode")?,
        weissabgleich: r.get("weissabgleich")?,
        farbraum: r.get("farbraum")?,
        software: r.get("software")?,
        fotograf: r.get("fotograf")?,
        copyright: r.get("copyright")?,
        titel: r.get("titel")?,
        beschreibung: r.get("beschreibung")?,
        bewertung: r.get("bewertung")?,
        farbmarkierung: r.get("farbmarkierung")?,
        stichwoerter: stichwoerter.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(),
        gps_breite: r.get("gps_breite")?,
        gps_laenge: r.get("gps_laenge")?,
        gps_hoehe: r.get("gps_hoehe")?,
        zeitzone: r.get("zeitzone")?,
        datei_geaendert: r.get("datei_geaendert")?,
    })
}

impl Bibliothek {
    /// Öffnet die Bibliothek im angegebenen Ordner (legt ihn bei Bedarf an).
    pub fn oeffnen(wurzel: &Path) -> Ergebnis<Bibliothek> {
        fs::create_dir_all(wurzel.join(FOTO_ORDNER))?;
        fs::create_dir_all(wurzel.join(VORSCHAU_ORDNER))?;
        let bib = Bibliothek {
            wurzel: wurzel.to_path_buf(),
            db: Mutex::new(db::oeffnen(&wurzel.join(DATENBANK_NAME))?),
            verknuepfen: AtomicBool::new(true),
        };
        bib.unfertiges_aufraeumen();
        match bib.geloeschte_alben_entfernen() {
            Ok(0) => {}
            Ok(n) => crate::protokoll::schreiben(&format!("{n} gelöschte Alben endgültig entfernt")),
            Err(e) => crate::protokoll::schreiben(&format!("Gelöschte Alben entfernen: {e}")),
        }
        match bib.automatische_schlagwoerter_nachtragen() {
            Ok(0) => {}
            Ok(n) => crate::protokoll::schreiben(&format!("Stichwörter von {n} Fotos als Schlagwörter übernommen")),
            Err(e) => crate::protokoll::schreiben(&format!("Automatische Schlagwörter: {e}")),
        }
        Ok(bib)
    }

    pub fn verknuepfen_erlaubt(&self) -> bool {
        self.verknuepfen.load(Ordering::Relaxed)
    }

    pub fn verknuepfen_setzen(&self, an: bool) {
        self.verknuepfen.store(an, Ordering::Relaxed);
    }

    pub fn wurzel(&self) -> &Path {
        &self.wurzel
    }

    pub fn db(&self) -> MutexGuard<'_, Connection> {
        // Ein abgestürzter Thread soll die Bibliothek nicht dauerhaft sperren.
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn unfertig_ordner(&self) -> PathBuf {
        self.wurzel.join(FOTO_ORDNER).join(UNFERTIG_ORDNER)
    }

    /// Reste eines abgebrochenen Hinzufügens entfernen (nach Absturz oder Stromausfall).
    /// Ist ein Rest eine Verknüpfung, wird nur dieser Name entfernt – das Original bleibt.
    fn unfertiges_aufraeumen(&self) {
        let ordner = self.unfertig_ordner();
        if let Ok(eintraege) = fs::read_dir(&ordner) {
            for e in eintraege.flatten() {
                let _ = fs::remove_file(e.path());
            }
        }
    }

    /// Relativer Ablagepfad: library/JJJJ/MM/<sha>.<endung> (immer mit '/').
    pub fn ablage_relativ(zeit: &str, sha256: &str, endung: &str) -> String {
        let jahr = &zeit[0..4];
        let monat = &zeit[5..7];
        format!("{FOTO_ORDNER}/{jahr}/{monat}/{sha256}.{endung}")
    }

    /// Ort der Datei eines Fotos. `datei` ist meist relativ zur Bibliothek (`library/…`);
    /// bei Fotos an Ort und Stelle (Handy, siehe `an_ort.rs`) ein absoluter Pfad.
    pub fn absolut(&self, relativ: &str) -> PathBuf {
        if crate::an_ort::ist_an_ort(relativ) {
            return PathBuf::from(relativ);
        }
        let mut p = self.wurzel.clone();
        for teil in relativ.split('/') {
            p.push(teil);
        }
        p
    }

    pub fn vorschau_pfad(&self, sha256: &str) -> PathBuf {
        self.wurzel.join(VORSCHAU_ORDNER).join(&sha256[0..2]).join(format!("{sha256}.jpg"))
    }

    /// Großansicht als JPEG für Formate, die das Fenster nicht zeigen kann (iPhone-Fotos)
    pub fn grossbild_pfad(&self, sha256: &str) -> PathBuf {
        self.wurzel.join(VORSCHAU_ORDNER).join(&sha256[0..2]).join(format!("{sha256}-gross.jpg"))
    }

    // ---------- Einstellungen ----------

    pub fn einstellung(&self, schluessel: &str) -> Ergebnis<Option<String>> {
        let db = self.db();
        Ok(db
            .query_row("SELECT wert FROM einstellungen WHERE schluessel = ?1", [schluessel], |r| r.get(0))
            .optional()?)
    }

    pub fn einstellung_setzen(&self, schluessel: &str, wert: &str) -> Ergebnis<()> {
        let db = self.db();
        db.execute(
            "INSERT INTO einstellungen (schluessel, wert) VALUES (?1, ?2)
             ON CONFLICT(schluessel) DO UPDATE SET wert = excluded.wert",
            params![schluessel, wert],
        )?;
        Ok(())
    }

    // ---------- Abfragen ----------

    /// Nummer des Fotos mit diesem Inhalt, falls schon vorhanden.
    pub fn id_von_sha(&self, sha256: &str) -> Ergebnis<Option<i64>> {
        let db = self.db();
        Ok(db.query_row("SELECT id FROM fotos WHERE sha256 = ?1", [sha256], |r| r.get(0)).optional()?)
    }

    pub fn eintragen(&self, f: &NeuesFoto) -> Ergebnis<i64> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let jetzt = crate::bildinfo::zeit_text(&chrono::Local::now().naive_local());
        tx.execute(
            "INSERT INTO fotos (sha256, datei, endung, groesse, breite, hoehe, ausrichtung,
                                aufnahme_zeit, zeit_aus_aufnahme, original_name, original_pfad, hinzugefuegt_am, dauer_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                f.sha256,
                f.datei_relativ,
                f.endung,
                f.groesse as i64,
                f.breite,
                f.hoehe,
                f.ausrichtung,
                f.aufnahme_zeit,
                f.zeit_aus_aufnahme,
                f.original_name,
                f.original_pfad,
                jetzt,
                f.dauer_ms.map(|d| d as i64)
            ],
        )?;
        let id = tx.last_insert_rowid();
        kameradaten_schreiben(&tx, id, f.meta, f.datei_geaendert.as_deref())?;
        tx.commit()?;
        Ok(id)
    }

    // ---------- Kameradaten ----------

    /// Fotos ohne Kameradaten oder mit älterem Auslese-Stand (zum Nachtragen im Hintergrund).
    pub fn fotos_fuer_kameradaten(&self, anzahl: usize) -> Ergebnis<Vec<(i64, PathBuf)>> {
        let roh: Vec<(i64, String)> = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT f.id, f.datei FROM fotos f
                 LEFT JOIN foto_kameradaten k ON k.foto_id = f.id
                 WHERE k.foto_id IS NULL OR k.version < ?1
                 ORDER BY f.id LIMIT ?2",
            )?;
            let z = st.query_map(params![metadaten::VERSION, anzahl as i64], |r| Ok((r.get(0)?, r.get(1)?)))?;
            z.collect::<Result<Vec<_>, _>>()?
        };
        Ok(roh.into_iter().map(|(id, rel)| (id, self.absolut(&rel))).collect())
    }

    pub fn kameradaten_nachtragen(&self, eintraege: &[(i64, Gelesen)]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        for (id, g) in eintraege {
            kameradaten_schreiben(&tx, *id, g, None)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn kameradaten(&self, id: i64) -> Ergebnis<Option<Kameradaten>> {
        let db = self.db();
        Ok(db
            .query_row("SELECT * FROM foto_kameradaten WHERE foto_id = ?1", [id], kameradaten_aus_zeile)
            .optional()?)
    }

    /// Alle lesbaren Felder (Experten-Ansicht).
    pub fn alle_kameradaten(&self, id: i64) -> Ergebnis<Vec<Feld>> {
        let db = self.db();
        let json: Option<String> = db
            .query_row("SELECT alle_felder FROM foto_kameradaten WHERE foto_id = ?1", [id], |r| r.get(0))
            .optional()?
            .flatten();
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    /// Alle Fotos außerhalb des Papierkorbs, neueste zuerst.
    pub fn alle_fotos(&self) -> Ergebnis<Vec<FotoKurz>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT id, aufnahme_zeit, vorschau, favorit, dauer_ms FROM fotos
             WHERE im_papierkorb_seit IS NULL
             ORDER BY aufnahme_zeit DESC, id DESC",
        )?;
        let zeilen = st.query_map([], |r| Ok(FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)?, fav: r.get(3)?, dauer: r.get(4)? }))?;
        Ok(zeilen.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn anzahl_fotos(&self) -> Ergebnis<i64> {
        let db = self.db();
        Ok(db.query_row("SELECT COUNT(*) FROM fotos WHERE im_papierkorb_seit IS NULL", [], |r| r.get(0))?)
    }

    pub fn foto_details(&self, id: i64) -> Ergebnis<FotoDetails> {
        let mut d = {
            let db = self.db();
            db.query_row(
                "SELECT id, aufnahme_zeit, zeit_aus_aufnahme, breite, hoehe, original_name, groesse, endung,
                        hinzugefuegt_am, favorit, beschreibung, dauer_ms
                 FROM fotos WHERE id = ?1",
                [id],
                |r| {
                    Ok(FotoDetails {
                        id: r.get(0)?,
                        zeit: r.get(1)?,
                        zeit_aus_aufnahme: r.get(2)?,
                        breite: r.get(3)?,
                        hoehe: r.get(4)?,
                        original_name: r.get(5)?,
                        groesse: r.get::<_, i64>(6)? as u64,
                        endung: r.get(7)?,
                        hinzugefuegt_am: r.get(8)?,
                        favorit: r.get(9)?,
                        kamera: None,
                        alben: Vec::new(),
                        schlagwoerter: Vec::new(),
                        ort: None,
                        lage: None,
                        zeit_vorher: None,
                        ort_von_hand: false,
                        bearbeitet: false,
                        beschreibung: r.get(10)?,
                        dauer: r.get(11)?,
                    })
                },
            )?
        };
        d.kamera = self.kameradaten(id)?;
        d.alben = self.alben_von_foto(id)?;
        d.schlagwoerter = self.schlagwoerter_von_foto(id)?;
        d.ort = self.ort_von_foto(id)?;
        d.lage = self.lage_von_foto(id)?;
        (d.zeit_vorher, d.ort_von_hand) = self.von_hand(id)?;
        d.bearbeitet = self.bearbeitung(id)?.is_some();
        Ok(d)
    }

    pub fn foto_datei(&self, id: i64) -> Ergebnis<FotoDatei> {
        let (sha256, rel, endung, ausrichtung): (String, String, String, u16) = {
            let db = self.db();
            db.query_row("SELECT sha256, datei, endung, ausrichtung FROM fotos WHERE id = ?1", [id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
        };
        let format = Format::aus_endung(&endung).ok_or_else(|| Fehler::Sonstiges(format!("Endung {endung}")))?;
        Ok(FotoDatei { id, datei: self.absolut(&rel), sha256, format, ausrichtung })
    }

    /// Nächste Fotos ohne Vorschau, neueste zuerst (die sieht man oben im Raster zuerst).
    pub fn offene_vorschauen(&self, anzahl: usize) -> Ergebnis<Vec<FotoDatei>> {
        let roh: Vec<(i64, String, String, String, u16)> = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT id, sha256, datei, endung, ausrichtung FROM fotos
                 WHERE vorschau = 0 ORDER BY aufnahme_zeit DESC LIMIT ?1",
            )?;
            let z = st.query_map([anzahl as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?;
            z.collect::<Result<Vec<_>, _>>()?
        };
        Ok(roh
            .into_iter()
            .filter_map(|(id, sha256, rel, endung, ausrichtung)| {
                Some(FotoDatei { id, datei: self.absolut(&rel), sha256, format: Format::aus_endung(&endung)?, ausrichtung })
            })
            .collect())
    }

    pub fn anzahl_offene_vorschauen(&self) -> Ergebnis<i64> {
        let db = self.db();
        Ok(db.query_row("SELECT COUNT(*) FROM fotos WHERE vorschau = 0", [], |r| r.get(0))?)
    }

    /// Videos ohne Vorschaubild beim Start noch einmal versuchen – vielleicht wurde inzwischen die
    /// Windows-Erweiterung (HEVC) installiert. Liefert die Anzahl.
    pub fn video_vorschauen_neu_versuchen(&self) -> Ergebnis<usize> {
        let db = self.db();
        Ok(db.execute("UPDATE fotos SET vorschau = 0 WHERE vorschau = 2 AND dauer_ms IS NOT NULL", [])?)
    }

    pub fn vorschau_status_setzen(&self, status: &[(i64, u8)]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        {
            let mut st = tx.prepare_cached("UPDATE fotos SET vorschau = ?2 WHERE id = ?1")?;
            for (id, v) in status {
                st.execute(params![id, v])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ablagepfad_hat_jahr_monat_und_fingerabdruck() {
        assert_eq!(
            Bibliothek::ablage_relativ("2024-07-14T10:22:01", "abcdef", "jpg"),
            "library/2024/07/abcdef.jpg"
        );
    }

    #[test]
    fn unfertige_kopien_werden_beim_oeffnen_entfernt() {
        let ordner = tempfile::tempdir().unwrap();
        let bib = Bibliothek::oeffnen(ordner.path()).unwrap();
        let unfertig = bib.unfertig_ordner();
        fs::create_dir_all(&unfertig).unwrap();
        fs::write(unfertig.join("abc.tmp"), b"halb").unwrap();
        drop(bib);
        let bib = Bibliothek::oeffnen(ordner.path()).unwrap();
        assert_eq!(fs::read_dir(bib.unfertig_ordner()).unwrap().count(), 0);
    }
}
