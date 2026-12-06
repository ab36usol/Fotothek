//! Orte: aus den Koordinaten eines Fotos (GPS) wird „Lucca, Toskana, Italien“ – ganz ohne Internet.
//!
//! Grundlage ist ein mitgeliefertes Ortsverzeichnis (`daten/orte.tsv`, aus GeoNames, CC BY 4.0;
//! erzeugt mit `scripts/orte-vorbereiten.mjs`): rund 160.000 Orte ab etwa 1.000 Einwohnern mit
//! deutschen Namen, dazu Länder und Regionen (Bundesländer, italienische Regionen …).
//!
//! Jedes Foto bekommt den passenden nahen Ort; Land und Region übernimmt es von diesem Ort.
//! Das Ergebnis steht in `foto_orte` (nur Kürzel, Namen kommen aus dem Verzeichnis) und
//! lässt sich jederzeit neu berechnen.

use rusqlite::params;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::bibliothek::Bibliothek;
use crate::fehler::Ergebnis;

/// Stand der Zuordnung. Erhöhen, wenn sich Verzeichnis oder Regeln ändern → alles wird neu zugeordnet.
pub const STAND: i64 = 1;

/// Bis zu dieser Entfernung (km) bekommt ein Foto einen Ort.
const ORT_MAX_KM: f64 = 50.0;
/// Bis zu dieser Entfernung (km) zum nächsten Ort bekommt ein Foto wenigstens ein Land (z. B. auf dem Meer vor der Küste).
const LAND_MAX_KM: f64 = 250.0;

const VERZEICHNIS_TEXT: &str = include_str!("../daten/orte.tsv");

/// Bedingung (SQL, auf `foto_kameradaten k`) für brauchbare Koordinaten. 0/0 schreiben manche Kameras ohne Empfang.
pub(crate) const GPS_BRAUCHBAR: &str = "k.gps_breite IS NOT NULL AND k.gps_laenge IS NOT NULL
     AND k.gps_breite BETWEEN -90 AND 90 AND k.gps_laenge BETWEEN -180 AND 180
     AND NOT (abs(k.gps_breite) < 0.000001 AND abs(k.gps_laenge) < 0.000001)";

/// Koordinaten je Foto (SQL, Spalten `foto_id, b, l`): von Hand gesetzt vor den Koordinaten der Kamera.
fn koordinaten_sql() -> String {
    format!(
        "SELECT h.foto_id AS foto_id, h.breite AS b, h.laenge AS l FROM foto_ort_von_hand h
         UNION ALL
         SELECT k.foto_id, k.gps_breite, k.gps_laenge FROM foto_kameradaten k
         WHERE {GPS_BRAUCHBAR} AND k.foto_id NOT IN (SELECT foto_id FROM foto_ort_von_hand)"
    )
}

struct Ort {
    id: i64,
    name: Box<str>,
    breite: f64,
    laenge: f64,
    land: Box<str>,
    /// „IT.16“ – leer, wenn unbekannt
    region: Box<str>,
    /// Halbmesser der Stadt in km (große Städte „ziehen“ Fotos aus ihren Vororten an)
    halbmesser: f64,
    einwohner: u32,
    /// Name klein und ohne Umlaute (zum Suchen)
    gefaltet: Box<str>,
}

pub struct Verzeichnis {
    laender: HashMap<Box<str>, Box<str>>,
    regionen: HashMap<Box<str>, Box<str>>,
    orte: Vec<Ort>,
    nach_id: HashMap<i64, u32>,
    /// Gitter aus 1°-Feldern → Orte darin
    gitter: HashMap<(i32, i32), Vec<u32>>,
}

/// Was zu einer Stelle gefunden wurde (Kürzel).
#[derive(Debug, Clone, PartialEq)]
pub struct Treffer {
    pub ort: Option<i64>,
    pub region: Option<String>,
    pub land: Option<String>,
}

/// Ein Ort aus dem Verzeichnis als Vorschlag (Ortssuche, Orte vom selben Tag).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct OrtVorschlag {
    pub name: OrtName,
    pub b: f64,
    pub l: f64,
    /// Bei Vorschlägen vom selben Tag: so viele Fotos sind dort
    pub fotos: i64,
}

/// Ort, Breite, Länge, Region, Land, Anzahl Fotos (Zeile der Abfrage „Orte vom selben Tag“)
type TagOrt = (Option<i64>, f64, f64, Option<String>, Option<String>, i64);

/// Ort eines Fotos in Worten.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct OrtName {
    pub ort: Option<String>,
    pub region: Option<String>,
    pub land: Option<String>,
}

fn feld(breite: f64, laenge: f64) -> (i32, i32) {
    (breite.floor() as i32, laenge.floor() as i32)
}

/// Entfernung in km (für kurze Strecken genau genug, schnell).
pub fn entfernung(b1: f64, l1: f64, b2: f64, l2: f64) -> f64 {
    let mut dl = (l2 - l1).abs();
    if dl > 180.0 {
        dl = 360.0 - dl;
    }
    let x = dl.to_radians() * ((b1 + b2) / 2.0).to_radians().cos();
    let y = (b2 - b1).to_radians();
    (x * x + y * y).sqrt() * 6371.0
}

impl Verzeichnis {
    /// Das mitgelieferte Verzeichnis (wird beim ersten Gebrauch einmal eingelesen).
    pub fn global() -> &'static Verzeichnis {
        static V: OnceLock<Verzeichnis> = OnceLock::new();
        V.get_or_init(|| Verzeichnis::aus_text(VERZEICHNIS_TEXT))
    }

    fn aus_text(text: &str) -> Verzeichnis {
        let mut v = Verzeichnis {
            laender: HashMap::new(),
            regionen: HashMap::new(),
            orte: Vec::with_capacity(170_000),
            nach_id: HashMap::new(),
            gitter: HashMap::new(),
        };
        for zeile in text.lines() {
            let f: Vec<&str> = zeile.split('\t').collect();
            match f.as_slice() {
                ["L", k, name] => {
                    v.laender.insert((*k).into(), (*name).into());
                }
                ["R", k, name] => {
                    v.regionen.insert((*k).into(), (*name).into());
                }
                ["O", id, name, b, l, land, region, einwohner] => {
                    let (Ok(id), Ok(breite), Ok(laenge)) = (id.parse(), b.parse(), l.parse()) else { continue };
                    let einwohner: f64 = einwohner.parse().unwrap_or(0.0);
                    let region = if region.is_empty() || *region == "00" { String::new() } else { format!("{land}.{region}") };
                    let nr = v.orte.len() as u32;
                    v.nach_id.insert(id, nr);
                    v.gitter.entry(feld(breite, laenge)).or_default().push(nr);
                    v.orte.push(Ort {
                        id,
                        name: (*name).into(),
                        breite,
                        laenge,
                        land: (*land).into(),
                        region: region.into(),
                        halbmesser: (0.012 * einwohner.sqrt()).min(25.0),
                        einwohner: einwohner.clamp(0.0, u32::MAX as f64) as u32,
                        gefaltet: crate::suche::falten(name).into(),
                    });
                }
                _ => {}
            }
        }
        v
    }

    /// Orte in den Feldern rund um eine Stelle (±`weite` Grad Breite, entsprechend mehr Länge in Polnähe).
    fn umgebung(&self, breite: f64, laenge: f64, weite: i32) -> impl Iterator<Item = &Ort> {
        let (fb, fl) = feld(breite, laenge);
        let streckung = 1.0 / breite.to_radians().cos().abs().max(0.05);
        let lw = ((weite as f64) * streckung).ceil().min(180.0) as i32;
        let mut felder = Vec::new();
        for b in (fb - weite)..=(fb + weite) {
            for l in (fl - lw)..=(fl + lw) {
                let l = (l + 180).rem_euclid(360) - 180;
                felder.push((b, l));
            }
        }
        felder.sort();
        felder.dedup();
        felder
            .into_iter()
            .filter_map(|k| self.gitter.get(&k))
            .flatten()
            .map(|&nr| &self.orte[nr as usize])
    }

    /// Ort, Region und Land zu einer Stelle.
    pub fn bestimmen(&self, breite: f64, laenge: f64) -> Treffer {
        // Bester Ort: Entfernung minus Stadtgröße – ein Foto am Stadtrand von Berlin heißt „Berlin“,
        // nicht nach dem kleinen Nachbardorf; Potsdam bleibt trotzdem Potsdam.
        let mut bester: Option<(f64, &Ort)> = None;
        for o in self.umgebung(breite, laenge, 1) {
            let d = entfernung(breite, laenge, o.breite, o.laenge);
            if d > ORT_MAX_KM {
                continue;
            }
            let wert = d - o.halbmesser;
            if bester.is_none_or(|(w, _)| wert < w) {
                bester = Some((wert, o));
            }
        }
        if let Some((_, o)) = bester {
            return Treffer {
                ort: Some(o.id),
                region: (!o.region.is_empty()).then(|| o.region.to_string()),
                land: Some(o.land.to_string()),
            };
        }
        // Weit weg von jedem Ort (Meer, Wüste, Gebirge): wenigstens das Land des nächsten Ortes
        let naechster = self
            .umgebung(breite, laenge, 3)
            .map(|o| (entfernung(breite, laenge, o.breite, o.laenge), o))
            .filter(|(d, _)| *d <= LAND_MAX_KM)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        Treffer { ort: None, region: None, land: naechster.map(|(_, o)| o.land.to_string()) }
    }

    /// Orte nach Namen suchen, z. B. „Lucca“ oder „Neustadt, Bayern“ (nach dem Komma: Region oder Land).
    /// Genaue Treffer zuerst, dann Namensanfang, dann Wortanfang, dann irgendwo im Namen; jeweils große und
    /// nahe Orte zuerst (nahe an `nahe`, sonst an Mitteleuropa) – „Flor“ findet Florenz vor Florianópolis.
    pub fn suchen(&self, text: &str, nahe: Option<(f64, f64)>, hoechstens: usize) -> Vec<OrtVorschlag> {
        let (nb, nl) = nahe.filter(|(b, l)| b.is_finite() && l.is_finite()).unwrap_or((50.0, 10.0));
        let wert = |o: &Ort| {
            let d = entfernung(nb, nl, o.breite, o.laenge);
            (f64::from(o.einwohner) + 100.0).ln() - 1.5 * (1.0 + d / 50.0).ln()
        };
        let mut teile = text.split(',').map(|t| crate::suche::falten(t.trim()));
        let name = teile.next().unwrap_or_default();
        let zusatz: Vec<String> = teile.filter(|t| !t.is_empty()).collect();
        if name.chars().count() < 2 {
            return Vec::new();
        }
        let mut treffer: Vec<(u8, &Ort)> = Vec::new();
        for o in &self.orte {
            let g = &*o.gefaltet;
            let rang = if g == name {
                0
            } else if g.starts_with(&name) {
                1
            } else if let Some(i) = g.find(&name) {
                if g[..i].ends_with([' ', '-', '\'', '(']) { 2 } else { 3 }
            } else {
                continue;
            };
            if !zusatz.is_empty() {
                let region = self.regionen.get(&o.region).map(|r| crate::suche::falten(r)).unwrap_or_default();
                let land = self.laender.get(&o.land).map(|l| crate::suche::falten(l)).unwrap_or_default();
                if !zusatz.iter().all(|z| region.contains(z.as_str()) || land.contains(z.as_str()) || o.land.eq_ignore_ascii_case(z)) {
                    continue;
                }
            }
            treffer.push((rang, o));
        }
        treffer.sort_by(|a, b| a.0.cmp(&b.0).then(wert(b.1).total_cmp(&wert(a.1))));
        treffer
            .into_iter()
            .take(hoechstens)
            .map(|(_, o)| OrtVorschlag {
                name: self.namen(Some(o.id), (!o.region.is_empty()).then_some(&*o.region), Some(&o.land)),
                b: o.breite,
                l: o.laenge,
                fotos: 0,
            })
            .collect()
    }

    /// Ort in Worten zu einer Stelle (z. B. wo die Nadel auf der Karte steht).
    pub fn name_an(&self, breite: f64, laenge: f64) -> OrtName {
        let t = self.bestimmen(breite, laenge);
        self.namen(t.ort, t.region.as_deref(), t.land.as_deref())
    }

    pub fn land_name(&self, land: &str) -> Option<&str> {
        self.laender.get(land).map(|s| &**s)
    }
    pub fn region_name(&self, region: &str) -> Option<&str> {
        self.regionen.get(region).map(|s| &**s)
    }
    pub fn ort_name(&self, id: i64) -> Option<&str> {
        self.nach_id.get(&id).map(|&nr| &*self.orte[nr as usize].name)
    }
    /// Lage eines Ortes (Breite, Länge)
    pub fn ort_lage(&self, id: i64) -> Option<(f64, f64)> {
        self.nach_id.get(&id).map(|&nr| (self.orte[nr as usize].breite, self.orte[nr as usize].laenge))
    }

    pub fn namen(&self, ort: Option<i64>, region: Option<&str>, land: Option<&str>) -> OrtName {
        OrtName {
            ort: ort.and_then(|o| self.ort_name(o)).map(str::to_string),
            region: region.and_then(|r| self.region_name(r)).map(str::to_string),
            land: land.and_then(|l| self.land_name(l)).map(str::to_string),
        }
    }
}

/// Ein Foto auf der Karte.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct KartenFoto {
    pub id: i64,
    /// Breite und Länge
    pub b: f64,
    pub l: f64,
    pub ort: Option<i64>,
    pub region: Option<String>,
    pub land: Option<String>,
    pub zeit: String,
    pub v: u8,
    pub fav: bool,
}

/// Ein Ort aus dem Verzeichnis, an dem es Fotos gibt.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct KartenOrt {
    pub name: String,
    pub b: f64,
    pub l: f64,
}

/// Alles, was die Karte braucht: Fotos mit Ort und die Namen dazu.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct KartenDaten {
    pub fotos: Vec<KartenFoto>,
    pub orte: HashMap<i64, KartenOrt>,
    pub regionen: HashMap<String, String>,
    pub laender: HashMap<String, String>,
    /// Fotos ohne Ortsangabe (erscheinen nicht auf der Karte)
    pub ohne_ort: i64,
}

impl Bibliothek {
    /// Alle Fotos mit Ort (ohne Papierkorb), neueste zuerst – samt Namen von Orten, Regionen und Ländern.
    pub fn karte(&self) -> Ergebnis<KartenDaten> {
        self.orte_nachtragen()?;
        let (fotos, gesamt) = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT f.id, o.breite, o.laenge, o.ort, o.region, o.land, f.aufnahme_zeit, f.vorschau, f.favorit
                 FROM foto_orte o JOIN fotos f ON f.id = o.foto_id
                 WHERE f.im_papierkorb_seit IS NULL
                 ORDER BY f.aufnahme_zeit DESC, f.id DESC",
            )?;
            let z = st.query_map([], |r| {
                Ok(KartenFoto {
                    id: r.get(0)?,
                    b: r.get(1)?,
                    l: r.get(2)?,
                    ort: r.get(3)?,
                    region: r.get(4)?,
                    land: r.get(5)?,
                    zeit: r.get(6)?,
                    v: r.get(7)?,
                    fav: r.get(8)?,
                })
            })?;
            let fotos: Vec<KartenFoto> = z.collect::<Result<_, _>>()?;
            let gesamt: i64 = db.query_row("SELECT COUNT(*) FROM fotos WHERE im_papierkorb_seit IS NULL", [], |r| r.get(0))?;
            (fotos, gesamt)
        };
        let v = Verzeichnis::global();
        let mut orte = HashMap::new();
        let mut regionen = HashMap::new();
        let mut laender = HashMap::new();
        for f in &fotos {
            if let Some(o) = f.ort {
                if let (Some(name), Some((b, l))) = (v.ort_name(o), v.ort_lage(o)) {
                    orte.entry(o).or_insert_with(|| KartenOrt { name: name.to_string(), b, l });
                }
            }
            if let Some(r) = &f.region {
                if let Some(n) = v.region_name(r) {
                    regionen.entry(r.clone()).or_insert_with(|| n.to_string());
                }
            }
            if let Some(l) = &f.land {
                if let Some(n) = v.land_name(l) {
                    laender.entry(l.clone()).or_insert_with(|| n.to_string());
                }
            }
        }
        let ohne_ort = gesamt - fotos.len() as i64;
        Ok(KartenDaten { fotos, orte, regionen, laender, ohne_ort })
    }

    /// Ordnet allen Fotos mit Koordinaten ihren Ort zu, die noch keinen (aktuellen) haben.
    /// Schnell, wenn nichts zu tun ist – darf daher oft aufgerufen werden. Gibt die Anzahl zurück.
    pub fn orte_nachtragen(&self) -> Ergebnis<usize> {
        let offen: Vec<(i64, f64, f64)> = {
            let db = self.db();
            let quelle = koordinaten_sql();
            // Fotos, deren Koordinaten verschwunden sind, verlieren ihren Ort
            db.execute(&format!("DELETE FROM foto_orte WHERE foto_id NOT IN (SELECT foto_id FROM ({quelle}))"), [])?;
            let mut st = db.prepare_cached(&format!(
                "SELECT q.foto_id, q.b, q.l FROM ({quelle}) q
                 LEFT JOIN foto_orte o ON o.foto_id = q.foto_id
                 WHERE o.foto_id IS NULL OR o.stand < ?1 OR o.breite <> q.b OR o.laenge <> q.l"
            ))?;
            let z = st.query_map([STAND], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            z.collect::<Result<_, _>>()?
        };
        if offen.is_empty() {
            return Ok(0);
        }
        // Ohne Datenbank-Sperre rechnen; gleiche Stellen nur einmal
        let v = Verzeichnis::global();
        let mut schon: HashMap<(i64, i64), Treffer> = HashMap::new();
        let ergebnisse: Vec<(i64, f64, f64, Treffer)> = offen
            .into_iter()
            .map(|(id, b, l)| {
                let schluessel = ((b * 10_000.0).round() as i64, (l * 10_000.0).round() as i64);
                let t = schon.entry(schluessel).or_insert_with(|| v.bestimmen(b, l)).clone();
                (id, b, l, t)
            })
            .collect();

        let mut db = self.db();
        let tx = db.transaction()?;
        {
            let mut st = tx.prepare_cached(
                "INSERT INTO foto_orte (foto_id, stand, breite, laenge, ort, region, land) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(foto_id) DO UPDATE SET stand = excluded.stand, breite = excluded.breite, laenge = excluded.laenge,
                     ort = excluded.ort, region = excluded.region, land = excluded.land",
            )?;
            for (id, b, l, t) in &ergebnisse {
                st.execute(params![id, STAND, b, l, t.ort, t.region, t.land])?;
            }
        }
        tx.commit()?;
        crate::protokoll::schreiben(&format!("Orte für {} Fotos bestimmt", ergebnisse.len()));
        Ok(ergebnisse.len())
    }

    /// Wo das Foto liegt (Breite, Länge) – von Hand gesetzt oder von der Kamera.
    pub fn lage_von_foto(&self, id: i64) -> Ergebnis<Option<(f64, f64)>> {
        use rusqlite::OptionalExtension;
        let db = self.db();
        Ok(db
            .query_row("SELECT breite, laenge FROM foto_orte WHERE foto_id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?)
    }

    /// Orte anderer Fotos vom selben Tag (häufigste zuerst) – Vorschläge für Fotos ohne Ort.
    pub fn orte_vom_selben_tag(&self, fotos: &[i64]) -> Ergebnis<Vec<OrtVorschlag>> {
        self.orte_nachtragen()?;
        let zeilen: Vec<TagOrt> = {
            let db = self.db();
            let ids = serde_json::to_string(fotos).unwrap_or_else(|_| "[]".into());
            let mut st = db.prepare_cached(
                "WITH gewaehlt AS (SELECT value AS id FROM json_each(?1)),
                      tage AS (SELECT DISTINCT substr(aufnahme_zeit, 1, 10) AS tag FROM fotos WHERE id IN gewaehlt)
                 SELECT o.ort, MIN(f.id), o.breite, o.laenge, o.region, o.land, COUNT(*) AS n
                 FROM foto_orte o JOIN fotos f ON f.id = o.foto_id
                 WHERE f.im_papierkorb_seit IS NULL AND f.id NOT IN gewaehlt
                   AND substr(f.aufnahme_zeit, 1, 10) IN (SELECT tag FROM tage)
                 GROUP BY COALESCE(o.ort, printf('%.2f/%.2f', o.breite, o.laenge))
                 ORDER BY n DESC LIMIT 6",
            )?;
            // Breite/Länge stammen (dank MIN) vom ersten Foto der Gruppe – eine Stelle, an der wirklich fotografiert wurde
            let z = st.query_map([ids], |r| Ok((r.get(0)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let v = Verzeichnis::global();
        Ok(zeilen
            .into_iter()
            .map(|(ort, b, l, region, land, n)| OrtVorschlag { name: v.namen(ort, region.as_deref(), land.as_deref()), b, l, fotos: n })
            .collect())
    }

    /// Ort eines Fotos in Worten (falls es Koordinaten hat).
    pub fn ort_von_foto(&self, id: i64) -> Ergebnis<Option<OrtName>> {
        use rusqlite::OptionalExtension;
        let zeile: Option<(Option<i64>, Option<String>, Option<String>)> = {
            let db = self.db();
            db.query_row("SELECT ort, region, land FROM foto_orte WHERE foto_id = ?1", [id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?
        };
        Ok(zeile.map(|(o, r, l)| Verzeichnis::global().namen(o, r.as_deref(), l.as_deref())))
    }

    /// Ortsnamen je Foto (für die Suche): „Lucca“, „Toskana“, „Italien“.
    pub(crate) fn ortsnamen_je_foto(&self, db: &rusqlite::Connection) -> Ergebnis<HashMap<i64, Vec<String>>> {
        let v = Verzeichnis::global();
        let mut st = db.prepare_cached("SELECT foto_id, ort, region, land FROM foto_orte")?;
        let z = st.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, Option<String>>(3)?))
        })?;
        let mut aus = HashMap::new();
        for e in z {
            let (id, o, r, l) = e?;
            let n = v.namen(o, r.as_deref(), l.as_deref());
            aus.insert(id, [n.ort, n.region, n.land].into_iter().flatten().collect());
        }
        Ok(aus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn namen(b: f64, l: f64) -> OrtName {
        let v = Verzeichnis::global();
        let t = v.bestimmen(b, l);
        v.namen(t.ort, t.region.as_deref(), t.land.as_deref())
    }

    fn n(ort: Option<&str>, region: Option<&str>, land: Option<&str>) -> OrtName {
        OrtName { ort: ort.map(Into::into), region: region.map(Into::into), land: land.map(Into::into) }
    }

    #[test]
    fn bekannte_orte_auf_deutsch() {
        // Lucca, Piazza dell'Anfiteatro
        assert_eq!(namen(43.8457, 10.5068), n(Some("Lucca"), Some("Toskana"), Some("Italien")));
        // Florenz, Dom
        assert_eq!(namen(43.7731, 11.2560), n(Some("Florenz"), Some("Toskana"), Some("Italien")));
        // München, Marienplatz
        assert_eq!(namen(48.1374, 11.5755), n(Some("München"), Some("Bayern"), Some("Deutschland")));
        // Split, Diokletianpalast
        assert_eq!(namen(43.5081, 16.4402).land.as_deref(), Some("Kroatien"));
    }

    #[test]
    fn grosse_stadt_zieht_vororte_an_aber_nicht_die_nachbarstadt() {
        // Berlin-Kreuzberg
        assert_eq!(namen(52.4986, 13.4030).ort.as_deref(), Some("Berlin"));
        // Potsdam, Schloss Sanssouci
        assert_eq!(namen(52.4043, 13.0384).ort.as_deref(), Some("Potsdam"));
    }

    #[test]
    fn auf_dem_meer_nur_das_land_und_weit_draussen_nichts() {
        // Adria, ca. 60 km vor der kroatischen Küste
        let t = namen(43.30, 15.40);
        assert!(t.land.is_some());
        // Mitten im Atlantik
        assert_eq!(namen(30.0, -40.0), n(None, None, None));
    }

    #[test]
    fn datumsgrenze_und_pol() {
        // Fidschi liegt beiderseits von 180°
        assert_eq!(namen(-16.80, 179.99).land.as_deref(), Some("Fidschi"));
        // Nordpol: nichts, aber kein Absturz
        assert_eq!(namen(89.9, 0.0).ort, None);
    }
}
