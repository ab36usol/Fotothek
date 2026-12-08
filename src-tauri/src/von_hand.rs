//! Datum und Ort von Hand: wenn die Kamera ein falsches Datum oder keinen Ort gespeichert hat.
//!
//! Alles steht nur in der Datenbank, die Fotodatei bleibt unverändert. Das ursprüngliche Datum wird
//! aufgehoben (`fotos.zeit_vorher`) und lässt sich jederzeit wiederherstellen. Ein Ort von Hand
//! (`foto_ort_von_hand`) gilt vor den Koordinaten der Kamera; entfernt man ihn, gelten diese wieder.
//! Jede Änderung liefert den vorherigen Stand zurück – damit funktioniert „Rückgängig“.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::bibliothek::Bibliothek;
use crate::fehler::{Ergebnis, Fehler};

/// Datum eines Fotos vor einer Änderung (für „Rückgängig“).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatumVorher {
    pub id: i64,
    pub zeit: String,
    pub zeit_vorher: Option<String>,
}

/// Ort von Hand vor einer Änderung (für „Rückgängig“). `None` = es gab keinen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrtVorher {
    pub id: i64,
    pub lage: Option<(f64, f64)>,
}

/// Prüft „JJJJ-MM-TT“ und optional „HH:MM“ und liefert die Uhrzeit-Ergänzung „HH:MM:00“.
fn datum_pruefen(datum: &str, uhrzeit: Option<&str>) -> Ergebnis<Option<String>> {
    let falsch = || Fehler::Sonstiges(format!("ungültiges Datum {datum} {uhrzeit:?}"));
    let d = chrono::NaiveDate::parse_from_str(datum, "%Y-%m-%d").map_err(|_| falsch())?;
    if datum.len() != 10 || !(1800..=2200).contains(&chrono::Datelike::year(&d)) {
        return Err(falsch());
    }
    match uhrzeit.map(str::trim).filter(|u| !u.is_empty()) {
        None => Ok(None),
        Some(u) => {
            let t = chrono::NaiveTime::parse_from_str(u, "%H:%M").map_err(|_| falsch())?;
            Ok(Some(t.format("%H:%M:%S").to_string()))
        }
    }
}

fn jetzt() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

impl Bibliothek {
    fn daten_vorher(tx: &rusqlite::Transaction, fotos: &[i64]) -> Ergebnis<Vec<DatumVorher>> {
        let mut st = tx.prepare_cached("SELECT aufnahme_zeit, zeit_vorher FROM fotos WHERE id = ?1")?;
        let mut aus = Vec::with_capacity(fotos.len());
        for &id in fotos {
            if let Some((zeit, zeit_vorher)) = st.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).optional()? {
                aus.push(DatumVorher { id, zeit, zeit_vorher });
            }
        }
        Ok(aus)
    }

    /// Neues Datum für Fotos („JJJJ-MM-TT“). Mit Uhrzeit („HH:MM“) bekommen alle diese Uhrzeit,
    /// ohne Uhrzeit behält jedes Foto seine eigene. Liefert den Stand vorher.
    pub fn datum_setzen(&self, fotos: &[i64], datum: &str, uhrzeit: Option<&str>) -> Ergebnis<Vec<DatumVorher>> {
        let zeit = datum_pruefen(datum, uhrzeit)?;
        let mut db = self.db();
        let tx = db.transaction()?;
        let vorher = Self::daten_vorher(&tx, fotos)?;
        {
            let mut st = tx.prepare_cached(
                // Ursprüngliches Datum nur beim ersten Ändern merken; landet man wieder dort, ist nichts mehr geändert
                "UPDATE fotos SET zeit_vorher = CASE WHEN ?2 = COALESCE(zeit_vorher, aufnahme_zeit) THEN NULL
                                                    ELSE COALESCE(zeit_vorher, aufnahme_zeit) END,
                                  aufnahme_zeit = ?2, datum_am = ?3
                 WHERE id = ?1",
            )?;
            let am = crate::uebertragen::jetzt();
            for v in &vorher {
                let uhr = zeit.clone().unwrap_or_else(|| v.zeit.get(11..19).unwrap_or("12:00:00").to_string());
                st.execute(params![v.id, format!("{datum}T{uhr}"), am])?;
            }
        }
        tx.commit()?;
        Ok(vorher)
    }

    /// Ursprüngliches Datum (aus der Kamera bzw. der Datei) wiederherstellen. Liefert den Stand vorher.
    pub fn datum_zuruecksetzen(&self, fotos: &[i64]) -> Ergebnis<Vec<DatumVorher>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let vorher: Vec<DatumVorher> = Self::daten_vorher(&tx, fotos)?.into_iter().filter(|v| v.zeit_vorher.is_some()).collect();
        {
            let mut st = tx.prepare_cached(
                "UPDATE fotos SET aufnahme_zeit = zeit_vorher, zeit_vorher = NULL, datum_am = ?2 WHERE id = ?1 AND zeit_vorher IS NOT NULL",
            )?;
            let am = crate::uebertragen::jetzt();
            for v in &vorher {
                st.execute(params![v.id, am])?;
            }
        }
        tx.commit()?;
        Ok(vorher)
    }

    /// „Rückgängig“: Datum genau wie vorher.
    pub fn daten_wiederherstellen(&self, liste: &[DatumVorher]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        {
            let mut st = tx.prepare_cached("UPDATE fotos SET aufnahme_zeit = ?2, zeit_vorher = ?3 WHERE id = ?1")?;
            for v in liste {
                if datum_pruefen(v.zeit.get(..10).unwrap_or(""), None).is_ok() {
                    st.execute(params![v.id, v.zeit, v.zeit_vorher])?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn orte_vorher(tx: &rusqlite::Transaction, fotos: &[i64]) -> Ergebnis<Vec<OrtVorher>> {
        let mut st = tx.prepare_cached("SELECT breite, laenge FROM foto_ort_von_hand WHERE foto_id = ?1")?;
        let mut da = tx.prepare_cached("SELECT 1 FROM fotos WHERE id = ?1")?;
        let mut aus = Vec::with_capacity(fotos.len());
        for &id in fotos {
            if !da.exists([id])? {
                continue;
            }
            let lage = st.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            aus.push(OrtVorher { id, lage });
        }
        Ok(aus)
    }

    fn orte_schreiben(&self, liste: &[OrtVorher]) -> Ergebnis<()> {
        {
            let mut db = self.db();
            let tx = db.transaction()?;
            {
                let mut setzen = tx.prepare_cached(
                    "INSERT INTO foto_ort_von_hand (foto_id, breite, laenge, gesetzt_am) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(foto_id) DO UPDATE SET breite = excluded.breite, laenge = excluded.laenge, gesetzt_am = excluded.gesetzt_am",
                )?;
                let mut weg = tx.prepare_cached("DELETE FROM foto_ort_von_hand WHERE foto_id = ?1")?;
                let zeit = jetzt();
                for o in liste {
                    match o.lage {
                        Some((b, l)) => setzen.execute(params![o.id, b, l, zeit])?,
                        None => weg.execute([o.id])?,
                    };
                }
            }
            tx.commit()?;
        }
        // Ortsnamen gleich neu bestimmen (Karte, Suche, Details)
        self.orte_nachtragen()?;
        Ok(())
    }

    /// Ort von Hand für Fotos setzen. Liefert den Stand vorher.
    pub fn ort_setzen(&self, fotos: &[i64], breite: f64, laenge: f64) -> Ergebnis<Vec<OrtVorher>> {
        if !(-90.0..=90.0).contains(&breite) || !breite.is_finite() || !laenge.is_finite() {
            return Err(Fehler::Sonstiges(format!("ungültige Koordinaten {breite} {laenge}")));
        }
        // Über die Datumsgrenze hinaus gezogene Karten liefern z. B. 190° → −170°
        let laenge = if (-180.0..=180.0).contains(&laenge) { laenge } else { (laenge + 180.0).rem_euclid(360.0) - 180.0 };
        let vorher = {
            let mut db = self.db();
            let tx = db.transaction()?;
            let v = Self::orte_vorher(&tx, fotos)?;
            tx.commit()?;
            v
        };
        let neu: Vec<OrtVorher> = vorher.iter().map(|v| OrtVorher { id: v.id, lage: Some((breite, laenge)) }).collect();
        self.orte_schreiben(&neu)?;
        Ok(vorher)
    }

    /// Ort von Hand wieder entfernen (dann gilt wieder der Ort der Kamera, falls es einen gibt).
    pub fn ort_von_hand_entfernen(&self, fotos: &[i64]) -> Ergebnis<Vec<OrtVorher>> {
        let vorher: Vec<OrtVorher> = {
            let mut db = self.db();
            let tx = db.transaction()?;
            let v = Self::orte_vorher(&tx, fotos)?;
            tx.commit()?;
            v.into_iter().filter(|o| o.lage.is_some()).collect()
        };
        let neu: Vec<OrtVorher> = vorher.iter().map(|v| OrtVorher { id: v.id, lage: None }).collect();
        self.orte_schreiben(&neu)?;
        Ok(vorher)
    }

    /// „Rückgängig“: Orte von Hand genau wie vorher.
    pub fn orte_wiederherstellen(&self, liste: &[OrtVorher]) -> Ergebnis<()> {
        self.orte_schreiben(liste)
    }

    /// Wurde Datum bzw. Ort dieses Fotos von Hand gesetzt? (für die Details)
    pub fn von_hand(&self, id: i64) -> Ergebnis<(Option<String>, bool)> {
        let db = self.db();
        let zeit_vorher: Option<String> = db.query_row("SELECT zeit_vorher FROM fotos WHERE id = ?1", [id], |r| r.get(0))?;
        let ort = db.prepare_cached("SELECT 1 FROM foto_ort_von_hand WHERE foto_id = ?1")?.exists([id])?;
        Ok((zeit_vorher, ort))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datum_wird_geprueft() {
        assert_eq!(datum_pruefen("2024-07-15", None).unwrap(), None);
        assert_eq!(datum_pruefen("2024-07-15", Some("09:05")).unwrap().as_deref(), Some("09:05:00"));
        assert_eq!(datum_pruefen("2024-07-15", Some("")).unwrap(), None);
        assert!(datum_pruefen("2024-02-30", None).is_err());
        assert!(datum_pruefen("15.07.2024", None).is_err());
        assert!(datum_pruefen("2024-07-15", Some("25:00")).is_err());
        assert!(datum_pruefen("0024-07-15", None).is_err());
    }
}
