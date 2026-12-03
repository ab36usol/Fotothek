//! Entwickler-Werkzeug: fügt einer Bibliothek einige Demo-Fotos mit vollständigen Kameradaten hinzu.
//!
//!   cargo run --example demofotos -- <bibliotheksordner>

#[path = "../tests/gemeinsam/mod.rs"]
mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen;
use gemeinsam::*;
use image::{ImageBuffer, Rgb};
use std::io::Cursor;
use std::path::PathBuf;

fn landschaft(b: u32, h: u32, saat: u32) -> Vec<u8> {
    let bild: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(b, h, |x, y| {
        let t = y as f32 / h as f32;
        if t < 0.55 {
            // Himmel mit Verlauf
            Rgb([(40.0 + 180.0 * t) as u8, (90.0 + 120.0 * t) as u8, (200.0 - 40.0 * t) as u8])
        } else {
            let welle = ((x as f32 / 37.0 + saat as f32).sin() * 20.0) as i32;
            let g = (90 + welle + ((y * 3) % 40) as i32).clamp(0, 255) as u8;
            Rgb([20 + (saat * 13 % 40) as u8, g, 30])
        }
    });
    let mut out = Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88).encode_image(&bild).unwrap();
    out.into_inner()
}

fn mit_metadaten(roh: Vec<u8>, tiff: &[u8], xmp: Option<&str>) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&((8 + tiff.len()) as u16).to_be_bytes());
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

fn main() {
    let ziel = PathBuf::from(std::env::args().nth(1).expect("Bibliotheksordner fehlt"));
    let quelle = tempfile::tempdir().unwrap();

    let fotos = [
        ("Canon", "Canon EOS R6", "RF24-105mm F4 L IS USM", (40u32, 10u32), (1u32, 250u32), 400u16, 50u32, 50u16, "2026:11:30 07:45:10", 5, "Alpen, Sonnenaufgang", "Morgenstimmung am Eibsee"),
        ("NIKON CORPORATION", "NIKON Z 6_2", "NIKKOR Z 70-200mm f/2.8 VR S", (28, 10), (1, 1000), 800, 200, 200, "2026:11:29 15:20:44", 4, "Wildtiere, Reh", "Reh am Waldrand"),
        ("FUJIFILM", "X-T5", "XF16-55mmF2.8 R LM WR", (80, 10), (1, 60), 160, 23, 35, "2026:11:28 12:02:00", 3, "Stadt, Architektur", "Altstadt"),
    ];
    for (i, (make, model, lens, f, t, iso, fl, fl35, datum, sterne, worte, titel)) in fotos.iter().enumerate() {
        let tiff = exif_bauen(
            vec![
                (0x010F, W::A(*make)),
                (0x0110, W::A(*model)),
                (0x0112, W::S(1)),
                (0x0131, W::A("Adobe Lightroom Classic 14.1")),
                (0x013B, W::A("Erika Muster")),
                (0x8298, W::A("© Erika Muster")),
            ],
            vec![
                (0x829A, W::R(vec![*t])),
                (0x829D, W::R(vec![*f])),
                (0x8822, W::S(3)),
                (0x8827, W::S(*iso)),
                (0x9003, W::A(*datum)),
                (0x9011, W::A("+01:00")),
                (0x9204, W::SR(-1, 3)),
                (0x9207, W::S(5)),
                (0x9209, W::S(16)),
                (0x920A, W::R(vec![(*fl, 1)])),
                (0xA405, W::S(*fl35)),
                (0xA403, W::S(0)),
                (0xA001, W::S(1)),
                (0xA431, W::A("2049123")),
                (0xA434, W::A(*lens)),
            ],
            vec![
                (0x0001, W::A("N")),
                (0x0002, W::R(vec![(47, 1), (27, 1), (3600, 100)])),
                (0x0003, W::A("E")),
                (0x0004, W::R(vec![(10, 1), (56, 1), (1200, 100)])),
                (0x0005, W::B(0)),
                (0x0006, W::R(vec![(973, 1)])),
            ],
        );
        let liste: String = worte.split(", ").map(|w| format!("<rdf:li>{w}</rdf:li>")).collect();
        let xmp = format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description xmp:Rating="{sterne}" xmp:Label="Grün"><dc:subject><rdf:Bag>{liste}</rdf:Bag></dc:subject><dc:title><rdf:Alt><rdf:li xml:lang="x-default">{titel}</rdf:li></rdf:Alt></dc:title></rdf:Description></rdf:RDF></x:xmpmeta>"#
        );
        let daten = mit_metadaten(landschaft(1800, 1200, i as u32), &tiff, Some(&xmp));
        std::fs::write(quelle.path().join(format!("demo-{i}.jpg")), daten).unwrap();
    }
    let _ = jpeg_mit_metadaten; // aus gemeinsam, hier nicht gebraucht

    let bib = Bibliothek::oeffnen(&ziel).unwrap();
    let z = hinzufuegen(&bib, &[quelle.path().to_path_buf()], |_, _, _| {}, || {});
    println!("{z:?}");
}
