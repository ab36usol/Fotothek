//! Lokales Protokoll für technische Details (nie sichtbar in der Oberfläche,
//! wird nirgendwohin gesendet). Datei: <App-Datenordner>/protokoll.txt

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

static DATEI: Mutex<Option<(PathBuf, File)>> = Mutex::new(None);
const MAX_GROESSE: u64 = 2 * 1024 * 1024;

pub fn einrichten(ordner: PathBuf) {
    let _ = fs::create_dir_all(&ordner);
    let pfad = ordner.join("protokoll.txt");
    // Zu große Protokolle umbenennen, damit die Datei nicht endlos wächst.
    if fs::metadata(&pfad).map(|m| m.len() > MAX_GROESSE).unwrap_or(false) {
        let _ = fs::rename(&pfad, ordner.join("protokoll-alt.txt"));
    }
    if let Ok(f) = OpenOptions::new().create(true).append(true).open(&pfad) {
        if let Ok(mut g) = DATEI.lock() {
            *g = Some((pfad, f));
        }
    }
}

pub fn schreiben(text: &str) {
    let zeit = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    if let Ok(mut g) = DATEI.lock() {
        if let Some((_, f)) = g.as_mut() {
            let _ = writeln!(f, "{zeit}  {text}");
            return;
        }
    }
    // Ohne Protokolldatei (z. B. in Tests): auf die Konsole
    eprintln!("{zeit}  {text}");
}
