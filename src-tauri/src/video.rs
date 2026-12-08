//! Videos (MOV vom iPhone, MP4 von Handys und Kameras): Eckdaten aus dem Aufbau der Datei lesen
//! (Länge, Größe, Drehung, Aufnahmedatum, Ort, Gerät) und ein Standbild für die Vorschau holen.
//!
//! Der Aufbau („Atome“: moov → mvhd, trak → tkhd, meta → keys/ilst, udta → ©xyz) wird selbst gelesen,
//! ohne die ganze Datei zu laden. Das Standbild entschlüsselt Windows (Media Foundation); für
//! HEVC-Videos vom iPhone braucht Windows die „HEVC-Videoerweiterungen“ aus dem Microsoft Store.
//! Keine Netzwerkfunktionen – nur Dateien lesen.

use chrono::{DateTime, Local, NaiveDateTime, TimeZone, Utc};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::metadaten::{Feld, Gelesen};

/// So groß darf der Inhaltsteil („moov“) höchstens sein, den wir in den Speicher lesen
const MOOV_MAX: u64 = 64 * 1024 * 1024;

/// Live-Foto-Filme (die kurzen Clips zu iPhone-Fotos) sind höchstens so lang
const LIVE_FOTO_MAX_MS: u64 = 5_000;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VideoInfo {
    /// Wie angezeigt (Drehung schon berücksichtigt)
    pub breite: u32,
    pub hoehe: u32,
    /// Drehung beim Anzeigen im Uhrzeigersinn: 0, 90, 180, 270
    pub drehung: u16,
    pub dauer_ms: u64,
    /// Ortszeit der Aufnahme
    pub aufnahme: Option<NaiveDateTime>,
    /// „+02:00“, falls bekannt
    pub zeitzone: Option<String>,
    pub hersteller: Option<String>,
    pub modell: Option<String>,
    pub software: Option<String>,
    /// Breite, Länge, Höhe
    pub lage: Option<(f64, f64, Option<f64>)>,
    /// Kennung, die ein Live-Foto mit seinem Film verbindet
    pub live_kennung: Option<String>,
}

impl VideoInfo {
    /// Kurzer Film, der zu einem iPhone-Live-Foto gehört (wird nicht übernommen – Entscheidung des Nutzers)
    pub fn ist_live_foto(&self) -> bool {
        self.live_kennung.is_some() && self.dauer_ms <= LIVE_FOTO_MAX_MS
    }

    /// Drehung als EXIF-Ausrichtung (so drehen Vorschau und Großansicht das Standbild richtig)
    pub fn ausrichtung(&self) -> u16 {
        match self.drehung {
            90 => 6,
            180 => 3,
            270 => 8,
            _ => 1,
        }
    }

    /// Als „Kameradaten“ (Gerät, Ort, Zeitzone) – wie bei Fotos
    pub fn gelesen(&self) -> Gelesen {
        let mut g = Gelesen { ausrichtung: self.ausrichtung(), aufnahme: self.aufnahme, ..Default::default() };
        let k = &mut g.kamera;
        k.hersteller = self.hersteller.clone();
        k.modell = self.modell.clone();
        k.software = self.software.clone();
        k.zeitzone = self.zeitzone.clone();
        if let Some((b, l, h)) = self.lage {
            k.gps_breite = Some(b);
            k.gps_laenge = Some(l);
            k.gps_hoehe = h;
        }
        let mut feld = |name: &str, wert: String, zahl: Option<f64>| {
            g.alle_felder.push(Feld { gruppe: "bild".into(), name: name.into(), wert, roh: None, zahl });
        };
        feld("Videolaenge", format!("{:.1} s", self.dauer_ms as f64 / 1000.0), Some(self.dauer_ms as f64 / 1000.0));
        feld("Videogroesse", format!("{} × {}", self.breite, self.hoehe), None);
        if self.drehung != 0 {
            feld("Videodrehung", format!("{}°", self.drehung), Some(self.drehung as f64));
        }
        g
    }
}

// ---------------------------------------------------------------------------
// Aufbau lesen
// ---------------------------------------------------------------------------

/// Liest die Eckdaten eines Videos. Fehler heißt: kein lesbares Video.
pub fn lesen(pfad: &Path) -> Result<VideoInfo, String> {
    let moov = moov_lesen(pfad)?;
    auswerten(&moov)
}

fn moov_lesen(pfad: &Path) -> Result<Vec<u8>, String> {
    moov_finden(pfad).map(|(_, d)| d)
}

/// Sucht auf oberster Ebene den Teil „moov“ und liest nur ihn (die Bilddaten „mdat“ werden übersprungen).
/// Liefert auch, wo sein Inhalt in der Datei beginnt.
fn moov_finden(pfad: &Path) -> Result<(u64, Vec<u8>), String> {
    let mut f = File::open(pfad).map_err(|e| e.to_string())?;
    let laenge = f.metadata().map_err(|e| e.to_string())?.len();
    let mut pos = 0u64;
    while pos + 8 <= laenge {
        f.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
        let mut kopf = [0u8; 16];
        f.read_exact(&mut kopf[..8]).map_err(|e| e.to_string())?;
        let mut groesse = u32::from_be_bytes(kopf[0..4].try_into().unwrap()) as u64;
        let typ: [u8; 4] = kopf[4..8].try_into().unwrap();
        let mut kopf_laenge = 8u64;
        if groesse == 1 {
            f.read_exact(&mut kopf[8..16]).map_err(|e| e.to_string())?;
            groesse = u64::from_be_bytes(kopf[8..16].try_into().unwrap());
            kopf_laenge = 16;
        } else if groesse == 0 {
            groesse = laenge - pos;
        }
        if groesse < kopf_laenge || pos + groesse > laenge {
            return Err("Aufbau der Datei ist beschädigt".into());
        }
        if &typ == b"moov" {
            let inhalt = groesse - kopf_laenge;
            if inhalt > MOOV_MAX {
                return Err("Inhaltsverzeichnis zu groß".into());
            }
            let mut daten = vec![0u8; inhalt as usize];
            f.read_exact(&mut daten).map_err(|e| e.to_string())?;
            return Ok((pos + kopf_laenge, daten));
        }
        pos += groesse;
    }
    Err("Kein Inhaltsverzeichnis (moov) gefunden".into())
}

/// Die Teile („Atome“) innerhalb eines Bereichs: (Typ, Inhalt)
fn teile(daten: &[u8]) -> Vec<([u8; 4], &[u8])> {
    bereiche(daten).into_iter().map(|(t, _, a, e)| (t, &daten[a..e])).collect()
}

/// Wie `teile`, aber mit Stellen: (Typ, Beginn des Teils, Beginn des Inhalts, Ende)
fn bereiche(daten: &[u8]) -> Vec<([u8; 4], usize, usize, usize)> {
    let mut v = Vec::new();
    let mut pos = 0usize;
    while pos + 8 <= daten.len() {
        let mut groesse = u32::from_be_bytes(daten[pos..pos + 4].try_into().unwrap()) as usize;
        let typ: [u8; 4] = daten[pos + 4..pos + 8].try_into().unwrap();
        let mut kopf = 8usize;
        if groesse == 1 {
            if pos + 16 > daten.len() {
                break;
            }
            let g = u64::from_be_bytes(daten[pos + 8..pos + 16].try_into().unwrap());
            groesse = usize::try_from(g).unwrap_or(usize::MAX);
            kopf = 16;
        } else if groesse == 0 {
            groesse = daten.len() - pos;
        }
        if groesse < kopf || groesse > daten.len() - pos {
            break;
        }
        v.push((typ, pos, pos + kopf, pos + groesse));
        pos += groesse;
    }
    v
}

fn kind<'a>(daten: &'a [u8], typ: &[u8; 4]) -> Option<&'a [u8]> {
    teile(daten).into_iter().find(|(t, _)| t == typ).map(|(_, d)| d)
}

fn u16_bei(d: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(i..i + 2)?.try_into().ok()?))
}
fn u32_bei(d: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(i..i + 4)?.try_into().ok()?))
}
fn i32_bei(d: &[u8], i: usize) -> Option<i32> {
    Some(i32::from_be_bytes(d.get(i..i + 4)?.try_into().ok()?))
}
fn u64_bei(d: &[u8], i: usize) -> Option<u64> {
    Some(u64::from_be_bytes(d.get(i..i + 8)?.try_into().ok()?))
}

fn auswerten(moov: &[u8]) -> Result<VideoInfo, String> {
    let mut info = VideoInfo::default();

    // Länge und Entstehungszeit (Sekunden seit 1904, Weltzeit)
    let mvhd = kind(moov, b"mvhd").ok_or("Kein Kopf (mvhd)")?;
    let (erstellt, takt, dauer) = if mvhd.first() == Some(&1) {
        (u64_bei(mvhd, 4), u32_bei(mvhd, 20), u64_bei(mvhd, 24))
    } else {
        (u32_bei(mvhd, 4).map(u64::from), u32_bei(mvhd, 12), u32_bei(mvhd, 16).map(u64::from))
    };
    if let (Some(takt), Some(dauer)) = (takt, dauer) {
        if takt > 0 {
            info.dauer_ms = dauer.saturating_mul(1000) / takt as u64;
        }
    }

    // Bildspur: Größe und Drehung
    let mut gefunden = false;
    for (typ, trak) in teile(moov) {
        if &typ != b"trak" {
            continue;
        }
        let ist_bild = kind(trak, b"mdia")
            .and_then(|m| kind(m, b"hdlr"))
            .is_some_and(|h| h.get(8..12) == Some(b"vide"));
        if !ist_bild {
            continue;
        }
        let Some(tkhd) = kind(trak, b"tkhd") else { continue };
        let basis = if tkhd.first() == Some(&1) { 36 } else { 24 } + 16;
        let matrix: Vec<i32> = (0..9).filter_map(|i| i32_bei(tkhd, basis + i * 4)).collect();
        let mut b = u32_bei(tkhd, basis + 36).unwrap_or(0) >> 16;
        let mut h = u32_bei(tkhd, basis + 40).unwrap_or(0) >> 16;
        if b == 0 || h == 0 {
            // Ersatzweise aus der Beschreibung der Bilddaten
            if let Some((sb, sh)) = stsd_groesse(trak) {
                (b, h) = (sb, sh);
            }
        }
        if b == 0 || h == 0 {
            continue;
        }
        info.drehung = if matrix.len() == 9 { drehung(&matrix) } else { 0 };
        (info.breite, info.hoehe) = if info.drehung % 180 == 90 { (h, b) } else { (b, h) };
        gefunden = true;
        break;
    }
    if !gefunden {
        return Err("Keine Bildspur gefunden".into());
    }

    // Apple: moov/meta mit keys + ilst
    if let Some(meta) = kind(moov, b"meta") {
        apple_meta(meta, &mut info);
    }
    // Ältere Form und viele Android-Handys: moov/udta mit ©xyz, ©mak, ©mod
    if let Some(udta) = kind(moov, b"udta") {
        if info.lage.is_none() {
            info.lage = udta_text(udta, b"\xa9xyz").and_then(|t| iso6709(&t));
        }
        if info.hersteller.is_none() {
            info.hersteller = udta_text(udta, b"\xa9mak");
        }
        if info.modell.is_none() {
            info.modell = udta_text(udta, b"\xa9mod");
        }
        if info.software.is_none() {
            info.software = udta_text(udta, b"\xa9swr");
        }
        if let Some(m) = kind(udta, b"meta") {
            apple_meta(m, &mut info);
        }
    }

    if info.aufnahme.is_none() {
        info.aufnahme = erstellt.and_then(zeit_seit_1904);
    }
    Ok(info)
}

/// Drehung aus der Anzeige-Matrix (a b u / c d v / x y w, Werte als 16.16-Festkomma)
fn drehung(m: &[i32]) -> u16 {
    let (a, b, c, d) = (m[0], m[1], m[3], m[4]);
    if a == 0 && d == 0 && b > 0 && c < 0 {
        90
    } else if a == 0 && d == 0 && b < 0 && c > 0 {
        270
    } else if a < 0 && d < 0 && b == 0 && c == 0 {
        180
    } else {
        0
    }
}

fn stsd_groesse(trak: &[u8]) -> Option<(u32, u32)> {
    let stsd = kind(kind(kind(kind(trak, b"mdia")?, b"minf")?, b"stbl")?, b"stsd")?;
    // [Version/Flags 4][Anzahl 4] dann Eintrag: [Größe 4][Typ 4][6 reserviert][2 Verweis][16 …][Breite 2][Höhe 2]
    let b = u16_bei(stsd, 8 + 8 + 8 + 16)? as u32;
    let h = u16_bei(stsd, 8 + 8 + 8 + 18)? as u32;
    Some((b, h))
}

/// meta (QuickTime-Form ohne, ISO-Form mit 4 Bytes Version/Flags) → keys + ilst
fn apple_meta(meta: &[u8], info: &mut VideoInfo) {
    let meta = if meta.get(4..8) == Some(b"hdlr") { meta } else { meta.get(4..).unwrap_or(&[]) };
    let Some(keys) = kind(meta, b"keys") else { return };
    let Some(ilst) = kind(meta, b"ilst") else { return };
    // keys: [Version/Flags 4][Anzahl 4] dann je [Größe 4][Namensraum 4][Name]
    let mut namen: Vec<String> = Vec::new();
    let mut pos = 8usize;
    while let Some(g) = u32_bei(keys, pos) {
        let g = g as usize;
        if g < 8 || pos + g > keys.len() {
            break;
        }
        namen.push(String::from_utf8_lossy(&keys[pos + 8..pos + g]).into_owned());
        pos += g;
    }
    for (typ, eintrag) in teile(ilst) {
        let nr = u32::from_be_bytes(typ) as usize;
        let Some(name) = nr.checked_sub(1).and_then(|i| namen.get(i)) else { continue };
        let Some(wert) = kind(eintrag, b"data").and_then(data_text) else { continue };
        match name.as_str() {
            "com.apple.quicktime.creationdate" => {
                if let Some((z, zone)) = iso_zeit(&wert) {
                    info.aufnahme = Some(z);
                    info.zeitzone = zone;
                }
            }
            "com.apple.quicktime.location.ISO6709" => info.lage = iso6709(&wert).or(info.lage),
            "com.apple.quicktime.make" => info.hersteller = Some(wert),
            "com.apple.quicktime.model" => info.modell = Some(wert),
            "com.apple.quicktime.software" => info.software = Some(wert),
            "com.apple.quicktime.content.identifier" => info.live_kennung = Some(wert),
            _ => {}
        }
    }
}

/// data: [Typ 4][Sprache 4][Wert]; Typ 1 = Text (UTF-8)
fn data_text(data: &[u8]) -> Option<String> {
    if u32_bei(data, 0)? & 0x00FF_FFFF != 1 {
        return None;
    }
    let t = String::from_utf8_lossy(data.get(8..)?).trim().trim_end_matches('\0').to_string();
    (!t.is_empty()).then_some(t)
}

/// udta-Text: [Länge 2][Sprache 2][Text]
fn udta_text(udta: &[u8], typ: &[u8; 4]) -> Option<String> {
    let d = kind(udta, typ)?;
    let n = u16_bei(d, 0)? as usize;
    let t = String::from_utf8_lossy(d.get(4..4 + n).or_else(|| d.get(4..))?).trim().trim_end_matches('\0').to_string();
    (!t.is_empty()).then_some(t)
}

/// „2019-07-24T11:25:40+0300“ → Ortszeit 11:25:40 und Zeitzone „+03:00“
fn iso_zeit(t: &str) -> Option<(NaiveDateTime, Option<String>)> {
    for muster in ["%Y-%m-%dT%H:%M:%S%z", "%Y-%m-%dT%H:%M:%S%.f%z", "%Y-%m-%dT%H:%M:%S%:z", "%Y-%m-%dT%H:%M:%S%.f%:z"] {
        if let Ok(z) = DateTime::parse_from_str(t, muster) {
            let s = z.offset().local_minus_utc();
            let zone = format!("{}{:02}:{:02}", if s < 0 { '-' } else { '+' }, s.abs() / 3600, s.abs() % 3600 / 60);
            return plausibel(z.naive_local()).map(|n| (n, Some(zone)));
        }
    }
    for muster in ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M:%S"] {
        if let Ok(n) = NaiveDateTime::parse_from_str(t, muster) {
            return plausibel(n).map(|n| (n, None));
        }
    }
    None
}

/// Sekunden seit 1.1.1904 (Weltzeit) → Ortszeit dieses Computers
fn zeit_seit_1904(s: u64) -> Option<NaiveDateTime> {
    const BIS_1970: i64 = 2_082_844_800;
    let unix = i64::try_from(s).ok()? - BIS_1970;
    let utc = Utc.timestamp_opt(unix, 0).single()?;
    plausibel(utc.with_timezone(&Local).naive_local())
}

/// Viele Geräte schreiben „0“ (= 1904) oder Unsinn – nur Zeiten ab 1990 und nicht in der Zukunft gelten
fn plausibel(z: NaiveDateTime) -> Option<NaiveDateTime> {
    let ab = chrono::NaiveDate::from_ymd_opt(1990, 1, 1)?.and_hms_opt(0, 0, 0)?;
    let bis = Local::now().naive_local() + chrono::Duration::days(2);
    (z >= ab && z <= bis).then_some(z)
}

/// „+32.0929+034.8620+011.000/“ → (Breite, Länge, Höhe)
fn iso6709(t: &str) -> Option<(f64, f64, Option<f64>)> {
    let mut zahlen = Vec::new();
    let mut aktuell = String::new();
    for c in t.chars() {
        if (c == '+' || c == '-') && !aktuell.is_empty() {
            zahlen.push(std::mem::take(&mut aktuell));
        }
        if c == '/' {
            break;
        }
        aktuell.push(c);
    }
    if !aktuell.is_empty() {
        zahlen.push(aktuell);
    }
    let z: Vec<f64> = zahlen.iter().map(|s| s.parse::<f64>()).collect::<Result<_, _>>().ok()?;
    let (b, l) = (*z.first()?, *z.get(1)?);
    if !(-90.0..=90.0).contains(&b) || !(-180.0..=180.0).contains(&l) || (b == 0.0 && l == 0.0) {
        return None;
    }
    Some((b, l, z.get(2).copied()))
}

/// „bytes=100-199“, „bytes=100-“, „bytes=-500“ → erstes und letztes Byte (nur der erste Bereich zählt)
pub fn bereich(kopf: &str, gesamt: u64) -> Option<(u64, u64)> {
    let r = kopf.trim().strip_prefix("bytes=")?.split(',').next()?.trim();
    let (a, e) = r.split_once('-')?;
    if gesamt == 0 {
        return None;
    }
    if a.is_empty() {
        let n: u64 = e.trim().parse().ok()?;
        return (n > 0).then(|| (gesamt.saturating_sub(n), gesamt - 1));
    }
    let von: u64 = a.trim().parse().ok()?;
    if von >= gesamt {
        return None;
    }
    let bis = if e.trim().is_empty() { gesamt - 1 } else { e.trim().parse::<u64>().ok()?.min(gesamt - 1) };
    (bis >= von).then_some((von, bis))
}

// ---------------------------------------------------------------------------
// Ortsangaben entfernen (Kopien zum Weitergeben)
// ---------------------------------------------------------------------------

/// Entfernt die Ortsangaben aus einer Videodatei – nur für eigene Kopien, nie für Originale!
/// Es werden nur einzelne Bytes im Inhaltsverzeichnis überschrieben, Länge und Aufbau bleiben gleich.
/// Liefert, ob etwas entfernt wurde.
pub fn ort_entfernen(pfad: &Path) -> Result<bool, String> {
    use std::io::Write;
    let (pos, mut moov) = moov_finden(pfad)?;
    if !ort_entfernen_in(&mut moov) {
        return Ok(false);
    }
    let mut f = std::fs::OpenOptions::new().write(true).open(pfad).map_err(|e| e.to_string())?;
    f.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
    f.write_all(&moov).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    Ok(true)
}

fn ort_entfernen_in(moov: &mut [u8]) -> bool {
    let mut geaendert = false;
    let mut metas: Vec<(usize, usize)> = Vec::new();
    for (typ, _, a, e) in bereiche(moov) {
        if &typ == b"meta" {
            metas.push((a, e));
        }
        if &typ == b"udta" {
            for (t2, k2, a2, e2) in bereiche(&moov[a..e]) {
                if &t2 == b"\xa9xyz" {
                    // Teil unkenntlich machen: „free“ wird von allen Programmen übersprungen
                    moov[a + k2 + 4..a + k2 + 8].copy_from_slice(b"free");
                    geaendert = true;
                }
                if &t2 == b"meta" {
                    metas.push((a + a2, a + e2));
                }
            }
        }
    }
    for (a, e) in metas {
        geaendert |= meta_ort_entfernen(moov, a, e);
    }
    geaendert
}

/// Apple-Angaben „com.apple.quicktime.location…“: Name umbenennen, Wert mit Leerzeichen überschreiben
fn meta_ort_entfernen(moov: &mut [u8], a: usize, e: usize) -> bool {
    let start = if moov.get(a + 4..a + 8) == Some(b"hdlr") { a } else { a + 4 };
    if start >= e {
        return false;
    }
    let teile = bereiche(&moov[start..e]);
    let Some(&(_, _, ka, ke)) = teile.iter().find(|t| &t.0 == b"keys") else { return false };
    let Some(&(_, _, ia, ie)) = teile.iter().find(|t| &t.0 == b"ilst") else { return false };
    let (ka, ke, ia, ie) = (start + ka, start + ke, start + ia, start + ie);
    const ORT: &[u8] = b"com.apple.quicktime.location";
    let mut nummern = Vec::new();
    let mut pos = ka + 8;
    let mut nr = 1u32;
    while let Some(g) = u32_bei(moov, pos) {
        let g = g as usize;
        if g < 8 || pos + g > ke {
            break;
        }
        let name = pos + 8..pos + g;
        if moov[name.clone()].starts_with(ORT) {
            // „location“ → „entfernt“ (gleich lang)
            let stelle = name.start + ORT.len() - 8;
            moov[stelle..stelle + 8].copy_from_slice(b"entfernt");
            nummern.push(nr);
        }
        pos += g;
        nr += 1;
    }
    if nummern.is_empty() {
        return false;
    }
    for (typ, _, ea, ee) in bereiche(&moov[ia..ie]) {
        if !nummern.contains(&u32::from_be_bytes(typ)) {
            continue;
        }
        for (t2, _, da, de) in bereiche(&moov[ia + ea..ia + ee]) {
            if &t2 == b"data" && de >= da + 8 {
                let (von, bis) = (ia + ea + da + 8, ia + ea + de);
                moov[von..bis].fill(b' ');
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Standbild über Windows (Media Foundation)
// ---------------------------------------------------------------------------

/// Holt ein Standbild (nach etwa einer Sekunde) in voller Größe, noch nicht gedreht.
pub fn standbild(pfad: &Path, dauer_ms: u64) -> Result<image::DynamicImage, crate::wic::WicFehler> {
    // Windows stürzt bei manchen unvollständigen Dateien ab (statt einen Fehler zu melden) –
    // darum bekommt es nur Videos, deren Bildspur vollständig beschrieben ist.
    let moov = moov_lesen(pfad).map_err(crate::wic::WicFehler::Kaputt)?;
    if !bildspur_vollstaendig(&moov) {
        return Err(crate::wic::WicFehler::Kaputt("Bildspur unvollständig".into()));
    }
    let stelle_ms = if dauer_ms > 2_000 { 1_000 } else { 0 };
    innen::standbild(pfad, stelle_ms)
}

/// Ist das Video mit HEVC („H.265“, iPhone ab 2017) gespeichert? Dafür braucht Windows eine Erweiterung.
pub fn ist_hevc(pfad: &Path) -> bool {
    moov_lesen(pfad).ok().and_then(|m| codec(&m)).is_some_and(|c| matches!(&c, b"hvc1" | b"hev1" | b"dvh1" | b"dvhe"))
}

/// Kann Windows dieses (HEVC-)Video entschlüsseln? `false` nur, wenn sicher die Erweiterung fehlt.
pub fn abspielbar(pfad: &Path) -> bool {
    let dauer = lesen(pfad).map(|v| v.dauer_ms).unwrap_or(0);
    !matches!(standbild(pfad, dauer), Err(crate::wic::WicFehler::ErweiterungFehlt))
}

/// Art der Bilddaten der Bildspur (z. B. „avc1“ = H.264, „hvc1“ = HEVC)
fn codec(moov: &[u8]) -> Option<[u8; 4]> {
    teile(moov).into_iter().filter(|(t, _)| t == b"trak").find_map(|(_, trak)| {
        let mdia = kind(trak, b"mdia")?;
        if kind(mdia, b"hdlr").and_then(|h| h.get(8..12)) != Some(b"vide") {
            return None;
        }
        let stsd = kind(kind(kind(mdia, b"minf")?, b"stbl")?, b"stsd")?;
        stsd.get(12..16)?.try_into().ok()
    })
}

/// Hat die Bildspur alle Tabellen, die zum Abspielen nötig sind, und mindestens ein Bild?
fn bildspur_vollstaendig(moov: &[u8]) -> bool {
    teile(moov).into_iter().filter(|(t, _)| t == b"trak").any(|(_, trak)| {
        let Some(mdia) = kind(trak, b"mdia") else { return false };
        if kind(mdia, b"hdlr").and_then(|h| h.get(8..12)) != Some(b"vide") {
            return false;
        }
        let Some(stbl) = kind(mdia, b"minf").and_then(|m| kind(m, b"stbl")) else { return false };
        let eintraege = kind(stbl, b"stsd").and_then(|d| u32_bei(d, 4)).unwrap_or(0);
        let bilder = kind(stbl, b"stsz").and_then(|d| u32_bei(d, 8)).or_else(|| kind(stbl, b"stz2").and_then(|d| u32_bei(d, 8)));
        eintraege > 0
            && bilder.unwrap_or(0) > 0
            && kind(stbl, b"stts").is_some()
            && kind(stbl, b"stsc").is_some()
            && (kind(stbl, b"stco").is_some() || kind(stbl, b"co64").is_some())
    })
}

#[cfg(windows)]
mod innen {
    use crate::wic::WicFehler;
    use image::{DynamicImage, RgbImage};
    use std::path::Path;
    use std::sync::OnceLock;
    use windows::core::{Interface, GUID, HSTRING};
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Variant::VT_I8;
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    fn fehler(e: windows::core::Error) -> WicFehler {
        let code = e.code().0 as u32;
        // 0xC00D… = Media Foundation; z. B. kein passender Entschlüssler (HEVC-Erweiterung fehlt)
        const NICHT_UNTERSTUETZT: [u32; 4] = [0xC00D_5212, 0xC00D_36B4, 0xC00D_36C4, 0xC00D_36B3];
        if NICHT_UNTERSTUETZT.contains(&code) {
            WicFehler::ErweiterungFehlt
        } else {
            WicFehler::Kaputt(format!("{e}"))
        }
    }

    fn starten() -> Result<(), WicFehler> {
        static GESTARTET: OnceLock<Result<(), String>> = OnceLock::new();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        GESTARTET
            .get_or_init(|| unsafe { MFStartup(MF_VERSION, MFSTARTUP_LITE).map_err(|e| e.to_string()) })
            .clone()
            .map_err(WicFehler::Kaputt)
    }

    pub fn standbild(pfad: &Path, stelle_ms: u64) -> Result<DynamicImage, WicFehler> {
        starten()?;
        let erster = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        unsafe {
            let mut attr: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attr, 1).map_err(fehler)?;
            let attr = attr.ok_or_else(|| WicFehler::Kaputt("keine Attribute".into()))?;
            attr.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1).map_err(fehler)?;
            let leser = MFCreateSourceReaderFromURL(&HSTRING::from(pfad.as_os_str()), &attr).map_err(fehler)?;
            leser.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false).map_err(fehler)?;
            leser.SetStreamSelection(erster, true).map_err(fehler)?;

            let art = MFCreateMediaType().map_err(fehler)?;
            art.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(fehler)?;
            art.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).map_err(fehler)?;
            leser.SetCurrentMediaType(erster, None, &art).map_err(fehler)?;
            if stelle_ms > 0 {
                // Stelle in 100-Nanosekunden-Schritten
                let mut stelle = PROPVARIANT::default();
                (*stelle.Anonymous.Anonymous).vt = VT_I8;
                (*stelle.Anonymous.Anonymous).Anonymous.hVal = (stelle_ms * 10_000) as i64;
                let _ = leser.SetCurrentPosition(&GUID::zeroed(), &stelle);
            }

            // Erstes echtes Bild holen (vorher kommen evtl. leere Meldungen)
            let mut probe = None;
            for _ in 0..200 {
                let mut flags = 0u32;
                let mut s: Option<IMFSample> = None;
                leser.ReadSample(erster, 0, None, Some(&mut flags), None, Some(&mut s)).map_err(fehler)?;
                if s.is_some() {
                    probe = s;
                    break;
                }
                if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 | MF_SOURCE_READERF_ERROR.0 as u32) != 0 {
                    break;
                }
            }
            let probe = probe.ok_or_else(|| WicFehler::Kaputt("kein Bild im Video".into()))?;
            // Größe erst jetzt abfragen: Beim ersten Bild kann sie sich noch ändern (z. B. 576 statt 568 Spalten)
            let art = leser.GetCurrentMediaType(erster).map_err(fehler)?;
            let groesse = art.GetUINT64(&MF_MT_FRAME_SIZE).map_err(fehler)?;
            let (b, h) = ((groesse >> 32) as u32, groesse as u32);
            if b == 0 || h == 0 || b > 16_384 || h > 16_384 {
                return Err(WicFehler::Kaputt(format!("Bildgröße {b}×{h}")));
            }
            // Sichtbarer Bereich (Entschlüssler liefern oft 1088 statt 1080 Zeilen)
            let mut bereich = (0u32, 0u32, b, h);
            let mut blob = [0u8; 16];
            if art.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut blob, None).is_ok() {
                let x = i16::from_le_bytes([blob[2], blob[3]]).max(0) as u32;
                let y = i16::from_le_bytes([blob[6], blob[7]]).max(0) as u32;
                let sb = i32::from_le_bytes(blob[8..12].try_into().unwrap()).max(0) as u32;
                let sh = i32::from_le_bytes(blob[12..16].try_into().unwrap()).max(0) as u32;
                if sb > 0 && sh > 0 && x + sb <= b && y + sh <= h {
                    bereich = (x, y, sb, sh);
                }
            }

            let puffer = probe.ConvertToContiguousBuffer().map_err(fehler)?;

            let mut pixel = vec![0u8; (bereich.2 * bereich.3 * 3) as usize];
            let mut kopieren = |zeile0: *const u8, schritt: isize, laenge: usize| -> Result<(), WicFehler> {
                let (x0, y0, sb, sh) = bereich;
                let noetig = (y0 + sh) as isize * schritt.abs();
                if noetig as usize > laenge && laenge != usize::MAX {
                    return Err(WicFehler::Kaputt("Bildpuffer zu klein".into()));
                }
                for y in 0..sh as usize {
                    let quelle = zeile0.offset((y0 as isize + y as isize) * schritt + x0 as isize * 4);
                    let zeile = std::slice::from_raw_parts(quelle, sb as usize * 4);
                    let ziel = &mut pixel[y * sb as usize * 3..(y + 1) * sb as usize * 3];
                    for (z, q) in ziel.as_chunks_mut::<3>().0.iter_mut().zip(zeile.as_chunks::<4>().0) {
                        // Speicherreihenfolge Blau, Grün, Rot, (frei)
                        z[0] = q[2];
                        z[1] = q[1];
                        z[2] = q[0];
                    }
                }
                Ok(())
            };
            if let Ok(zwei_d) = puffer.cast::<IMF2DBuffer>() {
                let mut zeile0: *mut u8 = std::ptr::null_mut();
                let mut schritt = 0i32;
                zwei_d.Lock2D(&mut zeile0, &mut schritt).map_err(fehler)?;
                // Lock2D zeigt auf die oberste Zeile; ein negativer Schritt heißt „von unten nach oben gespeichert“
                let r = kopieren(zeile0, schritt as isize, usize::MAX);
                let _ = zwei_d.Unlock2D();
                r?;
            } else {
                let mut daten: *mut u8 = std::ptr::null_mut();
                let mut laenge = 0u32;
                puffer.Lock(&mut daten, None, Some(&mut laenge)).map_err(fehler)?;
                let schritt = art.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|s| s as i32).unwrap_or((b * 4) as i32);
                let r = if schritt < 0 {
                    // von unten nach oben: oberste Zeile liegt am Ende
                    let start = daten.add(((h - 1) * (-schritt) as u32) as usize);
                    kopieren(start, schritt as isize, usize::MAX)
                } else {
                    kopieren(daten, schritt as isize, laenge as usize)
                };
                let _ = puffer.Unlock();
                r?;
            }
            let bild = RgbImage::from_raw(bereich.2, bereich.3, pixel)
                .ok_or_else(|| WicFehler::Kaputt("Bildpuffer passt nicht".into()))?;
            Ok(DynamicImage::ImageRgb8(bild))
        }
    }
}

/// Handy: Standbild über Android (handy_bilder.rs)
#[cfg(target_os = "android")]
mod innen {
    pub use crate::handy_bilder::video_bild as standbild;
}

#[cfg(not(any(windows, target_os = "android")))]
mod innen {
    use crate::wic::WicFehler;
    pub fn standbild(_pfad: &std::path::Path, _stelle_ms: u64) -> Result<image::DynamicImage, WicFehler> {
        Err(WicFehler::ErweiterungFehlt)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// Für Tests: selbst gebaute Mini-Videos (ohne Bilddaten)
#[doc(hidden)]
pub mod testdatei {
    fn atom(typ: &[u8; 4], inhalt: &[u8]) -> Vec<u8> {
        let mut v = ((inhalt.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(typ);
        v.extend_from_slice(inhalt);
        v
    }

    /// Baut ein kleines (nicht abspielbares) MOV mit allen Eckdaten.
    pub fn mov(drehung: u16, dauer_s: u32, schluessel: &[(&str, &str)]) -> Vec<u8> {
        let mut mvhd = vec![0u8; 4];
        mvhd.extend(3_600_000_000u32.to_be_bytes()); // erstellt (2018)
        mvhd.extend(0u32.to_be_bytes());
        mvhd.extend(600u32.to_be_bytes()); // Takt
        mvhd.extend((dauer_s * 600).to_be_bytes());
        mvhd.extend([0u8; 80]);

        let mut tkhd = vec![0u8; 4];
        tkhd.extend([0u8; 20]);
        tkhd.extend([0u8; 16]);
        let eins = 0x0001_0000i32;
        let (a, b, c, d) = match drehung {
            90 => (0, eins, -eins, 0),
            180 => (-eins, 0, 0, -eins),
            270 => (0, -eins, eins, 0),
            _ => (eins, 0, 0, eins),
        };
        for z in [a, b, 0, c, d, 0, 0, 0, 0x4000_0000] {
            tkhd.extend(z.to_be_bytes());
        }
        tkhd.extend((1920u32 << 16).to_be_bytes());
        tkhd.extend((1080u32 << 16).to_be_bytes());

        let mut hdlr = vec![0u8; 8];
        hdlr.extend(b"vide");
        hdlr.extend([0u8; 12]);
        let trak = atom(b"trak", &[atom(b"tkhd", &tkhd), atom(b"mdia", &atom(b"hdlr", &hdlr))].concat());

        let mut keys = vec![0u8; 4];
        keys.extend((schluessel.len() as u32).to_be_bytes());
        let mut ilst = Vec::new();
        for (i, (k, w)) in schluessel.iter().enumerate() {
            keys.extend(((k.len() + 8) as u32).to_be_bytes());
            keys.extend(b"mdta");
            keys.extend(k.as_bytes());
            let mut data = 1u32.to_be_bytes().to_vec();
            data.extend([0u8; 4]);
            data.extend(w.as_bytes());
            ilst.extend(atom(&((i + 1) as u32).to_be_bytes(), &atom(b"data", &data)));
        }
        let mut mhdlr = vec![0u8; 8];
        mhdlr.extend(b"mdta");
        mhdlr.extend([0u8; 12]);
        let meta = atom(b"meta", &[atom(b"hdlr", &mhdlr), atom(b"keys", &keys), atom(b"ilst", &ilst)].concat());

        let moov = atom(b"moov", &[atom(b"mvhd", &mvhd), trak, meta].concat());
        let mut ftyp = b"qt  ".to_vec();
        ftyp.extend([0u8; 4]);
        ftyp.extend(b"qt  ");
        [atom(b"ftyp", &ftyp), atom(b"wide", &[]), atom(b"mdat", &[0u8; 100]), moov].concat()
    }
}

#[cfg(test)]
mod tests {
    use super::testdatei::mov as test_mov;
    use super::*;

    #[test]
    fn eckdaten_werden_gelesen() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("a.mov");
        std::fs::write(
            &p,
            test_mov(
                90,
                12,
                &[
                    ("com.apple.quicktime.creationdate", "2019-07-24T11:25:40+0300"),
                    ("com.apple.quicktime.location.ISO6709", "+48.1374+011.5755+519.000/"),
                    ("com.apple.quicktime.make", "Apple"),
                    ("com.apple.quicktime.model", "iPhone 12"),
                ],
            ),
        )
        .unwrap();
        let v = lesen(&p).unwrap();
        assert_eq!(v.dauer_ms, 12_000);
        assert_eq!((v.breite, v.hoehe, v.drehung), (1080, 1920, 90));
        assert_eq!(v.ausrichtung(), 6);
        assert_eq!(v.aufnahme.unwrap().to_string(), "2019-07-24 11:25:40");
        assert_eq!(v.zeitzone.as_deref(), Some("+03:00"));
        assert_eq!(v.lage, Some((48.1374, 11.5755, Some(519.0))));
        assert_eq!(v.modell.as_deref(), Some("iPhone 12"));
        assert!(!v.ist_live_foto());
        let g = v.gelesen();
        assert_eq!(g.kamera.gps_breite, Some(48.1374));
        assert_eq!(g.ausrichtung, 6);
    }

    #[test]
    fn ohne_apple_datum_gilt_die_entstehungszeit() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("b.mov");
        std::fs::write(&p, test_mov(0, 3, &[])).unwrap();
        let v = lesen(&p).unwrap();
        assert_eq!((v.breite, v.hoehe, v.drehung), (1920, 1080, 0));
        // 3 600 000 000 s nach 1904 = 2018-01-29 (Weltzeit)
        assert_eq!(v.aufnahme.unwrap().date().to_string()[..7], *"2018-01");
        assert!(v.lage.is_none());
    }

    #[test]
    fn live_foto_wird_erkannt() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("c.mov");
        let kennung = [("com.apple.quicktime.content.identifier", "1F2E3D4C")];
        std::fs::write(&p, test_mov(0, 3, &kennung)).unwrap();
        assert!(lesen(&p).unwrap().ist_live_foto());
        // Lange Filme mit Kennung sind keine Live-Fotos
        std::fs::write(&p, test_mov(0, 30, &kennung)).unwrap();
        assert!(!lesen(&p).unwrap().ist_live_foto());
    }

    #[test]
    fn kaputte_dateien_geben_fehler() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("d.mov");
        std::fs::write(&p, b"\0\0\0\x14ftypqt  \0\0\0\0qt  \0\0\0\x08mdat").unwrap();
        assert!(lesen(&p).is_err());
        std::fs::write(&p, b"\xff\xff\xff\xffmoov").unwrap();
        assert!(lesen(&p).is_err());
    }

    #[test]
    fn ort_wird_aus_der_kopie_entfernt() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("k.mov");
        let schluessel = [
            ("com.apple.quicktime.location.ISO6709", "+48.1374+011.5755+519.000/"),
            ("com.apple.quicktime.location.accuracy.horizontal", "4.5"),
            ("com.apple.quicktime.model", "iPhone 12"),
        ];
        std::fs::write(&p, test_mov(0, 8, &schluessel)).unwrap();
        let vorher = std::fs::metadata(&p).unwrap().len();
        assert!(lesen(&p).unwrap().lage.is_some());
        assert!(ort_entfernen(&p).unwrap());
        let v = lesen(&p).unwrap();
        assert!(v.lage.is_none());
        assert_eq!(v.modell.as_deref(), Some("iPhone 12"), "anderes bleibt");
        assert_eq!(v.dauer_ms, 8000);
        assert_eq!(std::fs::metadata(&p).unwrap().len(), vorher, "gleich lang");
        let roh = std::fs::read(&p).unwrap();
        assert!(!roh.windows(8).any(|w| w == b"+48.1374"));
        assert!(!ort_entfernen(&p).unwrap(), "nichts mehr zu tun");
    }

    #[test]
    fn bereiche() {
        assert_eq!(bereich("bytes=0-", 1000), Some((0, 999)));
        assert_eq!(bereich("bytes=100-199", 1000), Some((100, 199)));
        assert_eq!(bereich("bytes=900-5000", 1000), Some((900, 999)));
        assert_eq!(bereich("bytes=-100", 1000), Some((900, 999)));
        assert_eq!(bereich("bytes=-5000", 1000), Some((0, 999)));
        assert_eq!(bereich("bytes=1000-", 1000), None);
        assert_eq!(bereich("bytes=5-2", 1000), None);
        assert_eq!(bereich("bytes=0-", 0), None);
        assert_eq!(bereich("Unsinn", 1000), None);
    }

    #[test]
    fn ortsangaben() {
        assert_eq!(iso6709("+32.0929+034.8620/"), Some((32.0929, 34.862, None)));
        assert_eq!(iso6709("-33.8688+151.2093+010.5/"), Some((-33.8688, 151.2093, Some(10.5))));
        assert_eq!(iso6709("+00.0000+000.0000/"), None);
        assert_eq!(iso6709("Unsinn"), None);
    }

    /// Nur von Hand mit echten Videos: `cargo test video_ordner_zeigen -- --ignored --nocapture`
    /// (Ordner in der Umgebungsvariable FOTOTHEK_TESTVIDEOS)
    #[test]
    #[ignore]
    fn video_ordner_zeigen() {
        let ordner = std::env::var("FOTOTHEK_TESTVIDEOS").expect("FOTOTHEK_TESTVIDEOS setzen");
        let ziel = std::env::temp_dir().join("fotothek-standbilder");
        std::fs::create_dir_all(&ziel).unwrap();
        for e in std::fs::read_dir(ordner).unwrap().filter_map(Result::ok) {
            let p = e.path();
            let v = lesen(&p);
            println!("{}: {v:?}", p.display());
            if let Ok(v) = v {
                match standbild(&p, v.dauer_ms) {
                    Ok(b) => {
                        let n = ziel.join(format!("{}.jpg", p.file_stem().unwrap().to_string_lossy()));
                        b.to_rgb8().save(&n).unwrap();
                        println!("   Standbild {}×{} → {}", b.width(), b.height(), n.display());
                    }
                    Err(f) => println!("   kein Standbild: {f}"),
                }
                // Ort aus einer Kopie entfernen: danach ohne Ort, aber weiter abspielbar
                let kopie = ziel.join(format!("ohne-ort-{}", p.file_name().unwrap().to_string_lossy()));
                let _ = std::fs::remove_file(&kopie);
                std::fs::copy(&p, &kopie).unwrap();
                println!("   Ort entfernt: {:?}", ort_entfernen(&kopie));
                let w = lesen(&kopie).unwrap();
                assert!(w.lage.is_none());
                assert_eq!(w.dauer_ms, v.dauer_ms);
                println!("   Kopie abspielbar: {}", standbild(&kopie, w.dauer_ms).is_ok());
                println!("   HEVC: {} – Windows kann es zeigen: {}", ist_hevc(&p), abspielbar(&p));
            }
        }
    }
}
