//! Hilfsfunktionen für Tests: Testbilder selbst erzeugen.
#![allow(dead_code)]

use image::{ImageBuffer, Rgb, Rgba};
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Ein Bild mit Farbverlauf; `saat` macht den Inhalt einzigartig.
fn muster(b: u32, h: u32, saat: u8) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
    ImageBuffer::from_fn(b, h, |x, y| {
        Rgb([(x * 7) as u8 ^ saat, (y * 5) as u8, saat.wrapping_mul(31).wrapping_add((x + y) as u8)])
    })
}

pub fn jpeg(b: u32, h: u32, saat: u8) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(&muster(b, h, saat)).unwrap();
    out.into_inner()
}

/// JPEG mit Kameradaten (EXIF): Ausrichtung und Aufnahmedatum „JJJJ:MM:TT HH:MM:SS“.
pub fn jpeg_mit_exif(b: u32, h: u32, saat: u8, ausrichtung: u16, datum: &str) -> Vec<u8> {
    let roh = jpeg(b, h, saat);
    assert_eq!(&roh[0..2], &[0xFF, 0xD8]);
    let tiff = exif_tiff(ausrichtung, datum);
    let laenge = (2 + 6 + tiff.len()) as u16;
    let mut out = Vec::with_capacity(roh.len() + tiff.len() + 10);
    out.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xE1]);
    out.extend_from_slice(&laenge.to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(&tiff);
    out.extend_from_slice(&roh[2..]);
    out
}

/// Minimaler EXIF-Block (TIFF, little endian): IFD0 mit Orientation + Verweis auf Exif-IFD mit DateTimeOriginal.
fn exif_tiff(ausrichtung: u16, datum: &str) -> Vec<u8> {
    assert_eq!(datum.len(), 19);
    let mut t = Vec::new();
    t.extend_from_slice(b"II\x2A\x00");
    t.extend_from_slice(&8u32.to_le_bytes());
    // IFD0 bei 8: 2 Einträge
    t.extend_from_slice(&2u16.to_le_bytes());
    // Orientation (0x0112), SHORT, 1
    t.extend_from_slice(&0x0112u16.to_le_bytes());
    t.extend_from_slice(&3u16.to_le_bytes());
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(&ausrichtung.to_le_bytes());
    t.extend_from_slice(&[0, 0]);
    // ExifIFDPointer (0x8769), LONG, 1 → 38
    t.extend_from_slice(&0x8769u16.to_le_bytes());
    t.extend_from_slice(&4u16.to_le_bytes());
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(&38u32.to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes()); // kein weiteres IFD
    assert_eq!(t.len(), 38);
    // Exif-IFD bei 38: 1 Eintrag
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&0x9003u16.to_le_bytes()); // DateTimeOriginal
    t.extend_from_slice(&2u16.to_le_bytes()); // ASCII
    t.extend_from_slice(&20u32.to_le_bytes());
    t.extend_from_slice(&56u32.to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(t.len(), 56);
    t.extend_from_slice(datum.as_bytes());
    t.push(0);
    t
}

/// Wert eines EXIF-Felds für den Test-Generator.
pub enum W {
    A(&'static str),
    S(u16),
    B(u8),
    R(Vec<(u32, u32)>),
    SR(i32, i32),
}

impl W {
    fn typ_anzahl_daten(&self) -> (u16, u32, Vec<u8>) {
        match self {
            W::A(s) => {
                let mut d = s.as_bytes().to_vec();
                d.push(0);
                (2, d.len() as u32, d)
            }
            W::S(v) => (3, 1, v.to_le_bytes().to_vec()),
            W::B(v) => (1, 1, vec![*v]),
            W::R(v) => (5, v.len() as u32, v.iter().flat_map(|(z, n)| [z.to_le_bytes(), n.to_le_bytes()].concat()).collect()),
            W::SR(z, n) => (10, 1, [z.to_le_bytes(), n.to_le_bytes()].concat()),
        }
    }
}

/// Baut einen vollständigen EXIF-Block (TIFF, little endian) mit IFD0, Exif-IFD und GPS-IFD.
pub fn exif_bauen(ifd0: Vec<(u16, W)>, exif: Vec<(u16, W)>, gps: Vec<(u16, W)>) -> Vec<u8> {
    fn groesse(eintraege: usize, werte: &[(u16, W)]) -> usize {
        let daten: usize = werte
            .iter()
            .map(|(_, w)| {
                let l = w.typ_anzahl_daten().2.len();
                if l > 4 { l + (l & 1) } else { 0 }
            })
            .sum();
        2 + 12 * eintraege + 4 + daten
    }
    fn schreiben(start: usize, mut werte: Vec<(u16, W)>, zeiger: Vec<(u16, u32)>) -> Vec<u8> {
        let mut alle: Vec<(u16, u16, u32, Vec<u8>)> =
            werte.drain(..).map(|(t, w)| { let (ty, n, d) = w.typ_anzahl_daten(); (t, ty, n, d) }).collect();
        for (t, z) in zeiger {
            alle.push((t, 4, 1, z.to_le_bytes().to_vec()));
        }
        alle.sort_by_key(|e| e.0);
        let mut kopf = Vec::new();
        let mut daten = Vec::new();
        let daten_start = start + 2 + 12 * alle.len() + 4;
        kopf.extend_from_slice(&(alle.len() as u16).to_le_bytes());
        for (t, ty, n, d) in alle {
            kopf.extend_from_slice(&t.to_le_bytes());
            kopf.extend_from_slice(&ty.to_le_bytes());
            kopf.extend_from_slice(&n.to_le_bytes());
            if d.len() <= 4 {
                let mut feld = d.clone();
                feld.resize(4, 0);
                kopf.extend_from_slice(&feld);
            } else {
                kopf.extend_from_slice(&((daten_start + daten.len()) as u32).to_le_bytes());
                daten.extend_from_slice(&d);
                if daten.len() & 1 == 1 {
                    daten.push(0);
                }
            }
        }
        kopf.extend_from_slice(&0u32.to_le_bytes());
        kopf.extend_from_slice(&daten);
        kopf
    }
    let n0 = ifd0.len() + usize::from(!exif.is_empty()) + usize::from(!gps.is_empty());
    let g0 = groesse(n0, &ifd0);
    let exif_start = 8 + g0;
    let g_exif = if exif.is_empty() { 0 } else { groesse(exif.len(), &exif) };
    let gps_start = exif_start + g_exif;

    let mut zeiger = Vec::new();
    if !exif.is_empty() {
        zeiger.push((0x8769, exif_start as u32));
    }
    if !gps.is_empty() {
        zeiger.push((0x8825, gps_start as u32));
    }
    let mut t = b"II\x2A\x00\x08\x00\x00\x00".to_vec();
    t.extend(schreiben(8, ifd0, zeiger));
    if !exif.is_empty() {
        t.extend(schreiben(exif_start, exif, vec![]));
    }
    if !gps.is_empty() {
        t.extend(schreiben(gps_start, gps, vec![]));
    }
    t
}

/// JPEG mit beliebigem EXIF-Block und optionalem XMP-Paket.
pub fn jpeg_mit_metadaten(b: u32, h: u32, saat: u8, tiff: &[u8], xmp: Option<&str>) -> Vec<u8> {
    let roh = jpeg(b, h, saat);
    let mut out = vec![0xFF, 0xD8];
    out.extend_from_slice(&[0xFF, 0xE1]);
    out.extend_from_slice(&((2 + 6 + tiff.len()) as u16).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(tiff);
    if let Some(x) = xmp {
        let ns = b"http://ns.adobe.com/xap/1.0/\0";
        out.extend_from_slice(&[0xFF, 0xE1]);
        out.extend_from_slice(&((2 + ns.len() + x.len()) as u16).to_be_bytes());
        out.extend_from_slice(ns);
        out.extend_from_slice(x.as_bytes());
    }
    out.extend_from_slice(&roh[2..]);
    out
}

pub fn png(b: u32, h: u32, saat: u8) -> Vec<u8> {
    let bild: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_fn(b, h, |x, y| Rgba([x as u8 ^ saat, y as u8, saat, if x < b / 2 { 255 } else { 0 }]));
    let mut out = Cursor::new(Vec::new());
    bild.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

pub fn webp(b: u32, h: u32, saat: u8) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(muster(b, h, saat)).write_to(&mut out, image::ImageFormat::WebP).unwrap();
    out.into_inner()
}

pub fn gif(b: u32, h: u32, saat: u8) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(muster(b, h, saat)).write_to(&mut out, image::ImageFormat::Gif).unwrap();
    out.into_inner()
}

pub fn schreiben(ordner: &Path, name: &str, daten: &[u8]) -> PathBuf {
    let p = ordner.join(name);
    if let Some(o) = p.parent() {
        std::fs::create_dir_all(o).unwrap();
    }
    std::fs::write(&p, daten).unwrap();
    p
}

/// Alle Dateien unterhalb von `ordner` (rekursiv), ohne Datenbank-Dateien.
pub fn dateien_in(ordner: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(ordner)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .collect()
}
