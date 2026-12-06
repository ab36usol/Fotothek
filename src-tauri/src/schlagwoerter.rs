//! Schlagwörter und Favoriten: nur Angaben in der Datenbank, die Fotos bleiben unverändert.
//!
//! - Schlagwörter sind Groß/klein-unabhängig („Strand“ = „strand“, auch bei Umlauten).
//! - Automatische Schlagwörter kommen aus den Stichwörtern der Datei (z. B. aus Lightroom) und sind
//!   als `automatisch` markiert. Entfernt der Nutzer eines, kommt es nicht wieder (`schlagwoerter_abgewaehlt`).
//! - Schlagwörter können Unter-Schlagwörter haben („Tiere“ → „Hund“, „Katze“), beliebig tief. Namen bleiben
//!   trotzdem im ganzen Programm eindeutig. Ein Schlagwort steht beim Filtern und Suchen immer auch für alle
//!   Schlagwörter darunter (Filter „Tiere“ zeigt auch Fotos mit „Hund“).
//! - Lose Schlagwörter ohne Fotos werden entfernt, damit die Vorschläge beim Tippen aufgeräumt bleiben.
//!   Selbst angelegte oder einsortierte Schlagwörter (`angelegt`) und solche im Baum bleiben erhalten.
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
    /// Übergeordnetes Schlagwort (None = ganz oben)
    pub eltern: Option<i64>,
    /// Fotos mit genau diesem Schlagwort (ohne Papierkorb)
    pub anzahl: i64,
    /// Fotos mit diesem Schlagwort oder einem darunter (jedes Foto nur einmal gezählt)
    pub gesamt: i64,
    /// Nur automatisch vergeben (aus den Stichwörtern der Dateien), nie vom Nutzer
    pub automatisch: bool,
}

/// Für „Rückgängig“ nach dem Löschen eines Schlagworts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SchlagwortGeloescht {
    pub name: String,
    pub eltern: Option<i64>,
    /// Unter-Schlagwörter, die beim Löschen eine Ebene nach oben gerückt sind
    pub kinder: Vec<i64>,
    pub angelegt: bool,
    pub eintraege: Vec<SchlagwortEintrag>,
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

/// Alle Schlagwörter als Baum.
pub(crate) struct WortBaum {
    eltern: HashMap<i64, Option<i64>>,
    kinder: HashMap<i64, Vec<i64>>,
}

impl WortBaum {
    pub(crate) fn laden(db: &Connection) -> Ergebnis<WortBaum> {
        let mut st = db.prepare_cached("SELECT id, eltern_id FROM schlagwoerter")?;
        let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?)))?;
        let roh: Vec<(i64, Option<i64>)> = z.collect::<Result<_, _>>()?;
        Ok(WortBaum::aus(&roh))
    }

    fn aus(roh: &[(i64, Option<i64>)]) -> WortBaum {
        let da: HashSet<i64> = roh.iter().map(|(id, _)| *id).collect();
        let mut eltern = HashMap::new();
        let mut kinder: HashMap<i64, Vec<i64>> = HashMap::new();
        for &(id, e) in roh {
            let e = e.filter(|e| da.contains(e) && *e != id);
            eltern.insert(id, e);
            if let Some(e) = e {
                kinder.entry(e).or_default().push(id);
            }
        }
        WortBaum { eltern, kinder }
    }

    pub(crate) fn da(&self, id: i64) -> bool {
        self.eltern.contains_key(&id)
    }

    fn hat_kinder(&self, id: i64) -> bool {
        self.kinder.get(&id).is_some_and(|k| !k.is_empty())
    }

    /// Das Schlagwort selbst und alle darunter (beliebig tief).
    pub(crate) fn mit_unteren(&self, id: i64) -> Vec<i64> {
        let mut aus = Vec::new();
        let mut gesehen = HashSet::new();
        let mut stapel = vec![id];
        while let Some(w) = stapel.pop() {
            if !gesehen.insert(w) {
                continue; // Schutz gegen Kreise in beschädigten Daten
            }
            aus.push(w);
            if let Some(k) = self.kinder.get(&w) {
                stapel.extend(k.iter().copied());
            }
        }
        aus
    }

    /// Alle Schlagwörter über diesem (nächstes zuerst), ohne das Schlagwort selbst.
    pub(crate) fn obere(&self, id: i64) -> Vec<i64> {
        let mut aus = Vec::new();
        let mut gesehen = HashSet::from([id]);
        let mut aktuell = self.eltern.get(&id).copied().flatten();
        while let Some(e) = aktuell {
            if !gesehen.insert(e) {
                break;
            }
            aus.push(e);
            aktuell = self.eltern.get(&e).copied().flatten();
        }
        aus
    }

    /// Mehrere Schlagwörter samt allem darunter als eine Menge.
    pub(crate) fn menge(&self, ids: &[i64]) -> HashSet<i64> {
        ids.iter().flat_map(|&id| self.mit_unteren(id)).collect()
    }
}

/// Lose Schlagwörter ohne Fotos entfernen. Selbst angelegte und solche im Baum (mit Ober- oder
/// Unter-Schlagwort) bleiben.
pub(crate) fn verwaiste_entfernen(db: &Connection) -> Ergebnis<()> {
    db.execute(
        "DELETE FROM schlagwoerter
         WHERE angelegt = 0 AND eltern_id IS NULL
           AND id NOT IN (SELECT schlagwort_id FROM foto_schlagwoerter)
           AND id NOT IN (SELECT eltern_id FROM schlagwoerter WHERE eltern_id IS NOT NULL)",
        [],
    )?;
    Ok(())
}

fn schlagwort_pruefen(db: &Connection, id: i64) -> Ergebnis<()> {
    db.query_row("SELECT 1 FROM schlagwoerter WHERE id = ?1", [id], |_| Ok(()))
        .optional()?
        .ok_or(Fehler::NichtGefunden)
}

/// Verbindungen Foto–Schlagwort wiederherstellen (legt fehlende Schlagwörter wieder an).
fn eintraege_einfuegen(tx: &Transaction, woerter: &mut Woerter, eintraege: &[SchlagwortEintrag]) -> Ergebnis<()> {
    let mut einfuegen = tx.prepare_cached(
        "INSERT OR IGNORE INTO foto_schlagwoerter (foto_id, schlagwort_id, automatisch)
         SELECT f.id, ?2, ?3 FROM fotos f WHERE f.id = ?1",
    )?;
    let mut nicht_mehr_abgewaehlt = tx.prepare_cached("DELETE FROM schlagwoerter_abgewaehlt WHERE foto_id = ?1 AND name = ?2")?;
    for e in eintraege {
        let id = woerter.holen(tx, &e.name)?;
        einfuegen.execute(params![e.foto_id, id, e.automatisch])?;
        nicht_mehr_abgewaehlt.execute(params![e.foto_id, schluessel(&e.name)])?;
    }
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

    /// Alle Schlagwörter mit Anzahl der Fotos und ihrem Platz im Baum, nach Namen sortiert.
    /// Lose Schlagwörter, deren Fotos alle im Papierkorb liegen, werden nicht gezeigt.
    pub fn schlagwoerter(&self) -> Ergebnis<Vec<Schlagwort>> {
        let db = self.db();
        let roh: Vec<(i64, String, Option<i64>, bool)> = {
            let mut st = db.prepare_cached("SELECT id, name, eltern_id, angelegt FROM schlagwoerter")?;
            let z = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let baum = WortBaum::aus(&roh.iter().map(|(id, _, e, _)| (*id, *e)).collect::<Vec<_>>());
        // Fotos je Schlagwort (ohne Papierkorb) und ob es irgendwo vom Nutzer selbst vergeben wurde
        let mut fotos: HashMap<i64, HashSet<i64>> = HashMap::new();
        let mut verbunden: HashSet<i64> = HashSet::new();
        let mut eigen: HashSet<i64> = HashSet::new();
        {
            let mut st = db.prepare_cached(
                "SELECT fs.schlagwort_id, fs.foto_id, fs.automatisch, f.im_papierkorb_seit IS NULL
                 FROM foto_schlagwoerter fs JOIN fotos f ON f.id = fs.foto_id",
            )?;
            let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, bool>(2)?, r.get::<_, bool>(3)?)))?;
            for e in z {
                let (wort, foto, automatisch, sichtbar) = e?;
                verbunden.insert(wort);
                if !automatisch {
                    eigen.insert(wort);
                }
                if sichtbar {
                    fotos.entry(wort).or_default().insert(foto);
                }
            }
        }
        let mut liste: Vec<Schlagwort> = roh
            .into_iter()
            .map(|(id, name, _, angelegt)| {
                let anzahl = fotos.get(&id).map_or(0, |f| f.len() as i64);
                let unten = baum.mit_unteren(id);
                let gesamt = if unten.len() == 1 {
                    anzahl
                } else {
                    let mut alle: HashSet<i64> = HashSet::new();
                    for w in unten {
                        if let Some(f) = fotos.get(&w) {
                            alle.extend(f);
                        }
                    }
                    alle.len() as i64
                };
                let eltern = baum.eltern.get(&id).copied().flatten();
                let automatisch = verbunden.contains(&id) && !eigen.contains(&id) && !angelegt;
                let zeigen = gesamt > 0 || eltern.is_some() || baum.hat_kinder(id) || angelegt;
                (zeigen, Schlagwort { id, name, eltern, anzahl, gesamt, automatisch })
            })
            .filter(|(zeigen, _)| *zeigen)
            .map(|(_, s)| s)
            .collect();
        liste.sort_by(|a, b| sortierung::natuerlich(&a.name, &b.name).then(a.id.cmp(&b.id)));
        Ok(liste)
    }

    /// Neues Schlagwort anlegen (auch ohne Fotos), ganz oben oder unter einem anderen.
    /// Namen sind im ganzen Programm eindeutig.
    pub fn schlagwort_anlegen(&self, name: &str, eltern: Option<i64>) -> Ergebnis<i64> {
        let name = name_bereinigen(name)?;
        let db = self.db();
        if let Some(e) = eltern {
            schlagwort_pruefen(&db, e)?;
        }
        if Woerter::laden(&db)?.finden(&name).is_some() {
            return Err(Fehler::NameVorhanden);
        }
        db.execute("INSERT INTO schlagwoerter (name, eltern_id, angelegt) VALUES (?1, ?2, 1)", params![name, eltern])?;
        Ok(db.last_insert_rowid())
    }

    /// Schlagwort unter ein anderes einsortieren (None = ganz nach oben). Unter-Schlagwörter kommen mit.
    pub fn schlagwort_verschieben(&self, schlagwort_id: i64, eltern: Option<i64>) -> Ergebnis<()> {
        let db = self.db();
        schlagwort_pruefen(&db, schlagwort_id)?;
        if let Some(e) = eltern {
            schlagwort_pruefen(&db, e)?;
            if WortBaum::laden(&db)?.mit_unteren(schlagwort_id).contains(&e) {
                return Err(Fehler::ZielUngueltig);
            }
        }
        db.execute(
            "UPDATE schlagwoerter SET eltern_id = ?2, angelegt = 1 WHERE id = ?1",
            params![schlagwort_id, eltern],
        )?;
        Ok(())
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

    /// Schlagwort überall löschen. Seine Unter-Schlagwörter bleiben und rücken eine Ebene nach oben.
    /// Die Fotos bleiben unverändert. Rückgabe für „Rückgängig“.
    pub fn schlagwort_loeschen(&self, schlagwort_id: i64) -> Ergebnis<SchlagwortGeloescht> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let (name, eltern, angelegt): (String, Option<i64>, bool) = tx.query_row(
            "SELECT name, eltern_id, angelegt FROM schlagwoerter WHERE id = ?1",
            [schlagwort_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let eintraege = eintraege_lesen(&tx, schlagwort_id, None)?;
        abwaehlen(&tx, &eintraege)?;
        let kinder: Vec<i64> = {
            let mut st = tx.prepare_cached("SELECT id FROM schlagwoerter WHERE eltern_id = ?1")?;
            let z = st.query_map([schlagwort_id], |r| r.get(0))?;
            z.collect::<Result<_, _>>()?
        };
        tx.execute("UPDATE schlagwoerter SET eltern_id = ?2 WHERE eltern_id = ?1", params![schlagwort_id, eltern])?;
        tx.execute("DELETE FROM schlagwoerter WHERE id = ?1", [schlagwort_id])?;
        tx.commit()?;
        Ok(SchlagwortGeloescht { name, eltern, kinder, angelegt, eintraege })
    }

    /// „Rückgängig“ nach dem Löschen: Schlagwort an seinem alten Platz wieder anlegen, die nach oben
    /// gerückten Unter-Schlagwörter wieder darunter hängen (sofern sie inzwischen nicht verschoben wurden)
    /// und alle Fotos wieder verbinden. Rückgabe: Nummer des Schlagworts.
    pub fn schlagwort_wiederherstellen(&self, g: &SchlagwortGeloescht) -> Ergebnis<i64> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut woerter = Woerter::laden(&tx)?;
        let id = woerter.holen(&tx, &g.name)?;
        let baum = WortBaum::laden(&tx)?;
        let eltern = g.eltern.filter(|e| baum.da(*e) && !baum.mit_unteren(id).contains(e));
        tx.execute(
            "UPDATE schlagwoerter SET eltern_id = ?2, angelegt = MAX(angelegt, ?3) WHERE id = ?1",
            params![id, eltern, g.angelegt],
        )?;
        for &k in &g.kinder {
            if k == id || WortBaum::laden(&tx)?.mit_unteren(k).contains(&id) {
                continue;
            }
            tx.execute(
                "UPDATE schlagwoerter SET eltern_id = ?1 WHERE id = ?2 AND eltern_id IS ?3",
                params![id, k, g.eltern],
            )?;
        }
        eintraege_einfuegen(&tx, &mut woerter, &g.eintraege)?;
        verwaiste_entfernen(&tx)?;
        tx.commit()?;
        Ok(id)
    }

    /// „Rückgängig“: Verbindungen wiederherstellen (legt gelöschte Schlagwörter wieder an).
    pub fn schlagwort_eintraege_zurueck(&self, eintraege: &[SchlagwortEintrag]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut woerter = Woerter::laden(&tx)?;
        eintraege_einfuegen(&tx, &mut woerter, eintraege)?;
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
                // Unter-Schlagwörter ziehen mit zum anderen Schlagwort. Liegt das andere selbst darunter,
                // rücken sie stattdessen eine Ebene nach oben (sonst entstünde ein Kreis).
                let (alt_eltern, angelegt): (Option<i64>, bool) = tx.query_row(
                    "SELECT eltern_id, angelegt FROM schlagwoerter WHERE id = ?1",
                    [schlagwort_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;
                let neue_eltern = if WortBaum::laden(&tx)?.mit_unteren(schlagwort_id).contains(&anderes) {
                    alt_eltern
                } else {
                    Some(anderes)
                };
                tx.execute(
                    "UPDATE schlagwoerter SET eltern_id = ?2 WHERE eltern_id = ?1",
                    params![schlagwort_id, neue_eltern],
                )?;
                tx.execute("UPDATE schlagwoerter SET angelegt = MAX(angelegt, ?2) WHERE id = ?1", params![anderes, angelegt])?;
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
