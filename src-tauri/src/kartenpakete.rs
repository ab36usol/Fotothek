//! Kartenpakete (Detailkarten): PMTiles-Dateien (Version 3, Vektorkacheln) im Ordner „Fotothek Karten“ der Bibliothek.
//! Erzeugt werden sie am Entwicklungsrechner mit `scripts/kartenpaket.mjs`; die Fotothek liest sie nur – ohne Internet.
//!
//! Aufbau einer PMTiles-Datei: Kopf (127 Bytes) → Wurzelverzeichnis → Metadaten (JSON) → Blattverzeichnisse → Kacheln.
//! Verzeichnisse ordnen jeder Kachelnummer (Hilbert-Kurve je Zoomstufe) Lage und Länge der Kachel zu.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use serde::Serialize;

/// Ordner in der Bibliothek, in dem die Kartenpakete liegen.
pub const ORDNER: &str = "Fotothek Karten";
pub const ENDUNG: &str = "pmtiles";

/// So viele Blattverzeichnisse je Paket im Speicher halten.
const BLAETTER_MERKEN: usize = 256;

#[derive(Debug)]
pub enum PaketFehler {
    /// Keine (passende) Karte für die Fotothek
    KeinPaket(String),
    Lesen(std::io::Error),
}

impl std::fmt::Display for PaketFehler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PaketFehler::KeinPaket(g) => write!(f, "kein Kartenpaket: {g}"),
            PaketFehler::Lesen(e) => write!(f, "Lesefehler: {e}"),
        }
    }
}

impl From<std::io::Error> for PaketFehler {
    fn from(e: std::io::Error) -> Self {
        PaketFehler::Lesen(e)
    }
}

type Ergebnis<T> = Result<T, PaketFehler>;

/// Angaben zu einem Paket für die Oberfläche
#[derive(Debug, Clone, Serialize)]
pub struct PaketInfo {
    /// Nummer in der aktuellen Liste (Teil der Kachel-Adresse)
    pub nr: usize,
    /// Dateiname (ohne Ordner)
    pub datei: String,
    /// Name der Gegend, z. B. „Deutschland“
    pub name: String,
    /// Stand der Kartendaten (JJJJ-MM-TT)
    pub stand: String,
    pub bytes: u64,
    pub min_zoom: u8,
    pub max_zoom: u8,
    /// [West, Süd, Ost, Nord]
    pub grenzen: [f64; 4],
    /// Umriss der Gegend (GeoJSON-MultiPolygon)
    pub gebiet: serde_json::Value,
}

#[derive(Debug, Clone, Copy)]
struct Eintrag {
    id: u64,
    lauf: u32,
    off: u64,
    len: u32,
}

#[derive(Debug, Clone, Copy)]
struct Kopf {
    meta_off: u64,
    meta_len: u64,
    blatt_off: u64,
    daten_off: u64,
    intern: u8,
    kachel: u8,
}

/// Gelesene Blattverzeichnisse (Lage, Länge → Einträge)
type BlattSpeicher = HashMap<(u64, u32), Arc<Vec<Eintrag>>>;

pub struct Paket {
    pub info: PaketInfo,
    datei: File,
    kopf: Kopf,
    wurzel: Vec<Eintrag>,
    blaetter: Mutex<BlattSpeicher>,
}

// ---------------------------------------------------------------------------
// Lesen
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn lesen_bei(datei: &File, off: u64, len: usize) -> std::io::Result<Vec<u8>> {
    use std::os::windows::fs::FileExt;
    let mut buf = vec![0u8; len];
    let mut fertig = 0;
    while fertig < len {
        let n = datei.seek_read(&mut buf[fertig..], off + fertig as u64)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        fertig += n;
    }
    Ok(buf)
}

#[cfg(unix)]
fn lesen_bei(datei: &File, off: u64, len: usize) -> std::io::Result<Vec<u8>> {
    use std::os::unix::fs::FileExt;
    let mut buf = vec![0u8; len];
    datei.read_exact_at(&mut buf, off)?;
    Ok(buf)
}

/// Entpacken je nach Kompression (1 = keine, 2 = gzip)
fn entpacken(daten: Vec<u8>, art: u8) -> std::io::Result<Vec<u8>> {
    match art {
        1 => Ok(daten),
        2 => {
            let mut aus = Vec::with_capacity(daten.len() * 3);
            flate2::read::GzDecoder::new(&daten[..]).read_to_end(&mut aus)?;
            Ok(aus)
        }
        _ => Err(std::io::Error::other("unbekannte Kompression")),
    }
}

fn varint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut x = 0u64;
    let mut schieben = 0;
    loop {
        let b = *buf.get(*pos)?;
        *pos += 1;
        x |= u64::from(b & 0x7f) << schieben;
        if b & 0x80 == 0 {
            return Some(x);
        }
        schieben += 7;
        if schieben > 63 {
            return None;
        }
    }
}

fn verzeichnis(buf: &[u8]) -> Option<Vec<Eintrag>> {
    let mut p = 0;
    let n = varint(buf, &mut p)? as usize;
    if n > buf.len() {
        return None; // unmöglich viele Einträge
    }
    let mut e = vec![Eintrag { id: 0, lauf: 0, off: 0, len: 0 }; n];
    let mut id = 0u64;
    for x in e.iter_mut() {
        id = id.checked_add(varint(buf, &mut p)?)?;
        x.id = id;
    }
    for x in e.iter_mut() {
        x.lauf = varint(buf, &mut p)? as u32;
    }
    for x in e.iter_mut() {
        x.len = varint(buf, &mut p)? as u32;
    }
    for i in 0..n {
        let o = varint(buf, &mut p)?;
        e[i].off = if o == 0 && i > 0 { e[i - 1].off + u64::from(e[i - 1].len) } else { o.checked_sub(1)? };
    }
    Some(e)
}

/// Kachelnummer (Zoom, x, y) → Nummer auf der Hilbert-Kurve, über alle Zoomstufen fortlaufend
pub fn kachel_id(z: u8, x: u32, y: u32) -> u64 {
    let mut acc = 0u64;
    for i in 0..z {
        acc += 1u64 << (2 * u32::from(i));
    }
    let n = 1u64 << z;
    let (mut x, mut y) = (u64::from(x), u64::from(y));
    let mut d = 0u64;
    let mut s = n / 2;
    while s >= 1 {
        let rx = u64::from(x & s > 0);
        let ry = u64::from(y & s > 0);
        d += s * s * ((3 * rx) ^ ry);
        if ry == 0 {
            if rx == 1 {
                x = n - 1 - x;
                y = n - 1 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        s /= 2;
    }
    acc + d
}

/// Eintrag, der die Kachel enthält (oder auf ein Blatt verweist)
fn suchen(e: &[Eintrag], id: u64) -> Option<Eintrag> {
    let i = e.partition_point(|x| x.id <= id).checked_sub(1)?;
    let x = e[i];
    if x.lauf == 0 || id < x.id + u64::from(x.lauf) {
        Some(x)
    } else {
        None
    }
}

impl Paket {
    pub fn oeffnen(pfad: &Path, nr: usize) -> Ergebnis<Paket> {
        let kein = |g: &str| PaketFehler::KeinPaket(g.to_string());
        let datei = File::open(pfad)?;
        let bytes = datei.metadata()?.len();
        if bytes < 127 {
            return Err(kein("zu klein"));
        }
        let k = lesen_bei(&datei, 0, 127)?;
        if &k[0..7] != b"PMTiles" || k[7] != 3 {
            return Err(kein("keine PMTiles-Datei (Version 3)"));
        }
        let u = |o: usize| u64::from_le_bytes(k[o..o + 8].try_into().unwrap());
        let kopf = Kopf {
            meta_off: u(24),
            meta_len: u(32),
            blatt_off: u(40),
            daten_off: u(56),
            intern: k[97],
            kachel: k[98],
        };
        if k[99] != 1 {
            return Err(kein("keine Vektorkacheln"));
        }
        let (wurzel_off, wurzel_len) = (u(8), u(16));
        if wurzel_len > 16_384 || wurzel_off + wurzel_len > bytes || kopf.meta_off + kopf.meta_len > bytes || kopf.meta_len > 64 << 20 {
            return Err(kein("Verzeichnis beschädigt"));
        }
        let wurzel = verzeichnis(&entpacken(lesen_bei(&datei, wurzel_off, wurzel_len as usize)?, kopf.intern)?)
            .ok_or_else(|| kein("Verzeichnis beschädigt"))?;
        let meta: serde_json::Value =
            serde_json::from_slice(&entpacken(lesen_bei(&datei, kopf.meta_off, kopf.meta_len as usize)?, kopf.intern)?)
                .map_err(|_| kein("Metadaten unlesbar"))?;
        let f = &meta["fotothek"];
        if f["art"] != "kartenpaket" {
            return Err(kein("nicht für die Fotothek erzeugt"));
        }
        if f["version"].as_u64() != Some(1) {
            return Err(kein("Paket-Version unbekannt"));
        }
        let text = |w: &serde_json::Value| w.as_str().unwrap_or_default().to_string();
        let g = &f["grenzen"];
        let grenzen = [0, 1, 2, 3].map(|i| g[i].as_f64().unwrap_or(0.0));
        let info = PaketInfo {
            nr,
            datei: pfad.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            name: text(&f["name"]),
            stand: text(&f["stand"]),
            bytes,
            min_zoom: k[100],
            max_zoom: k[101],
            grenzen,
            gebiet: f["gebiet"].clone(),
        };
        Ok(Paket { info, datei, kopf, wurzel, blaetter: Mutex::new(HashMap::new()) })
    }

    fn blatt(&self, off: u64, len: u32) -> Ergebnis<Arc<Vec<Eintrag>>> {
        if let Some(b) = self.blaetter.lock().unwrap_or_else(|e| e.into_inner()).get(&(off, len)) {
            return Ok(b.clone());
        }
        let roh = lesen_bei(&self.datei, self.kopf.blatt_off + off, len as usize)?;
        let b = Arc::new(
            verzeichnis(&entpacken(roh, self.kopf.intern)?).ok_or_else(|| PaketFehler::KeinPaket("Verzeichnis beschädigt".into()))?,
        );
        let mut merk = self.blaetter.lock().unwrap_or_else(|e| e.into_inner());
        if merk.len() >= BLAETTER_MERKEN {
            merk.clear();
        }
        merk.insert((off, len), b.clone());
        Ok(b)
    }

    /// Kachel als entpackte Vektorkachel; `None`, wenn das Paket dort nichts hat
    pub fn kachel(&self, z: u8, x: u32, y: u32) -> Ergebnis<Option<Vec<u8>>> {
        if z > 31 || u64::from(x) >= 1u64 << z || u64::from(y) >= 1u64 << z {
            return Ok(None);
        }
        let id = kachel_id(z, x, y);
        let mut e = match suchen(&self.wurzel, id) {
            Some(e) => e,
            None => return Ok(None),
        };
        for _ in 0..4 {
            if e.lauf > 0 {
                let roh = lesen_bei(&self.datei, self.kopf.daten_off + e.off, e.len as usize)?;
                return Ok(Some(entpacken(roh, self.kopf.kachel)?));
            }
            let blatt = self.blatt(e.off, e.len)?;
            e = match suchen(&blatt, id) {
                Some(e) => e,
                None => return Ok(None),
            };
        }
        Ok(None)
    }
}

// ---------------------------------------------------------------------------
// Alle Pakete der Bibliothek
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct Kartenpakete {
    pakete: RwLock<Vec<Arc<Paket>>>,
}

impl Kartenpakete {
    pub fn ordner(bibliothek: &Path) -> PathBuf {
        bibliothek.join(ORDNER)
    }

    /// Ordner (neu) einlesen; unbrauchbare Dateien werden übersprungen (Grund ins Protokoll)
    pub fn laden(&self, bibliothek: &Path) {
        let mut dateien: Vec<PathBuf> = std::fs::read_dir(Self::ordner(bibliothek))
            .map(|it| {
                it.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ENDUNG)))
                    .collect()
            })
            .unwrap_or_default();
        dateien.sort();
        let mut neu = Vec::new();
        for p in dateien {
            match Paket::oeffnen(&p, neu.len()) {
                Ok(paket) => neu.push(Arc::new(paket)),
                Err(e) => crate::protokoll::schreiben(&format!("Kartenpaket {} übersprungen: {e}", p.display())),
            }
        }
        *self.pakete.write().unwrap_or_else(|e| e.into_inner()) = neu;
    }

    pub fn liste(&self) -> Vec<PaketInfo> {
        self.pakete.read().unwrap_or_else(|e| e.into_inner()).iter().map(|p| p.info.clone()).collect()
    }

    pub fn paket(&self, nr: usize) -> Option<Arc<Paket>> {
        self.pakete.read().unwrap_or_else(|e| e.into_inner()).get(nr).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kachelnummern_wie_pmtiles() {
        // Werte aus der PMTiles-Beschreibung
        assert_eq!(kachel_id(0, 0, 0), 0);
        assert_eq!(kachel_id(1, 0, 0), 1);
        assert_eq!(kachel_id(1, 0, 1), 2);
        assert_eq!(kachel_id(1, 1, 1), 3);
        assert_eq!(kachel_id(1, 1, 0), 4);
        assert_eq!(kachel_id(2, 0, 0), 5);
        assert_eq!(kachel_id(12, 3423, 1763), 19_078_479);
    }
}
