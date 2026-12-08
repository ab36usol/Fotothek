//! Datenbank: Öffnen, robuste Einstellungen (WAL) und Migrationen.

use rusqlite::Connection;
use std::path::Path;

use crate::fehler::{Fehler, Ergebnis};

/// Alle Migrationen in Reihenfolge. Nur hinten anhängen, nie bestehende ändern!
/// Die aktuelle Version steht in `PRAGMA user_version`.
const MIGRATIONEN: &[&str] = &[
    include_str!("migrationen/0001_start.sql"),
    include_str!("migrationen/0002_kameradaten.sql"),
    include_str!("migrationen/0003_alben.sql"),
    include_str!("migrationen/0004_album_sortierung.sql"),
    include_str!("migrationen/0005_unteralben.sql"),
    include_str!("migrationen/0006_schlagwoerter.sql"),
    include_str!("migrationen/0007_schlagwort_baum.sql"),
    include_str!("migrationen/0008_orte.sql"),
    include_str!("migrationen/0009_von_hand.sql"),
    include_str!("migrationen/0010_bearbeitung.sql"),
    include_str!("migrationen/0011_beschreibung_winkel.sql"),
    include_str!("migrationen/0012_videos.sql"),
    include_str!("migrationen/0013_an_ort.sql"),
    include_str!("migrationen/0014_angaben_zeitpunkte.sql"),
];

pub fn schema_version_aktuell() -> u32 {
    MIGRATIONEN.len() as u32
}

/// Öffnet (oder erstellt) die Datenbank und bringt sie auf den neuesten Stand.
pub fn oeffnen(pfad: &Path) -> Ergebnis<Connection> {
    let mut db = Connection::open(pfad)?;
    einrichten(&db)?;
    migrieren(&mut db)?;
    Ok(db)
}

fn einrichten(db: &Connection) -> Ergebnis<()> {
    // WAL: Absturzsicher und erlaubt Lesen während des Schreibens.
    let modus: String = db.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    if !modus.eq_ignore_ascii_case("wal") {
        crate::protokoll::schreiben(&format!("Hinweis: journal_mode ist {modus}, nicht WAL"));
    }
    db.execute_batch(
        "PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )?;
    Ok(())
}

fn migrieren(db: &mut Connection) -> Ergebnis<()> {
    let version: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let ziel = schema_version_aktuell();
    if version > ziel {
        return Err(Fehler::NeuereVersion);
    }
    for (i, sql) in MIGRATIONEN.iter().enumerate().skip(version as usize) {
        let neu = (i + 1) as u32;
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", neu)?;
        tx.commit()?;
        crate::protokoll::schreiben(&format!("Datenbank auf Version {neu} gebracht"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neue_datenbank_bekommt_aktuelle_version_und_wal() {
        let ordner = tempfile::tempdir().unwrap();
        let pfad = ordner.path().join("t.db");
        let db = oeffnen(&pfad).unwrap();
        let v: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, schema_version_aktuell());
        let modus: String = db.query_row("PRAGMA journal_mode", [], |r| r.get(0)).unwrap();
        assert_eq!(modus.to_lowercase(), "wal");
        drop(db);
        // Zweites Öffnen darf nichts kaputtmachen
        let db = oeffnen(&pfad).unwrap();
        let n: i64 = db.query_row("SELECT COUNT(*) FROM fotos", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn neuere_datenbank_wird_abgelehnt() {
        let ordner = tempfile::tempdir().unwrap();
        let pfad = ordner.path().join("t.db");
        {
            let db = Connection::open(&pfad).unwrap();
            db.pragma_update(None, "user_version", 999).unwrap();
        }
        assert!(matches!(oeffnen(&pfad), Err(Fehler::NeuereVersion)));
    }
}
