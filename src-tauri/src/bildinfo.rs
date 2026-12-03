//! Bilder erkennen und Eckdaten lesen: Format (am Inhalt, nicht an der Endung),
//! Größe, Aufnahmedatum und Ausrichtung aus den Kameradaten (EXIF).
//!
//! Neue Formate (z. B. HEIC) kommen später hier hinzu: `Format` erweitern,
//! Erkennung in `Format::erkennen`, Dekodierung in `vorschau::dekodieren`.

use chrono::{DateTime, Local, NaiveDateTime};
use std::fs::File;
use std::io::Read;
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
    /// Alle übrigen Kameradaten (Kamera, Objektiv, Belichtung, XMP …)
    pub meta: crate::metadaten::Gelesen,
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

    let meta = crate::metadaten::lesen(pfad);
    // GIF hat keine Kameradaten zur Ausrichtung
    let ausrichtung = if format == Format::Gif { 1 } else { meta.ausrichtung };
    let aufnahme = meta.aufnahme;
    let (breite, hoehe) = if (5..=8).contains(&ausrichtung) { (h, b) } else { (b, h) };

    Ok(BildInfo { format, breite, hoehe, ausrichtung, aufnahme, meta })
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

}
