//! Kameradaten auslesen: EXIF (Kamera, Objektiv, Belichtung, GPS …) und XMP
//! (Bewertung, Stichwörter, Titel … z. B. aus Lightroom).
//!
//! Grundsatz: so viel wie möglich merken. Strukturierte Felder dienen zum Anzeigen/Sortieren/Filtern,
//! `alle_felder` enthält zusätzlich jedes lesbare EXIF-Feld. Die vollständige Quelle bleibt die
//! Originaldatei in der Bibliothek – bei Verbesserungen hier `VERSION` erhöhen, dann wird nachgelesen.

use chrono::{NaiveDate, NaiveDateTime};
use exif::{Context, Exif, In, Tag, Value};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

/// Stand des Auslesens. Erhöhen, wenn hier etwas verbessert wird → vorhandene Fotos werden nachgelesen.
/// 1: erste Fassung · 2: Rohwerte in `alle_felder`, Texte ohne Anführungszeichen, Latin-1-Texte
pub const VERSION: i64 = 3;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Kameradaten {
    pub hersteller: Option<String>,
    pub modell: Option<String>,
    pub seriennummer: Option<String>,
    pub objektiv: Option<String>,
    pub objektiv_hersteller: Option<String>,
    pub objektiv_seriennummer: Option<String>,

    pub brennweite: Option<f64>,
    pub brennweite_kb: Option<i64>,
    pub blende: Option<f64>,
    pub belichtungszeit: Option<f64>,
    pub iso: Option<i64>,
    pub belichtungskorrektur: Option<f64>,
    pub blitz: Option<i64>,
    pub belichtungsprogramm: Option<i64>,
    pub messmethode: Option<i64>,
    pub weissabgleich: Option<i64>,
    pub farbraum: Option<i64>,

    pub software: Option<String>,
    pub fotograf: Option<String>,
    pub copyright: Option<String>,
    pub titel: Option<String>,
    pub beschreibung: Option<String>,
    pub bewertung: Option<i64>,
    pub farbmarkierung: Option<String>,
    pub stichwoerter: Vec<String>,

    pub gps_breite: Option<f64>,
    pub gps_laenge: Option<f64>,
    pub gps_hoehe: Option<f64>,
    pub zeitzone: Option<String>,

    pub datei_geaendert: Option<String>,
}

/// Ein einzelnes Feld für die Experten-Ansicht „Alle Kameradaten“.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Feld {
    /// bild | aufnahme | ort | sonstiges | xmp
    pub gruppe: String,
    /// Feldname (wird in der Oberfläche übersetzt)
    pub name: String,
    pub wert: String,
    /// Ganzzahliger Rohwert (für Aufzählungen wie Belichtungsprogramm – die Oberfläche übersetzt ihn)
    #[serde(default)]
    pub roh: Option<i64>,
    /// Kommazahl (z. B. Belichtungskorrektur), damit die Oberfläche sie schön darstellen kann
    #[serde(default)]
    pub zahl: Option<f64>,
}

/// Alles, was beim Auslesen herauskommt.
#[derive(Debug, Clone, Default)]
pub struct Gelesen {
    pub kamera: Kameradaten,
    pub alle_felder: Vec<Feld>,
    pub xmp: Option<String>,
    /// EXIF-Ausrichtung 1–8
    pub ausrichtung: u16,
    /// Aufnahmezeitpunkt (DateTimeOriginal, ersatzweise Digitized/DateTime)
    pub aufnahme: Option<NaiveDateTime>,
}

/// Liest alle Metadaten einer Bilddatei. Fehler führen nie zum Abbruch – dann bleibt eben weniger übrig.
pub fn lesen(pfad: &Path) -> Gelesen {
    // Videos haben keine EXIF-Daten, ihre Angaben stehen im Aufbau der Datei
    let ist_video = crate::bildinfo::kopf_lesen(pfad)
        .ok()
        .and_then(|k| crate::bildinfo::Format::erkennen(&k))
        .is_some_and(|f| f.ist_video());
    if ist_video {
        return crate::video::lesen(pfad).map(|v| v.gelesen()).unwrap_or(Gelesen { ausrichtung: 1, ..Default::default() });
    }

    let mut g = Gelesen { ausrichtung: 1, ..Default::default() };

    if let Ok(datei) = File::open(pfad) {
        let mut r = BufReader::new(datei);
        if let Ok(exif) = exif::Reader::new().read_from_container(&mut r) {
            exif_auswerten(&exif, &mut g);
        }
    }

    if let Some(xmp) = xmp_finden(pfad) {
        xmp_auswerten(&xmp, &mut g.kamera);
        let mut gekuerzt = xmp;
        if gekuerzt.len() > 64 * 1024 {
            let mut ende = 64 * 1024;
            while !gekuerzt.is_char_boundary(ende) {
                ende -= 1;
            }
            gekuerzt.truncate(ende);
        }
        g.xmp = Some(gekuerzt);
    }
    g
}

/// Trägt fehlende oder veraltete Kameradaten für alle Fotos der Bibliothek nach (läuft im Hintergrund).
/// Gibt die Anzahl der bearbeiteten Fotos zurück.
pub fn nachtragen(bib: &crate::bibliothek::Bibliothek) -> usize {
    let mut gesamt = 0;
    loop {
        let paket = match bib.fotos_fuer_kameradaten(200) {
            Ok(p) if !p.is_empty() => p,
            Ok(_) => break,
            Err(e) => {
                crate::protokoll::schreiben(&format!("Kameradaten nachtragen: {e}"));
                break;
            }
        };
        let gelesen: Vec<(i64, Gelesen)> = paket.iter().map(|(id, pfad)| (*id, lesen(pfad))).collect();
        if let Err(e) = bib.kameradaten_nachtragen(&gelesen) {
            crate::protokoll::schreiben(&format!("Kameradaten speichern: {e}"));
            break;
        }
        gesamt += gelesen.len();
    }
    if gesamt > 0 {
        crate::protokoll::schreiben(&format!("Kameradaten für {gesamt} Fotos nachgetragen"));
    }
    gesamt
}

// ---------------------------------------------------------------------------
// EXIF
// ---------------------------------------------------------------------------

fn exif_auswerten(exif: &Exif, g: &mut Gelesen) {
    let k = &mut g.kamera;
    k.hersteller = text(exif, Tag::Make);
    k.modell = text(exif, Tag::Model);
    k.seriennummer = text(exif, Tag::BodySerialNumber);
    k.objektiv = text(exif, Tag::LensModel);
    k.objektiv_hersteller = text(exif, Tag::LensMake);
    k.objektiv_seriennummer = text(exif, Tag::LensSerialNumber);

    k.brennweite = zahl(exif, Tag::FocalLength).filter(|v| *v > 0.0);
    k.brennweite_kb = ganz(exif, Tag::FocalLengthIn35mmFilm).filter(|v| *v > 0);
    k.blende = zahl(exif, Tag::FNumber).filter(|v| *v > 0.0);
    k.belichtungszeit = zahl(exif, Tag::ExposureTime).filter(|v| *v > 0.0);
    k.iso = ganz(exif, Tag::PhotographicSensitivity).filter(|v| *v > 0);
    k.belichtungskorrektur = zahl(exif, Tag::ExposureBiasValue);
    k.blitz = ganz(exif, Tag::Flash);
    k.belichtungsprogramm = ganz(exif, Tag::ExposureProgram);
    k.messmethode = ganz(exif, Tag::MeteringMode);
    k.weissabgleich = ganz(exif, Tag::WhiteBalance);
    k.farbraum = ganz(exif, Tag::ColorSpace);

    k.software = text(exif, Tag::Software);
    k.fotograf = text(exif, Tag::Artist);
    k.copyright = text(exif, Tag::Copyright);
    k.beschreibung = text(exif, Tag::ImageDescription);
    k.zeitzone = text(exif, Tag::OffsetTimeOriginal).or_else(|| text(exif, Tag::OffsetTime));

    k.gps_breite = gps_grad(exif, Tag::GPSLatitude, Tag::GPSLatitudeRef, "S");
    k.gps_laenge = gps_grad(exif, Tag::GPSLongitude, Tag::GPSLongitudeRef, "W");
    k.gps_hoehe = zahl(exif, Tag::GPSAltitude).map(|h| {
        let unter_null = ganz(exif, Tag::GPSAltitudeRef) == Some(1);
        if unter_null { -h } else { h }
    });

    g.ausrichtung = ganz(exif, Tag::Orientation).filter(|v| (1..=8).contains(v)).unwrap_or(1) as u16;
    g.aufnahme = [Tag::DateTimeOriginal, Tag::DateTimeDigitized, Tag::DateTime]
        .iter()
        .find_map(|t| match &exif.get_field(*t, In::PRIMARY)?.value {
            Value::Ascii(v) if !v.is_empty() => datum(&v[0]),
            _ => None,
        });

    // Alle lesbaren Felder für die Experten-Ansicht
    for f in exif.fields() {
        if f.ifd_num != In::PRIMARY || f.tag == Tag::MakerNote {
            continue; // Vorschaubild-Bereich und herstellereigene Binärdaten auslassen
        }
        if let Value::Undefined(b, _) = &f.value {
            if b.len() > 64 {
                continue;
            }
        }
        let (roh, zahl) = match &f.value {
            Value::Byte(v) if v.len() == 1 => (Some(v[0] as i64), None),
            Value::Short(v) if v.len() == 1 => (Some(v[0] as i64), None),
            Value::Long(v) if v.len() == 1 => (Some(v[0] as i64), None),
            Value::Rational(v) if v.len() == 1 && v[0].denom != 0 => (None, Some(v[0].to_f64())),
            Value::SRational(v) if v.len() == 1 && v[0].denom != 0 => (None, Some(v[0].to_f64())),
            _ => (None, None),
        };
        let mut wert = match &f.value {
            // Texte selbst entschlüsseln: ohne Anführungszeichen, Umlaute/© richtig
            Value::Ascii(teile) => teile.iter().map(|t| bytes_zu_text(t)).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" / "),
            _ => f.display_value().with_unit(exif).to_string(),
        };
        if wert.trim().is_empty() {
            continue;
        }
        if wert.len() > 300 {
            let mut ende = 300;
            while !wert.is_char_boundary(ende) {
                ende -= 1;
            }
            wert.truncate(ende);
            wert.push('…');
        }
        let gruppe = match f.tag.context() {
            Context::Tiff => "bild",
            Context::Exif => "aufnahme",
            Context::Gps => "ort",
            _ => "sonstiges",
        };
        g.alle_felder.push(Feld { gruppe: gruppe.into(), name: f.tag.to_string(), wert, roh, zahl });
    }
}

/// EXIF-Texte sind meist UTF-8, ältere Kameras schreiben aber Latin-1 (z. B. „©“ als ein Byte).
fn bytes_zu_text(b: &[u8]) -> String {
    let s = match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|&c| c as char).collect(),
    };
    s.trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_string()
}

fn text(exif: &Exif, tag: Tag) -> Option<String> {
    match &exif.get_field(tag, In::PRIMARY)?.value {
        Value::Ascii(teile) => {
            let s = teile
                .iter()
                .map(|t| bytes_zu_text(t))
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" / ");
            (!s.is_empty()).then_some(s)
        }
        _ => None,
    }
}

fn zahl(exif: &Exif, tag: Tag) -> Option<f64> {
    let wert = match &exif.get_field(tag, In::PRIMARY)?.value {
        Value::Rational(v) => v.first().filter(|r| r.denom != 0).map(|r| r.to_f64()),
        Value::SRational(v) => v.first().filter(|r| r.denom != 0).map(|r| r.to_f64()),
        Value::Short(v) => v.first().map(|x| *x as f64),
        Value::Long(v) => v.first().map(|x| *x as f64),
        _ => None,
    }?;
    wert.is_finite().then_some(wert)
}

fn ganz(exif: &Exif, tag: Tag) -> Option<i64> {
    exif.get_field(tag, In::PRIMARY)?.value.get_uint(0).map(|v| v as i64)
}

fn gps_grad(exif: &Exif, tag: Tag, ref_tag: Tag, negativ: &str) -> Option<f64> {
    let Value::Rational(v) = &exif.get_field(tag, In::PRIMARY)?.value else { return None };
    if v.len() < 3 || v.iter().any(|r| r.denom == 0) {
        return None;
    }
    let grad = v[0].to_f64() + v[1].to_f64() / 60.0 + v[2].to_f64() / 3600.0;
    let richtung = text(exif, ref_tag).unwrap_or_default();
    let grad = if richtung.eq_ignore_ascii_case(negativ) { -grad } else { grad };
    grad.is_finite().then_some(grad)
}

fn datum(roh: &[u8]) -> Option<NaiveDateTime> {
    let d = exif::DateTime::from_ascii(roh).ok()?;
    if !(1900..=2200).contains(&d.year) {
        return None;
    }
    NaiveDate::from_ymd_opt(d.year as i32, d.month as u32, d.day as u32)?
        .and_hms_opt(d.hour as u32, d.minute as u32, d.second.min(59) as u32)
}

// ---------------------------------------------------------------------------
// XMP (einfacher Text in der Datei; ohne zusätzliche Bibliothek gelesen)
// ---------------------------------------------------------------------------

const XMP_ANFANG: &str = "<x:xmpmeta";
const XMP_ENDE: &str = "</x:xmpmeta>";

/// Sucht das XMP-Paket am Dateianfang (JPEG, PNG) und am Dateiende (WebP legt es oft hinten ab).
pub fn xmp_finden(pfad: &Path) -> Option<String> {
    let mut f = File::open(pfad).ok()?;
    let laenge = f.metadata().ok()?.len();
    let mut kopf = Vec::new();
    (&mut f).take(1024 * 1024).read_to_end(&mut kopf).ok()?;
    if let Some(x) = xmp_in(&kopf) {
        return Some(x);
    }
    if laenge > 1024 * 1024 {
        let start = laenge.saturating_sub(512 * 1024).max(1024 * 1024 - 64 * 1024);
        f.seek(SeekFrom::Start(start)).ok()?;
        let mut ende = Vec::new();
        f.take(1024 * 1024).read_to_end(&mut ende).ok()?;
        return xmp_in(&ende);
    }
    None
}

fn xmp_in(daten: &[u8]) -> Option<String> {
    let a = finde(daten, XMP_ANFANG.as_bytes())?;
    let e = finde(&daten[a..], XMP_ENDE.as_bytes())? + a + XMP_ENDE.len();
    Some(String::from_utf8_lossy(&daten[a..e]).into_owned())
}

fn finde(heu: &[u8], nadel: &[u8]) -> Option<usize> {
    heu.windows(nadel.len()).position(|w| w == nadel)
}

fn xmp_auswerten(xmp: &str, k: &mut Kameradaten) {
    if let Some(r) = xmp_wert(xmp, "xmp:Rating").and_then(|s| s.trim().parse::<f64>().ok()) {
        k.bewertung = Some(r.round() as i64);
    }
    if let Some(l) = xmp_wert(xmp, "xmp:Label").filter(|s| !s.trim().is_empty()) {
        k.farbmarkierung = Some(l);
    }
    k.stichwoerter = xmp_liste(xmp, "dc:subject");
    if let Some(t) = xmp_liste(xmp, "dc:title").into_iter().next() {
        k.titel = Some(t);
    }
    if k.beschreibung.is_none() {
        k.beschreibung = xmp_liste(xmp, "dc:description").into_iter().next();
    }
    if k.fotograf.is_none() {
        k.fotograf = xmp_liste(xmp, "dc:creator").into_iter().next();
    }
    if k.copyright.is_none() {
        k.copyright = xmp_liste(xmp, "dc:rights").into_iter().next();
    }
    if k.objektiv.is_none() {
        k.objektiv = xmp_wert(xmp, "aux:Lens").filter(|s| !s.trim().is_empty());
    }
}

/// Wert als Attribut (`name="…"`) oder als Element (`<name>…</name>`).
fn xmp_wert(xmp: &str, name: &str) -> Option<String> {
    let attr = format!("{name}=\"");
    if let Some(p) = xmp.find(&attr) {
        let rest = &xmp[p + attr.len()..];
        let e = rest.find('"')?;
        return Some(entschluesseln(&rest[..e]));
    }
    let auf = format!("<{name}>");
    let zu = format!("</{name}>");
    let p = xmp.find(&auf)? + auf.len();
    let e = xmp[p..].find(&zu)? + p;
    Some(entschluesseln(xmp[p..e].trim()))
}

/// Alle `<rdf:li>`-Einträge innerhalb von `<name>…</name>`.
fn xmp_liste(xmp: &str, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(a) = xmp.find(&format!("<{name}")) else { return out };
    let zu = format!("</{name}>");
    let Some(e) = xmp[a..].find(&zu).map(|e| e + a) else { return out };
    let mut rest = &xmp[a..e];
    while let Some(p) = rest.find("<rdf:li") {
        rest = &rest[p..];
        let Some(gt) = rest.find('>') else { break };
        if rest[..gt].ends_with('/') {
            rest = &rest[gt + 1..];
            continue;
        }
        let inhalt = &rest[gt + 1..];
        let Some(ende) = inhalt.find("</rdf:li>") else { break };
        let wert = entschluesseln(inhalt[..ende].trim());
        if !wert.is_empty() && !out.contains(&wert) {
            out.push(wert);
        }
        rest = &inhalt[ende..];
    }
    out
}

fn entschluesseln(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#xA;", "\n")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xmp_bewertung_stichwoerter_titel() {
        let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description xmp:Rating="4" xmp:Label="Rot">
            <dc:subject><rdf:Bag><rdf:li>Urlaub</rdf:li><rdf:li>Berge &amp; Seen</rdf:li></rdf:Bag></dc:subject>
            <dc:title><rdf:Alt><rdf:li xml:lang="x-default">Am Gipfel</rdf:li></rdf:Alt></dc:title>
            <dc:creator><rdf:Seq><rdf:li>Erika Muster</rdf:li></rdf:Seq></dc:creator>
            </rdf:Description></rdf:RDF></x:xmpmeta>"#;
        let mut k = Kameradaten::default();
        xmp_auswerten(xmp, &mut k);
        assert_eq!(k.bewertung, Some(4));
        assert_eq!(k.farbmarkierung.as_deref(), Some("Rot"));
        assert_eq!(k.stichwoerter, vec!["Urlaub", "Berge & Seen"]);
        assert_eq!(k.titel.as_deref(), Some("Am Gipfel"));
        assert_eq!(k.fotograf.as_deref(), Some("Erika Muster"));
    }

    #[test]
    fn exif_datum_wird_gelesen_und_unsinn_verworfen() {
        assert_eq!(
            datum(b"2024:07:14 10:22:01").map(|d| d.format("%Y-%m-%dT%H:%M:%S").to_string()),
            Some("2024-07-14T10:22:01".into())
        );
        assert_eq!(datum(b"0000:00:00 00:00:00"), None);
        assert_eq!(datum(b"kaputt"), None);
    }

    #[test]
    fn xmp_als_element() {
        let mut k = Kameradaten::default();
        xmp_auswerten("<x:xmpmeta><xmp:Rating>5</xmp:Rating></x:xmpmeta>", &mut k);
        assert_eq!(k.bewertung, Some(5));
    }
}
