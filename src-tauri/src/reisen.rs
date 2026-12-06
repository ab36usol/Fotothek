//! Reisen erkennen: Tage, an denen weit weg von zu Hause fotografiert wurde, werden zu Reisen
//! zusammengefasst und als Album vorgeschlagen. Es wird nichts automatisch angelegt oder gelöscht.
//!
//! „Zu Hause“ sind die Gegenden (Raster von etwa 10 km), in denen an den meisten verschiedenen Tagen
//! fotografiert wurde. Ein Tag gilt als „unterwegs“, wenn mindestens die Hälfte seiner Fotos mit Ort
//! mehr als 50 km von zu Hause entfernt ist. Unterwegs-Tage mit höchstens zwei Tagen Lücke (ohne
//! Zuhause-Tag dazwischen) bilden eine Reise.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDate;
use serde::Serialize;

use crate::bibliothek::{Bibliothek, FotoKurz};
use crate::fehler::{Ergebnis, Fehler};
use crate::orte::{entfernung, Verzeichnis};

/// Ab dieser Entfernung (km) von zu Hause ist man unterwegs
const WEIT_KM: f64 = 50.0;
/// Höchstens so viele Tage ohne Fotos zwischen zwei Unterwegs-Tagen
const LUECKE_TAGE: i64 = 3;
/// Mindestens so viele Fotos je Reise; Tagesausflüge erst ab `TAGESAUSFLUG_FOTOS`
const MIN_FOTOS: usize = 10;
const TAGESAUSFLUG_FOTOS: usize = 25;
/// Gilt als „schon als Album vorhanden“, wenn ein Album so viel der Reise enthält
const ALBUM_ANTEIL: f64 = 0.8;
/// Einstellung: abgelehnte Vorschläge („von/bis“)
const ABGELEHNT: &str = "reisen_abgelehnt";

const MONATE: [&str; 12] =
    ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/// Foto mit Ort
#[derive(Debug, Clone)]
pub struct Punkt {
    /// „JJJJ-MM-TT“
    pub tag: String,
    pub b: f64,
    pub l: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Reise {
    /// „von/bis“ – zum Ablehnen
    pub schluessel: String,
    /// Vorschlag für den Albumnamen, z. B. „Toskana, Juli 2024“
    pub name: String,
    /// „JJJJ-MM-TT“
    pub von: String,
    pub bis: String,
    pub anzahl: usize,
    /// Einige Fotos als Vorschau (Favoriten zuerst)
    pub vorschau: Vec<FotoKurz>,
    /// Alle Fotos der Reise (zeitlich)
    pub ids: Vec<i64>,
}

/// Punkt auf dem Reiseweg
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct WegPunkt {
    pub id: i64,
    pub b: f64,
    pub l: f64,
    pub zeit: String,
}

fn zelle(b: f64, l: f64) -> (i32, i32) {
    ((b * 10.0).floor() as i32, (l * 10.0).floor() as i32)
}

/// Zuhause-Gegenden: Mitte der Rasterzellen, in denen an besonders vielen Tagen fotografiert wurde
pub fn zuhause(punkte: &[Punkt]) -> Vec<(f64, f64)> {
    let mut tage: HashMap<(i32, i32), HashSet<&str>> = HashMap::new();
    for p in punkte {
        tage.entry(zelle(p.b, p.l)).or_default().insert(&p.tag);
    }
    let meiste = tage.values().map(HashSet::len).max().unwrap_or(0);
    let schwelle = ((meiste as f64) * 0.3).ceil().max(3.0) as usize;
    let mut z: Vec<(f64, f64)> = tage
        .iter()
        .filter(|(_, t)| t.len() >= schwelle.min(meiste))
        .map(|(&(b, l), _)| ((b as f64 + 0.5) / 10.0, (l as f64 + 0.5) / 10.0))
        .collect();
    z.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    z
}

/// Reisen als (erster Tag, letzter Tag) – nur nach Orten, ohne Mindestzahl an Fotos
pub fn reisen_erkennen(punkte: &[Punkt]) -> Vec<(String, String)> {
    let heim = zuhause(punkte);
    if heim.is_empty() {
        return Vec::new();
    }
    let weit = |p: &Punkt| heim.iter().all(|&(b, l)| entfernung(p.b, p.l, b, l) > WEIT_KM);
    // Je Tag: Fotos insgesamt und weit weg
    let mut tage: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for p in punkte {
        let t = tage.entry(&p.tag).or_default();
        t.0 += 1;
        if weit(p) {
            t.1 += 1;
        }
    }
    let datum = |t: &str| NaiveDate::parse_from_str(t, "%Y-%m-%d").ok();
    let mut aus: Vec<(String, String)> = Vec::new();
    let mut offen: Option<(String, String)> = None;
    for (&tag, &(alle, fern)) in &tage {
        let unterwegs = fern * 2 >= alle;
        if !unterwegs {
            aus.extend(offen.take());
            continue;
        }
        match &mut offen {
            Some((_, bis)) if matches!((datum(bis), datum(tag)), (Some(a), Some(b)) if (b - a).num_days() <= LUECKE_TAGE) => {
                *bis = tag.to_string();
            }
            _ => {
                aus.extend(offen.take());
                offen = Some((tag.to_string(), tag.to_string()));
            }
        }
    }
    aus.extend(offen);
    aus
}

/// „Juli 2024“, „Juli – August 2024“ oder „Dezember 2023 – Januar 2024“
pub fn zeitraum_name(von: &str, bis: &str) -> String {
    let teile = |t: &str| -> Option<(i32, usize)> { Some((t.get(..4)?.parse().ok()?, t.get(5..7)?.parse().ok()?)) };
    let (Some((j1, m1)), Some((j2, m2))) = (teile(von), teile(bis)) else { return String::new() };
    let monat = |m: usize| MONATE.get(m.wrapping_sub(1)).copied().unwrap_or("");
    if (j1, m1) == (j2, m2) {
        format!("{} {j1}", monat(m1))
    } else if j1 == j2 {
        format!("{} – {} {j1}", monat(m1), monat(m2))
    } else {
        format!("{} {j1} – {} {j2}", monat(m1), monat(m2))
    }
}

/// Häufigster Wert
fn haeufigster<T: Eq + std::hash::Hash + Clone>(werte: impl Iterator<Item = T>) -> (Option<T>, usize) {
    let mut z: HashMap<T, usize> = HashMap::new();
    for w in werte {
        *z.entry(w).or_default() += 1;
    }
    let verschiedene = z.len();
    (z.into_iter().max_by_key(|(_, n)| *n).map(|(w, _)| w), verschiedene)
}

impl Bibliothek {
    /// Vorschläge für Reisen (neueste zuerst) – ohne abgelehnte und ohne solche, die schon ein Album haben
    pub fn reisen(&self) -> Ergebnis<Vec<Reise>> {
        self.orte_nachtragen()?;
        // Fotos mit Ort: Tag, Lage und Ortskürzel
        type Zeile = (i64, String, f64, f64, Option<i64>, Option<String>, Option<String>);
        let zeilen: Vec<Zeile> = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT f.id, substr(f.aufnahme_zeit, 1, 10), o.breite, o.laenge, o.ort, o.region, o.land
                 FROM foto_orte o JOIN fotos f ON f.id = o.foto_id
                 WHERE f.im_papierkorb_seit IS NULL ORDER BY f.aufnahme_zeit",
            )?;
            let z = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let punkte: Vec<Punkt> = zeilen.iter().map(|z| Punkt { tag: z.1.clone(), b: z.2, l: z.3 }).collect();
        let heim = zuhause(&punkte);
        let weit = |b: f64, l: f64| heim.iter().all(|&(hb, hl)| entfernung(b, l, hb, hl) > WEIT_KM);
        // Land von zu Hause: häufigstes Land der nahen Fotos
        let (heimatland, _) = haeufigster(zeilen.iter().filter(|z| !weit(z.2, z.3)).filter_map(|z| z.6.clone()));
        let abgelehnt: HashSet<String> =
            self.einstellung(ABGELEHNT)?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let v = Verzeichnis::global();

        let mut aus = Vec::new();
        for (von, bis) in reisen_erkennen(&punkte) {
            let schluessel = format!("{von}/{bis}");
            if abgelehnt.contains(&schluessel) {
                continue;
            }
            let fotos = self.fotos_von_bis(&von, &bis)?;
            let mehrtaegig = von != bis;
            if fotos.len() < MIN_FOTOS || (!mehrtaegig && fotos.len() < TAGESAUSFLUG_FOTOS) {
                continue;
            }
            let ids: Vec<i64> = fotos.iter().map(|f| f.id).collect();
            if self.groesster_album_anteil(&ids)? >= ALBUM_ANTEIL {
                continue;
            }
            // Name aus den Fotos, die weit weg sind
            let fern: Vec<&Zeile> = zeilen.iter().filter(|z| z.1 >= von && z.1 <= bis && weit(z.2, z.3)).collect();
            let (land, laender) = haeufigster(fern.iter().filter_map(|z| z.6.clone()));
            let (region, regionen) = haeufigster(fern.iter().filter_map(|z| z.5.clone()));
            let (ort, orte) = haeufigster(fern.iter().filter_map(|z| z.4));
            let ort_name = ort.and_then(|o| v.ort_name(o)).map(str::to_string);
            let region_name = region.as_deref().and_then(|r| v.region_name(r)).map(str::to_string);
            let land_name = land.as_deref().and_then(|l| v.land_name(l)).map(str::to_string);
            let ort_teil = if orte <= 1 && ort_name.is_some() {
                ort_name
            } else if laender > 1 {
                let mut namen: Vec<String> = {
                    let mut z: HashMap<String, usize> = HashMap::new();
                    for l in fern.iter().filter_map(|z| z.6.as_deref()) {
                        *z.entry(l.to_string()).or_default() += 1;
                    }
                    let mut z: Vec<(String, usize)> = z.into_iter().collect();
                    z.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
                    z.into_iter().take(2).filter_map(|(l, _)| v.land_name(&l).map(str::to_string)).collect()
                };
                namen.dedup();
                (!namen.is_empty()).then(|| namen.join(" und "))
            } else if regionen <= 1 && region_name.is_some() {
                region_name
            } else if land.is_some() && land != heimatland {
                land_name
            } else {
                region_name.or(ort_name)
            };
            let zeit = zeitraum_name(&von, &bis);
            let name = match ort_teil {
                Some(o) => format!("{o}, {zeit}"),
                None => format!("Reise {zeit}"),
            };
            let mut vorschau: Vec<FotoKurz> = fotos.iter().filter(|f| f.fav).cloned().collect();
            vorschau.extend(fotos.iter().filter(|f| !f.fav).cloned());
            vorschau.truncate(4);
            aus.push(Reise { schluessel, name, von, bis, anzahl: fotos.len(), vorschau, ids });
        }
        aus.reverse();
        Ok(aus)
    }

    /// Vorschlag nicht mehr zeigen
    pub fn reise_ablehnen(&self, schluessel: &str) -> Ergebnis<()> {
        let mut liste: Vec<String> = self.einstellung(ABGELEHNT)?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if !liste.iter().any(|s| s == schluessel) {
            liste.push(schluessel.to_string());
        }
        let text = serde_json::to_string(&liste).map_err(|e| Fehler::Sonstiges(e.to_string()))?;
        self.einstellung_setzen(ABGELEHNT, &text)
    }

    /// Reiseweg: Fotos mit Ort in zeitlicher Folge (sehr nahe Punkte hintereinander nur einmal)
    pub fn reiseweg(&self, ids: &[i64]) -> Ergebnis<Vec<WegPunkt>> {
        self.orte_nachtragen()?;
        let mut punkte: Vec<WegPunkt> = Vec::new();
        {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT f.id, o.breite, o.laenge, f.aufnahme_zeit FROM foto_orte o JOIN fotos f ON f.id = o.foto_id WHERE f.id = ?1",
            )?;
            for &id in ids {
                let mut z = st.query_map([id], |r| Ok(WegPunkt { id: r.get(0)?, b: r.get(1)?, l: r.get(2)?, zeit: r.get(3)? }))?;
                if let Some(p) = z.next() {
                    punkte.push(p?);
                }
            }
        }
        punkte.sort_by(|a, b| a.zeit.cmp(&b.zeit).then(a.id.cmp(&b.id)));
        let mut aus: Vec<WegPunkt> = Vec::new();
        for p in punkte {
            if aus.last().is_some_and(|q| entfernung(q.b, q.l, p.b, p.l) < 0.3) {
                continue;
            }
            aus.push(p);
        }
        Ok(aus)
    }

    fn fotos_von_bis(&self, von: &str, bis: &str) -> Ergebnis<Vec<FotoKurz>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT id, aufnahme_zeit, vorschau, favorit, dauer_ms FROM fotos
             WHERE im_papierkorb_seit IS NULL AND aufnahme_zeit >= ?1 AND aufnahme_zeit < ?2 || 'U'
             ORDER BY aufnahme_zeit, id",
        )?;
        let z = st.query_map([von, bis], |r| Ok(FotoKurz { id: r.get(0)?, zeit: r.get(1)?, v: r.get(2)?, fav: r.get(3)?, dauer: r.get(4)? }))?;
        Ok(z.collect::<Result<_, _>>()?)
    }

    /// Größter Anteil der Fotos, der in ein und demselben Album liegt
    fn groesster_album_anteil(&self, ids: &[i64]) -> Ergebnis<f64> {
        if ids.is_empty() {
            return Ok(0.0);
        }
        let liste = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let db = self.db();
        let groesste: Option<i64> = db.query_row(
            &format!("SELECT MAX(n) FROM (SELECT COUNT(*) AS n FROM album_fotos af JOIN alben a ON a.id = af.album_id
                 WHERE a.geloescht_am IS NULL AND af.foto_id IN ({liste}) GROUP BY af.album_id)"),
            [],
            |r| r.get(0),
        )?;
        Ok(groesste.unwrap_or(0) as f64 / ids.len() as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(tag: &str, b: f64, l: f64) -> Punkt {
        Punkt { tag: tag.into(), b, l }
    }

    #[test]
    fn reisen_aus_tagen_weit_weg() {
        let mut punkte = Vec::new();
        // Zu Hause (München) an vielen Tagen
        for t in 1..=28 {
            punkte.push(p(&format!("2024-06-{t:02}"), 48.137, 11.575));
            punkte.push(p(&format!("2024-08-{t:02}"), 48.14, 11.58));
        }
        // Toskana 10.–14. Juli, mit einem Tag ohne Fotos (12.)
        for t in [10, 11, 13, 14] {
            punkte.push(p(&format!("2024-07-{t:02}"), 43.84, 10.50));
        }
        // Zwischendurch zu Hause, dann ein Tagesausflug nach Salzburg
        punkte.push(p("2024-07-20", 48.137, 11.575));
        punkte.push(p("2024-07-21", 47.80, 13.04));
        punkte.sort_by(|a, b| a.tag.cmp(&b.tag));
        let r = reisen_erkennen(&punkte);
        assert_eq!(
            r,
            vec![("2024-07-10".to_string(), "2024-07-14".to_string()), ("2024-07-21".to_string(), "2024-07-21".to_string())]
        );
    }

    #[test]
    fn zuhause_tag_trennt_reisen() {
        let mut punkte = Vec::new();
        for t in 1..=20 {
            punkte.push(p(&format!("2024-01-{t:02}"), 52.52, 13.40));
        }
        punkte.push(p("2024-02-01", 43.84, 10.50));
        punkte.push(p("2024-02-02", 52.52, 13.40));
        punkte.push(p("2024-02-03", 43.84, 10.50));
        assert_eq!(reisen_erkennen(&punkte).len(), 2);
    }

    #[test]
    fn zeitraeume() {
        assert_eq!(zeitraum_name("2024-07-10", "2024-07-14"), "Juli 2024");
        assert_eq!(zeitraum_name("2024-07-30", "2024-08-02"), "Juli – August 2024");
        assert_eq!(zeitraum_name("2023-12-30", "2024-01-02"), "Dezember 2023 – Januar 2024");
    }
}
