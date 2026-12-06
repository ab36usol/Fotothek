//! Bilder erkennen und Eckdaten lesen: Format (am Inhalt, nicht an der Endung),
//! Größe, Aufnahmedatum und Ausrichtung aus den Kameradaten (EXIF).
//!
//! Neue Formate kommen hier hinzu: `Format` erweitern, Erkennung in `Format::erkennen`,
//! Dekodierung in `vorschau::dekodieren`. iPhone-Fotos (HEIC) entschlüsselt Windows (`wic`), ihren Aufbau liest `heif`.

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
    /// iPhone-Foto (HEIF mit HEVC)
    Heic,
    /// Video im QuickTime-Format (iPhone, viele Kameras)
    Mov,
    /// Video im MP4-Format (Android-Handys, Kameras)
    Mp4,
}

impl Format {
    pub fn endung(self) -> &'static str {
        match self {
            Format::Jpeg => "jpg",
            Format::Png => "png",
            Format::Webp => "webp",
            Format::Gif => "gif",
            Format::Heic => "heic",
            Format::Mov => "mov",
            Format::Mp4 => "mp4",
        }
    }

    pub fn ist_video(self) -> bool {
        matches!(self, Format::Mov | Format::Mp4)
    }

    pub fn mime(self) -> &'static str {
        match self {
            Format::Jpeg => "image/jpeg",
            Format::Png => "image/png",
            Format::Webp => "image/webp",
            Format::Gif => "image/gif",
            Format::Heic => "image/heic",
            // MOV und MP4 sind fast gleich aufgebaut; als „mp4“ spielt die Oberfläche beide ab
            Format::Mov | Format::Mp4 => "video/mp4",
        }
    }

    pub fn aus_endung(endung: &str) -> Option<Format> {
        match endung {
            "jpg" => Some(Format::Jpeg),
            "png" => Some(Format::Png),
            "webp" => Some(Format::Webp),
            "gif" => Some(Format::Gif),
            "heic" => Some(Format::Heic),
            "mov" => Some(Format::Mov),
            "mp4" => Some(Format::Mp4),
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
        } else if crate::heif::ist_heic(kopf) {
            Some(Format::Heic)
        } else {
            video_erkennen(kopf)
        }
    }
}

/// Video am Kopf erkennen: „ftyp“ mit Marke (qt = QuickTime, sonst MP4-Familie) oder ältere QuickTime-Dateien ohne „ftyp“
fn video_erkennen(kopf: &[u8]) -> Option<Format> {
    let typ = kopf.get(4..8)?;
    if typ == b"ftyp" {
        let marke = kopf.get(8..12)?;
        if marke == b"qt  " {
            return Some(Format::Mov);
        }
        const MP4: &[&[u8; 4]] = &[
            b"isom", b"iso2", b"iso4", b"iso5", b"iso6", b"mp41", b"mp42", b"M4V ", b"M4VH", b"M4VP", b"avc1", b"MSNV",
            b"3gp4", b"3gp5", b"3gp6", b"3g2a", b"XAVC", b"mmp4", b"dash",
        ];
        return MP4.iter().any(|m| *m == marke).then_some(Format::Mp4);
    }
    // Sehr alte QuickTime-Dateien beginnen direkt mit diesen Teilen
    (typ == b"moov" || typ == b"wide" || typ == b"mdat").then_some(Format::Mov)
}

/// Dateiendungen, die wir öffnen können (Fotos und Videos).
pub const UNTERSTUETZTE_ENDUNGEN: &[&str] =
    &["jpg", "jpeg", "jpe", "jfif", "png", "webp", "gif", "heic", "heif", "hif", "mov", "mp4", "m4v"];

/// Davon die Videos
pub const VIDEO_ENDUNGEN: &[&str] = &["mov", "mp4", "m4v"];

/// Bildformate, die wir (noch) nicht öffnen können – werden beim Ordner-Hinzufügen
/// gezählt, damit der Nutzer einen Hinweis bekommt. Alles andere (Texte, Videos …) wird still übersprungen.
pub const BEKANNTE_ANDERE_BILDFORMATE: &[&str] = &[
    "avif", "tif", "tiff", "bmp", "dng", "cr2", "cr3", "nef", "arw", "orf", "rw2", "raf", "srw", "pef",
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
    /// Nur bei Videos: Länge in Millisekunden
    pub dauer_ms: Option<u64>,
    /// Nur bei Videos: kurzer Film zu einem iPhone-Live-Foto
    pub live_foto: bool,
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

    if format.ist_video() {
        let v = crate::video::lesen(pfad).map_err(BildFehler::Beschaedigt)?;
        return Ok(BildInfo {
            format,
            breite: v.breite,
            hoehe: v.hoehe,
            ausrichtung: v.ausrichtung(),
            aufnahme: v.aufnahme,
            meta: v.gelesen(),
            dauer_ms: Some(v.dauer_ms),
            live_foto: v.ist_live_foto(),
        });
    }

    let meta = crate::metadaten::lesen(pfad);
    let aufnahme = meta.aufnahme;

    if format == Format::Heic {
        // Größe aus dem Aufbau der Datei; Drehen steckt dort (nicht in den Kameradaten) und
        // wird schon beim Entschlüsseln angewendet → Ausrichtung immer „normal“
        let a = crate::heif::aufbau(pfad).map_err(BildFehler::Beschaedigt)?;
        let (breite, hoehe) = a.angezeigt();
        return Ok(BildInfo { format, breite, hoehe, ausrichtung: 1, aufnahme, meta, dauer_ms: None, live_foto: false });
    }

    let leser = image::ImageReader::open(pfad)
        .map_err(BildFehler::NichtLesbar)?
        .with_guessed_format()
        .map_err(BildFehler::NichtLesbar)?;
    let (b, h) = leser.into_dimensions().map_err(|e| BildFehler::Beschaedigt(e.to_string()))?;
    if b == 0 || h == 0 {
        return Err(BildFehler::Beschaedigt("Größe 0".into()));
    }

    // GIF hat keine Kameradaten zur Ausrichtung
    let ausrichtung = if format == Format::Gif { 1 } else { meta.ausrichtung };
    let (breite, hoehe) = if (5..=8).contains(&ausrichtung) { (h, b) } else { (b, h) };

    Ok(BildInfo { format, breite, hoehe, ausrichtung, aufnahme, meta, dauer_ms: None, live_foto: false })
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
        assert_eq!(Format::erkennen(b"\0\0\0\x24ftypheic\0\0\0\0mif1MiHEMiPrmiafMiHBheic"), Some(Format::Heic));
        assert_eq!(Format::erkennen(b"\0\0\0\x18ftypqt  \0\0\0\0qt  "), Some(Format::Mov));
        assert_eq!(Format::erkennen(b"\0\0\0\x18ftypmp42\0\0\0\0isommp42"), Some(Format::Mp4));
        assert_eq!(Format::erkennen(b"\0\0\0\x1cftypavif\0\0\0\0avifmif1"), None);
        assert_eq!(Format::erkennen(b"\0\0\0\x08wide\0\0\0\0mdat"), Some(Format::Mov));
        assert_eq!(Format::erkennen(b"Hallo Welt"), None);
        assert_eq!(Format::erkennen(b""), None);
    }

}
