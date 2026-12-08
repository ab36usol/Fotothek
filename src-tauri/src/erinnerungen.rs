//! Erinnerungen: „Heute vor X Jahren“, Jahresrückblick und die eigene Beschreibung je Foto.

use rusqlite::params;
use serde::Serialize;

use crate::bibliothek::{Bibliothek, FotoKurz};
use crate::fehler::{Ergebnis, Fehler};

/// Höchstens so viele Fotos im Jahresrückblick
const RUECKBLICK_MAX: usize = 80;
/// Höchstens so viele Bilder je Jahr in der Vorschau „Heute vor X Jahren“
const HEUTE_VORSCHAU: usize = 6;
/// Längste Beschreibung (Zeichen)
pub(crate) const BESCHREIBUNG_MAX: usize = 2000;
/// Einstellung: Musikdatei für die Diashow (liegt irgendwo auf dem Computer, wird nur gelesen)
pub const MUSIK: &str = "diashow_musik";
/// Diese Musikdateien kann das Fenster abspielen
pub const MUSIK_ENDUNGEN: &[(&str, &str)] =
    &[("mp3", "audio/mpeg"), ("m4a", "audio/mp4"), ("aac", "audio/aac"), ("wav", "audio/wav"), ("ogg", "audio/ogg"), ("flac", "audio/flac")];

/// Art der Musikdatei (nach der Endung), `None` = kann nicht abgespielt werden
pub fn musik_art(pfad: &std::path::Path) -> Option<&'static str> {
    let endung = pfad.extension()?.to_str()?.to_ascii_lowercase();
    MUSIK_ENDUNGEN.iter().find(|(e, _)| *e == endung).map(|(_, m)| *m)
}

/// Fotos von diesem Kalendertag in einem früheren Jahr
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FruehererTag {
    pub jahr: i32,
    /// „JJJJ-MM-TT“
    pub tag: String,
    pub anzahl: i64,
    /// Die ersten Fotos (Favoriten zuerst) als Vorschau
    pub fotos: Vec<FotoKurz>,
    /// Alle Fotos des Tages in zeitlicher Reihenfolge (für die Diashow)
    pub alle: Vec<FotoKurz>,
}

impl Bibliothek {
    /// „Heute vor X Jahren“: Fotos vom Kalendertag `monat_tag` („MM-TT“) aus Jahren vor `jahr`, neueste zuerst.
    pub fn heute_vor_jahren(&self, monat_tag: &str, jahr: i32) -> Ergebnis<Vec<FruehererTag>> {
        if monat_tag.len() != 5 || !monat_tag.chars().enumerate().all(|(i, c)| if i == 2 { c == '-' } else { c.is_ascii_digit() }) {
            return Err(Fehler::Sonstiges(format!("Tag {monat_tag}")));
        }
        let fotos: Vec<(i32, FotoKurz)> = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT CAST(substr(aufnahme_zeit, 1, 4) AS INTEGER), id, aufnahme_zeit, vorschau, favorit, dauer_ms FROM fotos
                 WHERE im_papierkorb_seit IS NULL AND substr(aufnahme_zeit, 6, 5) = ?1
                   AND CAST(substr(aufnahme_zeit, 1, 4) AS INTEGER) < ?2
                 ORDER BY aufnahme_zeit DESC, id DESC",
            )?;
            let z = st.query_map(params![monat_tag, jahr], |r| {
                Ok((r.get(0)?, FotoKurz { id: r.get(1)?, zeit: r.get(2)?, v: r.get(3)?, fav: r.get(4)?, dauer: r.get(5)? }))
            })?;
            z.collect::<Result<_, _>>()?
        };
        let mut aus: Vec<FruehererTag> = Vec::new();
        for (j, f) in fotos {
            if aus.last().map(|t| t.jahr) != Some(j) {
                aus.push(FruehererTag { jahr: j, tag: f.zeit[..10].to_string(), anzahl: 0, fotos: Vec::new(), alle: Vec::new() });
            }
            let t = aus.last_mut().expect("eben angelegt");
            t.anzahl += 1;
            t.alle.push(f);
        }
        for t in &mut aus {
            t.alle.reverse(); // zeitlich aufsteigend
            let mut v: Vec<FotoKurz> = t.alle.iter().filter(|f| f.fav).cloned().collect();
            v.extend(t.alle.iter().filter(|f| !f.fav).cloned());
            v.truncate(HEUTE_VORSCHAU);
            t.fotos = v;
        }
        Ok(aus)
    }

    /// Jahresrückblick: alle Favoriten des Jahres und je Tag ein typisches Foto, zeitlich geordnet, höchstens 80.
    pub fn jahresrueckblick(&self, jahr: i32) -> Ergebnis<Vec<FotoKurz>> {
        let fotos: Vec<FotoKurz> = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT id, aufnahme_zeit, vorschau, favorit, dauer_ms FROM fotos
                 WHERE im_papierkorb_seit IS NULL AND substr(aufnahme_zeit, 1, 4) = ?1
                 ORDER BY aufnahme_zeit, id",
            )?;
            let z = st.query_map([format!("{jahr:04}")], |r| Ok(FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)?, fav: r.get(3)?, dauer: r.get(4)? }))?;
            z.collect::<Result<_, _>>()?
        };
        Ok(rueckblick_auswahl(fotos, RUECKBLICK_MAX))
    }

    /// Gewählte Musik für die Diashow (nur, wenn die Datei noch da ist)
    pub fn musik(&self) -> Ergebnis<Option<std::path::PathBuf>> {
        Ok(self
            .einstellung(MUSIK)?
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_file() && musik_art(p).is_some()))
    }

    /// Musik für die Diashow wählen (`None` = keine). Die Datei bleibt, wo sie ist.
    pub fn musik_setzen(&self, pfad: Option<&std::path::Path>) -> Ergebnis<()> {
        match pfad {
            None => {
                self.db().execute("DELETE FROM einstellungen WHERE schluessel = ?1", [MUSIK])?;
                Ok(())
            }
            Some(p) => {
                if musik_art(p).is_none() {
                    return Err(Fehler::Sonstiges("musik_format".into()));
                }
                if !p.is_file() {
                    return Err(Fehler::Sonstiges("musik_fehlt".into()));
                }
                self.einstellung_setzen(MUSIK, &p.to_string_lossy())
            }
        }
    }

    /// Eigene Beschreibung setzen (leer = keine). Liefert die vorherige (für „Rückgängig“).
    pub fn beschreibung_setzen(&self, id: i64, text: &str) -> Ergebnis<Option<String>> {
        let text: String = text.trim().chars().take(BESCHREIBUNG_MAX).collect();
        let neu = (!text.is_empty()).then_some(text);
        let db = self.db();
        let vorher: Option<String> = db.query_row("SELECT beschreibung FROM fotos WHERE id = ?1", [id], |r| r.get(0))?;
        if vorher != neu {
            // Zeitpunkt für das Übertragen zwischen Geräten (die jüngere Änderung gewinnt)
            db.execute(
                "UPDATE fotos SET beschreibung = ?2, beschreibung_am = ?3 WHERE id = ?1",
                params![id, neu, crate::uebertragen::jetzt()],
            )?;
        }
        Ok(vorher)
    }
}

/// Auswahl für den Rückblick aus zeitlich geordneten Fotos: Favoriten immer (bis `max`), dazu je Tag das
/// mittlere Foto; sind es zu viele Tage, gleichmäßig verteilt. Ergebnis zeitlich geordnet.
pub fn rueckblick_auswahl(fotos: Vec<FotoKurz>, max: usize) -> Vec<FotoKurz> {
    let mut favoriten: Vec<usize> = (0..fotos.len()).filter(|&i| fotos[i].fav).collect();
    if favoriten.len() > max {
        favoriten = gleichmaessig(&favoriten, max);
    }
    let mut tage: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < fotos.len() {
        let tag = &fotos[i].zeit[..10];
        let mut j = i;
        while j < fotos.len() && &fotos[j].zeit[..10] == tag {
            j += 1;
        }
        // Tage mit Favorit sind schon vertreten
        if !(i..j).any(|k| fotos[k].fav) {
            tage.push(i + (j - i) / 2);
        }
        i = j;
    }
    let platz = max.saturating_sub(favoriten.len());
    if tage.len() > platz {
        tage = gleichmaessig(&tage, platz);
    }
    let mut alle: Vec<usize> = favoriten.into_iter().chain(tage).collect();
    alle.sort_unstable();
    alle.dedup();
    alle.into_iter().map(|k| fotos[k].clone()).collect()
}

fn gleichmaessig(liste: &[usize], n: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    (0..n).map(|k| liste[k * liste.len() / n]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(id: i64, zeit: &str, fav: bool) -> FotoKurz {
        FotoKurz { id, zeit: zeit.into(), v: 1, fav, dauer: None }
    }

    #[test]
    fn rueckblick_nimmt_favoriten_und_je_tag_eins() {
        let fotos = vec![
            f(1, "2024-01-01T10:00:00", false),
            f(2, "2024-01-01T11:00:00", false),
            f(3, "2024-01-01T12:00:00", false),
            f(4, "2024-02-02T10:00:00", true),
            f(5, "2024-02-02T11:00:00", false),
            f(6, "2024-03-03T10:00:00", false),
        ];
        let ids: Vec<i64> = rueckblick_auswahl(fotos.clone(), 80).iter().map(|f| f.id).collect();
        assert_eq!(ids, vec![2, 4, 6]);
        // Zu wenig Platz: Favoriten zuerst
        let ids: Vec<i64> = rueckblick_auswahl(fotos, 1).iter().map(|f| f.id).collect();
        assert_eq!(ids, vec![4]);
    }
}
