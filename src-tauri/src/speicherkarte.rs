//! Speicherkarte oder Kamera erkennen: Wird ein Laufwerk mit einem Ordner „DCIM“ (so legen Kameras und
//! viele Handys ihre Fotos ab) angesteckt, meldet die Fotothek es und bietet an, die Fotos zu übernehmen.
//! Es wird nur gelesen – auf der Karte wird nie etwas verändert oder gelöscht.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use serde::Serialize;
use walkdir::WalkDir;

use crate::bildinfo::UNTERSTUETZTE_ENDUNGEN;

/// So oft wird nachgesehen
const TAKT: Duration = Duration::from_secs(3);
/// So oft wird ein neues Laufwerk noch einmal angesehen, falls „DCIM“ nicht sofort lesbar ist
const VERSUCHE: u8 = 4;
/// Höchstens so viele Dateien zählen (große Karten sollen nicht lange aufhalten)
const ZAEHLEN_MAX: usize = 200_000;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Speicherkarte {
    /// „E:“
    pub laufwerk: String,
    /// Name des Laufwerks („EOS_DIGITAL“), falls vorhanden
    pub name: Option<String>,
    /// Ordner mit den Fotos (…\DCIM)
    pub ordner: PathBuf,
    pub fotos: usize,
}

/// Fotos (unterstützte Formate) in einem Ordner zählen
pub fn fotos_zaehlen(ordner: &Path) -> usize {
    WalkDir::new(ordner)
        .max_depth(5)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| UNTERSTUETZTE_ENDUNGEN.contains(&x.to_ascii_lowercase().as_str()))
        })
        .take(ZAEHLEN_MAX)
        .count()
}

/// Ordner mit Fotos auf einem Laufwerk („X:\DCIM“), falls vorhanden und mit Fotos
pub fn fotoordner(wurzel: &Path) -> Option<(PathBuf, usize)> {
    let dcim = std::fs::read_dir(wurzel)
        .ok()?
        .filter_map(Result::ok)
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("DCIM") && e.path().is_dir())?
        .path();
    let n = fotos_zaehlen(&dcim);
    (n > 0).then_some((dcim, n))
}

/// Laufwerke: Buchstabe und ob es ein Wechseldatenträger ist (Speicherkarte, USB-Stick)
#[cfg(windows)]
fn laufwerke() -> Vec<(char, bool)> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    let maske = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| maske & (1 << i) != 0)
        .map(|i| {
            let c = (b'A' + i) as char;
            let wurzel: Vec<u16> = format!("{c}:\\").encode_utf16().chain(Some(0)).collect();
            let art = unsafe { GetDriveTypeW(PCWSTR(wurzel.as_ptr())) };
            // 2 = Wechseldatenträger, 3 = Festplatte, 4 = Netzlaufwerk, 5 = CD/DVD
            (c, art == 2)
        })
        .filter(|&(c, _)| c != 'A' && c != 'B')
        .collect()
}

#[cfg(not(windows))]
fn laufwerke() -> Vec<(char, bool)> {
    Vec::new()
}

#[cfg(windows)]
fn laufwerk_name(c: char) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetVolumeInformationW;
    let wurzel: Vec<u16> = format!("{c}:\\").encode_utf16().chain(Some(0)).collect();
    let mut name = [0u16; 261];
    unsafe { GetVolumeInformationW(PCWSTR(wurzel.as_ptr()), Some(&mut name), None, None, None, None) }.ok()?;
    let laenge = name.iter().position(|&z| z == 0).unwrap_or(name.len());
    let n = String::from_utf16_lossy(&name[..laenge]).trim().to_string();
    (!n.is_empty()).then_some(n)
}

#[cfg(not(windows))]
fn laufwerk_name(_c: char) -> Option<String> {
    None
}

fn ansehen(c: char) -> Option<Speicherkarte> {
    let (ordner, fotos) = fotoordner(Path::new(&format!("{c}:\\")))?;
    Some(Speicherkarte { laufwerk: format!("{c}:"), name: laufwerk_name(c), ordner, fotos })
}

/// Im Hintergrund auf Speicherkarten achten (nur einmal je Programmstart). Beim Start werden
/// eingesteckte Wechseldatenträger gemeldet, danach jedes neu erscheinende Laufwerk mit Fotos.
pub fn beobachten(melden: impl Fn(Speicherkarte) + Send + 'static) {
    static GESTARTET: OnceLock<()> = OnceLock::new();
    if GESTARTET.set(()).is_err() {
        return;
    }
    let _ = std::thread::Builder::new().name("speicherkarte".into()).spawn(move || {
        let mut bekannt: HashSet<char> = HashSet::new();
        // Neu erschienen, „DCIM“ aber noch nicht gefunden: noch einige Male nachsehen
        let mut offen: HashMap<char, u8> = HashMap::new();
        for (c, wechsel) in laufwerke() {
            bekannt.insert(c);
            if wechsel {
                if let Some(k) = ansehen(c) {
                    melden(k);
                }
            }
        }
        loop {
            std::thread::sleep(TAKT);
            let jetzt: HashSet<char> = laufwerke().into_iter().map(|(c, _)| c).collect();
            for &c in jetzt.difference(&bekannt) {
                offen.insert(c, VERSUCHE);
            }
            offen.retain(|c, _| jetzt.contains(c));
            let mut fertig = Vec::new();
            for (&c, rest) in offen.iter_mut() {
                if let Some(k) = ansehen(c) {
                    melden(k);
                    fertig.push(c);
                } else {
                    *rest -= 1;
                    if *rest == 0 {
                        fertig.push(c);
                    }
                }
            }
            for c in fertig {
                offen.remove(&c);
            }
            bekannt = jetzt;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nur von Hand: zeigt die Laufwerke dieses Computers (`cargo test laufwerke_zeigen -- --ignored --nocapture`)
    #[test]
    #[ignore]
    fn laufwerke_zeigen() {
        for (c, wechsel) in laufwerke() {
            println!("{c}: wechselbar={wechsel} name={:?}", laufwerk_name(c));
        }
    }

    #[test]
    fn dcim_wird_gefunden_und_gezaehlt() {
        let t = tempfile::tempdir().unwrap();
        assert!(fotoordner(t.path()).is_none());
        let dcim = t.path().join("DCIM").join("100CANON");
        std::fs::create_dir_all(&dcim).unwrap();
        assert!(fotoordner(t.path()).is_none(), "leer");
        for n in ["IMG_0001.JPG", "IMG_0002.jpeg", "IMG_0003.HEIC", "MVI_0004.MOV", "notiz.txt"] {
            std::fs::write(dcim.join(n), b"x").unwrap();
        }
        let (ordner, n) = fotoordner(t.path()).unwrap();
        assert_eq!(ordner, t.path().join("DCIM"));
        assert_eq!(n, 4, "Fotos und Videos");
    }
}
