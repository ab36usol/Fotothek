//! Bilder erkennen und Eckdaten lesen: Format (am Inhalt, nicht an der Endung),
//! Größe, Aufnahmedatum und Ausrichtung aus den Kameradaten (EXIF).
//!
//! Neue Formate (z. B. HEIC) kommen später hier hinzu: `Format` erweitern,
//! Erkennung in `Format::erkennen`, Dekodierung in `vorschau::dekodieren`.

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
    Webp,
    Gif,
}

impl Format {
    pub fn endung(self) -> &'static str {
        match self {
            Format::Jpeg => "jpg",
            Format::Png => "png",
            Format::Webp => "webp",
            Format::Gif => "gif",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Format::Jpeg => "image/jpeg",
            Format::Png => "image/png",
            Format::Webp => "image/webp",
            Format::Gif => "image/gif",
        }
    }

    pub fn aus_endung(endung: &str) -> Option<Format> {
        match endung {
            "jpg" => Some(Format::Jpeg),
            "png" => Some(Format::Png),
            "webp" => Some(Format::Webp),
            "gif" => Some(Format::Gif),
            _ => None,
        }
    }

    /// Erkennt das Format an den ersten Bytes der Datei.
    pub fn erkennen(kopf: &[u8]) -> Option<Format> {
        if kopf.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Format::Jpeg)
        } else if kopf.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
            Some(Format::Png)
        } else if kopf.starts_with(b"GIF87a") || kopf.starts_with(b"GIF89a") {
            Some(Format::Gif)
        } else if kopf.len() >= 12 && &kopf[0..4] == b"RIFF" && &kopf[8..12] == b"WEBP" {
            Some(Format::Webp)
        } else {
            None
        }
    }
}

/// Dateiendungen, die wir öffnen können.
pub const UNTERSTUETZTE_ENDUNGEN: &[&str] = &["jpg", "jpeg", "jpe", "jfif", "png", "webp", "gif"];

/// Bildformate, die wir (noch) nicht öffnen können – werden beim Ordner-Hinzufügen
/// gezählt, damit der Nutzer einen Hinweis bekommt. Alles andere (Texte, Videos …) wird still übersprungen.
pub const BEKANNTE_ANDERE_BILDFORMATE: &[&str] = &[
    "heic", "heif", "avif", "tif", "tiff", "bmp", "dng", "cr2", "cr3", "nef", "arw", "orf", "rw2", "raf", "srw", "pef",
];

pub fn endung_klein(pfad: &Path) -> String {
    pfad.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

#[derive(Debug, Clone)]
pub struct BildInfo {
    pub format: Format,
    /// Breite/Höhe wie angezeigt (Ausrichtung schon berücksichtigt)
    pub breite: u32,
    pub hoehe: u32,
    /// EXIF-Ausrichtung 1–8 (1 = normal)
    pub ausrichtung: u16,
    /// Aufnahmezeitpunkt aus den Kameradaten, falls vorhanden und plausibel
    pub aufnahme: Option<NaiveDateTime>,
}

#[derive(Debug)]
pub enum BildFehler {
    /// Datei konnte nicht gelesen werden (z. B. USB-Stick abgezogen)
    NichtLesbar(std::io::Error),
    /// Kein unterstütztes Bildformat
    NichtUnterstuetzt,
    /// Sieht aus wie ein Bild, lässt sich aber nicht öffnen
    Beschaedigt(String),
}

pub fn kopf_lesen(pfad: &Path) -> std::io::Result<Vec<u8>> {
    let mut f = File::open(pfad)?;
    let mut puffer = vec![0u8; 32];
    let mut n = 0;
    while n < puffer.len() {
        let k = f.read(&mut puffer[n..])?;
        if k == 0 {
            break;
        }
        n += k;
    }
    puffer.truncate(n);
    Ok(puffer)
}

/// Liest Format, Abmessungen, Ausrichtung und Aufnahmedatum.
pub fn lesen(pfad: &Path) -> Result<BildInfo, BildFehler> {
    let kopf = kopf_lesen(pfad).map_err(BildFehler::NichtLesbar)?;
    let format = Format::erkennen(&kopf).ok_or(BildFehler::NichtUnterstuetzt)?;

    let leser = image::ImageReader::open(pfad)
        .map_err(BildFehler::NichtLesbar)?
        .with_guessed_format()
        .map_err(BildFehler::NichtLesbar)?;
    let (b, h) = leser.into_dimensions().map_err(|e| BildFehler::Beschaedigt(e.to_string()))?;
    if b == 0 || h == 0 {
        return Err(BildFehler::Beschaedigt("Größe 0".into()));
    }

    let (ausrichtung, aufnahme) = match format {
        Format::Gif => (1, None),
        _ => exif_lesen(pfad),
    };
    let (breite, hoehe) = if (5..=8).contains(&ausrichtung) { (h, b) } else { (b, h) };

    Ok(BildInfo { format, breite, hoehe, ausrichtung, aufnahme })
}

fn exif_lesen(pfad: &Path) -> (u16, Option<NaiveDateTime>) {
    let Ok(datei) = File::open(pfad) else { return (1, None) };
    let mut r = BufReader::new(datei);
    let Ok(exif) = exif::Reader::new().read_from_container(&mut r) else { return (1, None) };

    let ausrichtung = exif
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .and_then(|f| f.value.get_uint(0))
        .filter(|v| (1..=8).contains(v))
        .unwrap_or(1) as u16;

    let aufnahme = [exif::Tag::DateTimeOriginal, exif::Tag::DateTimeDigitized, exif::Tag::DateTime]
        .iter()
        .find_map(|tag| {
            let feld = exif.get_field(*tag, exif::In::PRIMARY)?;
            match &feld.value {
                exif::Value::Ascii(v) if !v.is_empty() => exif_datum(&v[0]),
                _ => None,
            }
        });

    (ausrichtung, aufnahme)
}

fn exif_datum(roh: &[u8]) -> Option<NaiveDateTime> {
    let d = exif::DateTime::from_ascii(roh).ok()?;
    if !(1900..=2200).contains(&d.year) {
        return None;
    }
    NaiveDate::from_ymd_opt(d.year as i32, d.month as u32, d.day as u32)?
        .and_hms_opt(d.hour as u32, d.minute as u32, d.second.min(59) as u32)
}

/// Änderungsdatum der Datei als Ortszeit (Ersatz, wenn keine Kameradaten vorhanden sind).
pub fn datei_zeit(pfad: &Path) -> NaiveDateTime {
    std::fs::metadata(pfad)
        .and_then(|m| m.modified())
        .map(|t| DateTime::<Local>::from(t).naive_local())
        .unwrap_or_else(|_| Local::now().naive_local())
}

pub fn zeit_text(z: &NaiveDateTime) -> String {
    z.format("%Y-%m-%dT%H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formate_werden_am_inhalt_erkannt() {
        assert_eq!(Format::erkennen(&[0xFF, 0xD8, 0xFF, 0xE0]), Some(Format::Jpeg));
        assert_eq!(Format::erkennen(b"\x89PNG\r\n\x1a\nxxxx"), Some(Format::Png));
        assert_eq!(Format::erkennen(b"GIF89a...."), Some(Format::Gif));
        assert_eq!(Format::erkennen(b"RIFF\0\0\0\0WEBPVP8 "), Some(Format::Webp));
        assert_eq!(Format::erkennen(b"Hallo Welt"), None);
        assert_eq!(Format::erkennen(b""), None);
    }

    #[test]
    fn exif_datum_wird_gelesen_und_unsinn_verworfen() {
        assert_eq!(
            exif_datum(b"2024:07:14 10:22:01").map(|d| zeit_text(&d)),
            Some("2024-07-14T10:22:01".into())
        );
        assert_eq!(exif_datum(b"0000:00:00 00:00:00"), None);
        assert_eq!(exif_datum(b"kaputt"), None);
    }
}
