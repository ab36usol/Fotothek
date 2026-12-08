//! Speicherplatz: Wie viel Platz braucht die Fotothek, wofür, und wie viel ist auf der Festplatte noch frei?
//!
//! Gezählt wird, was wirklich im Bibliotheksordner liegt (Dateigrößen), aufgeteilt nach Fotos, Videos,
//! Papierkorb, Vorschaubildern, Detailkarten und den Fotothek-Daten (Alben, Schlagwörter … in der
//! Datenbank). Fotos werden außerdem nach Jahresordnern und nach dem Ordner, aus dem sie kamen, gruppiert.
//! Verknüpfte Fotos (Hardlink zum Original) belegen keinen zusätzlichen Platz – das wird extra ausgewiesen.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use walkdir::WalkDir;

use crate::bibliothek::{Bibliothek, DATENBANK_NAME, FOTO_ORDNER, VORSCHAU_ORDNER};
use crate::fehler::Ergebnis;

/// Höchstens so viele Ordner einzeln; der Rest wird zu „Sonstige“ zusammengefasst (macht die Oberfläche)
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Teil {
    /// Schlüssel oder Name (Jahr, Ordnername, Bereich der Daten)
    pub name: String,
    pub bytes: u64,
    pub anzahl: u64,
    /// Nur bei Herkunftsordnern: der volle Ordnerpfad
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pfad: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Laufwerk {
    /// „D:“
    pub name: String,
    pub frei: u64,
    pub gesamt: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Speicherplatz {
    /// Alles im Bibliotheksordner zusammen
    pub gesamt: u64,
    pub fotos: Teil,
    pub videos: Teil,
    /// Handy: Fotos und Videos, die an Ort und Stelle bleiben (nicht im Bibliotheksordner, nicht in `gesamt`,
    /// ohne Papierkorb) – sie brauchen keinen zusätzlichen Platz
    pub handy_fotos: Teil,
    pub handy_videos: Teil,
    pub papierkorb: Teil,
    /// Vorschaubilder und große Standbilder (jederzeit neu erzeugbar)
    pub vorschau: u64,
    /// Fotothek-Daten (Datenbank mit Alben, Schlagwörtern, Kameradaten …)
    pub daten: u64,
    pub karten: u64,
    /// Alles andere im Ordner (z. B. halbfertige Kopien)
    pub sonstiges: u64,
    /// Fotos/Videos, die sich den Platz mit dem Original teilen (Verknüpfung) – belegen keinen Extra-Platz
    pub geteilt: u64,
    pub laufwerk: Option<Laufwerk>,
    /// Fotos und Videos (ohne Papierkorb) nach Jahresordner, neueste zuerst
    pub nach_jahr: Vec<Teil>,
    /// … nach dem Ordner, aus dem sie hinzugefügt wurden, größte zuerst
    pub nach_herkunft: Vec<Teil>,
    /// Fotothek-Daten aufgeteilt (Schlüssel: kameradaten, fotoliste, alben, schlagwoerter, orte, von_hand,
    /// bearbeitungen, einstellungen, frei, sonstiges), größte zuerst
    pub daten_teile: Vec<Teil>,
}

struct Eintrag {
    video: bool,
    papierkorb: bool,
    herkunft: PathBuf,
}

/// Ein Foto an Ort und Stelle (Handy)
struct AnOrt {
    video: bool,
    bytes: u64,
    jahr: String,
    herkunft: PathBuf,
}

impl Bibliothek {
    /// Speicherplatz zählen (dauert bei vielen Fotos einige Sekunden – im Hintergrund aufrufen)
    pub fn speicherplatz(&self) -> Ergebnis<Speicherplatz> {
        let wurzel = self.wurzel().to_path_buf();

        // Was in der Bibliothek liegt, laut Datenbank; Fotos an Ort und Stelle (Handy) extra
        let mut eintraege: HashMap<String, Eintrag> = HashMap::new();
        let mut an_ort: Vec<AnOrt> = Vec::new();
        {
            let db = self.db();
            let mut st = db.prepare(
                "SELECT datei, dauer_ms IS NOT NULL, im_papierkorb_seit IS NOT NULL, original_pfad, groesse, aufnahme_zeit
                 FROM fotos",
            )?;
            let mut z = st.query([])?;
            while let Some(r) = z.next()? {
                let datei: String = r.get(0)?;
                let video: bool = r.get(1)?;
                let papierkorb: bool = r.get(2)?;
                let original: String = r.get(3)?;
                let herkunft = Path::new(&original).parent().map(Path::to_path_buf).unwrap_or_default();
                if crate::an_ort::ist_an_ort(&datei) {
                    // Im Papierkorb nur ausgeblendet – das Foto bleibt ohnehin auf dem Handy
                    if !papierkorb {
                        let zeit: String = r.get(5)?;
                        an_ort.push(AnOrt {
                            video,
                            bytes: r.get::<_, i64>(4)?.max(0) as u64,
                            jahr: zeit.get(..4).unwrap_or("?").to_string(),
                            herkunft,
                        });
                    }
                } else {
                    eintraege.insert(schluessel(&datei), Eintrag { video, papierkorb, herkunft });
                }
            }
        }

        let mut s = Speicherplatz {
            gesamt: 0,
            fotos: Teil::default(),
            videos: Teil::default(),
            handy_fotos: Teil::default(),
            handy_videos: Teil::default(),
            papierkorb: Teil::default(),
            vorschau: 0,
            daten: 0,
            karten: 0,
            sonstiges: 0,
            geteilt: 0,
            laufwerk: laufwerk(&wurzel),
            nach_jahr: Vec::new(),
            nach_herkunft: Vec::new(),
            daten_teile: Vec::new(),
        };
        let mut jahre: HashMap<String, Teil> = HashMap::new();
        let mut herkunft: HashMap<PathBuf, Teil> = HashMap::new();

        for e in WalkDir::new(&wurzel).follow_links(false).into_iter().filter_map(Result::ok) {
            if !e.file_type().is_file() {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            let groesse = m.len();
            s.gesamt += groesse;
            let Ok(rel) = e.path().strip_prefix(&wurzel) else { continue };
            let oben = rel.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
            if oben == FOTO_ORDNER {
                let rel_text = rel.to_string_lossy().replace('\\', "/");
                let Some(eintrag) = eintraege.get(&schluessel(&rel_text)) else {
                    s.sonstiges += groesse;
                    continue;
                };
                if verknuepft(e.path()) {
                    s.geteilt += groesse;
                }
                let teil = if eintrag.papierkorb {
                    &mut s.papierkorb
                } else if eintrag.video {
                    &mut s.videos
                } else {
                    &mut s.fotos
                };
                teil.bytes += groesse;
                teil.anzahl += 1;
                if eintrag.papierkorb {
                    continue;
                }
                // library/JJJJ/MM/… → Jahresordner
                let jahr = rel_text.split('/').nth(1).unwrap_or("").to_string();
                let j = jahre.entry(jahr.clone()).or_insert_with(|| Teil { name: jahr, ..Default::default() });
                j.bytes += groesse;
                j.anzahl += 1;
                let h = herkunft.entry(eintrag.herkunft.clone()).or_insert_with(|| Teil {
                    name: ordner_name(&eintrag.herkunft),
                    pfad: Some(eintrag.herkunft.to_string_lossy().into_owned()),
                    ..Default::default()
                });
                h.bytes += groesse;
                h.anzahl += 1;
            } else if oben == VORSCHAU_ORDNER {
                s.vorschau += groesse;
            } else if oben == crate::kartenpakete::ORDNER {
                s.karten += groesse;
            } else if oben.starts_with(DATENBANK_NAME) {
                // fotothek.db, fotothek.db-wal, fotothek.db-shm
                s.daten += groesse;
            } else {
                s.sonstiges += groesse;
            }
        }

        for e in an_ort {
            let teil = if e.video { &mut s.handy_videos } else { &mut s.handy_fotos };
            teil.bytes += e.bytes;
            teil.anzahl += 1;
            let j = jahre.entry(e.jahr.clone()).or_insert_with(|| Teil { name: e.jahr, ..Default::default() });
            j.bytes += e.bytes;
            j.anzahl += 1;
            let h = herkunft.entry(e.herkunft.clone()).or_insert_with(|| Teil {
                name: ordner_name(&e.herkunft),
                pfad: Some(e.herkunft.to_string_lossy().into_owned()),
                ..Default::default()
            });
            h.bytes += e.bytes;
            h.anzahl += 1;
        }

        s.nach_jahr = jahre.into_values().collect();
        s.nach_jahr.sort_by(|a, b| b.name.cmp(&a.name));
        s.nach_herkunft = herkunft.into_values().collect();
        s.nach_herkunft.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
        s.daten_teile = self.daten_teile(s.daten)?;
        Ok(s)
    }

    /// Wofür die Fotothek-Daten ihren Platz brauchen (aus der Datenbank selbst gemessen)
    fn daten_teile(&self, daten_gesamt: u64) -> Ergebnis<Vec<Teil>> {
        let db = self.db();
        // Jede Tabelle und jedes Verzeichnis gehört zu einer Tabelle
        let zu_tabelle: HashMap<String, String> = {
            let mut st = db.prepare("SELECT name, tbl_name FROM sqlite_schema WHERE type IN ('table', 'index')")?;
            let z = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let groessen: Vec<(String, i64)> = {
            let mut st = db.prepare("SELECT name, SUM(pgsize) FROM dbstat GROUP BY name")?;
            let z = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            z.collect::<Result<_, _>>()?
        };
        let seite: i64 = db.query_row("PRAGMA page_size", [], |r| r.get(0))?;
        let frei: i64 = db.query_row("PRAGMA freelist_count", [], |r| r.get(0))?;
        let anzahl: i64 = db.query_row("SELECT COUNT(*) FROM fotos", [], |r| r.get(0))?;

        let mut teile: HashMap<&'static str, u64> = HashMap::new();
        for (name, bytes) in groessen {
            let tabelle = zu_tabelle.get(&name).map(String::as_str).unwrap_or(name.as_str());
            *teile.entry(bereich(tabelle)).or_default() += bytes.max(0) as u64;
        }
        *teile.entry("frei").or_default() += (frei.max(0) * seite.max(0)) as u64;
        let gezaehlt: u64 = teile.values().sum();
        // Rest (z. B. die Änderungsdatei, die SQLite regelmäßig einarbeitet)
        if daten_gesamt > gezaehlt {
            *teile.entry("sonstiges").or_default() += daten_gesamt - gezaehlt;
        }
        let mut v: Vec<Teil> = teile
            .into_iter()
            .filter(|(_, b)| *b > 0)
            .map(|(n, b)| Teil { name: n.to_string(), bytes: b, anzahl: if n == "fotoliste" { anzahl as u64 } else { 0 }, pfad: None })
            .collect();
        v.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
        Ok(v)
    }
}

/// Tabelle → Bereich, wie er dem Nutzer gezeigt wird
fn bereich(tabelle: &str) -> &'static str {
    match tabelle {
        "fotos" => "fotoliste",
        "foto_kameradaten" => "kameradaten",
        "alben" | "album_fotos" => "alben",
        "schlagwoerter" | "foto_schlagwoerter" | "schlagwoerter_abgewaehlt" => "schlagwoerter",
        "foto_orte" => "orte",
        "foto_ort_von_hand" => "von_hand",
        "foto_bearbeitung" => "bearbeitungen",
        "einstellungen" => "einstellungen",
        _ => "sonstiges",
    }
}

/// Vergleichsschlüssel für Pfade in der Bibliothek (Windows unterscheidet keine Groß-/Kleinschreibung)
fn schluessel(rel: &str) -> String {
    rel.replace('\\', "/").to_lowercase()
}

/// „D:\Bilder\Urlaub 2019“ → „Urlaub 2019“; ein Laufwerk allein → „D:“
fn ordner_name(p: &Path) -> String {
    match p.file_name() {
        Some(n) => n.to_string_lossy().into_owned(),
        None => {
            let t = p.to_string_lossy().trim_end_matches(['\\', '/']).to_string();
            if t.is_empty() { "?".into() } else { t }
        }
    }
}

/// Teilt sich die Datei den Platz mit einer anderen (Verknüpfung, mehr als ein Name)?
#[cfg(windows)]
fn verknuepft(pfad: &Path) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION};
    let Ok(f) = std::fs::File::open(pfad) else { return false };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(f.as_raw_handle()), &mut info) }.is_ok() && info.nNumberOfLinks > 1
}

#[cfg(not(windows))]
fn verknuepft(pfad: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(pfad).map(|m| m.nlink() > 1).unwrap_or(false)
}

/// Freier und gesamter Platz auf dem Laufwerk der Bibliothek
#[cfg(windows)]
fn laufwerk(wurzel: &Path) -> Option<Laufwerk> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let echt = std::fs::canonicalize(wurzel).unwrap_or_else(|_| wurzel.to_path_buf());
    let (mut frei, mut gesamt) = (0u64, 0u64);
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(echt.as_os_str()), Some(&mut frei), Some(&mut gesamt), None) }.ok()?;
    // „\\?\D:\…“ → „D:“
    let text = echt.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let name = text.get(..2).filter(|n| n.ends_with(':')).map(str::to_string).unwrap_or(text);
    Some(Laufwerk { name, frei, gesamt })
}

/// Handy: freier und gesamter Platz im Speicher des Handys (der Name wird in der Oberfläche gesetzt)
#[cfg(target_os = "android")]
fn laufwerk(wurzel: &Path) -> Option<Laufwerk> {
    use std::os::unix::ffi::OsStrExt;
    let pfad = std::ffi::CString::new(wurzel.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(pfad.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let block = s.f_frsize as u64;
    Some(Laufwerk { name: String::new(), frei: s.f_bavail as u64 * block, gesamt: s.f_blocks as u64 * block })
}

#[cfg(not(any(windows, target_os = "android")))]
fn laufwerk(_wurzel: &Path) -> Option<Laufwerk> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_und_bereiche() {
        assert_eq!(ordner_name(Path::new(r"D:\Bilder\Urlaub 2019")), "Urlaub 2019");
        assert_eq!(ordner_name(Path::new(r"E:\")), "E:");
        assert_eq!(bereich("album_fotos"), "alben");
        assert_eq!(bereich("foto_schlagwoerter"), "schlagwoerter");
        assert_eq!(bereich("sqlite_schema"), "sonstiges");
        assert_eq!(schluessel(r"library\2024\07\AB.JPG"), "library/2024/07/ab.jpg");
    }
}
