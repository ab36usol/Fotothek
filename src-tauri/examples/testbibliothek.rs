//! Entwickler-Werkzeug: erzeugt eine Test-Bibliothek mit vielen künstlichen Fotos.
//!
//!   cargo run --release --example testbibliothek -- <bibliotheksordner> <anzahl>
//!
//! Danach die App mit dieser Bibliothek starten (nur Entwicklerversion):
//!   $env:FOTOTHEK_BIBLIOTHEK = "<bibliotheksordner>"; npm run tauri dev

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen;
use image::{ImageBuffer, Rgb};
use std::io::Cursor;
use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ziel = PathBuf::from(args.get(1).expect("Bibliotheksordner fehlt"));
    let anzahl: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(500);

    let quelle = tempfile::tempdir().unwrap();
    println!("Erzeuge {anzahl} Testfotos …");
    let start = Instant::now();
    for i in 0..anzahl {
        // Über ~12 Jahre verteilt, mehrere Fotos pro Tag
        let tag = (i as u64 * 7919) % (365 * 12);
        let jahr = 2014 + (tag / 365) as u32;
        let monat = 1 + ((tag % 365) / 31).min(11) as u32;
        let t = 1 + ((tag % 365) % 28) as u32;
        let std = 8 + (i % 12);
        let datum = format!("{jahr:04}:{monat:02}:{t:02} {std:02}:{:02}:00", i % 60);
        let (b, h) = if i % 5 == 0 { (360, 480) } else { (480, 360) };
        let daten = jpeg_mit_datum(b, h, i, &datum);
        std::fs::write(quelle.path().join(format!("foto-{i:06}.jpg")), daten).unwrap();
    }
    println!("  fertig in {:.1?}", start.elapsed());

    let bib = Bibliothek::oeffnen(&ziel).unwrap();
    println!("Füge hinzu …");
    let start = Instant::now();
    let z = hinzufuegen(&bib, &[quelle.path().to_path_buf()], |_, _, _| {}, || {});
    println!("  {z:?} in {:.1?}", start.elapsed());
}

fn jpeg_mit_datum(b: u32, h: u32, saat: u32, datum: &str) -> Vec<u8> {
    let farbe = [(saat * 37 % 200) as u8 + 30, (saat * 91 % 200) as u8 + 30, (saat * 53 % 200) as u8 + 30];
    let bild: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(b, h, |x, y| {
        let himmel = y < h / 2;
        let kreis = { let dx = x as i32 - (b as i32 * 2 / 3); let dy = y as i32 - (h as i32 / 4); dx * dx + dy * dy < 1600 };
        if kreis {
            Rgb([255, 200, 40])
        } else if himmel {
            Rgb([farbe[0] / 2 + 100, farbe[1] / 2 + 120, 230])
        } else {
            Rgb([farbe[0] / 3, farbe[1], farbe[2] / 3 + (x % 40) as u8])
        }
    });
    let mut roh = Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut roh, 80).encode_image(&bild).unwrap();
    let roh = roh.into_inner();

    // EXIF mit Aufnahmedatum einfügen
    let mut t = Vec::new();
    t.extend_from_slice(b"II\x2A\x00\x08\x00\x00\x00");
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&0x8769u16.to_le_bytes());
    t.extend_from_slice(&4u16.to_le_bytes());
    t.extend_from_slice(&1u32.to_le_bytes());
    t.extend_from_slice(&26u32.to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    t.extend_from_slice(&1u16.to_le_bytes());
    t.extend_from_slice(&0x9003u16.to_le_bytes());
    t.extend_from_slice(&2u16.to_le_bytes());
    t.extend_from_slice(&20u32.to_le_bytes());
    t.extend_from_slice(&44u32.to_le_bytes());
    t.extend_from_slice(&0u32.to_le_bytes());
    t.extend_from_slice(datum.as_bytes());
    t.push(0);
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&((8 + t.len()) as u16).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(&t);
    out.extend_from_slice(&roh[2..]);
    out
}
