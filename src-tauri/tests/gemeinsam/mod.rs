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
