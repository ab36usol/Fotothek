//! Fotos bearbeiten, ohne das Original zu verändern: Drehen, Zuschneiden, Helligkeit, Kontrast,
//! Farbstärke und Wärme.
//!
//! Gespeichert werden nur die Angaben (`foto_bearbeitung`). Vorschaubild und Großansicht werden daraus
//! berechnet; das große bearbeitete Bild liegt als `<sha>-b<schlüssel>.jpg` im Vorschau-Ordner und ist
//! jederzeit neu erzeugbar. „Original wiederherstellen“ löscht einfach die Angaben.
//!
//! Die Farbänderung ist eine einzige Farbmatrix. Die Oberfläche zeigt sie während des Bearbeitens mit
//! derselben Matrix (SVG `feColorMatrix`, siehe `src/lib/bearbeitung.ts`) – was man sieht, ist was gespeichert wird.

use image::{DynamicImage, RgbImage};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::BufWriter;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use crate::bibliothek::{Bibliothek, FotoDatei, VORSCHAU_ORDNER};
use crate::bildinfo::Format;
use crate::fehler::{Ergebnis, Fehler};

/// Kleinster Ausschnitt (Anteil an Breite bzw. Höhe)
const MIN_AUSSCHNITT: f64 = 0.02;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bearbeitung {
    /// Drehen im Uhrzeigersinn: 0, 90, 180 oder 270 Grad
    pub drehung: u16,
    /// Gerade richten: feines Drehen im Uhrzeigersinn (−10 … 10 Grad); das Foto wird dabei so weit
    /// vergrößert, dass keine leeren Ecken entstehen
    #[serde(default)]
    pub winkel: f64,
    /// Ausschnitt im gedrehten Foto als Anteile: links, oben, Breite, Höhe (0–1)
    pub ausschnitt: [f64; 4],
    /// Schieberegler −100 … 100 (0 = unverändert)
    pub helligkeit: f64,
    pub kontrast: f64,
    pub farbe: f64,
    pub waerme: f64,
}

impl Default for Bearbeitung {
    fn default() -> Self {
        Bearbeitung { drehung: 0, winkel: 0.0, ausschnitt: [0.0, 0.0, 1.0, 1.0], helligkeit: 0.0, kontrast: 0.0, farbe: 0.0, waerme: 0.0 }
    }
}

/// Farbmatrix 3×4 (Zeilen R, G, B; Spalten R, G, B, Verschiebung) für Werte 0–1.
pub type Matrix = [[f64; 4]; 3];

fn mal(a: &Matrix, b: &Matrix) -> Matrix {
    // a · b als affine Abbildungen (erst b, dann a)
    let mut m = [[0.0; 4]; 3];
    for i in 0..3 {
        for j in 0..4 {
            let mut s = if j == 3 { a[i][3] } else { 0.0 };
            for k in 0..3 {
                s += a[i][k] * b[k][j];
            }
            m[i][j] = s;
        }
    }
    m
}

fn diagonal(r: f64, g: f64, b: f64, verschiebung: f64) -> Matrix {
    [[r, 0.0, 0.0, verschiebung], [0.0, g, 0.0, verschiebung], [0.0, 0.0, b, verschiebung]]
}

impl Bearbeitung {
    /// Ändert sie überhaupt etwas?
    pub fn ist_leer(&self) -> bool {
        *self == Bearbeitung::default()
    }

    pub fn hat_farbe(&self) -> bool {
        self.helligkeit != 0.0 || self.kontrast != 0.0 || self.farbe != 0.0 || self.waerme != 0.0
    }

    /// Werte in gültige Grenzen bringen; ungültige Drehung → Fehler.
    pub fn geprueft(mut self) -> Ergebnis<Bearbeitung> {
        if ![0, 90, 180, 270].contains(&self.drehung) {
            return Err(Fehler::Sonstiges(format!("Drehung {}", self.drehung)));
        }
        let regler = |v: f64| if v.is_finite() { v.clamp(-100.0, 100.0) } else { 0.0 };
        self.winkel = if self.winkel.is_finite() { (self.winkel.clamp(-10.0, 10.0) * 10.0).round() / 10.0 } else { 0.0 };
        self.helligkeit = regler(self.helligkeit);
        self.kontrast = regler(self.kontrast);
        self.farbe = regler(self.farbe);
        self.waerme = regler(self.waerme);
        let [x, y, b, h] = self.ausschnitt;
        if ![x, y, b, h].iter().all(|v| v.is_finite()) {
            return Err(Fehler::Sonstiges("Ausschnitt ungültig".into()));
        }
        let b = b.clamp(MIN_AUSSCHNITT, 1.0);
        let h = h.clamp(MIN_AUSSCHNITT, 1.0);
        let x = x.clamp(0.0, 1.0 - b);
        let y = y.clamp(0.0, 1.0 - h);
        // Fast ganz = ganz (Rundung beim Ziehen am Rand)
        self.ausschnitt = if b > 0.999 && h > 0.999 { [0.0, 0.0, 1.0, 1.0] } else { [x, y, b, h] };
        Ok(self)
    }

    /// Eine Matrix für alle Farbänderungen: erst Farbstärke, dann Kontrast, Helligkeit, Wärme.
    /// Muss genau `farbmatrix` in `src/lib/bearbeitung.ts` entsprechen.
    pub fn farbmatrix(&self) -> Matrix {
        // Farbstärke (wie CSS saturate, Gewichte nach Rec. 709)
        let s = 1.0 + self.farbe / 100.0;
        let (lr, lg, lb) = (0.2126, 0.7152, 0.0722);
        let farbe: Matrix = [
            [lr + (1.0 - lr) * s, lg - lg * s, lb - lb * s, 0.0],
            [lr - lr * s, lg + (1.0 - lg) * s, lb - lb * s, 0.0],
            [lr - lr * s, lg - lg * s, lb + (1.0 - lb) * s, 0.0],
        ];
        // Kontrast um die Mitte
        let k = (1.0 + self.kontrast / 100.0).max(0.05);
        let kontrast = diagonal(k, k, k, 0.5 * (1.0 - k));
        // Helligkeit: dunkler = abdunkeln, heller = zu Weiß hin aufhellen (Lichter brennen nicht so schnell aus)
        let h = self.helligkeit / 100.0;
        let hell = if h >= 0.0 { diagonal(1.0 - 0.5 * h, 1.0 - 0.5 * h, 1.0 - 0.5 * h, 0.5 * h) } else { diagonal(1.0 + 0.6 * h, 1.0 + 0.6 * h, 1.0 + 0.6 * h, 0.0) };
        // Wärme: mehr Rot und weniger Blau (oder umgekehrt)
        let w = self.waerme / 100.0 * 0.12;
        let waerme = diagonal(1.0 + w, 1.0, 1.0 - w, 0.0);
        mal(&waerme, &mal(&hell, &mal(&kontrast, &farbe)))
    }

    /// Kurzer Schlüssel für den Dateinamen des berechneten Bildes
    pub fn schluessel(&self) -> String {
        let text = serde_json::to_string(self).unwrap_or_default();
        let h = Sha256::digest(text.as_bytes());
        h.iter().take(5).map(|b| format!("{b:02x}")).collect()
    }
}

/// Bearbeitung auf ein Bild (schon richtig herum, wie angezeigt) anwenden.
pub fn anwenden(bild: DynamicImage, b: &Bearbeitung) -> RgbImage {
    let bild = match b.drehung {
        90 => bild.rotate90(),
        180 => bild.rotate180(),
        270 => bild.rotate270(),
        _ => bild,
    };
    let bild = if b.winkel != 0.0 { gerade_richten(&crate::vorschau::auf_weiss(bild), b.winkel) } else { bild };
    let [x, y, w, h] = b.ausschnitt;
    let (bb, bh) = (bild.width() as f64, bild.height() as f64);
    let px = (x * bb).round().clamp(0.0, bb - 1.0) as u32;
    let py = (y * bh).round().clamp(0.0, bh - 1.0) as u32;
    let pw = ((w * bb).round() as u32).clamp(1, bild.width() - px);
    let ph = ((h * bh).round() as u32).clamp(1, bild.height() - py);
    let bild = if (px, py, pw, ph) == (0, 0, bild.width(), bild.height()) { bild } else { bild.crop_imm(px, py, pw, ph) };
    let mut rgb = crate::vorschau::auf_weiss(bild);
    if b.hat_farbe() {
        farbe_anwenden(&mut rgb, &b.farbmatrix());
    }
    rgb
}

/// Vergrößerung beim Geraderichten, damit keine leeren Ecken entstehen (wie in `src/lib/bearbeitung.ts`)
pub fn vergroesserung(winkel: f64, breite: f64, hoehe: f64) -> f64 {
    let t = winkel.abs().to_radians();
    let (c, s) = (t.cos(), t.sin());
    (c + s * hoehe / breite).max(c + s * breite / hoehe)
}

/// Um einen kleinen Winkel drehen (im Uhrzeigersinn), gleiche Größe, ohne leere Ecken (bilinear).
fn gerade_richten(bild: &RgbImage, winkel: f64) -> DynamicImage {
    let (w, h) = bild.dimensions();
    let s = vergroesserung(winkel, w as f64, h as f64);
    let t = winkel.to_radians();
    let (cos, sin) = (t.cos(), t.sin());
    let (cx, cy) = (w as f64 / 2.0, h as f64 / 2.0);
    let max_x = (w - 1) as f64;
    let max_y = (h - 1) as f64;
    let aus = RgbImage::from_fn(w, h, |x, y| {
        let u = (x as f64 + 0.5 - cx) / s;
        let v = (y as f64 + 0.5 - cy) / s;
        // Rückwärts drehen: wo im Original liegt dieser Punkt?
        let sx = (u * cos + v * sin + cx - 0.5).clamp(0.0, max_x);
        let sy = (-u * sin + v * cos + cy - 0.5).clamp(0.0, max_y);
        let (x0, y0) = (sx.floor() as u32, sy.floor() as u32);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (fx, fy) = (sx - x0 as f64, sy - y0 as f64);
        let p = |xx: u32, yy: u32| bild.get_pixel(xx, yy).0;
        let (a, b, c, d) = (p(x0, y0), p(x1, y0), p(x0, y1), p(x1, y1));
        let mut px = [0u8; 3];
        for i in 0..3 {
            let oben = a[i] as f64 * (1.0 - fx) + b[i] as f64 * fx;
            let unten = c[i] as f64 * (1.0 - fx) + d[i] as f64 * fx;
            px[i] = (oben * (1.0 - fy) + unten * fy).round().clamp(0.0, 255.0) as u8;
        }
        image::Rgb(px)
    });
    DynamicImage::ImageRgb8(aus)
}

fn farbe_anwenden(rgb: &mut RgbImage, m: &Matrix) {
    // In Ganzzahlen (×256) gerechnet: schnell genug für große Fotos
    let f = |v: f64| (v * 256.0).round() as i32;
    let z: [[i32; 4]; 3] = [
        [f(m[0][0]), f(m[0][1]), f(m[0][2]), f(m[0][3] * 255.0)],
        [f(m[1][0]), f(m[1][1]), f(m[1][2]), f(m[1][3] * 255.0)],
        [f(m[2][0]), f(m[2][1]), f(m[2][2]), f(m[2][3] * 255.0)],
    ];
    for p in rgb.pixels_mut() {
        let [r, g, b] = p.0.map(i32::from);
        for (i, zeile) in z.iter().enumerate() {
            let v = (zeile[0] * r + zeile[1] * g + zeile[2] * b + zeile[3] + 128) >> 8;
            p.0[i] = v.clamp(0, 255) as u8;
        }
    }
}

/// „Automatisch verbessern“: Helligkeit, Kontrast und Farbstärke so, dass das Foto den Tonwertbereich
/// gut nutzt und im Mittel weder zu dunkel noch zu hell ist. Rückgabe: (helligkeit, kontrast, farbe).
pub fn automatische_werte(bild: &DynamicImage) -> (f64, f64, f64) {
    let rgb = bild.to_rgb8();
    let mut zaehler = [0u64; 256];
    let mut saettigung = 0.0;
    let n = (rgb.width() as u64 * rgb.height() as u64).max(1);
    for p in rgb.pixels() {
        let [r, g, b] = p.0.map(f64::from);
        let l = (0.2126 * r + 0.7152 * g + 0.0722 * b).round().clamp(0.0, 255.0) as usize;
        zaehler[l] += 1;
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        if hi > 0.0 {
            saettigung += (hi - lo) / hi;
        }
    }
    let anteil = |p: f64| {
        let ziel = (n as f64 * p) as u64;
        let mut summe = 0;
        for (i, z) in zaehler.iter().enumerate() {
            summe += z;
            if summe > ziel {
                return i as f64 / 255.0;
            }
        }
        1.0
    };
    let (unten, oben) = (anteil(0.01), anteil(0.99));
    let mittel = zaehler.iter().enumerate().map(|(i, &z)| i as f64 * z as f64).sum::<f64>() / n as f64 / 255.0;
    // Kontrast: Tonwertbereich strecken (vorsichtig, höchstens +50)
    let k = (0.96 / (oben - unten).max(0.05)).clamp(1.0, 1.5);
    let kontrast = ((k - 1.0) * 100.0).round();
    // Helligkeit: Mitte nach dem Kontrast Richtung 0,47 schieben
    let m = k * (mittel - 0.5) + 0.5;
    let ziel = 0.47;
    let h = if m < ziel - 0.03 {
        ((ziel - m) / (0.5 * (1.0 - m))).min(0.5)
    } else if m > ziel + 0.08 {
        ((ziel / m - 1.0) / 0.6).max(-0.4)
    } else {
        0.0
    };
    let helligkeit = (h * 100.0).round();
    // Blasse Fotos etwas kräftiger
    let s = saettigung / n as f64;
    let farbe = if s < 0.15 { 15.0 } else if s < 0.3 { 8.0 } else { 0.0 };
    (helligkeit, kontrast, farbe)
}

/// Foto in voller Größe, richtig herum (wie angezeigt), unbearbeitet.
pub fn voll_dekodieren(f: &FotoDatei) -> Result<DynamicImage, String> {
    if f.format == Format::Heic {
        return crate::vorschau::heic_dekodieren(&f.datei, None);
    }
    if f.format.ist_video() {
        // Standbild in voller Größe, richtig gedreht
        let dauer = crate::video::lesen(&f.datei).map(|v| v.dauer_ms).unwrap_or(0);
        let mut bild = crate::video::standbild(&f.datei, dauer).map_err(|e| e.to_string())?;
        if let Some(o) = image::metadata::Orientation::from_exif(f.ausrichtung as u8) {
            bild.apply_orientation(o);
        }
        return Ok(bild);
    }
    let mut bild = image::ImageReader::open(&f.datei)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())?;
    if f.format != Format::Gif {
        if let Some(o) = image::metadata::Orientation::from_exif(f.ausrichtung as u8) {
            bild.apply_orientation(o);
        }
    }
    Ok(bild)
}

fn jpeg_schreiben(rgb: &RgbImage, ziel: &Path, qualitaet: u8) -> Result<(), String> {
    if let Some(ordner) = ziel.parent() {
        fs::create_dir_all(ordner).map_err(|e| e.to_string())?;
    }
    // Eigener Name je Vorgang (zwei Anfragen gleichzeitig stören sich nicht)
    let temp = ziel.with_extension(format!(
        "{}.tmp",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    ));
    let geschrieben = (|| -> Result<(), String> {
        let datei = fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|e| e.to_string())?;
        let mut w = BufWriter::new(datei);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, qualitaet).encode_image(rgb).map_err(|e| e.to_string())?;
        std::io::Write::flush(&mut w).map_err(|e| e.to_string())
    })();
    if let Err(e) = geschrieben {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    if fs::rename(&temp, ziel).is_err() {
        let _ = fs::remove_file(&temp);
        if !ziel.is_file() {
            return Err("Bild konnte nicht gespeichert werden".into());
        }
    }
    Ok(())
}

impl Bibliothek {
    /// Großes bearbeitetes Bild (im Vorschau-Ordner, jederzeit neu erzeugbar)
    pub fn bearbeitet_pfad(&self, sha256: &str, b: &Bearbeitung) -> PathBuf {
        self.wurzel()
            .join(VORSCHAU_ORDNER)
            .join(&sha256[0..2])
            .join(format!("{sha256}-b{}.jpg", b.schluessel()))
    }

    /// Alle berechneten großen Bilder eines Fotos löschen (nicht das Vorschaubild)
    pub fn bearbeitete_bilder_loeschen(&self, sha256: &str) {
        let ordner = self.wurzel().join(VORSCHAU_ORDNER).join(&sha256[0..2]);
        let anfang = format!("{sha256}-b");
        if let Ok(e) = fs::read_dir(&ordner) {
            for d in e.flatten() {
                let name = d.file_name().to_string_lossy().to_string();
                if name.starts_with(&anfang) && name.ends_with(".jpg") {
                    let _ = fs::remove_file(d.path());
                }
            }
        }
    }

    pub fn bearbeitung(&self, id: i64) -> Ergebnis<Option<Bearbeitung>> {
        let db = self.db();
        Ok(db
            .query_row(
                "SELECT drehung, ausschnitt_x, ausschnitt_y, ausschnitt_b, ausschnitt_h, helligkeit, kontrast, farbe, waerme, winkel
                 FROM foto_bearbeitung WHERE foto_id = ?1",
                [id],
                |r| {
                    Ok(Bearbeitung {
                        drehung: r.get(0)?,
                        ausschnitt: [r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?],
                        helligkeit: r.get(5)?,
                        kontrast: r.get(6)?,
                        farbe: r.get(7)?,
                        waerme: r.get(8)?,
                        winkel: r.get(9)?,
                    })
                },
            )
            .optional()?)
    }

    /// Bearbeitung speichern (`None` oder leer = Original). Erzeugt das Vorschaubild neu.
    /// Liefert die Bearbeitung vorher (für „Rückgängig“).
    pub fn bearbeitung_speichern(&self, id: i64, neu: Option<Bearbeitung>) -> Ergebnis<Option<Bearbeitung>> {
        let neu = match neu {
            Some(b) => Some(b.geprueft()?).filter(|b| !b.ist_leer()),
            None => None,
        };
        let f = self.foto_datei(id)?;
        if f.format.ist_video() && neu.is_some() {
            return Err(Fehler::Sonstiges("Videos können nicht bearbeitet werden".into()));
        }
        let vorher = self.bearbeitung(id)?;
        {
            let db = self.db();
            match &neu {
                Some(b) => {
                    db.execute(
                        "INSERT INTO foto_bearbeitung (foto_id, drehung, ausschnitt_x, ausschnitt_y, ausschnitt_b, ausschnitt_h,
                                                       helligkeit, kontrast, farbe, waerme, geaendert_am, winkel)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                         ON CONFLICT(foto_id) DO UPDATE SET drehung = excluded.drehung,
                             ausschnitt_x = excluded.ausschnitt_x, ausschnitt_y = excluded.ausschnitt_y,
                             ausschnitt_b = excluded.ausschnitt_b, ausschnitt_h = excluded.ausschnitt_h,
                             helligkeit = excluded.helligkeit, kontrast = excluded.kontrast, farbe = excluded.farbe,
                             waerme = excluded.waerme, geaendert_am = excluded.geaendert_am, winkel = excluded.winkel",
                        params![
                            id,
                            b.drehung,
                            b.ausschnitt[0],
                            b.ausschnitt[1],
                            b.ausschnitt[2],
                            b.ausschnitt[3],
                            b.helligkeit,
                            b.kontrast,
                            b.farbe,
                            b.waerme,
                            chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
                            b.winkel
                        ],
                    )?;
                }
                None => {
                    db.execute("DELETE FROM foto_bearbeitung WHERE foto_id = ?1", [id])?;
                }
            }
        }
        // Alte berechnete Bilder weg, Vorschaubild neu
        self.bearbeitete_bilder_loeschen(&f.sha256);
        if let Err(e) = self.vorschau_neu(&f, neu.as_ref()) {
            crate::protokoll::schreiben(&format!("Vorschau nach Bearbeiten von Foto {id}: {e}"));
            let _ = fs::remove_file(self.vorschau_pfad(&f.sha256));
            self.db().execute("UPDATE fotos SET vorschau = 0 WHERE id = ?1", [id])?;
        }
        Ok(vorher)
    }

    /// Vorschaubild (neu) erzeugen – mit Bearbeitung, falls vorhanden.
    pub fn vorschau_neu(&self, f: &FotoDatei, b: Option<&Bearbeitung>) -> Result<(), String> {
        let ziel = self.vorschau_pfad(&f.sha256);
        match b {
            None => {
                let _ = fs::remove_file(&ziel);
                crate::vorschau::erzeugen(&f.datei, f.format, f.ausrichtung, &ziel)
            }
            Some(b) => {
                let rgb = catch_unwind(AssertUnwindSafe(|| -> Result<RgbImage, String> {
                    // Mit Ausschnitt in voller Größe lesen (sonst wird ein kleiner Ausschnitt unscharf)
                    let bild = if b.ausschnitt == [0.0, 0.0, 1.0, 1.0] {
                        let mut v = crate::vorschau::dekodieren(&f.datei, f.format)?;
                        if f.format != Format::Heic && f.format != Format::Gif {
                            if let Some(o) = image::metadata::Orientation::from_exif(f.ausrichtung as u8) {
                                v.apply_orientation(o);
                            }
                        }
                        v
                    } else {
                        voll_dekodieren(f)?
                    };
                    let rgb = anwenden(bild, b);
                    Ok(crate::vorschau::verkleinern(DynamicImage::ImageRgb8(rgb)).to_rgb8())
                }))
                .map_err(|_| "Absturz beim Bearbeiten".to_string())??;
                jpeg_schreiben(&rgb, &ziel, 82)
            }
        }
    }

    /// Großes bearbeitetes Bild (für Großansicht und Diashow); wird bei Bedarf einmal berechnet.
    pub fn bearbeitetes_bild(&self, f: &FotoDatei, b: &Bearbeitung) -> Result<PathBuf, String> {
        let ziel = self.bearbeitet_pfad(&f.sha256, b);
        if ziel.is_file() {
            return Ok(ziel);
        }
        let rgb = catch_unwind(AssertUnwindSafe(|| voll_dekodieren(f).map(|bild| anwenden(bild, b))))
            .map_err(|_| "Absturz beim Bearbeiten".to_string())??;
        jpeg_schreiben(&rgb, &ziel, 92)?;
        Ok(ziel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leere_bearbeitung_aendert_nichts() {
        let b = Bearbeitung::default();
        assert!(b.ist_leer());
        let m = b.farbmatrix();
        for (i, zeile) in m.iter().enumerate() {
            for (j, v) in zeile.iter().enumerate() {
                let soll = if i == j { 1.0 } else { 0.0 };
                assert!((v - soll).abs() < 1e-12, "{m:?}");
            }
        }
    }

    #[test]
    fn werte_werden_begrenzt() {
        let b = Bearbeitung { helligkeit: 500.0, kontrast: f64::NAN, ausschnitt: [0.9, -1.0, 0.5, 2.0], ..Default::default() }.geprueft().unwrap();
        assert_eq!(b.helligkeit, 100.0);
        assert_eq!(b.kontrast, 0.0);
        assert_eq!(b.ausschnitt, [0.5, 0.0, 0.5, 1.0]);
        assert!(Bearbeitung { drehung: 45, ..Default::default() }.geprueft().is_err());
    }

    #[test]
    fn drehen_und_zuschneiden() {
        // 40×20 Bild: links rot, rechts blau
        let bild = DynamicImage::ImageRgb8(RgbImage::from_fn(40, 20, |x, _| if x < 20 { image::Rgb([255, 0, 0]) } else { image::Rgb([0, 0, 255]) }));
        // Nach rechts gedreht: 20×40, rot oben
        let b = Bearbeitung { drehung: 90, ..Default::default() };
        let r = anwenden(bild.clone(), &b);
        assert_eq!(r.dimensions(), (20, 40));
        assert_eq!(r.get_pixel(10, 5).0, [255, 0, 0]);
        assert_eq!(r.get_pixel(10, 35).0, [0, 0, 255]);
        // Gedreht und untere Hälfte ausgeschnitten → nur blau
        let b = Bearbeitung { drehung: 90, ausschnitt: [0.0, 0.5, 1.0, 0.5], ..Default::default() };
        let r = anwenden(bild, &b);
        assert_eq!(r.dimensions(), (20, 20));
        assert!(r.pixels().all(|p| p.0 == [0, 0, 255]));
    }

    #[test]
    fn farben() {
        let grau = DynamicImage::ImageRgb8(RgbImage::from_pixel(2, 2, image::Rgb([100, 100, 100])));
        let heller = anwenden(grau.clone(), &Bearbeitung { helligkeit: 50.0, ..Default::default() });
        assert!(heller.get_pixel(0, 0).0[0] > 120);
        let dunkler = anwenden(grau.clone(), &Bearbeitung { helligkeit: -50.0, ..Default::default() });
        assert!(dunkler.get_pixel(0, 0).0[0] < 80);
        let warm = anwenden(grau.clone(), &Bearbeitung { waerme: 100.0, ..Default::default() });
        let [r, _, b] = warm.get_pixel(0, 0).0;
        assert!(r > 100 && b < 100);
        // Grau bleibt bei Farbstärke grau
        let bunt = anwenden(grau, &Bearbeitung { farbe: 100.0, ..Default::default() });
        assert_eq!(bunt.get_pixel(0, 0).0, [100, 100, 100]);
        let rot = DynamicImage::ImageRgb8(RgbImage::from_pixel(1, 1, image::Rgb([200, 100, 100])));
        let blass = anwenden(rot, &Bearbeitung { farbe: -100.0, ..Default::default() });
        let [r, g, b] = blass.get_pixel(0, 0).0;
        assert!(r.abs_diff(g) <= 1 && g.abs_diff(b) <= 1, "ganz ohne Farbe = grau");
    }

    #[test]
    fn gerade_richten_ohne_leere_ecken() {
        // 60×40, ganz grün: nach dem Geraderichten gleich groß und keine weißen Ecken
        let bild = DynamicImage::ImageRgb8(RgbImage::from_pixel(60, 40, image::Rgb([0, 160, 0])));
        let r = anwenden(bild, &Bearbeitung { winkel: 7.5, ..Default::default() });
        assert_eq!(r.dimensions(), (60, 40));
        assert!(r.pixels().all(|p| p.0[0] < 10 && p.0[1] > 150), "Ecke weiß");
        // Senkrechte Kante wird schräg
        let bild = DynamicImage::ImageRgb8(RgbImage::from_fn(100, 100, |x, _| if x < 50 { image::Rgb([0, 0, 0]) } else { image::Rgb([255, 255, 255]) }));
        let r = anwenden(bild, &Bearbeitung { winkel: 5.0, ..Default::default() });
        let kante = |y: u32| (0..100).find(|&x| r.get_pixel(x, y).0[0] > 128).unwrap();
        assert!(kante(10).abs_diff(kante(90)) >= 4, "{} {}", kante(10), kante(90));
        assert!(vergroesserung(0.0, 3.0, 2.0) == 1.0 && vergroesserung(10.0, 3.0, 2.0) > 1.2);
        assert_eq!(Bearbeitung { winkel: 33.0, ..Default::default() }.geprueft().unwrap().winkel, 10.0);
    }

    #[test]
    fn automatisch_verbessern() {
        // Dunkles, flaues, blasses Bild → heller, mehr Kontrast, etwas mehr Farbe
        let dunkel = DynamicImage::ImageRgb8(RgbImage::from_fn(50, 50, |x, _| {
            let v = 30 + (x as u8);
            image::Rgb([v + 4, v, v])
        }));
        let (h, k, f) = automatische_werte(&dunkel);
        assert!(h > 10.0 && k > 10.0 && f > 0.0, "{h} {k} {f}");
        // Ein gutes Bild bleibt (fast) wie es ist
        let gut = DynamicImage::ImageRgb8(RgbImage::from_fn(256, 4, |x, _| image::Rgb([x as u8, x as u8, (x / 2) as u8])));
        let (h, k, f) = automatische_werte(&gut);
        assert!(h.abs() <= 5.0 && k <= 5.0 && f == 0.0, "{h} {k} {f}");
    }

    #[test]
    fn schluessel_unterscheidet() {
        let a = Bearbeitung { drehung: 90, ..Default::default() };
        let b = Bearbeitung { drehung: 180, ..Default::default() };
        assert_ne!(a.schluessel(), b.schluessel());
        assert_eq!(a.schluessel().len(), 10);
    }
}
