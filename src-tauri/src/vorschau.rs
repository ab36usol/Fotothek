//! Vorschaubilder: im Hintergrund erzeugt, EXIF-Ausrichtung angewendet, als JPEG im Ordner „vorschau“.
//! Der Ordner ist ein reiner Zwischenspeicher und kann jederzeit neu erzeugt werden.

use image::{DynamicImage, GenericImageView, ImageBuffer, Rgb, RgbImage};
use serde::Serialize;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use crate::bibliothek::{Bibliothek, FotoDatei};
use crate::bildinfo::Format;
use crate::protokoll;

/// Kürzere Seite des Vorschaubilds in Pixeln (scharf genug auch für große Kacheln und hohe Bildschirmauflösung).
pub const KANTE: u32 = 400;
const QUALITAET: u8 = 82;
const PAKET: usize = 32;

/// Erzeugt das Vorschaubild für eine Bilddatei.
pub fn erzeugen(quelle: &Path, format: Format, ausrichtung: u16, ziel: &Path) -> Result<(), String> {
    let bild = catch_unwind(AssertUnwindSafe(|| dekodieren(quelle, format)))
        .map_err(|_| "Absturz beim Dekodieren".to_string())??;
    let mut bild = verkleinern(bild);
    if let Some(o) = image::metadata::Orientation::from_exif(ausrichtung as u8) {
        bild.apply_orientation(o);
    }
    let rgb = auf_weiss(bild);

    if let Some(ordner) = ziel.parent() {
        fs::create_dir_all(ordner).map_err(|e| e.to_string())?;
    }
    let temp = ziel.with_extension("tmp");
    {
        let datei = File::create(&temp).map_err(|e| e.to_string())?;
        let mut w = BufWriter::new(datei);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, QUALITAET)
            .encode_image(&rgb)
            .map_err(|e| e.to_string())?;
    }
    fs::rename(&temp, ziel).map_err(|e| {
        let _ = fs::remove_file(&temp);
        e.to_string()
    })
}

/// Liest das Bild. JPEGs und iPhone-Fotos werden gleich beim Lesen verkleinert (bis zu 8× schneller).
pub fn dekodieren(quelle: &Path, format: Format) -> Result<DynamicImage, String> {
    if format == Format::Heic {
        return heic_dekodieren(quelle, Some(KANTE));
    }
    if format.ist_video() {
        // Standbild aus dem Video (Drehung erledigt die Ausrichtung, wie bei Fotos)
        let dauer = crate::video::lesen(quelle).map(|v| v.dauer_ms).unwrap_or(0);
        return crate::video::standbild(quelle, dauer).map_err(|e| e.to_string());
    }
    if format == Format::Jpeg {
        if let Some(b) = jpeg_verkleinert(quelle) {
            return Ok(b);
        }
    }
    let leser = image::ImageReader::open(quelle).map_err(|e| e.to_string())?;
    let leser = leser.with_guessed_format().map_err(|e| e.to_string())?;
    leser.decode().map_err(|e| e.to_string())
}

/// iPhone-Foto über Windows entschlüsseln, richtig herum gedreht.
/// Windows dreht selbst schon (bisher immer beobachtet); falls nicht, holen wir es nach.
pub fn heic_dekodieren(quelle: &Path, kurze_kante: Option<u32>) -> Result<DynamicImage, String> {
    let bild = crate::wic::dekodieren(quelle, kurze_kante).map_err(|e| e.to_string())?;
    let Ok(a) = crate::heif::aufbau(quelle) else { return Ok(bild) };
    let (ab, ah) = a.angezeigt();
    // Nur wenn das Drehen Hoch- und Querformat tauscht, kann man erkennen, ob Windows schon gedreht hat
    let tauscht = (a.breite > a.hoehe) != (ab > ah);
    let ist_hoch = bild.height() > bild.width();
    let noch_drehen = tauscht && ist_hoch != (ah > ab);
    Ok(if noch_drehen { crate::heif::ausrichten(bild, &a.schritte) } else { bild })
}

/// Großansicht eines iPhone-Fotos: das Fenster kann HEIC nicht zeigen, deshalb einmal in ein
/// großes JPEG umwandeln (im Vorschau-Ordner, jederzeit neu erzeugbar). Rückgabe: Pfad des JPEG.
pub fn grossbild(bib: &Bibliothek, f: &FotoDatei) -> Result<std::path::PathBuf, String> {
    let ziel = bib.grossbild_pfad(&f.sha256);
    if ziel.is_file() {
        return Ok(ziel);
    }
    let bild = catch_unwind(AssertUnwindSafe(|| crate::bearbeitung::voll_dekodieren(f)))
        .map_err(|_| "Absturz beim Dekodieren".to_string())??;
    let rgb = bild.to_rgb8();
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
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut w, 92).encode_image(&rgb).map_err(|e| e.to_string())?;
        std::io::Write::flush(&mut w).map_err(|e| e.to_string())
    })();
    if let Err(e) = geschrieben {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    if fs::rename(&temp, &ziel).is_err() {
        let _ = fs::remove_file(&temp);
        if !ziel.is_file() {
            return Err("Großbild konnte nicht gespeichert werden".into());
        }
    }
    Ok(ziel)
}

fn jpeg_verkleinert(quelle: &Path) -> Option<DynamicImage> {
    let datei = File::open(quelle).ok()?;
    let mut d = jpeg_decoder::Decoder::new(BufReader::new(datei));
    d.read_info().ok()?;
    let info = d.info()?;
    let (b, h) = (info.width as u32, info.height as u32);
    let kurz = b.min(h).max(1);
    if kurz > KANTE {
        let f = KANTE as f64 / kurz as f64;
        let wb = ((b as f64 * f).ceil() as u32).clamp(1, u16::MAX as u32) as u16;
        let wh = ((h as f64 * f).ceil() as u32).clamp(1, u16::MAX as u32) as u16;
        d.scale(wb, wh).ok()?;
    }
    let pixel = d.decode().ok()?;
    let info = d.info()?;
    let (b, h) = (info.width as u32, info.height as u32);
    match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => RgbImage::from_raw(b, h, pixel).map(DynamicImage::ImageRgb8),
        jpeg_decoder::PixelFormat::L8 => image::GrayImage::from_raw(b, h, pixel).map(DynamicImage::ImageLuma8),
        // Seltene Sonderfälle (CMYK, 16 Bit): der allgemeine Weg kann das besser.
        _ => None,
    }
}

pub(crate) fn verkleinern(bild: DynamicImage) -> DynamicImage {
    let (b, h) = bild.dimensions();
    let kurz = b.min(h);
    if kurz <= KANTE {
        return bild;
    }
    let f = KANTE as f64 / kurz as f64;
    let nb = ((b as f64 * f).round() as u32).max(1);
    let nh = ((h as f64 * f).round() as u32).max(1);
    bild.resize_exact(nb, nh, image::imageops::FilterType::Triangle)
}

/// Durchsichtige Stellen (PNG, GIF, WebP) auf weißen Grund legen.
pub(crate) fn auf_weiss(bild: DynamicImage) -> RgbImage {
    if !bild.color().has_alpha() {
        return bild.to_rgb8();
    }
    let rgba = bild.to_rgba8();
    ImageBuffer::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y).0;
        let a = p[3] as u32;
        let mische = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        Rgb([mische(p[0]), mische(p[1]), mische(p[2])])
    })
}

// ---------------------------------------------------------------------------
// Histogramm
// ---------------------------------------------------------------------------

/// Häufigkeit jeder Helligkeitsstufe (0–255) für Rot, Grün, Blau und Helligkeit (Luminanz).
#[derive(Debug, Clone, Serialize)]
pub struct Histogramm {
    pub r: Vec<u32>,
    pub g: Vec<u32>,
    pub b: Vec<u32>,
    pub l: Vec<u32>,
}

pub fn histogramm(bild: &DynamicImage) -> Histogramm {
    let rgb = bild.to_rgb8();
    let (mut r, mut g, mut b, mut l) = (vec![0u32; 256], vec![0u32; 256], vec![0u32; 256], vec![0u32; 256]);
    for p in rgb.pixels() {
        let [pr, pg, pb] = p.0;
        r[pr as usize] += 1;
        g[pg as usize] += 1;
        b[pb as usize] += 1;
        // Rec. 709 Luminanz
        let y = (0.2126 * pr as f32 + 0.7152 * pg as f32 + 0.0722 * pb as f32).round() as usize;
        l[y.min(255)] += 1;
    }
    Histogramm { r, g, b, l }
}

/// Histogramm eines Fotos – aus dem Vorschaubild (schnell), sonst aus dem Original.
pub fn histogramm_fuer(bib: &Bibliothek, id: i64) -> Result<Histogramm, String> {
    let f = bib.foto_datei(id).map_err(|e| e.to_string())?;
    let vorschau = bib.vorschau_pfad(&f.sha256);
    let bild = if vorschau.is_file() {
        dekodieren(&vorschau, Format::Jpeg)?
    } else {
        verkleinern(dekodieren(&f.datei, f.format)?)
    };
    Ok(histogramm(&bild))
}

// ---------------------------------------------------------------------------
// Hintergrund-Dienst
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct NeuerStatus {
    pub id: i64,
    pub v: u8,
}

#[derive(Debug, Clone, Serialize)]
pub struct Fortschritt {
    pub fertig: usize,
    pub gesamt: usize,
    pub neu: Vec<NeuerStatus>,
}

#[derive(Clone)]
pub struct VorschauDienst {
    wecker: Arc<(Mutex<bool>, Condvar)>,
}

impl VorschauDienst {
    /// Startet den Hintergrund-Dienst. `melden` wird nach jedem Paket aufgerufen.
    pub fn starten(bib: Arc<Bibliothek>, melden: impl Fn(Fortschritt) + Send + 'static) -> VorschauDienst {
        let wecker = Arc::new((Mutex::new(true), Condvar::new())); // beim Start gleich nachsehen
        let w = wecker.clone();
        std::thread::Builder::new()
            .name("vorschau".into())
            .spawn(move || {
                let kerne = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
                // Einen Kern für die Oberfläche frei lassen; nicht zu viele gleichzeitig (Speicher).
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(kerne.saturating_sub(1).clamp(1, 6))
                    .thread_name(|i| format!("vorschau-{i}"))
                    .build()
                    .expect("Thread-Pool");
                loop {
                    {
                        let (m, cv) = &*w;
                        let mut wach = m.lock().unwrap_or_else(|e| e.into_inner());
                        while !*wach {
                            wach = cv.wait(wach).unwrap_or_else(|e| e.into_inner());
                        }
                        *wach = false;
                    }
                    durchlauf(&bib, &pool, &melden);
                }
            })
            .expect("Vorschau-Thread");
        VorschauDienst { wecker }
    }

    /// Weckt den Dienst (z. B. nachdem neue Fotos hinzugefügt wurden).
    pub fn wecken(&self) {
        let (m, cv) = &*self.wecker;
        *m.lock().unwrap_or_else(|e| e.into_inner()) = true;
        cv.notify_one();
    }
}

fn durchlauf(bib: &Bibliothek, pool: &rayon::ThreadPool, melden: &impl Fn(Fortschritt)) {
    let mut fertig = 0usize;
    loop {
        let paket = match bib.offene_vorschauen(PAKET) {
            Ok(p) => p,
            Err(e) => {
                protokoll::schreiben(&format!("Vorschau: Abfrage fehlgeschlagen: {e}"));
                std::thread::sleep(Duration::from_secs(5));
                return;
            }
        };
        if paket.is_empty() {
            melden(Fortschritt { fertig, gesamt: fertig, neu: vec![] });
            return;
        }
        let status: Vec<(i64, u8)> = pool.install(|| {
            use rayon::prelude::*;
            paket.par_iter().map(|f| (f.id, eine_vorschau(bib, f))).collect()
        });
        if let Err(e) = bib.vorschau_status_setzen(&status) {
            protokoll::schreiben(&format!("Vorschau: Status speichern fehlgeschlagen: {e}"));
            std::thread::sleep(Duration::from_secs(5));
            return;
        }
        fertig += status.len();
        let offen = bib.anzahl_offene_vorschauen().unwrap_or(0) as usize;
        melden(Fortschritt {
            fertig,
            gesamt: fertig + offen,
            neu: status.into_iter().map(|(id, v)| NeuerStatus { id, v }).collect(),
        });
    }
}

/// 1 = fertig, 2 = nicht möglich
fn eine_vorschau(bib: &Bibliothek, f: &FotoDatei) -> u8 {
    let ziel = bib.vorschau_pfad(&f.sha256);
    if ziel.exists() {
        return 1;
    }
    // Bearbeitete Fotos: Vorschau mit Bearbeitung
    let ergebnis = match bib.bearbeitung(f.id) {
        Ok(Some(b)) => bib.vorschau_neu(f, Some(&b)),
        _ => erzeugen(&f.datei, f.format, f.ausrichtung, &ziel),
    };
    match ergebnis {
        Ok(()) => 1,
        Err(e) => {
            protokoll::schreiben(&format!("Vorschau für Foto {} nicht möglich: {e}", f.id));
            2
        }
    }
}
