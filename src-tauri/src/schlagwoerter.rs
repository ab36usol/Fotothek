//! Schlagwörter und Favoriten: nur Angaben in der Datenbank, die Fotos bleiben unverändert.
//!
//! - Schlagwörter sind Groß/klein-unabhängig („Strand“ = „strand“, auch bei Umlauten).
//! - Automatische Schlagwörter kommen aus den Stichwörtern der Datei (z. B. aus Lightroom) und sind
//!   als `automatisch` markiert. Entfernt der Nutzer eines, kommt es nicht wieder (`schlagwoerter_abgewaehlt`).
//! - Schlagwörter ohne Fotos werden entfernt, damit die Vorschläge beim Tippen aufgeräumt bleiben.
//! - Alles, was entfernt wird, kommt als Liste zurück – damit „Rückgängig“ es genau so wiederherstellen kann.

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::alben::name_bereinigen;
use crate::bibliothek::Bibliothek;
use crate::fehler::{Ergebnis, Fehler};
use crate::sortierung;

/// Ein Schlagwort für Listen und Vorschläge.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Schlagwort {
    pub id: i64,
    pub name: String,
    /// Fotos mit diesem Schlagwort (ohne Papierkorb)
    pub anzahl: i64,
    /// Nur automatisch vergeben (aus den Stichwörtern der Dateien), nie vom Nutzer
    pub automatisch: bool,
}

/// Schlagwort an einem Foto (Großansicht).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SchlagwortKurz {
    pub id: i64,
    pub name: String,
    pub automatisch: bool,
}

/// Für „Rückgängig“: eine Verbindung Foto–Schlagwort (nach Namen, das Schlagwort kann inzwischen gelöscht sein).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SchlagwortEintrag {
    pub foto_id: i64,
    pub name: String,
    pub automatisch: bool,
}

/// Schlagwort in einer Auswahl von Fotos – wie viele davon haben es?
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SchlagwortInAuswahl {
    pub id: i64,
    pub name: String,
    pub anzahl: i64,
}

/// Groß/klein und Umlaute angleichen, damit „Äpfel“ und „äpfel“ dasselbe Schlagwort sind.
pub fn schluessel(name: &str) -> String {
    name.to_lowercase()
}

/// Alle Schlagwörter nach Schlüssel → Nummer (für viele Zuordnungen in einem Durchgang).
struct Woerter(HashMap<String, i64>);

impl Woerter {
    fn laden(db: &Connection) -> Ergebnis<Woerter> {
        let mut st = db.prepare_cached("SELECT id, name FROM schlagwoerter")?;
        let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        let mut m = HashMap::new();
        for e in z {
            let (id, name) = e?;
            m.insert(schluessel(&name), id);
        }
        Ok(Woerter(m))
    }

    fn finden(&self, name: &str) -> Option<i64> {
        self.0.get(&schluessel(name)).copied()
    }

    /// Nummer des Schlagworts; legt es an, wenn es das noch nicht gibt.
    fn holen(&mut self, db: &Connection, name: &str) -> Ergebnis<i64> {
        if let Some(id) = self.finden(name) {
            return Ok(id);
        }
        db.execute("INSERT INTO schlagwoerter (name) VALUES (?1)", [name])?;
        let id = db.last_insert_rowid();
        self.0.insert(schluessel(name), id);
        Ok(id)
    }
}

/// Schlagwörter ohne Fotos entfernen.
pub(crate) fn verwaiste_entfernen(db: &Connection) -> Ergebnis<()> {
    db.execute(
        "DELETE FROM schlagwoerter WHERE id NOT IN (SELECT DISTINCT schlagwort_id FROM foto_schlagwoerter)",
        [],
    )?;
    Ok(())
}

/// Stichwörter aus der Datei als automatische Schlagwörter vergeben (beim Hinzufügen und Nachlesen).
/// Vom Nutzer früher entfernte bleiben weg; schon vorhandene Verbindungen bleiben, wie sie sind.
pub(crate) fn automatisch_vergeben(db: &Connection, foto_id: i64, stichwoerter: &[String]) -> Ergebnis<()> {
    if stichwoerter.is_empty() {
        return Ok(());
    }
    let abgewaehlt: HashSet<String> = {
        let mut st = db.prepare_cached("SELECT name FROM schlagwoerter_abgewaehlt WHERE foto_id = ?1")?;
        let z = st.query_map([foto_id], |r| r.get::<_, String>(0))?;
        z.collect::<Result<_, _>>()?
    };
    let mut woerter = Woerter::laden(db)?;
    let mut st = db.prepare_cached(
        "INSERT OR IGNORE INTO foto_schlagwoerter (foto_id, schlagwort_id, automatisch) VALUES (?1, ?2, 1)",
    )?;
    for wort in stichwoerter {
        let Ok(name) = name_bereinigen(wort) else { continue };
        if abgewaehlt.contains(&schluessel(&name)) {
            continue;
        }
        let id = woerter.holen(db, &name)?;
        st.execute(params![foto_id, id])?;
    }
    Ok(())
}

fn eintraege_lesen(tx: &Transaction, schlagwort_id: i64, fotos: Option<&[i64]>) -> Ergebnis<Vec<SchlagwortEintrag>> {
    let name: String = tx.query_row("SELECT name FROM schlagwoerter WHERE id = ?1", [schlagwort_id], |r| r.get(0))?;
    let mut aus = Vec::new();
    let mut st = tx.prepare_cached("SELECT foto_id, automatisch FROM foto_schlagwoerter WHERE schlagwort_id = ?1")?;
    let z = st.query_map([schlagwort_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, bool>(1)?)))?;
    let nur: Option<HashSet<i64>> = fotos.map(|f| f.iter().copied().collect());
    for e in z {
        let (foto_id, automatisch) = e?;
        if nur.as_ref().is_none_or(|n| n.contains(&foto_id)) {
            aus.push(SchlagwortEintrag { foto_id, name: name.clone(), automatisch });
        }
    }
    Ok(aus)
}

/// Entfernte automatische Schlagwörter merken, damit sie nicht wiederkommen.
fn abwaehlen(tx: &Transaction, eintraege: &[SchlagwortEintrag]) -> Ergebnis<()> {
    let mut st = tx.prepare_cached("INSERT OR IGNORE INTO schlagwoerter_abgewaehlt (foto_id, name) VALUES (?1, ?2)")?;
    for e in eintraege.iter().filter(|e| e.automatisch) {
        st.execute(params![e.foto_id, schluessel(&e.name)])?;
    }
    Ok(())
}

impl Bibliothek {
    /// Einmalig nach dem Update: Stichwörter schon vorhandener Fotos als automatische Schlagwörter übernehmen.
    pub(crate) fn automatische_schlagwoerter_nachtragen(&self) -> Ergebnis<usize> {
        const SCHLUESSEL: &str = "automatische_schlagwoerter";
        if self.einstellung(SCHLUESSEL)?.as_deref() == Some("1") {
            return Ok(0);
        }
        let mut db = self.db();
        let tx = db.transaction()?;
        let liste: Vec<(i64, String)> = {
            let mut st = tx.prepare("SELECT foto_id, stichwoerter FROM foto_kameradaten WHERE stichwoerter IS NOT NULL")?;
            let z = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            z.collect::<Result<_, _>>()?
        };
        for (foto_id, json) in &liste {
            let woerter: Vec<String> = serde_json::from_str(json).unwrap_or_default();
            automatisch_vergeben(&tx, *foto_id, &woerter)?;
        }
        tx.execute(
            "INSERT INTO einstellungen (schluessel, wert) VALUES (?1, '1')
             ON CONFLICT(schluessel) DO UPDATE SET wert = '1'",
            [SCHLUESSEL],
        )?;
        tx.commit()?;
        Ok(liste.len())
    }

    /// Alle Schlagwörter mit Anzahl der Fotos, nach Namen sortiert.
    pub fn schlagwoerter(&self) -> Ergebnis<Vec<Schlagwort>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT s.id, s.name,
                    COUNT(f.id) AS anzahl,
                    COALESCE(MIN(fs.automatisch), 1) AS nur_auto
             FROM schlagwoerter s
             LEFT JOIN foto_schlagwoerter fs ON fs.schlagwort_id = s.id
             LEFT JOIN fotos f ON f.id = fs.foto_id AND f.im_papierkorb_seit IS NULL
             GROUP BY s.id",
        )?;
        let z = st.query_map([], |r| {
            Ok(Schlagwort { id: r.get(0)?, name: r.get(1)?, anzahl: r.get(2)?, automatisch: r.get(3)? })
        })?;
        let mut liste: Vec<Schlagwort> = z.collect::<Result<_, _>>()?;
        liste.retain(|s| s.anzahl > 0);
        liste.sort_by(|a, b| sortierung::natuerlich(&a.name, &b.name).then(a.id.cmp(&b.id)));
        Ok(liste)
    }

    /// Schlagwörter eines Fotos (für die Großansicht).
    pub fn schlagwoerter_von_foto(&self, foto_id: i64) -> Ergebnis<Vec<SchlagwortKurz>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT s.id, s.name, fs.automatisch FROM foto_schlagwoerter fs JOIN schlagwoerter s ON s.id = fs.schlagwort_id
             WHERE fs.foto_id = ?1",
        )?;
        let z = st.query_map([foto_id], |r| Ok(SchlagwortKurz { id: r.get(0)?, name: r.get(1)?, automatisch: r.get(2)? }))?;
        let mut liste: Vec<SchlagwortKurz> = z.collect::<Result<_, _>>()?;
        liste.sort_by(|a, b| sortierung::natuerlich(&a.name, &b.name));
        Ok(liste)
    }

    /// Welche Schlagwörter haben die ausgewählten Fotos – und wie viele davon?
    pub fn schlagwoerter_der_fotos(&self, fotos: &[i64]) -> Ergebnis<Vec<SchlagwortInAuswahl>> {
        let db = self.db();
        let mut zaehler: HashMap<i64, (String, i64)> = HashMap::new();
        let mut st = db.prepare_cached(
            "SELECT s.id, s.name FROM foto_schlagwoerter fs JOIN schlagwoerter s ON s.id = fs.schlagwort_id
             WHERE fs.foto_id = ?1",
        )?;
        for f in fotos.iter().copied().collect::<HashSet<_>>() {
            let z = st.query_map([f], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for e in z {
                let (id, name) = e?;
                zaehler.entry(id).or_insert((name, 0)).1 += 1;
            }
        }
        let mut liste: Vec<SchlagwortInAuswahl> =
            zaehler.into_iter().map(|(id, (name, anzahl))| SchlagwortInAuswahl { id, name, anzahl }).collect();
        liste.sort_by(|a, b| sortierung::natuerlich(&a.name, &b.name));
        Ok(liste)
    }

    /// Schlagwort an Fotos vergeben (legt es bei Bedarf an). Gibt die Nummer des Schlagworts und die Zahl
    /// der Fotos zurück, die es neu bekommen haben. Ein automatisches wird dadurch zu einem eigenen.
    pub fn schlagwort_vergeben(&self, fotos: &[i64], name: &str) -> Ergebnis<(i64, usize)> {
        let name = name_bereinigen(name)?;
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut woerter = Woerter::laden(&tx)?;
        let id = woerter.holen(&tx, &name)?;
        let mut neu = 0;
        {
            let mut einfuegen = tx.prepare_cached(
                "INSERT INTO foto_schlagwoerter (foto_id, schlagwort_id, automatisch)
                 SELECT f.id, ?2, 0 FROM fotos f WHERE f.id = ?1
                 ON CONFLICT(foto_id, schlagwort_id) DO UPDATE SET automatisch = 0",
            )?;
            let mut war_da = tx.prepare_cached("SELECT 1 FROM foto_schlagwoerter WHERE foto_id = ?1 AND schlagwort_id = ?2")?;
            let mut nicht_mehr_abgewaehlt = tx.prepare_cached("DELETE FROM schlagwoerter_abgewaehlt WHERE foto_id = ?1 AND name = ?2")?;
            for &f in fotos.iter().collect::<HashSet<_>>() {
                let vorher = war_da.query_row(params![f, id], |_| Ok(())).optional()?.is_some();
                if einfuegen.execute(params![f, id])? > 0 && !vorher {
                    neu += 1;
                }
                nicht_mehr_abgewaehlt.execute(params![f, schluessel(&name)])?;
            }
        }
        verwaiste_entfernen(&tx)?;
        tx.commit()?;
        Ok((id, neu))
    }

    /// Schlagwort von Fotos entfernen. Die Fotos bleiben unverändert. Rückgabe für „Rückgängig“.
    pub fn schlagwort_entfernen(&self, fotos: &[i64], schlagwort_id: i64) -> Ergebnis<Vec<SchlagwortEintrag>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let weg = eintraege_lesen(&tx, schlagwort_id, Some(fotos))?;
        {
            let mut st = tx.prepare_cached("DELETE FROM foto_schlagwoerter WHERE foto_id = ?1 AND schlagwort_id = ?2")?;
            for e in &weg {
                st.execute(params![e.foto_id, schlagwort_id])?;
            }
        }
        abwaehlen(&tx, &weg)?;
        verwaiste_entfernen(&tx)?;
        tx.commit()?;
        Ok(weg)
    }

    /// Schlagwort überall löschen. Rückgabe für „Rückgängig“.
    pub fn schlagwort_loeschen(&self, schlagwort_id: i64) -> Ergebnis<Vec<SchlagwortEintrag>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let weg = eintraege_lesen(&tx, schlagwort_id, None)?;
        abwaehlen(&tx, &weg)?;
        tx.execute("DELETE FROM schlagwoerter WHERE id = ?1", [schlagwort_id])?;
        tx.commit()?;
        Ok(weg)
    }

    /// „Rückgängig“: Verbindungen wiederherstellen (legt gelöschte Schlagwörter wieder an).
    pub fn schlagwort_eintraege_zurueck(&self, eintraege: &[SchlagwortEintrag]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut woerter = Woerter::laden(&tx)?;
        {
            let mut einfuegen = tx.prepare_cached(
                "INSERT OR IGNORE INTO foto_schlagwoerter (foto_id, schlagwort_id, automatisch)
                 SELECT f.id, ?2, ?3 FROM fotos f WHERE f.id = ?1",
            )?;
            let mut nicht_mehr_abgewaehlt = tx.prepare_cached("DELETE FROM schlagwoerter_abgewaehlt WHERE foto_id = ?1 AND name = ?2")?;
            for e in eintraege {
                let id = woerter.holen(&tx, &e.name)?;
                einfuegen.execute(params![e.foto_id, id, e.automatisch])?;
                nicht_mehr_abgewaehlt.execute(params![e.foto_id, schluessel(&e.name)])?;
            }
        }
        verwaiste_entfernen(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// Schlagwort umbenennen. Gibt es den neuen Namen schon, werden beide zusammengeführt
    /// (z. B. „Strände“ → „Strand“). Rückgabe: Nummer des Schlagworts danach.
    pub fn schlagwort_umbenennen(&self, schlagwort_id: i64, name: &str) -> Ergebnis<i64> {
        let name = name_bereinigen(name)?;
        let mut db = self.db();
        let tx = db.transaction()?;
        let alt: Option<String> =
            tx.query_row("SELECT name FROM schlagwoerter WHERE id = ?1", [schlagwort_id], |r| r.get(0)).optional()?;
        let Some(alt) = alt else {
            return Err(Fehler::NichtGefunden);
        };
        if schluessel(&alt) != schluessel(&name) {
            // Der alte Name soll beim erneuten Lesen der Stichwörter nicht als automatisches Schlagwort wiederkommen
            let weg = eintraege_lesen(&tx, schlagwort_id, None)?;
            abwaehlen(&tx, &weg)?;
        }
        let woerter = Woerter::laden(&tx)?;
        let ziel = match woerter.finden(&name) {
            Some(anderes) if anderes != schlagwort_id => {
                // Zusammenführen: eigene Vergabe gewinnt über automatische
                tx.execute(
                    "INSERT INTO foto_schlagwoerter (foto_id, schlagwort_id, automatisch)
                     SELECT foto_id, ?2, automatisch FROM foto_schlagwoerter WHERE schlagwort_id = ?1
                     ON CONFLICT(foto_id, schlagwort_id) DO UPDATE SET automatisch = MIN(automatisch, excluded.automatisch)",
                    params![schlagwort_id, anderes],
                )?;
                tx.execute("DELETE FROM schlagwoerter WHERE id = ?1", [schlagwort_id])?;
                anderes
            }
            _ => schlagwort_id,
        };
        tx.execute("UPDATE schlagwoerter SET name = ?2 WHERE id = ?1", params![ziel, name])?;
        tx.commit()?;
        Ok(ziel)
    }

    // ---------- Favoriten ----------

    /// Fotos als Favorit markieren (oder nicht). Gibt zurück, bei wie vielen sich etwas geändert hat.
    pub fn favorit_setzen(&self, fotos: &[i64], an: bool) -> Ergebnis<usize> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut n = 0;
        {
            let mut st = tx.prepare_cached("UPDATE fotos SET favorit = ?2 WHERE id = ?1 AND favorit != ?2")?;
            for f in fotos.iter().collect::<HashSet<_>>() {
                n += st.execute(params![f, an])?;
            }
        }
        tx.commit()?;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schluessel_ohne_gross_klein() {
        assert_eq!(schluessel("ÄPFEL"), schluessel("äpfel"));
        assert_eq!(schluessel("Strand"), "strand");
    }
}
