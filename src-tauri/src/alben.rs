//! Alben: nur Verweise auf Fotos (Tabelle `album_fotos`). Ein Foto kann in beliebig vielen Alben sein.
//! Nichts hier löscht oder verändert jemals ein Foto.
//!
//! - Reihenfolge im Album: Spalte `position` (aufsteigend). Neue Fotos kommen ans Ende,
//!   untereinander nach Aufnahmezeit sortiert.
//! - Löschen eines Albums setzt nur `geloescht_am` (für „Rückgängig“); endgültig entfernt
//!   wird es beim nächsten Start (`geloeschte_alben_entfernen`).
//! - Titelbild: selbst gewählt (`titelfoto_id`), sonst das erste Foto des Albums (eigene Reihenfolge).
//! - Anzeige-Sortierung je Album (`sortiert_nach`, `sortierung_umgekehrt`): nur eine Ansicht,
//!   die eigene Reihenfolge in `position` bleibt dabei immer erhalten.

use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::bibliothek::{Bibliothek, FotoKurz};
use crate::fehler::{Ergebnis, Fehler};
use crate::sortierung::{self, SortierFoto, Sortierung};

/// Ein Album für die Übersicht.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Album {
    pub id: i64,
    pub name: String,
    /// Fotos im Album (ohne Papierkorb)
    pub anzahl: i64,
    /// Foto für die Kachel (selbst gewählt oder das erste), None bei leerem Album
    pub titelfoto: Option<i64>,
    /// Vorschau-Zustand des Titelfotos (wie `FotoKurz::v`)
    pub titel_v: u8,
    pub erstellt_am: String,
    /// Wie das Album angezeigt wird
    pub sortiert_nach: Sortierung,
    pub umgekehrt: bool,
}

/// Name und Nummer – z. B. für „In den Alben: …“ in der Großansicht.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AlbumKurz {
    pub id: i64,
    pub name: String,
}

/// Ein Eintrag „Foto im Album“ – wird beim Entfernen zurückgegeben, damit „Rückgängig“ ihn
/// genau so (gleiche Stelle) wiederherstellen kann.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlbumEintrag {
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

fn jetzt() -> String {
    crate::bildinfo::zeit_text(&chrono::Local::now().naive_local())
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

/// Gibt es (außer `ausser`) schon ein sichtbares Album mit diesem Namen? Groß/klein egal, auch bei Umlauten.
fn name_vergeben(db: &Connection, name: &str, ausser: Option<i64>) -> Ergebnis<bool> {
    let klein = name.to_lowercase();
    let mut st = db.prepare_cached("SELECT id, name FROM alben WHERE geloescht_am IS NULL")?;
    let zeilen = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    for z in zeilen {
        let (id, n) = z?;
        if Some(id) != ausser && n.to_lowercase() == klein {
            return Ok(true);
        }
    }
    Ok(false)
}

fn album_pruefen(db: &Connection, album_id: i64) -> Ergebnis<()> {
    let da: Option<i64> = db
        .query_row("SELECT id FROM alben WHERE id = ?1 AND geloescht_am IS NULL", [album_id], |r| r.get(0))
        .optional()?;
    da.map(|_| ()).ok_or(Fehler::NichtGefunden)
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
        let db = self.db();
        Ok(db.execute("DELETE FROM alben WHERE geloescht_am IS NOT NULL", [])?)
    }

    /// Alle sichtbaren Alben (Reihenfolge legt die Oberfläche fest).
    pub fn alben(&self) -> Ergebnis<Vec<Album>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT a.id, a.name, a.erstellt_am, a.sortiert_nach, a.sortierung_umgekehrt,
                    (SELECT COUNT(*) FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                      WHERE af.album_id = a.id AND f.im_papierkorb_seit IS NULL) AS anzahl,
                    COALESCE(
                      (SELECT f.id FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                        WHERE af.album_id = a.id AND af.foto_id = a.titelfoto_id AND f.im_papierkorb_seit IS NULL),
                      (SELECT f.id FROM album_fotos af JOIN fotos f ON f.id = af.foto_id
                        WHERE af.album_id = a.id AND f.im_papierkorb_seit IS NULL
                        ORDER BY af.position, af.foto_id LIMIT 1)
                    ) AS titel
             FROM alben a
             WHERE a.geloescht_am IS NULL
             ORDER BY a.id",
        )?;
        let zeilen = st.query_map([], |r| {
            Ok(Album {
                id: r.get(0)?,
                name: r.get(1)?,
                erstellt_am: r.get(2)?,
                sortiert_nach: Sortierung::aus_text(&r.get::<_, String>(3)?),
                umgekehrt: r.get(4)?,
                anzahl: r.get(5)?,
                titelfoto: r.get(6)?,
                titel_v: 0,
            })
        })?;
        let mut alben = zeilen.collect::<Result<Vec<_>, _>>()?;
        let mut v = db.prepare_cached("SELECT vorschau FROM fotos WHERE id = ?1")?;
        for a in &mut alben {
            if let Some(t) = a.titelfoto {
                a.titel_v = v.query_row([t], |r| r.get(0)).optional()?.unwrap_or(0);
            }
        }
        Ok(alben)
    }

    pub fn album_anlegen(&self, name: &str) -> Ergebnis<i64> {
        let name = name_bereinigen(name)?;
        let db = self.db();
        if name_vergeben(&db, &name, None)? {
            return Err(Fehler::NameVorhanden);
        }
        db.execute("INSERT INTO alben (name, erstellt_am) VALUES (?1, ?2)", params![name, jetzt()])?;
        Ok(db.last_insert_rowid())
    }

    pub fn album_umbenennen(&self, album_id: i64, name: &str) -> Ergebnis<()> {
        let name = name_bereinigen(name)?;
        let db = self.db();
        album_pruefen(&db, album_id)?;
        if name_vergeben(&db, &name, Some(album_id))? {
            return Err(Fehler::NameVorhanden);
        }
        db.execute("UPDATE alben SET name = ?2 WHERE id = ?1", params![album_id, name])?;
        Ok(())
    }

    /// Album löschen – nur vorgemerkt, damit „Rückgängig“ möglich ist. Fotos bleiben immer erhalten.
    pub fn album_loeschen(&self, album_id: i64) -> Ergebnis<()> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        db.execute("UPDATE alben SET geloescht_am = ?2 WHERE id = ?1", params![album_id, jetzt()])?;
        Ok(())
    }

    /// „Rückgängig“ nach dem Löschen. Ist der Name inzwischen vergeben, wird „(2)“ angehängt.
    pub fn album_wiederherstellen(&self, album_id: i64) -> Ergebnis<()> {
        let db = self.db();
        let name: String = db.query_row(
            "SELECT name FROM alben WHERE id = ?1 AND geloescht_am IS NOT NULL",
            [album_id],
            |r| r.get(0),
        )?;
        let mut neu = name.clone();
        let mut n = 2;
        while name_vergeben(&db, &neu, Some(album_id))? {
            neu = format!("{name} ({n})");
            n += 1;
        }
        db.execute("UPDATE alben SET geloescht_am = NULL, name = ?2 WHERE id = ?1", params![album_id, neu])?;
        Ok(())
    }

    /// Fotos des Albums (ohne Papierkorb) – in der Sortierung, die für das Album gewählt ist.
    pub fn album_fotos(&self, album_id: i64) -> Ergebnis<Vec<FotoKurz>> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        let (nach, umgekehrt): (String, bool) = db.query_row(
            "SELECT sortiert_nach, sortierung_umgekehrt FROM alben WHERE id = ?1",
            [album_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let mut st = db.prepare_cached(
            "SELECT f.id, f.aufnahme_zeit, f.vorschau, af.position, f.original_name, af.hinzugefuegt_am,
                    k.hersteller, k.modell, k.objektiv, k.brennweite, k.blende, k.belichtungszeit, k.iso, k.bewertung
             FROM album_fotos af
             JOIN fotos f ON f.id = af.foto_id
             LEFT JOIN foto_kameradaten k ON k.foto_id = f.id
             WHERE af.album_id = ?1 AND f.im_papierkorb_seit IS NULL",
        )?;
        let z = st.query_map([album_id], |r| {
            let hersteller: Option<String> = r.get(6)?;
            let modell: Option<String> = r.get(7)?;
            let objektiv: Option<String> = r.get(8)?;
            Ok(SortierFoto {
                kurz: FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)? },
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
        let mut fotos = z.collect::<Result<Vec<_>, _>>()?;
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

    /// In welchen Alben ist dieses Foto?
    pub fn alben_von_foto(&self, foto_id: i64) -> Ergebnis<Vec<AlbumKurz>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT a.id, a.name FROM album_fotos af JOIN alben a ON a.id = af.album_id
             WHERE af.foto_id = ?1 AND a.geloescht_am IS NULL ORDER BY a.name COLLATE NOCASE",
        )?;
        let z = st.query_map([foto_id], |r| Ok(AlbumKurz { id: r.get(0)?, name: r.get(1)? }))?;
        Ok(z.collect::<Result<Vec<_>, _>>()?)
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
        let mut db = self.db();
        let tx = db.transaction()?;
        album_pruefen(&tx, album_id)?;
        let mut weg = Vec::new();
        {
            let mut lesen = tx.prepare_cached(
                "SELECT position, hinzugefuegt_am FROM album_fotos WHERE album_id = ?1 AND foto_id = ?2",
            )?;
            let mut loeschen = tx.prepare_cached("DELETE FROM album_fotos WHERE album_id = ?1 AND foto_id = ?2")?;
            for &foto_id in fotos {
                let Some((position, hinzugefuegt_am)) = lesen
                    .query_row(params![album_id, foto_id], |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()?
                else {
                    continue;
                };
                loeschen.execute(params![album_id, foto_id])?;
                weg.push(AlbumEintrag { foto_id, position, hinzugefuegt_am });
            }
        }
        tx.commit()?;
        Ok(weg)
    }

    /// „Rückgängig“ nach dem Entfernen: Einträge an ihrer alten Stelle wieder einfügen.
    pub fn album_eintraege_zurueck(&self, album_id: i64, eintraege: &[AlbumEintrag]) -> Ergebnis<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        album_pruefen(&tx, album_id)?;
        {
            let mut st = tx.prepare_cached(
                "INSERT OR IGNORE INTO album_fotos (album_id, foto_id, position, hinzugefuegt_am)
                 SELECT ?1, id, ?3, ?4 FROM fotos WHERE id = ?2",
            )?;
            for e in eintraege {
                st.execute(params![album_id, e.foto_id, e.position, e.hinzugefuegt_am])?;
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

    /// Titelbild wählen (`None` = wieder automatisch das erste Foto). Das Foto muss im Album sein.
    pub fn album_titelfoto_setzen(&self, album_id: i64, foto_id: Option<i64>) -> Ergebnis<()> {
        let db = self.db();
        album_pruefen(&db, album_id)?;
        if let Some(f) = foto_id {
            let drin: Option<i64> = db
                .query_row("SELECT foto_id FROM album_fotos WHERE album_id = ?1 AND foto_id = ?2", params![album_id, f], |r| r.get(0))
                .optional()?;
            if drin.is_none() {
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
