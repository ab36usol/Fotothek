//! Suchen, Filtern und Sortieren aller Fotos.
//!
//! Das Suchfeld versteht:
//! - Monat und Jahr: „Juli 2024“, „2024“, „Juli“ (auch abgekürzt: „Jul“, „Okt“)
//! - alle anderen Wörter: Albumname (auch übergeordnete Alben), Schlagwort, Kamera, Objektiv,
//!   Dateiname, Titel und Beschreibung. Jedes Wort muss irgendwo vorkommen (Groß/klein und Umlaute egal).
//!
//! Filter (zusätzlich): nur Favoriten, Schlagwort, Kamera, Objektiv, Mindest-Sterne, Brennweitenbereich,
//! mehrere Schlagwörter (mindestens eines oder alle), Schlagwörter ausschließen, Alben ausschließen.
//! Ein Schlagwort steht dabei immer auch für alle darunter, ein Album für alle Unteralben.

use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::bibliothek::{Bibliothek, FotoKurz};
use crate::fehler::Ergebnis;
use crate::schlagwoerter::WortBaum;
use crate::sortierung::{self, SortierFoto, Sortierung};

/// Brennweitenbereiche (auf Kleinbild umgerechnet, wenn bekannt).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Brennweite {
    /// unter 35 mm
    Weitwinkel,
    /// 35 bis 70 mm
    Normal,
    /// über 70 bis 200 mm
    Tele,
    /// über 200 mm
    Supertele,
}

impl Brennweite {
    pub const ALLE: [Brennweite; 4] = [Brennweite::Weitwinkel, Brennweite::Normal, Brennweite::Tele, Brennweite::Supertele];

    pub fn von_mm(mm: f64) -> Brennweite {
        if mm < 35.0 {
            Brennweite::Weitwinkel
        } else if mm <= 70.0 {
            Brennweite::Normal
        } else if mm <= 200.0 {
            Brennweite::Tele
        } else {
            Brennweite::Supertele
        }
    }
}

/// Was gezeigt werden soll. Fehlende Angaben = kein Filter.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Abfrage {
    pub text: String,
    pub nur_favoriten: bool,
    /// Ansicht eines Schlagworts: Fotos mit ihm oder einem Schlagwort darunter
    pub schlagwort: Option<i64>,
    /// Nur Fotos mit diesen Schlagwörtern (je mit allen darunter)
    pub schlagwoerter_mit: Vec<i64>,
    /// true = jedes gewählte Schlagwort muss passen, false = mindestens eines
    pub schlagwoerter_alle: bool,
    /// Fotos mit diesen Schlagwörtern (oder einem darunter) ausblenden
    pub schlagwoerter_ohne: Vec<i64>,
    /// Fotos aus diesen Alben (oder ihren Unteralben) ausblenden
    pub alben_ohne: Vec<i64>,
    /// Nur Fotos von diesem Aufnahmetag („JJJJ-MM-TT“, Kalender)
    pub tag: Option<String>,
    /// Nur diese Fotos (z. B. alle Fotos eines Ortes auf der Karte)
    pub nur: Option<Vec<i64>>,
    pub kamera: Option<String>,
    pub objektiv: Option<String>,
    /// Mindestens so viele Sterne (1–5)
    pub sterne_min: Option<i64>,
    pub brennweite: Option<Brennweite>,
    /// „Eigene“ gibt es hier nicht – wird wie „neueste zuerst“ behandelt
    pub sortiert_nach: Sortierung,
    pub umgekehrt: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Anzahl {
    pub name: String,
    pub anzahl: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BrennweiteAnzahl {
    pub bereich: Brennweite,
    pub anzahl: i64,
}

/// Was es zum Filtern gibt – mit der Zahl der Fotos.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FilterAuswahl {
    pub kameras: Vec<Anzahl>,
    pub objektive: Vec<Anzahl>,
    /// Index n (1–5): Fotos mit mindestens n Sternen; Index 0 bleibt 0
    pub sterne: [i64; 6],
    pub brennweiten: Vec<BrennweiteAnzahl>,
    pub favoriten: i64,
}

const ALLE_SORTIERUNG: &str = "alle_sortierung";

/// Sortierung der Ansicht „Alle Fotos“.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlleSortierung {
    pub nach: Sortierung,
    pub umgekehrt: bool,
}

impl Default for AlleSortierung {
    fn default() -> Self {
        AlleSortierung { nach: Sortierung::Datum, umgekehrt: true }
    }
}

/// Zerlegter Suchtext.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Suchbegriffe {
    pub jahr: Option<i32>,
    pub monat: Option<u32>,
    /// Übrige Wörter (angeglichen mit `falten`)
    pub woerter: Vec<String>,
}

impl Suchbegriffe {
    pub fn leer(&self) -> bool {
        self.jahr.is_none() && self.monat.is_none() && self.woerter.is_empty()
    }
}

/// Klein schreiben, Umlaute wie Grundbuchstaben, ß wie ss – für den Vergleich beim Suchen.
pub fn falten(s: &str) -> String {
    let mut aus = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        match c {
            'ä' | 'á' | 'à' | 'â' => aus.push('a'),
            'ö' | 'ó' | 'ò' | 'ô' => aus.push('o'),
            'ü' | 'ú' | 'ù' | 'û' => aus.push('u'),
            'é' | 'è' | 'ê' => aus.push('e'),
            'ß' => aus.push_str("ss"),
            andere => aus.push(andere),
        }
    }
    aus
}

fn monat_von(wort: &str) -> Option<u32> {
    let m = match wort {
        "januar" | "jan" | "jaenner" | "janner" => 1,
        "februar" | "feb" | "febr" => 2,
        "marz" | "maerz" | "mrz" | "mar" => 3,
        "april" | "apr" => 4,
        "mai" => 5,
        "juni" | "jun" => 6,
        "juli" | "jul" => 7,
        "august" | "aug" => 8,
        "september" | "sep" | "sept" => 9,
        "oktober" | "okt" => 10,
        "november" | "nov" => 11,
        "dezember" | "dez" => 12,
        _ => return None,
    };
    Some(m)
}

/// Suchtext zerlegen: Monat, Jahr und übrige Wörter.
pub fn zerlegen(text: &str) -> Suchbegriffe {
    let mut b = Suchbegriffe::default();
    for roh in falten(text).split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        let wort = roh.trim_matches(|c: char| c == '.' || c == '"' || c == '„' || c == '“');
        if wort.is_empty() {
            continue;
        }
        if let Some(m) = monat_von(wort) {
            b.monat = Some(m);
        } else if wort.len() == 4 && wort.chars().all(|c| c.is_ascii_digit()) {
            let j: i32 = wort.parse().unwrap_or(0);
            if (1800..=2200).contains(&j) {
                b.jahr = Some(j);
            } else {
                b.woerter.push(wort.to_string());
            }
        } else {
            b.woerter.push(wort.to_string());
        }
    }
    b
}

struct Zeile {
    s: SortierFoto,
    titel: Option<String>,
    beschreibung: Option<String>,
    brennweite_kb: Option<f64>,
}

impl Bibliothek {
    /// Fotos nach Suchtext und Filtern, sortiert wie gewünscht.
    pub fn fotos_abfragen(&self, a: &Abfrage) -> Ergebnis<Vec<FotoKurz>> {
        let begriffe = zerlegen(&a.text);
        let db = self.db();
        let mut sql = String::from(
            "SELECT f.id, f.aufnahme_zeit, f.vorschau, f.favorit, f.original_name, f.hinzugefuegt_am,
                    k.hersteller, k.modell, k.objektiv, k.brennweite, k.blende, k.belichtungszeit, k.iso, k.bewertung,
                    k.titel, TRIM(COALESCE(f.beschreibung, '') || ' ' || COALESCE(k.beschreibung, '')), k.brennweite_kb,
                    f.dauer_ms
             FROM fotos f LEFT JOIN foto_kameradaten k ON k.foto_id = f.id
             WHERE f.im_papierkorb_seit IS NULL",
        );
        if a.nur_favoriten {
            sql.push_str(" AND f.favorit = 1");
        }
        if a.schlagwort.is_some() {
            sql.push_str(
                " AND f.id IN (SELECT foto_id FROM foto_schlagwoerter WHERE schlagwort_id IN (
                     WITH RECURSIVE unten(id) AS (
                         SELECT ?1 UNION SELECT s.id FROM schlagwoerter s JOIN unten u ON s.eltern_id = u.id
                     ) SELECT id FROM unten))",
            );
        } else {
            sql.push_str(" AND ?1 IS NULL");
        }
        if a.sterne_min.is_some() {
            sql.push_str(" AND k.bewertung >= ?2");
        } else {
            sql.push_str(" AND ?2 IS NULL");
        }
        if a.tag.is_some() {
            sql.push_str(" AND substr(f.aufnahme_zeit, 1, 10) = ?3");
        } else {
            sql.push_str(" AND ?3 IS NULL");
        }
        let mut st = db.prepare(&sql)?;
        let z = st.query_map(params![a.schlagwort, a.sterne_min, a.tag], |r| {
            let hersteller: Option<String> = r.get(6)?;
            let modell: Option<String> = r.get(7)?;
            let objektiv: Option<String> = r.get(8)?;
            Ok(Zeile {
                s: SortierFoto {
                    kurz: FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)?, fav: r.get(3)?, dauer: r.get(17)? },
                    position: 0,
                    name: r.get(4)?,
                    hinzugefuegt: r.get(5)?,
                    kamera: sortierung::kamera_name(hersteller.as_deref(), modell.as_deref()),
                    objektiv: objektiv.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
                    brennweite: r.get(9)?,
                    blende: r.get(10)?,
                    belichtungszeit: r.get(11)?,
                    iso: r.get(12)?,
                    bewertung: r.get(13)?,
                },
                titel: r.get(14)?,
                beschreibung: r.get(15)?,
                brennweite_kb: r.get::<_, Option<i64>>(16)?.map(|v| v as f64),
            })
        })?;
        let mut zeilen: Vec<Zeile> = z.collect::<Result<_, _>>()?;
        drop(st);

        if let Some(nur) = &a.nur {
            let nur: HashSet<i64> = nur.iter().copied().collect();
            zeilen.retain(|z| nur.contains(&z.s.kurz.id));
        }

        // Filter nach Kameradaten
        zeilen.retain(|z| {
            a.kamera.as_ref().is_none_or(|k| z.s.kamera.as_ref() == Some(k))
                && a.objektiv.as_ref().is_none_or(|o| z.s.objektiv.as_ref() == Some(o))
                && a.brennweite.is_none_or(|b| {
                    z.brennweite_kb.filter(|v| *v > 0.0).or(z.s.brennweite).map(Brennweite::von_mm) == Some(b)
                })
        });

        // Schlagwörter (mit / ohne) und Alben (ohne)
        if !a.schlagwoerter_mit.is_empty() || !a.schlagwoerter_ohne.is_empty() {
            let baum = WortBaum::laden(&db)?;
            let mut je_foto: HashMap<i64, HashSet<i64>> = HashMap::new();
            {
                let mut st = db.prepare_cached("SELECT foto_id, schlagwort_id FROM foto_schlagwoerter")?;
                let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
                for e in z {
                    let (f, w) = e?;
                    je_foto.entry(f).or_default().insert(w);
                }
            }
            let leer = HashSet::new();
            let mit: Vec<HashSet<i64>> = a.schlagwoerter_mit.iter().map(|&w| baum.menge(&[w])).collect();
            let ohne = baum.menge(&a.schlagwoerter_ohne);
            zeilen.retain(|z| {
                let hat = je_foto.get(&z.s.kurz.id).unwrap_or(&leer);
                let passt = |m: &HashSet<i64>| !hat.is_disjoint(m);
                let mit_ok = mit.is_empty() || if a.schlagwoerter_alle { mit.iter().all(passt) } else { mit.iter().any(passt) };
                mit_ok && hat.is_disjoint(&ohne)
            });
        }
        if !a.alben_ohne.is_empty() {
            let weg = crate::alben::fotos_in_alben(&db, &a.alben_ohne)?;
            zeilen.retain(|z| !weg.contains(&z.s.kurz.id));
        }

        // Monat und Jahr
        if begriffe.jahr.is_some() || begriffe.monat.is_some() {
            zeilen.retain(|z| {
                let jahr: Option<i32> = z.s.kurz.zeit.get(0..4).and_then(|t| t.parse().ok());
                let monat: Option<u32> = z.s.kurz.zeit.get(5..7).and_then(|t| t.parse().ok());
                begriffe.jahr.is_none_or(|j| jahr == Some(j)) && begriffe.monat.is_none_or(|m| monat == Some(m))
            });
        }

        // Wörter: Alben, Schlagwörter, Orte, Kamera, Objektiv, Dateiname, Titel, Beschreibung
        if !begriffe.woerter.is_empty() {
            let alben = crate::alben::album_wege_je_foto(&db)?;
            let orte = self.ortsnamen_je_foto(&db)?;
            // Schlagwörter samt allen darüber: Ein Foto mit „Hund“ wird auch unter „Tiere“ gefunden.
            let mut woerter: HashMap<i64, Vec<String>> = HashMap::new();
            {
                let baum = WortBaum::laden(&db)?;
                let namen: HashMap<i64, String> = {
                    let mut st = db.prepare_cached("SELECT id, name FROM schlagwoerter")?;
                    let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
                    z.collect::<Result<_, _>>()?
                };
                let mut st = db.prepare_cached("SELECT foto_id, schlagwort_id FROM foto_schlagwoerter")?;
                let z = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?;
                for e in z {
                    let (f, w) = e?;
                    let liste = woerter.entry(f).or_default();
                    for id in std::iter::once(w).chain(baum.obere(w)) {
                        if let Some(n) = namen.get(&id) {
                            liste.push(n.clone());
                        }
                    }
                }
            }
            zeilen.retain(|z| {
                let id = z.s.kurz.id;
                let mut heu = String::new();
                for teil in [Some(&z.s.name), z.s.kamera.as_ref(), z.s.objektiv.as_ref(), z.titel.as_ref(), z.beschreibung.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    heu.push_str(teil);
                    heu.push('\n');
                }
                for w in alben
                    .get(&id)
                    .into_iter()
                    .flatten()
                    .chain(woerter.get(&id).into_iter().flatten())
                    .chain(orte.get(&id).into_iter().flatten())
                {
                    heu.push_str(w);
                    heu.push('\n');
                }
                let heu = falten(&heu);
                begriffe.woerter.iter().all(|w| heu.contains(w.as_str()))
            });
        }

        let (nach, umgekehrt) = match a.sortiert_nach {
            Sortierung::Eigene => (Sortierung::Datum, true),
            n => (n, a.umgekehrt),
        };
        let mut fotos: Vec<SortierFoto> = zeilen.into_iter().map(|z| z.s).collect();
        sortierung::sortieren(&mut fotos, nach, umgekehrt);
        Ok(fotos.into_iter().map(|f| f.kurz).collect())
    }

    /// Gemerkte Sortierung für „Alle Fotos“ (Standard: neueste zuerst).
    pub fn alle_sortierung(&self) -> Ergebnis<AlleSortierung> {
        Ok(self
            .einstellung(ALLE_SORTIERUNG)?
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default())
    }

    pub fn alle_sortierung_setzen(&self, s: AlleSortierung) -> Ergebnis<()> {
        let s = if s.nach == Sortierung::Eigene { AlleSortierung::default() } else { s };
        let text = serde_json::to_string(&s).map_err(|e| crate::fehler::Fehler::Sonstiges(e.to_string()))?;
        self.einstellung_setzen(ALLE_SORTIERUNG, &text)
    }

    /// Welche Kameras, Objektive, Sterne und Brennweiten gibt es – mit der Zahl der Fotos?
    pub fn filter_auswahl(&self) -> Ergebnis<FilterAuswahl> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT f.favorit, k.hersteller, k.modell, k.objektiv, k.bewertung, k.brennweite, k.brennweite_kb
             FROM fotos f LEFT JOIN foto_kameradaten k ON k.foto_id = f.id
             WHERE f.im_papierkorb_seit IS NULL",
        )?;
        let mut kameras: HashMap<String, i64> = HashMap::new();
        let mut objektive: HashMap<String, i64> = HashMap::new();
        let mut brennweiten: HashMap<Brennweite, i64> = HashMap::new();
        let mut sterne = [0i64; 6];
        let mut favoriten = 0;
        let z = st.query_map([], |r| {
            Ok((
                r.get::<_, bool>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, Option<f64>>(5)?,
                r.get::<_, Option<i64>>(6)?,
            ))
        })?;
        for e in z {
            let (fav, h, m, o, b, bw, bw_kb) = e?;
            if fav {
                favoriten += 1;
            }
            if let Some(k) = sortierung::kamera_name(h.as_deref(), m.as_deref()) {
                *kameras.entry(k).or_default() += 1;
            }
            if let Some(o) = o.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
                *objektive.entry(o).or_default() += 1;
            }
            if let Some(b) = b {
                for n in 1..=5 {
                    if b >= n {
                        sterne[n as usize] += 1;
                    }
                }
            }
            if let Some(mm) = bw_kb.map(|v| v as f64).filter(|v| *v > 0.0).or(bw) {
                *brennweiten.entry(Brennweite::von_mm(mm)).or_default() += 1;
            }
        }
        let liste = |m: HashMap<String, i64>| {
            let mut v: Vec<Anzahl> = m.into_iter().map(|(name, anzahl)| Anzahl { name, anzahl }).collect();
            v.sort_by(|a, b| sortierung::natuerlich(&a.name, &b.name));
            v
        };
        Ok(FilterAuswahl {
            kameras: liste(kameras),
            objektive: liste(objektive),
            sterne,
            brennweiten: Brennweite::ALLE
                .into_iter()
                .filter_map(|b| brennweiten.get(&b).map(|&anzahl| BrennweiteAnzahl { bereich: b, anzahl }))
                .collect(),
            favoriten,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suchtext_zerlegen() {
        let b = zerlegen("Juli 2024");
        assert_eq!((b.jahr, b.monat), (Some(2024), Some(7)));
        assert!(b.woerter.is_empty());
        let b = zerlegen("  Rügen   März ");
        assert_eq!(b.monat, Some(3));
        assert_eq!(b.woerter, vec!["rugen"]);
        let b = zerlegen("IMG_1234 okt. 1999");
        assert_eq!((b.jahr, b.monat), (Some(1999), Some(10)));
        assert_eq!(b.woerter, vec!["img_1234"]);
        // Eine Zahl, die kein Jahr ist, wird ein gewöhnliches Wort
        assert_eq!(zerlegen("0815").woerter, vec!["0815"]);
        assert!(zerlegen("   ").leer());
    }

    #[test]
    fn falten_gleicht_an() {
        assert_eq!(falten("Straße Über ÄPFEL"), "strasse uber apfel");
    }

    #[test]
    fn brennweitenbereiche() {
        assert_eq!(Brennweite::von_mm(24.0), Brennweite::Weitwinkel);
        assert_eq!(Brennweite::von_mm(35.0), Brennweite::Normal);
        assert_eq!(Brennweite::von_mm(70.0), Brennweite::Normal);
        assert_eq!(Brennweite::von_mm(135.0), Brennweite::Tele);
        assert_eq!(Brennweite::von_mm(400.0), Brennweite::Supertele);
    }
}
