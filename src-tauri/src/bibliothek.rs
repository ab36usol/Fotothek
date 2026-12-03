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
}

#[derive(Debug, Clone, Serialize)]
pub struct FotoDetails {
    pub id: i64,
    pub zeit: String,
    pub zeit_aus_aufnahme: bool,
    pub breite: u32,
    pub hoehe: u32,
    pub original_name: String,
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

    pub fn absolut(&self, relativ: &str) -> PathBuf {
        let mut p = self.wurzel.clone();
        for teil in relativ.split('/') {
            p.push(teil);
        }
        p
    }

    pub fn vorschau_pfad(&self, sha256: &str) -> PathBuf {
        self.wurzel.join(VORSCHAU_ORDNER).join(&sha256[0..2]).join(format!("{sha256}.jpg"))
    }

    // ---------- Abfragen ----------

    pub fn hat_sha(&self, sha256: &str) -> Ergebnis<bool> {
        let db = self.db();
        let gefunden: Option<i64> =
            db.query_row("SELECT id FROM fotos WHERE sha256 = ?1", [sha256], |r| r.get(0)).optional()?;
        Ok(gefunden.is_some())
    }

    pub fn eintragen(&self, f: &NeuesFoto) -> Ergebnis<i64> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let jetzt = crate::bildinfo::zeit_text(&chrono::Local::now().naive_local());
        tx.execute(
            "INSERT INTO fotos (sha256, datei, endung, groesse, breite, hoehe, ausrichtung,
                                aufnahme_zeit, zeit_aus_aufnahme, original_name, original_pfad, hinzugefuegt_am)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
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
                jetzt
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }

    /// Alle Fotos außerhalb des Papierkorbs, neueste zuerst.
    pub fn alle_fotos(&self) -> Ergebnis<Vec<FotoKurz>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT id, aufnahme_zeit, vorschau FROM fotos
             WHERE im_papierkorb_seit IS NULL
             ORDER BY aufnahme_zeit DESC, id DESC",
        )?;
        let zeilen = st.query_map([], |r| Ok(FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)? }))?;
        Ok(zeilen.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn anzahl_fotos(&self) -> Ergebnis<i64> {
        let db = self.db();
        Ok(db.query_row("SELECT COUNT(*) FROM fotos WHERE im_papierkorb_seit IS NULL", [], |r| r.get(0))?)
    }

    pub fn foto_details(&self, id: i64) -> Ergebnis<FotoDetails> {
        let db = self.db();
        Ok(db.query_row(
            "SELECT id, aufnahme_zeit, zeit_aus_aufnahme, breite, hoehe, original_name FROM fotos WHERE id = ?1",
            [id],
            |r| {
                Ok(FotoDetails {
                    id: r.get(0)?,
                    zeit: r.get(1)?,
                    zeit_aus_aufnahme: r.get(2)?,
                    breite: r.get(3)?,
                    hoehe: r.get(4)?,
                    original_name: r.get(5)?,
                })
            },
        )?)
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
