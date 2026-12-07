//! Papierkorb: Fotos werden erst nur vorgemerkt (`im_papierkorb_seit`) und überall ausgeblendet.
//! Zurückholen stellt alles wieder her (Alben, Schlagwörter, Herz bleiben die ganze Zeit erhalten).
//! Erst „Papierkorb leeren“ löscht endgültig – und zwar nur die Datei in der Bibliothek:
//! War sie eine Verknüpfung (Hardlink), verschwindet nur dieser Name, das Original bleibt unberührt.
//! Fotos an Ort und Stelle (Handy, `an_ort.rs`): Die Datei wird NIE gelöscht – das Foto verschwindet nur aus der
//! Fotothek und wird ausgeblendet, damit es beim nächsten Durchsehen nicht wiederkommt.

use rusqlite::params;
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Component, Path};

use crate::bibliothek::{Bibliothek, FotoKurz, FOTO_ORDNER};
use crate::fehler::Ergebnis;
use crate::protokoll;

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct LeerenErgebnis {
    /// Endgültig gelöscht
    pub geloescht: usize,
    /// Konnten gerade nicht gelöscht werden (z. B. Datei von einem anderen Programm geöffnet) – bleiben im Papierkorb
    pub fehlgeschlagen: usize,
}

/// Nur Dateien im Fotoordner der Bibliothek dürfen gelöscht werden (Schutz gegen fehlerhafte Einträge).
fn sicherer_relativer_pfad(relativ: &str) -> bool {
    let p = Path::new(relativ);
    relativ.starts_with(&format!("{FOTO_ORDNER}/"))
        && p.components().all(|c| matches!(c, Component::Normal(_)))
}

fn entfernen(pfad: &Path) -> io::Result<()> {
    match fs::remove_file(pfad) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

impl Bibliothek {
    /// Fotos in den Papierkorb legen. Rückgabe: die Fotos, die wirklich neu hineingekommen sind (für „Rückgängig“).
    pub fn in_papierkorb(&self, fotos: &[i64]) -> Ergebnis<Vec<i64>> {
        let jetzt = crate::alben::jetzt_genau();
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut neu = Vec::new();
        {
            let mut st = tx.prepare_cached("UPDATE fotos SET im_papierkorb_seit = ?2 WHERE id = ?1 AND im_papierkorb_seit IS NULL")?;
            let mut gesehen = HashSet::new();
            for &f in fotos {
                if gesehen.insert(f) && st.execute(params![f, jetzt])? > 0 {
                    neu.push(f);
                }
            }
        }
        tx.commit()?;
        Ok(neu)
    }

    /// Fotos aus dem Papierkorb zurückholen. Rückgabe: wie viele zurückgekommen sind.
    pub fn aus_papierkorb(&self, fotos: &[i64]) -> Ergebnis<usize> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut n = 0;
        {
            let mut st = tx.prepare_cached("UPDATE fotos SET im_papierkorb_seit = NULL WHERE id = ?1 AND im_papierkorb_seit IS NOT NULL")?;
            for f in fotos.iter().collect::<HashSet<_>>() {
                n += st.execute([f])?;
            }
        }
        tx.commit()?;
        Ok(n)
    }

    /// Fotos im Papierkorb, zuletzt hineingelegte zuerst.
    pub fn papierkorb(&self) -> Ergebnis<Vec<FotoKurz>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT id, aufnahme_zeit, vorschau, favorit, dauer_ms FROM fotos
             WHERE im_papierkorb_seit IS NOT NULL
             ORDER BY im_papierkorb_seit DESC, aufnahme_zeit DESC, id DESC",
        )?;
        let z = st.query_map([], |r| Ok(FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)?, fav: r.get(3)?, dauer: r.get(4)? }))?;
        Ok(z.collect::<Result<_, _>>()?)
    }

    pub fn papierkorb_anzahl(&self) -> Ergebnis<i64> {
        let db = self.db();
        Ok(db.query_row("SELECT COUNT(*) FROM fotos WHERE im_papierkorb_seit IS NOT NULL", [], |r| r.get(0))?)
    }

    /// Papierkorb leeren – alle Fotos darin oder nur die angegebenen. Endgültig!
    pub fn papierkorb_leeren(&self, nur: Option<&[i64]>) -> Ergebnis<LeerenErgebnis> {
        let kandidaten: Vec<(i64, String, String)> = {
            let db = self.db();
            let mut st = db.prepare("SELECT id, datei, sha256 FROM fotos WHERE im_papierkorb_seit IS NOT NULL")?;
            let z = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let nur: Option<HashSet<i64>> = nur.map(|n| n.iter().copied().collect());
        let mut erg = LeerenErgebnis::default();
        let mut weg = Vec::new();
        let mut ausblenden = Vec::new();
        for (id, datei, sha) in kandidaten {
            if nur.as_ref().is_some_and(|n| !n.contains(&id)) {
                continue;
            }
            if crate::an_ort::ist_an_ort(&datei) {
                // Handy-Foto: Datei bleibt, wo sie ist – nur die Fotothek vergisst das Foto
                let _ = entfernen(&self.vorschau_pfad(&sha));
                let _ = entfernen(&self.grossbild_pfad(&sha));
                self.bearbeitete_bilder_loeschen(&sha);
                ausblenden.push(sha);
                weg.push(id);
                continue;
            }
            if !sicherer_relativer_pfad(&datei) {
                protokoll::schreiben(&format!("Papierkorb: unerwarteter Ablageort bei Foto {id}, nicht gelöscht"));
                erg.fehlgeschlagen += 1;
                continue;
            }
            // Erst die Datei (nur der Name in der Bibliothek), dann der Eintrag. Bricht etwas ab,
            // bleibt höchstens ein Eintrag ohne Datei im Papierkorb – der beim nächsten Leeren verschwindet.
            match entfernen(&self.absolut(&datei)) {
                Ok(()) => {
                    let _ = entfernen(&self.vorschau_pfad(&sha));
                    let _ = entfernen(&self.grossbild_pfad(&sha));
                    self.bearbeitete_bilder_loeschen(&sha);
                    weg.push(id);
                }
                Err(e) => {
                    protokoll::schreiben(&format!("Papierkorb: Foto {id} konnte nicht gelöscht werden: {e}"));
                    erg.fehlgeschlagen += 1;
                }
            }
        }
        let mut db = self.db();
        let tx = db.transaction()?;
        {
            let mut st = tx.prepare_cached("DELETE FROM fotos WHERE id = ?1 AND im_papierkorb_seit IS NOT NULL")?;
            for id in &weg {
                erg.geloescht += st.execute([id])?;
            }
        }
        for sha in &ausblenden {
            Bibliothek::ausblenden(&tx, sha)?;
        }
        crate::schlagwoerter::verwaiste_entfernen(&tx)?;
        tx.commit()?;
        protokoll::schreiben(&format!("Papierkorb geleert: {erg:?}"));
        Ok(erg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_dateien_im_fotoordner() {
        assert!(sicherer_relativer_pfad("library/2024/07/abc.jpg"));
        assert!(!sicherer_relativer_pfad("library/../fotothek.db"));
        assert!(!sicherer_relativer_pfad("vorschau/ab/abc.jpg"));
        assert!(!sicherer_relativer_pfad("C:/Windows/x.jpg"));
    }
}
