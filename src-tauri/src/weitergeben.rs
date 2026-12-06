//! Fotos weitergeben: Kopien (mit Bearbeitung, auf Wunsch verkleinert) in einen neuen Ordner,
//! zum Beispiel zum Verschicken per E-Mail oder auf einen USB-Stick. Die Originale bleiben unverändert.
//!
//! Die Kopien werden neu als JPEG geschrieben und enthalten nur das Aufnahmedatum – den Aufnahmeort
//! nur, wenn man das ausdrücklich wählt. Kamera-Seriennummern usw. gehen so nicht mit.

use std::fs;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use image::{imageops::FilterType, DynamicImage};
use serde::{Deserialize, Serialize};

use crate::bearbeitung::{anwenden, voll_dekodieren};
use crate::bibliothek::Bibliothek;
use crate::fehler::{Ergebnis, Fehler};
use crate::protokoll;

/// Name des neuen Ordners (mit Datum); gibt es ihn schon, wird „(2)“ usw. angehängt
pub const ORDNER_NAME: &str = "Fotos zum Weitergeben";

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Weitergabe {
    /// Längste Seite in Pixeln; 0 = volle Größe
    pub groesse: u32,
    /// Aufnahmeort mitgeben
    pub mit_ort: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct WeitergabeErgebnis {
    /// Der neu angelegte Ordner
    pub ordner: PathBuf,
    /// Nur sein Name (zum Anzeigen)
    pub name: String,
    pub fertig: usize,
    pub fehlgeschlagen: usize,
}

impl Bibliothek {
    /// Fotos als Kopien in einen neuen Ordner in `ziel` legen. `fortschritt(erledigt, gesamt)`.
    pub fn weitergeben(
        &self,
        ids: &[i64],
        ziel: &Path,
        w: Weitergabe,
        mut fortschritt: impl FnMut(usize, usize),
    ) -> Ergebnis<WeitergabeErgebnis> {
        if !ziel.is_dir() {
            return Err(Fehler::NichtGefunden);
        }
        let heute = chrono::Local::now().format("%Y-%m-%d").to_string();
        let ordner = frei(ziel, &format!("{ORDNER_NAME} {heute}"), "");
        fs::create_dir(&ordner)?;
        let mut erg = WeitergabeErgebnis {
            name: ordner.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            ordner: ordner.clone(),
            ..Default::default()
        };
        for (i, &id) in ids.iter().enumerate() {
            match self.eine_kopie(id, &ordner, w) {
                Ok(()) => erg.fertig += 1,
                Err(e) => {
                    if matches!(&e, Fehler::Datei(io) if crate::fehler::ist_platte_voll(io)) {
                        return Err(Fehler::PlatteVoll);
                    }
                    protokoll::schreiben(&format!("Weitergeben, Foto {id}: {e}"));
                    erg.fehlgeschlagen += 1;
                }
            }
            fortschritt(i + 1, ids.len());
        }
        Ok(erg)
    }

    fn eine_kopie(&self, id: i64, ordner: &Path, w: Weitergabe) -> Ergebnis<()> {
        let f = self.foto_datei(id)?;
        let zeit = self.foto_details(id)?.zeit;
        if f.format.ist_video() {
            return video_kopie(&f.datei, ordner, &zeit, f.format.endung(), w.mit_ort);
        }
        let lage = if w.mit_ort { self.lage_von_foto(id)? } else { None };
        let b = self.bearbeitung(id)?;
        let bild = catch_unwind(AssertUnwindSafe(|| -> Result<DynamicImage, String> {
            let bild = voll_dekodieren(&f)?;
            let bild = match &b {
                Some(b) => DynamicImage::ImageRgb8(anwenden(bild, b)),
                None => DynamicImage::ImageRgb8(bild.to_rgb8()),
            };
            Ok(verkleinern(bild, w.groesse))
        }))
        .map_err(|_| Fehler::Sonstiges("Absturz beim Umwandeln".into()))?
        .map_err(Fehler::Sonstiges)?;

        let mut daten = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut daten, 90)
            .encode_image(&bild)
            .map_err(|e| Fehler::Sonstiges(e.to_string()))?;
        let daten = exif_einfuegen(&daten, &exif_bauen(&zeit, lage));

        // Dateiname nach dem Aufnahmedatum; nie etwas überschreiben
        let name = zeit.replace('T', " ").replace(':', "-");
        let ziel = frei(ordner, &name, ".jpg");
        let geschrieben = (|| -> std::io::Result<()> {
            let mut d = fs::OpenOptions::new().write(true).create_new(true).open(&ziel)?;
            d.write_all(&daten)?;
            d.sync_all()
        })();
        if let Err(e) = geschrieben {
            let _ = fs::remove_file(&ziel);
            return Err(e.into());
        }
        Ok(())
    }
}

/// Videos werden unverändert kopiert (nicht verkleinert); ohne `mit_ort` ohne Ortsangaben.
fn video_kopie(quelle: &Path, ordner: &Path, zeit: &str, endung: &str, mit_ort: bool) -> Ergebnis<()> {
    let name = zeit.replace('T', " ").replace(':', "-");
    let ziel = frei(ordner, &name, &format!(".{endung}"));
    let kopiert = (|| -> Ergebnis<()> {
        let mut q = fs::File::open(quelle)?;
        // Neu anlegen, nie überschreiben – erst danach wird (nur in der Kopie) der Ort entfernt
        let mut d = fs::OpenOptions::new().write(true).create_new(true).open(&ziel)?;
        std::io::copy(&mut q, &mut d)?;
        d.sync_all()?;
        drop(d);
        if !mit_ort {
            crate::video::ort_entfernen(&ziel).map_err(Fehler::Sonstiges)?;
        }
        Ok(())
    })();
    if kopiert.is_err() {
        let _ = fs::remove_file(&ziel);
    }
    kopiert
}

/// Freier Name in `ordner`: „name.endung“, sonst „name (2).endung“ usw.
fn frei(ordner: &Path, name: &str, endung: &str) -> PathBuf {
    let mut p = ordner.join(format!("{name}{endung}"));
    let mut n = 2;
    while p.exists() {
        p = ordner.join(format!("{name} ({n}){endung}"));
        n += 1;
    }
    p
}

/// Auf höchstens `groesse` Pixel an der längsten Seite verkleinern (0 = nicht verkleinern)
pub fn verkleinern(bild: DynamicImage, groesse: u32) -> DynamicImage {
    if groesse == 0 || (bild.width() <= groesse && bild.height() <= groesse) {
        return bild;
    }
    bild.resize(groesse, groesse, FilterType::Lanczos3)
}

// ---------------------------------------------------------------------------
// Kleine EXIF-Angaben: Aufnahmedatum, wahlweise GPS
// ---------------------------------------------------------------------------

const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;
const BYTE: u16 = 1;

struct Eintrag {
    tag: u16,
    typ: u16,
    anzahl: u32,
    daten: Vec<u8>,
}

fn ascii(tag: u16, text: &str) -> Eintrag {
    let mut daten = text.as_bytes().to_vec();
    daten.push(0);
    Eintrag { tag, typ: ASCII, anzahl: daten.len() as u32, daten }
}

fn rationale(tag: u16, werte: &[(u32, u32)]) -> Eintrag {
    let daten = werte.iter().flat_map(|(z, n)| z.to_le_bytes().into_iter().chain(n.to_le_bytes())).collect();
    Eintrag { tag, typ: RATIONAL, anzahl: werte.len() as u32, daten }
}

fn ifd_groesse(e: &[Eintrag]) -> usize {
    2 + 12 * e.len() + 4 + e.iter().map(|e| if e.daten.len() > 4 { e.daten.len() + e.daten.len() % 2 } else { 0 }).sum::<usize>()
}

/// Ein IFD ab `start` (Versatz im TIFF) anhängen
fn ifd_schreiben(aus: &mut Vec<u8>, start: usize, eintraege: &[Eintrag]) {
    let mut extra = start + 2 + 12 * eintraege.len() + 4;
    let mut daten_teil = Vec::new();
    aus.extend((eintraege.len() as u16).to_le_bytes());
    for e in eintraege {
        aus.extend(e.tag.to_le_bytes());
        aus.extend(e.typ.to_le_bytes());
        aus.extend(e.anzahl.to_le_bytes());
        if e.daten.len() <= 4 {
            let mut feld = e.daten.clone();
            feld.resize(4, 0);
            aus.extend(feld);
        } else {
            aus.extend((extra as u32).to_le_bytes());
            daten_teil.extend(&e.daten);
            if e.daten.len() % 2 == 1 {
                daten_teil.push(0);
            }
            extra += e.daten.len() + e.daten.len() % 2;
        }
    }
    aus.extend(0u32.to_le_bytes()); // kein weiteres IFD
    aus.extend(daten_teil);
}

fn grad_minuten_sekunden(wert: f64) -> [(u32, u32); 3] {
    let w = wert.abs();
    let grad = w.floor();
    let minuten = ((w - grad) * 60.0).floor();
    let sekunden = ((w - grad) * 60.0 - minuten) * 60.0;
    [(grad as u32, 1), (minuten as u32, 1), ((sekunden * 10000.0).round() as u32, 10000)]
}

/// TIFF-Block (ohne „Exif\0\0“) mit Ausrichtung, Aufnahmedatum („JJJJ-MM-TTTHH:MM:SS“) und wahlweise GPS
pub fn exif_bauen(zeit: &str, lage: Option<(f64, f64)>) -> Vec<u8> {
    let datum = zeit.get(..19).unwrap_or(zeit).replacen('-', ":", 2).replace('T', " ");
    let exif = vec![ascii(0x9003, &datum), ascii(0x9004, &datum)];
    let gps = lage.map(|(b, l)| {
        vec![
            Eintrag { tag: 0x0000, typ: BYTE, anzahl: 4, daten: vec![2, 3, 0, 0] },
            ascii(0x0001, if b >= 0.0 { "N" } else { "S" }),
            rationale(0x0002, &grad_minuten_sekunden(b)),
            ascii(0x0003, if l >= 0.0 { "E" } else { "W" }),
            rationale(0x0004, &grad_minuten_sekunden(l)),
        ]
    });
    let ifd0_anzahl = if gps.is_some() { 4 } else { 3 };
    let ifd0_groesse = 2 + 12 * ifd0_anzahl + 4 + 20; // + Datum (DateTime)
    let exif_start = 8 + ifd0_groesse;
    let gps_start = exif_start + ifd_groesse(&exif);
    let mut ifd0 = vec![
        Eintrag { tag: 0x0112, typ: SHORT, anzahl: 1, daten: 1u16.to_le_bytes().to_vec() },
        ascii(0x0132, &datum),
        Eintrag { tag: 0x8769, typ: LONG, anzahl: 1, daten: (exif_start as u32).to_le_bytes().to_vec() },
    ];
    if gps.is_some() {
        ifd0.push(Eintrag { tag: 0x8825, typ: LONG, anzahl: 1, daten: (gps_start as u32).to_le_bytes().to_vec() });
    }
    debug_assert_eq!(ifd_groesse(&ifd0), ifd0_groesse);
    let mut aus = b"II*\0".to_vec();
    aus.extend(8u32.to_le_bytes());
    ifd_schreiben(&mut aus, 8, &ifd0);
    ifd_schreiben(&mut aus, exif_start, &exif);
    if let Some(g) = &gps {
        ifd_schreiben(&mut aus, gps_start, g);
    }
    aus
}

/// EXIF-Block als APP1 hinter SOI (und ggf. JFIF-APP0) in ein JPEG einfügen
pub fn exif_einfuegen(jpeg: &[u8], tiff: &[u8]) -> Vec<u8> {
    if jpeg.len() < 4 || jpeg[0..2] != [0xFF, 0xD8] {
        return jpeg.to_vec();
    }
    let mut stelle = 2;
    if jpeg[2..4] == [0xFF, 0xE0] && jpeg.len() > 6 {
        stelle = 4 + u16::from_be_bytes([jpeg[4], jpeg[5]]) as usize;
    }
    let laenge = (2 + 6 + tiff.len()) as u16;
    let mut aus = Vec::with_capacity(jpeg.len() + tiff.len() + 10);
    aus.extend(&jpeg[..stelle]);
    aus.extend([0xFF, 0xE1]);
    aus.extend(laenge.to_be_bytes());
    aus.extend(b"Exif\0\0");
    aus.extend(tiff);
    aus.extend(&jpeg[stelle..]);
    aus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exif_wird_gelesen() {
        let mut jpeg = Vec::new();
        let bild = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(8, 8, image::Rgb([90, 120, 200])));
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90).encode_image(&bild).unwrap();
        let mit = exif_einfuegen(&jpeg, &exif_bauen("2019-07-14T18:05:09", Some((43.8437, -10.5045))));
        // Bild bleibt lesbar
        assert_eq!(image::load_from_memory(&mit).unwrap().width(), 8);
        let exif = exif::Reader::new().read_from_container(&mut std::io::Cursor::new(&mit)).unwrap();
        let wert = |t| exif.get_field(t, exif::In::PRIMARY).map(|f| f.display_value().to_string());
        assert_eq!(wert(exif::Tag::DateTimeOriginal).as_deref(), Some("2019-07-14 18:05:09"));
        assert_eq!(wert(exif::Tag::GPSLatitudeRef).as_deref(), Some("N"));
        assert_eq!(wert(exif::Tag::GPSLongitudeRef).as_deref(), Some("W"));
        let f = exif.get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY).unwrap();
        let exif::Value::Rational(r) = &f.value else { panic!() };
        let grad = r[0].to_f64() + r[1].to_f64() / 60.0 + r[2].to_f64() / 3600.0;
        assert!((grad - 43.8437).abs() < 1e-5, "{grad}");
        // Ohne Ort: kein GPS
        let ohne = exif_einfuegen(&jpeg, &exif_bauen("2019-07-14T18:05:09", None));
        let exif = exif::Reader::new().read_from_container(&mut std::io::Cursor::new(&ohne)).unwrap();
        assert!(exif.get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY).is_none());
        assert!(exif.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY).is_some());
    }

    #[test]
    fn verkleinern_behaelt_seitenverhaeltnis() {
        let bild = DynamicImage::ImageRgb8(image::RgbImage::new(400, 200));
        let k = verkleinern(bild.clone(), 100);
        assert_eq!((k.width(), k.height()), (100, 50));
        assert_eq!(verkleinern(bild.clone(), 0).width(), 400);
        assert_eq!(verkleinern(bild, 1000).width(), 400);
    }
}
