//! iPhone-Fotos (HEIC/HEIF): Aufbau der Datei lesen – Größe des Hauptbilds und wie es gedreht/gespiegelt
//! angezeigt werden soll (Eigenschaften `ispe`, `irot`, `imir`). Die Bilddaten selbst entschlüsselt Windows (`wic`).
//!
//! Aufbau (ISO-BMFF): Kisten aus Größe + Kennung. `meta` enthält `pitm` (Nummer des Hauptbilds) und `iprp`
//! mit `ipco` (Liste aller Eigenschaften) und `ipma` (welches Bild welche Eigenschaften hat, in Reihenfolge).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Bis zu dieser Größe wird die `meta`-Kiste gelesen (bei iPhones wenige KB bis ca. 100 KB)
const META_HOECHSTENS: u64 = 16 << 20;

/// Kennungen (Marken) von HEIF-Dateien mit HEVC-Bildern (HEIC)
const HEIC_MARKEN: &[&[u8; 4]] = &[b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"hevm", b"hevs"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schritt {
    /// Gegen den Uhrzeigersinn: 90, 180 oder 270 Grad
    Drehen(u16),
    /// 0 = an der senkrechten Achse (links ↔ rechts), 1 = an der waagerechten Achse (oben ↔ unten)
    Spiegeln(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aufbau {
    /// Größe der gespeicherten Pixel (vor dem Drehen)
    pub breite: u32,
    pub hoehe: u32,
    /// Drehen/Spiegeln in dieser Reihenfolge
    pub schritte: Vec<Schritt>,
}

impl Aufbau {
    /// Größe wie angezeigt
    pub fn angezeigt(&self) -> (u32, u32) {
        let quer = self.schritte.iter().filter(|s| matches!(s, Schritt::Drehen(90 | 270))).count() % 2 == 1;
        if quer {
            (self.hoehe, self.breite)
        } else {
            (self.breite, self.hoehe)
        }
    }
}

/// Ist das (anhand der ersten Bytes) eine HEIC-Datei?
pub fn ist_heic(kopf: &[u8]) -> bool {
    if kopf.len() < 12 || &kopf[4..8] != b"ftyp" {
        return false;
    }
    let groesse = u32::from_be_bytes([kopf[0], kopf[1], kopf[2], kopf[3]]) as usize;
    let haupt = &kopf[8..12];
    if HEIC_MARKEN.iter().any(|m| m[..] == *haupt) {
        return true;
    }
    // „mif1“/„msf1“ allgemein: nur, wenn eine HEIC-Marke unter den weiteren steht (sonst z. B. AVIF)
    if haupt == b"mif1" || haupt == b"msf1" {
        let ende = groesse.min(kopf.len());
        return (16..ende).step_by(4).any(|p| p + 4 <= ende && HEIC_MARKEN.iter().any(|m| m[..] == kopf[p..p + 4]));
    }
    false
}

struct Kiste<'a> {
    art: [u8; 4],
    inhalt: &'a [u8],
}

/// Kisten in einem Bereich (ohne Absturz bei kaputten Größen)
fn kisten(mut daten: &[u8]) -> Vec<Kiste<'_>> {
    let mut aus = Vec::new();
    while daten.len() >= 8 {
        let groesse = u32::from_be_bytes(daten[0..4].try_into().unwrap()) as u64;
        let art: [u8; 4] = daten[4..8].try_into().unwrap();
        let (kopf, groesse) = match groesse {
            0 => (8, daten.len() as u64),
            1 if daten.len() >= 16 => (16, u64::from_be_bytes(daten[8..16].try_into().unwrap())),
            1 => break,
            g => (8, g),
        };
        if groesse < kopf || groesse > daten.len() as u64 {
            break;
        }
        aus.push(Kiste { art, inhalt: &daten[kopf as usize..groesse as usize] });
        daten = &daten[groesse as usize..];
    }
    aus
}

fn finde<'a>(k: &'a [Kiste<'a>], art: &[u8; 4]) -> Option<&'a Kiste<'a>> {
    k.iter().find(|x| &x.art == art)
}

fn u16_bei(d: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(p..p + 2)?.try_into().ok()?))
}

fn u32_bei(d: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(p..p + 4)?.try_into().ok()?))
}

/// Die `meta`-Kiste aus der Datei holen (oberste Ebene, liegt meist ganz vorne)
fn meta_lesen(pfad: &Path) -> std::io::Result<Option<Vec<u8>>> {
    let mut f = File::open(pfad)?;
    let laenge = f.metadata()?.len();
    let mut pos = 0u64;
    while pos + 8 <= laenge {
        let mut kopf = [0u8; 16];
        f.seek(SeekFrom::Start(pos))?;
        let n = f.read(&mut kopf)?;
        if n < 8 {
            break;
        }
        let mut groesse = u32::from_be_bytes(kopf[0..4].try_into().unwrap()) as u64;
        let mut kopflaenge = 8;
        if groesse == 1 && n >= 16 {
            groesse = u64::from_be_bytes(kopf[8..16].try_into().unwrap());
            kopflaenge = 16;
        } else if groesse == 0 {
            groesse = laenge - pos;
        }
        if groesse < kopflaenge {
            break;
        }
        if &kopf[4..8] == b"meta" {
            let inhalt = groesse - kopflaenge;
            if inhalt > META_HOECHSTENS {
                return Ok(None);
            }
            let mut buf = vec![0u8; inhalt as usize];
            f.seek(SeekFrom::Start(pos + kopflaenge))?;
            f.read_exact(&mut buf)?;
            return Ok(Some(buf));
        }
        pos += groesse;
    }
    Ok(None)
}

/// Aufbau aus dem Inhalt der `meta`-Kiste
pub fn aufbau_aus_meta(meta: &[u8]) -> Option<Aufbau> {
    // meta ist eine „FullBox“: 4 Bytes Version/Flags vor den Kisten
    let k = kisten(meta.get(4..)?);
    let pitm = finde(&k, b"pitm")?.inhalt;
    let haupt = if pitm.first()? == &0 { u32::from(u16_bei(pitm, 4)?) } else { u32_bei(pitm, 4)? };
    let iprp = kisten(finde(&k, b"iprp")?.inhalt);
    let eigenschaften = kisten(finde(&iprp, b"ipco")?.inhalt);

    // ipma: welche Eigenschaften (Nummern ab 1) gehören zum Hauptbild?
    let ipma = finde(&iprp, b"ipma")?.inhalt;
    let version = *ipma.first()?;
    let lang = ipma.get(3)? & 1 == 1;
    let anzahl = u32_bei(ipma, 4)?;
    let mut p = 8;
    let mut nummern = Vec::new();
    for _ in 0..anzahl {
        let id = if version < 1 {
            p += 2;
            u32::from(u16_bei(ipma, p - 2)?)
        } else {
            p += 4;
            u32_bei(ipma, p - 4)?
        };
        let n = *ipma.get(p)? as usize;
        p += 1;
        let mut liste = Vec::with_capacity(n);
        for _ in 0..n {
            let nr = if lang {
                p += 2;
                usize::from(u16_bei(ipma, p - 2)? & 0x7fff)
            } else {
                p += 1;
                usize::from(ipma.get(p - 1)? & 0x7f)
            };
            liste.push(nr);
        }
        if id == haupt {
            nummern = liste;
        }
    }

    let mut groesse = None;
    let mut schritte = Vec::new();
    for nr in nummern {
        let Some(e) = nr.checked_sub(1).and_then(|i| eigenschaften.get(i)) else { continue };
        match &e.art {
            b"ispe" => groesse = Some((u32_bei(e.inhalt, 4)?, u32_bei(e.inhalt, 8)?)),
            b"irot" => {
                let grad = u16::from(e.inhalt.first()? & 3) * 90;
                if grad != 0 {
                    schritte.push(Schritt::Drehen(grad));
                }
            }
            b"imir" => schritte.push(Schritt::Spiegeln(e.inhalt.first()? & 1)),
            _ => {}
        }
    }
    let (breite, hoehe) = groesse?;
    (breite > 0 && hoehe > 0).then_some(Aufbau { breite, hoehe, schritte })
}

/// Aufbau einer HEIC-Datei lesen
pub fn aufbau(pfad: &Path) -> Result<Aufbau, String> {
    let meta = meta_lesen(pfad).map_err(|e| e.to_string())?.ok_or("keine meta-Kiste")?;
    aufbau_aus_meta(&meta).ok_or_else(|| "Aufbau unlesbar".to_string())
}

/// Drehen/Spiegeln anwenden
pub fn ausrichten(bild: image::DynamicImage, schritte: &[Schritt]) -> image::DynamicImage {
    schritte.iter().fold(bild, |b, s| match s {
        // HEIF dreht gegen den Uhrzeigersinn, `image` im Uhrzeigersinn
        Schritt::Drehen(90) => b.rotate270(),
        Schritt::Drehen(180) => b.rotate180(),
        Schritt::Drehen(270) => b.rotate90(),
        Schritt::Spiegeln(0) => b.fliph(),
        Schritt::Spiegeln(_) => b.flipv(),
        _ => b,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kiste(art: &[u8; 4], inhalt: &[u8]) -> Vec<u8> {
        let mut v = ((inhalt.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend(art);
        v.extend(inhalt);
        v
    }

    /// meta wie bei einem iPhone-Foto im Hochformat: Hauptbild 49, ispe 4032×3024, irot 270°
    fn iphone_meta(lang: bool) -> Vec<u8> {
        let mut pitm = vec![0, 0, 0, 0];
        pitm.extend(49u16.to_be_bytes());
        let mut ispe = vec![0, 0, 0, 0];
        ispe.extend(4032u32.to_be_bytes());
        ispe.extend(3024u32.to_be_bytes());
        let mut ipco = kiste(b"colr", b"nclx-------");
        ipco.extend(kiste(b"ispe", &ispe));
        ipco.extend(kiste(b"irot", &[3]));
        // ipma: Bild 1 hat nur ispe (2); Bild 49 hat colr (1), ispe (2), irot (3, wesentlich)
        let mut ipma = vec![0, 0, 0, u8::from(lang)];
        ipma.extend(2u32.to_be_bytes());
        let nr = |n: u16, wesentlich: bool| -> Vec<u8> {
            if lang {
                (n | if wesentlich { 0x8000 } else { 0 }).to_be_bytes().to_vec()
            } else {
                vec![n as u8 | if wesentlich { 0x80 } else { 0 }]
            }
        };
        ipma.extend(1u16.to_be_bytes());
        ipma.push(1);
        ipma.extend(nr(2, false));
        ipma.extend(49u16.to_be_bytes());
        ipma.push(3);
        ipma.extend(nr(1, false));
        ipma.extend(nr(2, false));
        ipma.extend(nr(3, true));
        let mut iprp = kiste(b"ipco", &ipco);
        iprp.extend(kiste(b"ipma", &ipma));
        let mut meta = vec![0, 0, 0, 0];
        meta.extend(kiste(b"hdlr", &[0; 24]));
        meta.extend(kiste(b"pitm", &pitm));
        meta.extend(kiste(b"iprp", &iprp));
        meta
    }

    #[test]
    fn hochformat_vom_iphone() {
        for lang in [false, true] {
            let a = aufbau_aus_meta(&iphone_meta(lang)).unwrap();
            assert_eq!((a.breite, a.hoehe), (4032, 3024));
            assert_eq!(a.schritte, [Schritt::Drehen(270)]);
            assert_eq!(a.angezeigt(), (3024, 4032));
        }
    }

    #[test]
    fn kaputte_daten_ohne_absturz() {
        let m = iphone_meta(false);
        for n in 0..m.len() {
            let _ = aufbau_aus_meta(&m[..n]);
        }
        assert_eq!(aufbau_aus_meta(b""), None);
    }

    #[test]
    fn heic_am_anfang_erkennen() {
        assert!(ist_heic(b"\0\0\0\x24ftypheic\0\0\0\0mif1MiHEMiPrmiafMiHBheic"));
        assert!(ist_heic(b"\0\0\0\x18ftypmif1\0\0\0\0mif1heic"));
        assert!(!ist_heic(b"\0\0\0\x18ftypmif1\0\0\0\0mif1avif"), "AVIF ist kein HEIC");
        assert!(!ist_heic(b"\0\0\0\x18ftypisom\0\0\0\0isommp42"), "Video");
        assert!(!ist_heic(b"\xFF\xD8\xFF\xE0"));
    }

    #[test]
    fn ausrichten_dreht_richtig() {
        // 2×1: links rot, rechts blau → nach 270° (gegen den Uhrzeigersinn) = 90° im Uhrzeigersinn: oben rot, unten blau
        let mut b = image::RgbImage::new(2, 1);
        b.put_pixel(0, 0, image::Rgb([255, 0, 0]));
        b.put_pixel(1, 0, image::Rgb([0, 0, 255]));
        let r = ausrichten(image::DynamicImage::ImageRgb8(b), &[Schritt::Drehen(270)]).to_rgb8();
        assert_eq!(r.dimensions(), (1, 2));
        assert_eq!(r.get_pixel(0, 0).0, [255, 0, 0]);
        assert_eq!(r.get_pixel(0, 1).0, [0, 0, 255]);
    }
}
