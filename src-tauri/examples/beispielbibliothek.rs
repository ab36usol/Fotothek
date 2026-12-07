//! Entwickler-Werkzeug: legt eine ansehnliche Beispiel-Bibliothek an – für Bildschirmfotos der Anleitung.
//! Die „Fotos“ sind gemalte Szenen (Strand, Berge, Garten …) mit Aufnahmedatum und Kameradaten.
//! Ordner werden wie bei „Ordner hinzufügen“ zu Alben (mit Unteralben).
//!
//!   cargo run --example beispielbibliothek -- <bibliotheksordner>

#[path = "../tests/gemeinsam/mod.rs"]
mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_dateien;
use fotothek_lib::ordner::{einsortieren, OrdnerAlben, OrdnerZiel};
use gemeinsam::*;
use image::{ImageBuffer, Rgb, RgbImage};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
enum Szene {
    Strand,
    Abend,
    Hafen,
    Berge,
    Garten,
    Winter,
    Fest,
    Stadt,
}

/// Einfacher Zufall (reproduzierbar)
struct Zufall(u64);
impl Zufall {
    fn zahl(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f32) / (u32::MAX >> 1) as f32
    }
    fn von(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.zahl()
    }
}

fn misch(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn px(c: [f32; 3]) -> Rgb<u8> {
    Rgb([c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8])
}

/// Bergkette: Höhe (0 = oben, 1 = unten) an Stelle x
fn kette(x: f32, gipfel: &[(f32, f32, f32)]) -> f32 {
    gipfel.iter().map(|&(gx, gy, steil)| gy + (x - gx).abs() * steil).fold(1.0, f32::min)
}

fn malen(szene: Szene, b: u32, h: u32, z: &mut Zufall) -> RgbImage {
    let (bf, hf) = (b as f32, h as f32);
    match szene {
        Szene::Strand | Szene::Abend => {
            let abend = matches!(szene, Szene::Abend);
            let horizont = z.von(0.48, 0.6);
            let strand = z.von(0.75, 0.85);
            let sonne = (z.von(0.2, 0.8), if abend { horizont - 0.06 } else { z.von(0.12, 0.25) }, z.von(0.05, 0.08));
            let welle = z.von(15.0, 30.0);
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                let d = ((u - sonne.0) * bf / hf).hypot(v - sonne.1);
                if v < horizont {
                    let himmel = if abend {
                        misch([70.0, 40.0, 110.0], [250.0, 150.0, 70.0], v / horizont)
                    } else {
                        misch([60.0, 130.0, 220.0], [170.0, 215.0, 245.0], v / horizont)
                    };
                    if d < sonne.2 {
                        return px(if abend { [255.0, 210.0, 120.0] } else { [255.0, 245.0, 190.0] });
                    }
                    px(misch(himmel, [255.0, 240.0, 200.0], (0.25 - d).max(0.0) * 1.5))
                } else if v < strand + ((u * welle).sin() * 0.01) {
                    let glanz = ((u * 90.0 + v * 400.0).sin() * 0.5 + 0.5) * 18.0;
                    let meer = if abend { [60.0, 50.0, 100.0] } else { [30.0, 100.0, 160.0] };
                    let c = misch(meer, [20.0, 60.0, 110.0], (v - horizont) * 2.0);
                    px([c[0] + glanz, c[1] + glanz, c[2] + glanz])
                } else {
                    let korn = ((x * 7919 + y * 104729) % 23) as f32;
                    px(misch([235.0, 215.0, 170.0], [200.0, 175.0, 130.0], (v - strand) * 3.0).map(|c| c - korn))
                }
            })
        }
        Szene::Hafen => {
            let horizont = z.von(0.45, 0.55);
            let boote: Vec<(f32, f32, f32, [f32; 3])> = (0..z.von(3.0, 6.0) as usize)
                .map(|_| {
                    let farbe = [z.von(150.0, 250.0), z.von(40.0, 200.0), z.von(40.0, 120.0)];
                    (z.von(0.05, 0.95), z.von(horizont + 0.12, 0.85), z.von(0.04, 0.08), farbe)
                })
                .collect();
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                for &(bx, by, g, farbe) in &boote {
                    let rel = (u - bx) * bf / hf;
                    // Rumpf
                    if v > by && v < by + g * 0.5 && rel.abs() < g * 1.3 - (v - by) * 1.2 {
                        return px(farbe);
                    }
                    // Segel
                    if v < by && v > by - g * 2.5 && rel > 0.0 && rel < (v - (by - g * 2.5)) * 0.45 {
                        return px([245.0, 245.0, 240.0]);
                    }
                    if v < by && v > by - g * 2.6 && rel.abs() < 0.003 {
                        return px([80.0, 60.0, 40.0]);
                    }
                }
                if v < horizont {
                    px(misch([110.0, 160.0, 220.0], [210.0, 225.0, 240.0], v / horizont))
                } else {
                    let glanz = ((u * 60.0 + v * 300.0).sin() * 0.5 + 0.5) * 20.0;
                    let c = misch([40.0, 110.0, 150.0], [20.0, 70.0, 100.0], (v - horizont) * 2.0);
                    px([c[0] + glanz, c[1] + glanz, c[2] + glanz])
                }
            })
        }
        Szene::Berge => {
            let hinten: Vec<_> = (0..4).map(|_| (z.von(0.0, 1.0), z.von(0.15, 0.35), z.von(0.8, 1.4))).collect();
            let vorne: Vec<_> = (0..3).map(|_| (z.von(0.0, 1.0), z.von(0.4, 0.55), z.von(0.5, 0.9))).collect();
            let wiese = z.von(0.72, 0.8);
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                let kh = kette(u, &hinten);
                let kv = kette(u, &vorne);
                if v > wiese + (u * 9.0).sin() * 0.015 {
                    px(misch([110.0, 170.0, 70.0], [60.0, 120.0, 40.0], (v - wiese) * 3.0))
                } else if v > kv {
                    px(misch([70.0, 100.0, 80.0], [50.0, 80.0, 60.0], (v - kv) * 3.0))
                } else if v > kh {
                    if v < kh + 0.07 {
                        px([245.0, 248.0, 252.0]) // Schnee
                    } else {
                        px(misch([120.0, 125.0, 140.0], [90.0, 95.0, 110.0], (v - kh) * 2.0))
                    }
                } else {
                    px(misch([70.0, 140.0, 225.0], [190.0, 220.0, 245.0], v * 2.0))
                }
            })
        }
        Szene::Garten => {
            let blumen: Vec<(f32, f32, f32, [f32; 3])> = (0..z.von(25.0, 45.0) as usize)
                .map(|_| {
                    let farben = [[230.0, 60.0, 80.0], [250.0, 200.0, 50.0], [200.0, 90.0, 200.0], [250.0, 140.0, 40.0], [250.0, 250.0, 250.0]];
                    let f = farben[(z.zahl() * 4.99) as usize];
                    (z.von(0.0, 1.0), z.von(0.35, 1.0), z.von(0.015, 0.04), f)
                })
                .collect();
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                for &(fx, fy, r, farbe) in &blumen {
                    let d = ((u - fx) * bf / hf).hypot(v - fy);
                    if d < r * 0.35 {
                        return px([250.0, 220.0, 60.0]);
                    }
                    if d < r {
                        let blatt = (((v - fy).atan2((u - fx) * bf / hf) * 5.0).cos() * 0.5 + 0.5) * 0.4 + 0.6;
                        if d < r * blatt {
                            return px(farbe);
                        }
                    }
                }
                if v < 0.3 {
                    px(misch([130.0, 180.0, 235.0], [200.0, 225.0, 240.0], v / 0.3))
                } else {
                    let halm = ((u * 400.0).sin() * 0.5 + 0.5) * 25.0;
                    px(misch([90.0, 160.0, 60.0], [40.0, 100.0, 30.0], (v - 0.3) * 1.5).map(|c| c + halm - 12.0))
                }
            })
        }
        Szene::Winter => {
            let baeume: Vec<(f32, f32, f32)> =
                (0..z.von(5.0, 10.0) as usize).map(|_| (z.von(0.0, 1.0), z.von(0.55, 0.8), z.von(0.05, 0.1))).collect();
            let flocken = z.von(0.0, 1.0) > 0.4;
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                if flocken && (x * 7 + y * 13) % 997 == 0 {
                    return px([255.0, 255.0, 255.0]);
                }
                for &(tx, ty, g) in &baeume {
                    let rel = ((u - tx) * bf / hf).abs();
                    if v < ty && v > ty - g * 2.5 && rel < (v - (ty - g * 2.5)) * 0.35 {
                        return px([30.0, 80.0, 55.0]);
                    }
                    if v >= ty && v < ty + g * 0.3 && rel < g * 0.08 {
                        return px([90.0, 60.0, 40.0]);
                    }
                }
                let huegel = 0.6 + (u * 5.0).sin() * 0.04;
                if v > huegel {
                    px(misch([250.0, 252.0, 255.0], [200.0, 215.0, 235.0], (v - huegel) * 2.0))
                } else {
                    px(misch([150.0, 170.0, 200.0], [225.0, 230.0, 240.0], v / huegel))
                }
            })
        }
        Szene::Fest => {
            let ballons: Vec<(f32, f32, f32, [f32; 3])> = (0..z.von(8.0, 14.0) as usize)
                .map(|_| {
                    let f = [z.von(120.0, 255.0), z.von(30.0, 200.0), z.von(60.0, 230.0)];
                    (z.von(0.05, 0.95), z.von(0.1, 0.6), z.von(0.05, 0.09), f)
                })
                .collect();
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                for &(bx, by, r, farbe) in &ballons {
                    let dx = (u - bx) * bf / hf;
                    let d = dx.hypot((v - by) * 0.85);
                    if d < r {
                        let licht = (1.0 - ((dx + r * 0.4).hypot(v - by + r * 0.4) / r)).max(0.0) * 90.0;
                        return px(farbe.map(|c| c + licht));
                    }
                    if v > by + r * 1.1 && v < by + r * 1.1 + 0.25 && dx.abs() < 0.0015 {
                        return px([220.0, 220.0, 220.0]);
                    }
                }
                let lichter = if (x / 40 + y / 40) % 7 == 0 && (x % 40) < 6 && (y % 40) < 6 { 120.0 } else { 0.0 };
                px(misch([40.0, 30.0, 70.0], [90.0, 50.0, 90.0], v).map(|c| c + lichter))
            })
        }
        Szene::Stadt => {
            let haeuser: Vec<(f32, f32, f32, [f32; 3])> = {
                let mut v = Vec::new();
                let mut x = 0.0;
                while x < 1.0 {
                    let breite = z.von(0.06, 0.14);
                    let farbe = [z.von(150.0, 230.0), z.von(80.0, 170.0), z.von(60.0, 120.0)];
                    v.push((x, x + breite, z.von(0.25, 0.55), farbe));
                    x += breite;
                }
                v
            };
            ImageBuffer::from_fn(b, h, |x, y| {
                let (u, v) = (x as f32 / bf, y as f32 / hf);
                if v > 0.85 {
                    return px([150.0, 145.0, 140.0]);
                }
                for &(l, r, oben, farbe) in &haeuser {
                    if u >= l && u < r {
                        let mitte = (l + r) / 2.0;
                        let giebel = oben - ((r - l) / 2.0 - (u - mitte).abs()) * 1.2;
                        if v > oben {
                            let fx = ((u - l) / (r - l) * 4.0).fract();
                            let fy = ((v - oben) * 14.0).fract();
                            if fx > 0.3 && fx < 0.7 && fy > 0.3 && fy < 0.75 {
                                return px([250.0, 240.0, 190.0]);
                            }
                            return px(farbe);
                        }
                        if v > giebel {
                            return px([150.0, 60.0, 45.0]);
                        }
                    }
                }
                px(misch([90.0, 150.0, 220.0], [200.0, 220.0, 240.0], v * 1.5))
            })
        }
    }
}

fn jpeg(bild: &RgbImage) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode_image(bild).unwrap();
    out.into_inner()
}

fn mit_exif(roh: Vec<u8>, tiff: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&((8 + tiff.len()) as u16).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(tiff);
    out.extend_from_slice(&roh[2..]);
    out
}

fn fest(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Grad als EXIF-Wert (Grad, Minuten, Sekunden)
fn grad(wert: f64) -> W {
    let w = wert.abs();
    let g = w.floor();
    let m = ((w - g) * 60.0).floor();
    let sek = ((w - g) * 60.0 - m) * 60.0;
    W::R(vec![(g as u32, 1), (m as u32, 1), ((sek * 100.0).round() as u32, 100)])
}

/// Ein Ordner mit Szenen; `datum` = (Jahr, Monat, erster Tag), `ort` = (Breite, Länge) mit etwas Streuung
fn ordner_fuellen(ordner: &Path, szenen: &[Szene], datum: (u32, u32, u32), kamera: usize, ort: Option<(f64, f64)>, z: &mut Zufall) {
    std::fs::create_dir_all(ordner).unwrap();
    const KAMERAS: [(&str, &str, u32); 3] = [("Google", "Pixel 8", 25), ("Canon", "Canon EOS R6", 50), ("SONY", "ILCE-7M3", 85)];
    for (i, &s) in szenen.iter().enumerate() {
        let (hersteller, modell, brennweite) = KAMERAS[(kamera + i / 4) % 3];
        let tag = datum.2 + (i as u32) / 3;
        let zeit = fest(format!("{:04}:{:02}:{:02} {:02}:{:02}:00", datum.0, datum.1, tag.min(28), 9 + (i % 9) as u32, (i * 7 % 60) as u32));
        let tiff = exif_bauen(
            vec![(0x010F, W::A(hersteller)), (0x0110, W::A(modell)), (0x0112, W::S(1))],
            vec![
                (0x9003, W::A(zeit)),
                (0x829A, W::R(vec![(1, 250)])),
                (0x829D, W::R(vec![(56, 10)])),
                (0x8827, W::S(200)),
                (0x920A, W::R(vec![(brennweite, 1)])),
                (0xA405, W::S(brennweite as u16)),
            ],
            match ort {
                Some((breite, laenge)) => {
                    let (b, l) = (breite + z.von(-0.01, 0.01) as f64, laenge + z.von(-0.015, 0.015) as f64);
                    vec![(0x0001, W::A(if b >= 0.0 { "N" } else { "S" })), (0x0002, grad(b)), (0x0003, W::A(if l >= 0.0 { "E" } else { "W" })), (0x0004, grad(l))]
                }
                None => vec![],
            },
        );
        let daten = mit_exif(jpeg(&malen(s, 1500, 1000, z)), &tiff);
        std::fs::write(ordner.join(format!("IMG_{:04}.jpg", 1000 + i)), daten).unwrap();
    }
}

fn main() {
    let ziel = PathBuf::from(std::env::args().nth(1).expect("Bibliotheksordner fehlt"));
    let quelle = tempfile::tempdir().unwrap();
    let q = quelle.path();
    let mut z = Zufall(20261204);
    use Szene::*;

    // Orte (zu Hause: München); die Karte, Reisen und Orte in der Suche brauchen sie
    let muenchen = Some((48.137, 11.575));
    ordner_fuellen(&q.join("Urlaub Ostsee").join("Strand"), &[Strand, Strand, Abend, Strand, Strand, Abend, Strand], (2025, 7, 12), 0, Some((53.995, 10.78)), &mut z);
    ordner_fuellen(&q.join("Urlaub Ostsee").join("Hafen"), &[Hafen, Hafen, Hafen, Hafen, Abend], (2025, 7, 16), 1, Some((53.962, 10.868)), &mut z);
    ordner_fuellen(&q.join("Bergwanderung"), &[Berge, Berge, Berge, Garten, Berge, Berge, Berge, Berge], (2025, 9, 6), 1, Some((47.47, 11.06)), &mut z);
    ordner_fuellen(&q.join("Weihnachten"), &[Winter, Fest, Winter, Fest, Winter, Fest, Winter], (2025, 12, 23), 0, muenchen, &mut z);
    ordner_fuellen(&q.join("Garten"), &[Garten, Garten, Garten, Garten, Garten, Garten], (2026, 5, 10), 2, muenchen, &mut z);
    ordner_fuellen(&q.join("Städtereise Lübeck"), &[Stadt, Stadt, Hafen, Stadt, Stadt, Stadt], (2026, 10, 3), 2, Some((53.866, 10.687)), &mut z);
    // Lose Fotos ohne Album
    ordner_fuellen(&q.join("Handy"), &[Garten, Strand, Stadt, Winter, Berge, Fest], (2026, 11, 1), 0, muenchen, &mut z);
    // Eine Reise ohne Album – die Fotothek schlägt sie als Album vor
    ordner_fuellen(&q.join("Toskana").join("Lucca"), &[Stadt, Stadt, Abend, Garten, Stadt, Stadt], (2024, 5, 14), 1, Some((43.843, 10.505)), &mut z);
    ordner_fuellen(&q.join("Toskana").join("Florenz"), &[Stadt, Stadt, Stadt, Abend, Stadt], (2024, 5, 17), 1, Some((43.769, 11.255)), &mut z);
    ordner_fuellen(&q.join("Toskana").join("Chianti"), &[Berge, Garten, Berge, Abend], (2024, 5, 19), 1, Some((43.47, 11.29)), &mut z);
    // „Heute vor … Jahren“: Fotos vom 7. Dezember früherer Jahre
    ordner_fuellen(&q.join("Advent 2025"), &[Winter, Fest, Winter], (2025, 12, 7), 0, muenchen, &mut z);
    ordner_fuellen(&q.join("Advent 2023"), &[Fest, Winter], (2023, 12, 7), 2, muenchen, &mut z);

    let bib = Bibliothek::oeffnen(&ziel).unwrap();
    let alben_ordner: Vec<PathBuf> =
        ["Urlaub Ostsee", "Bergwanderung", "Weihnachten", "Garten", "Städtereise Lübeck"].iter().map(|n| q.join(n)).collect();
    let (zusammenfassung, zuordnung) = hinzufuegen_mit_dateien(&bib, &alben_ordner, |_, _, _| {}, || {});
    let plan = OrdnerAlben { ziel: OrdnerZiel::Neu { name: None }, unteralben: true };
    let erg = einsortieren(&bib, &alben_ordner, &zuordnung, &plan).unwrap();
    let lose_ordner: Vec<PathBuf> = ["Handy", "Toskana", "Advent 2025", "Advent 2023"].iter().map(|n| q.join(n)).collect();
    let (_, lose) = hinzufuegen_mit_dateien(&bib, &lose_ordner, |_, _, _| {}, || {});
    println!("{zusammenfassung:?}\n{erg:?}\nlose: {}", lose.len());

    // Herzen und Schlagwörter
    let nummer = |name: &str, i: usize| -> Vec<i64> {
        zuordnung.iter().filter(|(p, _)| p.to_string_lossy().contains(name)).map(|(_, id)| *id).skip(i).step_by(2).collect()
    };
    bib.favorit_setzen(&nummer("Strand", 0), true).unwrap();
    bib.favorit_setzen(&nummer("Bergwanderung", 1), true).unwrap();
    bib.schlagwort_vergeben(&nummer("Strand", 0), "Meer").unwrap();
    bib.schlagwort_vergeben(&nummer("Hafen", 0), "Meer").unwrap();
    bib.schlagwort_vergeben(&nummer("Weihnachten", 0), "Familie").unwrap();
    bib.schlagwort_vergeben(&nummer("Weihnachten", 1), "Familie").unwrap();
    bib.schlagwort_vergeben(&nummer("Garten", 0), "Blumen").unwrap();
    bib.schlagwort_vergeben(&nummer("Bergwanderung", 0), "Wandern").unwrap();
    // Ober- und Unter-Schlagwörter: Natur › Meer, Berge, Blumen; Menschen › Familie; Unterwegs › Wandern, Stadt
    let (blumen, _) = bib.schlagwort_vergeben(&nummer("Garten", 1), "Blumen").unwrap();
    let (berge, _) = bib.schlagwort_vergeben(&nummer("Bergwanderung", 1), "Berge").unwrap();
    let (stadt, _) = bib.schlagwort_vergeben(&nummer("Lübeck", 0), "Stadt").unwrap();
    let wort = |name: &str| bib.schlagwoerter().unwrap().into_iter().find(|s| s.name == name).map(|s| s.id).unwrap();
    let natur = bib.schlagwort_anlegen("Natur", None).unwrap();
    let menschen = bib.schlagwort_anlegen("Menschen", None).unwrap();
    let unterwegs = bib.schlagwort_anlegen("Unterwegs", None).unwrap();
    bib.schlagwort_anlegen("Enkel", Some(menschen)).unwrap();
    for (w, oben) in [(wort("Meer"), natur), (berge, natur), (blumen, natur), (wort("Familie"), menschen), (wort("Wandern"), unterwegs), (stadt, unterwegs)] {
        bib.schlagwort_verschieben(w, Some(oben)).unwrap();
    }
    // Eine eigene Beschreibung
    if let Some(&id) = nummer("Strand", 0).first() {
        bib.beschreibung_setzen(id, "Abendspaziergang am Strand – das Wasser war noch ganz warm.").unwrap();
    }
    println!("fertig: {}", ziel.display());
    let _ = (jpeg_mit_metadaten, jpeg_mit_exif, dateien_in);
}
