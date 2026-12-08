//! Alben: nur Verweise auf Fotos (Tabelle `album_fotos`). Ein Foto kann in beliebig vielen Alben sein.
//! Nichts hier löscht oder verändert jemals ein Foto.
//!
//! - Reihenfolge im Album: Spalte `position` (aufsteigend). Neue Fotos kommen ans Ende,
//!   untereinander nach Aufnahmezeit sortiert.
//! - Löschen eines Albums setzt nur `geloescht_am` (für „Rückgängig“) – beim Album und allen
//!   Unteralben mit demselben Zeitstempel; endgültig entfernt wird es beim nächsten Start
//!   (`geloeschte_alben_entfernen`).
//! - Titelbild: selbst gewählt (`titelfoto_id`), sonst das erste Foto des Albums (eigene Reihenfolge),
//!   bei einem Album ohne eigene Fotos das Titelbild des ersten Unteralbums.
//! - Anzeige-Sortierung je Album (`sortiert_nach`, `sortierung_umgekehrt`): nur eine Ansicht,
//!   die eigene Reihenfolge in `position` bleibt dabei immer erhalten.
//! - Unteralben (`eltern_id`): beliebig tief. Namen müssen nur unter Geschwistern eindeutig sein.
//!   Mit `unteralben_zeigen` zeigt ein Album zusätzlich die Fotos aller Unteralben (jedes nur einmal).

use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::bibliothek::{Bibliothek, FotoKurz};
use crate::fehler::{Ergebnis, Fehler};
use crate::sortierung::{self, SortierFoto, Sortierung};

/// Ein Album für die Übersicht.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Album {
    pub id: i64,
    pub name: String,
    /// Übergeordnetes Album (None = ganz oben)
    pub eltern: Option<i64>,
    /// Fotos direkt im Album (ohne Papierkorb)
    pub anzahl: i64,
    /// Fotos im Album und allen Unteralben zusammen, jedes nur einmal gezählt
    pub anzahl_gesamt: i64,
    /// Foto für die Kachel (selbst gewählt oder das erste), None bei leerem Album
    pub titelfoto: Option<i64>,
    /// Vorschau-Zustand des Titelfotos (wie `FotoKurz::v`)
    pub titel_v: u8,
    pub erstellt_am: String,
    /// Wie das Album angezeigt wird
    pub sortiert_nach: Sortierung,
    pub umgekehrt: bool,
    /// Auch die Fotos der Unteralben zeigen
    pub unteralben_zeigen: bool,
}

/// Name und Nummer – z. B. für „In den Alben: …“ in der Großansicht.
/// Bei Unteralben ist `name` der ganze Weg, z. B. „Urlaub Italien › Lucca“.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AlbumKurz {
    pub id: i64,
    pub name: String,
}

/// Ein Eintrag „Foto im Album“ – wird beim Entfernen zurückgegeben, damit „Rückgängig“ ihn
/// genau so (gleiches Album, gleiche Stelle) wiederherstellen kann.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlbumEintrag {
    pub album_id: i64,
    pub foto_id: i64,
    pub position: i64,
    pub hinzugefuegt_am: String,
}

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct ZuAlbenErgebnis {
    /// Neu hinzugefügte Verweise (Foto × Album)
    pub neu: usize,
    /// War schon im jeweiligen Album
    pub schon_drin: usize,
}

const NAME_MAX: usize = 200;
/// Trennzeichen im Weg eines Unteralbums
pub const PFAD_TRENNER: &str = " › ";

fn jetzt() -> String {
    crate::bildinfo::zeit_text(&chrono::Local::now().naive_local())
}

/// Zeitstempel fürs Löschen: genau genug, damit zwei Löschvorgänge nie denselben haben.
pub(crate) fn jetzt_genau() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.6f").to_string()
}

/// Leerzeichen am Rand weg, mehrfache Leerzeichen zusammenfassen, Länge begrenzen.
pub fn name_bereinigen(name: &str) -> Ergebnis<String> {
    let mut n = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if n.is_empty() {
        return Err(Fehler::NameLeer);
    }
    if n.chars().count() > NAME_MAX {
        n = n.chars().take(NAME_MAX).collect();
    }
    Ok(n)
}

/// Gibt es (außer `ausser`) neben diesem Platz schon ein sichtbares Album mit diesem Namen?
/// Groß/klein egal, auch bei Umlauten. „Strand“ darf es in „Italien“ und in „Spanien“ geben.
fn name_vergeben(db: &Connection, name: &str, eltern: Option<i64>, ausser: Option<i64>) -> Ergebnis<bool> {
    let klein = name.to_lowercase();
    let mut st = db.prepare_cached("SELECT id, name FROM alben WHERE geloescht_am IS NULL AND eltern_id IS ?1")?;
    let zeilen = st.query_map([eltern], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    for z in zeilen {
        let (id, n) = z?;
        if Some(id) != ausser && n.to_lowercase() == klein {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Gibt es das Album (und ist es nicht gelöscht)?
pub(crate) fn album_da(bib: &Bibliothek, album_id: i64) -> Ergebnis<()> {
    album_pruefen(&bib.db(), album_id)
}

fn album_pruefen(db: &Connection, album_id: i64) -> Ergebnis<()> {
    let da: Option<i64> = db
        .query_row("SELECT id FROM alben WHERE id = ?1 AND geloescht_am IS NULL", [album_id], |r| r.get(0))
        .optional()?;
    da.map(|_| ()).ok_or(Fehler::NichtGefunden)
}

fn eltern_von(db: &Connection, album_id: i64) -> Ergebnis<Option<i64>> {
    Ok(db.query_row("SELECT eltern_id FROM alben WHERE id = ?1", [album_id], |r| r.get(0))?)
}

/// Alle sichtbaren Alben als Baum.
struct Baum {
    namen: HashMap<i64, (String, Option<i64>)>,
    /// Unteralben je Album (None = ganz oben), nach Namen sortiert wie im Explorer
    kinder: HashMap<Option<i64>, Vec<i64>>,
}

impl Baum {
    fn laden(db: &Connection) -> Ergebnis<Baum> {
        let mut st = db.prepare_cached("SELECT id, name, eltern_id FROM alben WHERE geloescht_am IS NULL")?;
        let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<i64>>(2)?)))?;
        let mut namen = HashMap::new();
        for e in z {
            let (id, name, eltern) = e?;
            namen.insert(id, (name, eltern));
        }
        Ok(Baum::aus(namen))
    }

    fn aus(namen: HashMap<i64, (String, Option<i64>)>) -> Baum {
        let mut kinder: HashMap<Option<i64>, Vec<i64>> = HashMap::new();
        for (&id, (_, eltern)) in &namen {
            // Ein Album, dessen Eltern nicht (mehr) sichtbar sind, gilt als ganz oben
            let platz = eltern.filter(|e| namen.contains_key(e));
            kinder.entry(platz).or_default().push(id);
        }
        for liste in kinder.values_mut() {
            liste.sort_by(|a, b| sortierung::natuerlich(&namen[a].0, &namen[b].0).then(a.cmp(b)));
        }
        Baum { namen, kinder }
    }

    /// Das Album selbst und danach alle Unteralben (Tiefe zuerst, nach Namen).
    fn mit_nachkommen(&self, id: i64) -> Vec<i64> {
        let mut aus = Vec::new();
        let mut gesehen = HashSet::new();
        let mut stapel = vec![id];
        while let Some(a) = stapel.pop() {
            if !gesehen.insert(a) {
                continue; // Schutz gegen Kreise in beschädigten Daten
            }
            aus.push(a);
            if let Some(k) = self.kinder.get(&Some(a)) {
                stapel.extend(k.iter().rev());
            }
        }
        aus
    }

    /// „Urlaub Italien › Lucca“
    fn pfad(&self, id: i64) -> String {
        let mut teile = Vec::new();
        let mut aktuell = Some(id);
        let mut gesehen = HashSet::new();
        while let Some(a) = aktuell {
            if !gesehen.insert(a) {
                break;
            }
            let Some((name, eltern)) = self.namen.get(&a) else { break };
            teile.push(name.as_str());
            aktuell = *eltern;
        }
        teile.reverse();
        teile.join(PFAD_TRENNER)
    }
}

/// Für den Filter „ohne Album“: alle Fotos in diesen Alben und ihren (sichtbaren) Unteralben.
pub(crate) fn fotos_in_alben(db: &Connection, alben: &[i64]) -> Ergebnis<HashSet<i64>> {
    let baum = Baum::laden(db)?;
    let alle: HashSet<i64> = alben
        .iter()
        .filter(|a| baum.namen.contains_key(a))
        .flat_map(|&a| baum.mit_nachkommen(a))
        .collect();
    let mut st = db.prepare_cached("SELECT foto_id, album_id FROM album_fotos")?;
    let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
    let mut aus = HashSet::new();
    for e in z {
        let (foto, album) = e?;
        if alle.contains(&album) {
            aus.insert(foto);
        }
    }
    Ok(aus)
}

/// Für die Suche: je Foto die Wege aller (sichtbaren) Alben, in denen es steckt –
/// z. B. „Urlaub Italien › Lucca“, damit ein Foto aus Lucca auch unter „Italien“ gefunden wird.
pub(crate) fn album_wege_je_foto(db: &Connection) -> Ergebnis<HashMap<i64, Vec<String>>> {
    let baum = Baum::laden(db)?;
    let wege: HashMap<i64, String> = baum.namen.keys().map(|&id| (id, baum.pfad(id))).collect();
    let mut st = db.prepare_cached("SELECT foto_id, album_id FROM album_fotos")?;
    let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
    let mut aus: HashMap<i64, Vec<String>> = HashMap::new();
    for e in z {
        let (foto, album) = e?;
        if let Some(w) = wege.get(&album) {
            aus.entry(foto).or_default().push(w.clone());
        }
    }
    Ok(aus)
}

fn platzhalter(n: usize) -> String {
    vec!["?"; n].join(",")
}

/// Alle Fotos des Albums in Reihenfolge (auch die im Papierkorb – deren Platz bleibt erhalten).
fn mitglieder(tx: &Connection, album_id: i64) -> Ergebnis<Vec<i64>> {
    let mut st = tx.prepare_cached("SELECT foto_id FROM album_fotos WHERE album_id = ?1 ORDER BY position, foto_id")?;
    let z = st.query_map([album_id], |r| r.get(0))?;
    Ok(z.collect::<Result<Vec<_>, _>>()?)
}

fn positionen_schreiben(tx: &Transaction, album_id: i64, reihenfolge: &[i64]) -> Ergebnis<()> {
    let mut st = tx.prepare_cached("UPDATE album_fotos SET position = ?3 WHERE album_id = ?1 AND foto_id = ?2")?;
    for (i, id) in reihenfolge.iter().enumerate() {
        st.execute(params![album_id, id, i as i64])?;
    }
    Ok(())
}

impl Bibliothek {
    /// Beim Start: Alben, die beim letzten Mal gelöscht (und nicht zurückgeholt) wurden, endgültig entfernen.
    /// Die Fotos bleiben – es verschwinden nur die Verweise.
    pub fn geloeschte_alben_entfernen(&self) -> Ergebnis<usize> {
        let n = self.db().execute("DELETE FROM alben WHERE geloescht_am IS NOT NULL", [])?;
        if n > 0 {
            // Handy-Ordner, die zu einem dieser Alben gehörten, wachsen nicht mehr mit
            self.ordner_alben_aufraeumen()?;
        }
        Ok(n)
    }

    /// Alle sichtbaren Alben (Reihenfolge legt die Oberfläche fest).
    pub fn alben(&self) -> Ergebnis<Vec<Album>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT a.id, a.name, a.erstellt_am, a.sortiert_nach, a.sortierung_umgekehrt, a.eltern_id, a.unteralben_zeigen,
                    (SELECT COUNT(*) FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                      WHERE af.album_id = a.id AND f.im_papierkorb_seit IS NULL) AS anzahl,
                    COALESCE(
                      (SELECT f.id FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                        WHERE af.album_id = a.id AND af.foto_id = a.titelfoto_id AND f.im_papierkorb_seit IS NULL),
                      (SELECT f.id FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                        WHERE af.album_id = a.id AND f.im_papierkorb_seit IS NULL
                        ORDER BY af.position, af.foto_id LIMIT 1)
                    ) AS titel,
                    a.titelfoto_id
             FROM alben a
             WHERE a.geloescht_am IS NULL
             ORDER BY a.id",
        )?;
        let mut gewaehlt: HashMap<i64, i64> = HashMap::new();
        let zeilen = st.query_map([], |r| {
            if let Some(t) = r.get::<_, Option<i64>>(9)? {
                gewaehlt.insert(r.get(0)?, t);
            }
            Ok(Album {
                id: r.get(0)?,
                name: r.get(1)?,
                erstellt_am: r.get(2)?,
                sortiert_nach: Sortierung::aus_text(&r.get::<_, String>(3)?),
                umgekehrt: r.get(4)?,
                eltern: r.get(5)?,
                unteralben_zeigen: r.get(6)?,
                anzahl: r.get(7)?,
                anzahl_gesamt: 0,
                titelfoto: r.get(8)?,
                titel_v: 0,
            })
        })?;
        let mut alben = zeilen.collect::<Result<Vec<_>, _>>()?;

        let baum = Baum::aus(alben.iter().map(|a| (a.id, (a.name.clone(), a.eltern))).collect());
        let eigenes_titelfoto: HashMap<i64, Option<i64>> = alben.iter().map(|a| (a.id, a.titelfoto)).collect();
        for a in &mut alben {
            let alle = baum.mit_nachkommen(a.id);
            if alle.len() == 1 {
                a.anzahl_gesamt = a.anzahl;
                continue;
            }
            a.anzahl_gesamt = db.query_row(
                &format!(
                    "SELECT COUNT(DISTINCT af.foto_id) FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                     WHERE af.album_id IN ({}) AND f.im_papierkorb_seit IS NULL",
                    platzhalter(alle.len())
                ),
                params_from_iter(alle.iter()),
                |r| r.get(0),
            )?;
            // Selbst gewähltes Titelbild aus einem Unteralbum
            if let Some(&t) = gewaehlt.get(&a.id) {
                if a.titelfoto != Some(t) {
                    let werte: Vec<i64> = std::iter::once(t).chain(alle.iter().copied()).collect();
                    let drin: i64 = db.query_row(
                        &format!(
                            "SELECT COUNT(*) FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                             WHERE af.foto_id = ? AND af.album_id IN ({}) AND f.im_papierkorb_seit IS NULL",
                            platzhalter(alle.len())
                        ),
                        params_from_iter(werte.iter()),
                        |r| r.get(0),
                    )?;
                    if drin > 0 {
                        a.titelfoto = Some(t);
                    }
                }
            }
            // Leeres Album mit Unteralben: Titelbild des ersten Unteralbums mit Fotos
            if a.titelfoto.is_none() {
                a.titelfoto = alle.iter().skip(1).find_map(|id| eigenes_titelfoto.get(id).copied().flatten());
            }
        }

        let mut v = db.prepare_cached("SELECT vorschau FROM fotos WHERE id = ?1")?;
        for a in &mut alben {
            if let Some(t) = a.titelfoto {
                a.titel_v = v.query_row([t], |r| r.get(0)).optional()?.unwrap_or(0);
            }
        }
        Ok(alben)
    }

    /// Neues Album ganz oben.
    pub fn album_anlegen(&self, name: &str) -> Ergebnis<i64> {
        self.album_anlegen_in(None, name)
    }

    /// Neues Album, mit `eltern` als Unteralbum davon.
    /// Album mit diesem Namen an diesem Platz suchen (groß/klein egal) oder neu anlegen.
    /// Rückgabe: Nummer und ob es neu angelegt wurde.
    pub fn album_finden_oder_anlegen(&self, eltern: Option<i64>, name: &str) -> Ergebnis<(i64, bool)> {
        let name = name_bereinigen(name)?;
        let db = self.db();
        if let Some(e) = eltern {
            album_pruefen(&db, e)?;
        }
        let klein = name.to_lowercase();
        {
            let mut st = db.prepare_cached("SELECT id, name FROM alben WHERE geloescht_am IS NULL AND eltern_id IS ?1")?;
            let zeilen = st.query_map([eltern], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for z in zeilen {
                let (id, n) = z?;
                if n.to_lowercase() == klein {
                    return Ok((id, false));
                }
            }
        }
        db.execute(
            "INSERT INTO alben (name, erstellt_am, eltern_id) VALUES (?1, ?2, ?3)",
            params![name, jetzt(), eltern],
        )?;
        Ok((db.last_insert_rowid(), true))
    }

    pub fn album_anlegen_in(&self, eltern: Option<i64>, name: &str) -> Ergebnis<i64> {
        let name = name_bereinigen(name)?;
        let db = self.db();
        if let Some(e) = eltern {
            album_pruefen(&db, e)?;
        }
        if name_vergeben(&db, &name, eltern, None)? {
            return Err(Fehler::NameVorhanden);
        }
        db.execute(
            "INSERT INTO alben (name, erstellt_am, eltern_id) VALUES (?1, ?2, ?3)",
            params![name, jetzt(), eltern],
        )?;
        Ok(db.last_insert_rowid())
    }

    pub fn album_umbenennen(&self, album_id: i64, name: &str) -> Ergebnis<()> {
        let name = name_bereinigen(name)?;
        let db = self.db();
        album_pruefen(&db, album_id)?;
        let eltern = eltern_von(&db, album_id)?;
        if name_vergeben(&db, &name, eltern, Some(album_id))? {
            return Err(Fehler::NameVorhanden);
        }
        db.execute("UPDATE alben SET name = ?2 WHERE id = ?1", params![album_id, name])?;
        Ok(())
    }

    /// Album in ein anderes Album verschieben (`None` = ganz nach oben). Unteralben wandern mit.
    pub fn album_verschieben(&self, album_id: i64, eltern: Option<i64>) -> Ergebnis<()> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        if let Some(e) = eltern {
            album_pruefen(&db, e)?;
            if Baum::laden(&db)?.mit_nachkommen(album_id).contains(&e) {
                return Err(Fehler::ZielUngueltig);
            }
        }
        let name: String = db.query_row("SELECT name FROM alben WHERE id = ?1", [album_id], |r| r.get(0))?;
        if name_vergeben(&db, &name, eltern, Some(album_id))? {
            return Err(Fehler::NameVorhanden);
        }
        db.execute("UPDATE alben SET eltern_id = ?2 WHERE id = ?1", params![album_id, eltern])?;
        Ok(())
    }

    /// Album löschen – nur vorgemerkt, damit „Rückgängig“ möglich ist. Unteralben werden mit gelöscht.
    /// Fotos bleiben immer erhalten.
    pub fn album_loeschen(&self, album_id: i64) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        album_pruefen(&tx, album_id)?;
        let stempel = jetzt_genau();
        {
            let mut st = tx.prepare_cached("UPDATE alben SET geloescht_am = ?2 WHERE id = ?1")?;
            for id in Baum::laden(&tx)?.mit_nachkommen(album_id) {
                st.execute(params![id, stempel])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// „Rückgängig“ nach dem Löschen – mit allen Unteralben, die dabei mit gelöscht wurden.
    /// Ist der Name inzwischen vergeben, wird „(2)“ angehängt. Gibt es das übergeordnete Album
    /// nicht mehr, kommt das Album nach ganz oben.
    pub fn album_wiederherstellen(&self, album_id: i64) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let (name, eltern, stempel): (String, Option<i64>, String) = tx.query_row(
            "SELECT name, eltern_id, geloescht_am FROM alben WHERE id = ?1 AND geloescht_am IS NOT NULL",
            [album_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let eltern = match eltern {
            Some(e) if album_pruefen(&tx, e).is_ok() => Some(e),
            _ => None,
        };
        let mut neu = name.clone();
        let mut n = 2;
        while name_vergeben(&tx, &neu, eltern, Some(album_id))? {
            neu = format!("{name} ({n})");
            n += 1;
        }
        tx.execute(
            "WITH RECURSIVE baum(id) AS (
                 SELECT ?1 UNION SELECT a.id FROM alben a JOIN baum b ON a.eltern_id = b.id
             )
             UPDATE alben SET geloescht_am = NULL WHERE id IN baum AND geloescht_am = ?2",
            params![album_id, stempel],
        )?;
        tx.execute("UPDATE alben SET name = ?2, eltern_id = ?3 WHERE id = ?1", params![album_id, neu, eltern])?;
        tx.commit()?;
        Ok(())
    }

    /// Fotos des Albums (ohne Papierkorb) – in der Sortierung, die für das Album gewählt ist.
    /// Ist „auch Fotos aus Unteralben zeigen“ an, kommen die Fotos aller Unteralben dazu (jedes nur
    /// einmal); in der eigenen Reihenfolge erst die des Albums, dann die der Unteralben nacheinander.
    pub fn album_fotos(&self, album_id: i64) -> Ergebnis<Vec<FotoKurz>> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        let (nach, umgekehrt, mit_unteralben): (String, bool, bool) = db.query_row(
            "SELECT sortiert_nach, sortierung_umgekehrt, unteralben_zeigen FROM alben WHERE id = ?1",
            [album_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let alben = if mit_unteralben { Baum::laden(&db)?.mit_nachkommen(album_id) } else { vec![album_id] };
        let mut st = db.prepare_cached(
            "SELECT f.id, f.aufnahme_zeit, f.vorschau, af.position, f.original_name, af.hinzugefuegt_am,
                    k.hersteller, k.modell, k.objektiv, k.brennweite, k.blende, k.belichtungszeit, k.iso, k.bewertung,
                    f.favorit, f.dauer_ms
             FROM album_fotos af
             JOIN fotos f ON f.id = af.foto_id
             LEFT JOIN foto_kameradaten k ON k.foto_id = f.id
             WHERE af.album_id = ?1 AND f.im_papierkorb_seit IS NULL
             ORDER BY af.position, af.foto_id",
        )?;
        let mut fotos: Vec<SortierFoto> = Vec::new();
        let mut gesehen = HashSet::new();
        for a in alben {
            let z = st.query_map([a], |r| {
                let hersteller: Option<String> = r.get(6)?;
                let modell: Option<String> = r.get(7)?;
                let objektiv: Option<String> = r.get(8)?;
                Ok(SortierFoto {
                    kurz: FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)?, fav: r.get(14)?, dauer: r.get(15)? },
                    position: r.get(3)?,
                    name: r.get(4)?,
                    hinzugefuegt: r.get(5)?,
                    kamera: sortierung::kamera_name(hersteller.as_deref(), modell.as_deref()),
                    objektiv: objektiv.filter(|s| !s.trim().is_empty()),
                    brennweite: r.get(9)?,
                    blende: r.get(10)?,
                    belichtungszeit: r.get(11)?,
                    iso: r.get(12)?,
                    bewertung: r.get(13)?,
                })
            })?;
            for f in z {
                let mut f = f?;
                if gesehen.insert(f.kurz.id) {
                    // Durchgehende Stelle über alle Alben hinweg (erst dieses Album, dann die Unteralben)
                    f.position = fotos.len() as i64;
                    fotos.push(f);
                }
            }
        }
        sortierung::sortieren(&mut fotos, Sortierung::aus_text(&nach), umgekehrt);
        Ok(fotos.into_iter().map(|f| f.kurz).collect())
    }

    /// Wie soll das Album angezeigt werden? Die eigene Reihenfolge bleibt dabei unangetastet.
    pub fn album_sortierung_setzen(&self, album_id: i64, nach: Sortierung, umgekehrt: bool) -> Ergebnis<()> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        db.execute(
            "UPDATE alben SET sortiert_nach = ?2, sortierung_umgekehrt = ?3 WHERE id = ?1",
            params![album_id, nach.als_text(), umgekehrt && nach != Sortierung::Eigene],
        )?;
        Ok(())
    }

    /// Im Album auch die Fotos aller Unteralben zeigen (an/aus). Ändert nichts an den Fotos.
    pub fn album_unteralben_zeigen(&self, album_id: i64, zeigen: bool) -> Ergebnis<()> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        db.execute("UPDATE alben SET unteralben_zeigen = ?2 WHERE id = ?1", params![album_id, zeigen])?;
        Ok(())
    }

    /// In welchen Alben ist dieses Foto? Unteralben mit ganzem Weg („Urlaub Italien › Lucca“).
    pub fn alben_von_foto(&self, foto_id: i64) -> Ergebnis<Vec<AlbumKurz>> {
        let db = self.db();
        let baum = Baum::laden(&db)?;
        let mut st = db.prepare_cached(
            "SELECT a.id FROM album_fotos af JOIN alben a ON a.id = af.album_id
             WHERE af.foto_id = ?1 AND a.geloescht_am IS NULL",
        )?;
        let z = st.query_map([foto_id], |r| r.get::<_, i64>(0))?;
        let mut liste = Vec::new();
        for id in z {
            let id = id?;
            liste.push(AlbumKurz { id, name: baum.pfad(id) });
        }
        liste.sort_by(|a, b| sortierung::natuerlich(&a.name, &b.name));
        Ok(liste)
    }

    /// Fotos zu einem oder mehreren Alben hinzufügen. Schon enthaltene werden übersprungen.
    /// Neue Fotos kommen ans Ende, untereinander nach Aufnahmezeit (älteste zuerst).
    pub fn zu_alben_hinzufuegen(&self, alben: &[i64], fotos: &[i64]) -> Ergebnis<ZuAlbenErgebnis> {
        let mut db = self.db();
        let tx = db.transaction()?;
        // Fotos nach Aufnahmezeit ordnen; unbekannte Nummern ignorieren, doppelte nur einmal
        let mut geordnet: Vec<(String, i64)> = Vec::with_capacity(fotos.len());
        {
            let mut st = tx.prepare_cached("SELECT aufnahme_zeit FROM fotos WHERE id = ?1")?;
            let mut gesehen = HashSet::new();
            for &id in fotos {
                if !gesehen.insert(id) {
                    continue;
                }
                if let Some(zeit) = st.query_row([id], |r| r.get::<_, String>(0)).optional()? {
                    geordnet.push((zeit, id));
                }
            }
        }
        geordnet.sort();

        let mut e = ZuAlbenErgebnis::default();
        let stempel = jetzt();
        for &album_id in alben {
            album_pruefen(&tx, album_id)?;
            let mut pos: i64 = tx.query_row(
                "SELECT COALESCE(MAX(position), -1) FROM album_fotos WHERE album_id = ?1",
                [album_id],
                |r| r.get(0),
            )?;
            let mut st = tx.prepare_cached(
                "INSERT OR IGNORE INTO album_fotos (album_id, foto_id, position, hinzugefuegt_am) VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (_, foto_id) in &geordnet {
                if st.execute(params![album_id, foto_id, pos + 1, stempel])? == 1 {
                    pos += 1;
                    e.neu += 1;
                } else {
                    e.schon_drin += 1;
                }
            }
        }
        tx.commit()?;
        Ok(e)
    }

    /// Fotos aus einem Album nehmen. Die Fotos selbst bleiben unverändert in der Fotothek.
    /// Gibt die entfernten Einträge zurück (für „Rückgängig“).
    pub fn aus_album_entfernen(&self, album_id: i64, fotos: &[i64]) -> Ergebnis<Vec<AlbumEintrag>> {
        self.entfernen(album_id, fotos, false)
    }

    /// Wie `aus_album_entfernen`, aber auch aus allen Unteralben (wenn das Album deren Fotos mit zeigt).
    pub fn aus_album_und_unteralben_entfernen(&self, album_id: i64, fotos: &[i64]) -> Ergebnis<Vec<AlbumEintrag>> {
        self.entfernen(album_id, fotos, true)
    }

    fn entfernen(&self, album_id: i64, fotos: &[i64], mit_unteralben: bool) -> Ergebnis<Vec<AlbumEintrag>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        album_pruefen(&tx, album_id)?;
        let alben = if mit_unteralben { Baum::laden(&tx)?.mit_nachkommen(album_id) } else { vec![album_id] };
        let mut weg = Vec::new();
        {
            let mut lesen = tx.prepare_cached(
                "SELECT position, hinzugefuegt_am FROM album_fotos WHERE album_id = ?1 AND foto_id = ?2",
            )?;
            let mut loeschen = tx.prepare_cached("DELETE FROM album_fotos WHERE album_id = ?1 AND foto_id = ?2")?;
            for &a in &alben {
                for &foto_id in fotos {
                    let Some((position, hinzugefuegt_am)) =
                        lesen.query_row(params![a, foto_id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?
                    else {
                        continue;
                    };
                    loeschen.execute(params![a, foto_id])?;
                    weg.push(AlbumEintrag { album_id: a, foto_id, position, hinzugefuegt_am });
                }
            }
        }
        tx.commit()?;
        Ok(weg)
    }

    /// „Rückgängig“ nach dem Entfernen: Einträge an ihrer alten Stelle wieder einfügen.
    /// Einträge für inzwischen gelöschte Alben werden übersprungen.
    pub fn album_eintraege_zurueck(&self, eintraege: &[AlbumEintrag]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        {
            let mut st = tx.prepare_cached(
                "INSERT OR IGNORE INTO album_fotos (album_id, foto_id, position, hinzugefuegt_am)
                 SELECT a.id, f.id, ?3, ?4 FROM alben a, fotos f
                 WHERE a.id = ?1 AND a.geloescht_am IS NULL AND f.id = ?2",
            )?;
            for e in eintraege {
                st.execute(params![e.album_id, e.foto_id, e.position, e.hinzugefuegt_am])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Neue Reihenfolge festlegen. `reihenfolge` darf unvollständig sein: Fehlende Fotos
    /// (z. B. im Papierkorb) behalten ihre Reihenfolge und kommen dahinter; Unbekanntes wird ignoriert.
    pub fn album_reihenfolge_setzen(&self, album_id: i64, reihenfolge: &[i64]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        album_pruefen(&tx, album_id)?;
        let alt = mitglieder(&tx, album_id)?;
        let drin: HashSet<i64> = alt.iter().copied().collect();
        let mut gesehen = HashSet::new();
        let mut neu: Vec<i64> = reihenfolge.iter().copied().filter(|id| drin.contains(id) && gesehen.insert(*id)).collect();
        neu.extend(alt.iter().copied().filter(|id| !gesehen.contains(id)));
        positionen_schreiben(&tx, album_id, &neu)?;
        tx.commit()?;
        Ok(())
    }

    /// Titelbild wählen (`None` = wieder automatisch das erste Foto).
    /// Das Foto muss im Album oder in einem seiner Unteralben sein.
    pub fn album_titelfoto_setzen(&self, album_id: i64, foto_id: Option<i64>) -> Ergebnis<()> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        if let Some(f) = foto_id {
            let alben = Baum::laden(&db)?.mit_nachkommen(album_id);
            let sql = format!("SELECT COUNT(*) FROM album_fotos WHERE foto_id = ? AND album_id IN ({})", platzhalter(alben.len()));
            let werte: Vec<i64> = std::iter::once(f).chain(alben.iter().copied()).collect();
            let n: i64 = db.query_row(&sql, params_from_iter(werte.iter()), |r| r.get(0))?;
            if n == 0 {
                return Err(Fehler::NichtGefunden);
            }
        }
        db.execute("UPDATE alben SET titelfoto_id = ?2 WHERE id = ?1", params![album_id, foto_id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_werden_bereinigt() {
        assert_eq!(name_bereinigen("  Urlaub   2024 ").unwrap(), "Urlaub 2024");
        assert!(matches!(name_bereinigen("   "), Err(Fehler::NameLeer)));
        assert_eq!(name_bereinigen(&"ä".repeat(500)).unwrap().chars().count(), NAME_MAX);
    }
}
