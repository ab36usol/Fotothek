//! Sicherung der Bibliothek auf eine andere Festplatte, einen USB-Stick oder in einen Ordner.
//!
//! Aufbau im Ziel: `<Ziel>/Fotothek-Sicherung/` – genau wie eine Bibliothek (`library/…`, `fotothek.db`).
//! Die Sicherung kann deshalb später direkt als Bibliothek geöffnet werden.
//!
//! Regeln:
//! - Immer **echte Kopien** (nie Verknüpfungen), jede Kopie wird nach dem Schreiben erneut gelesen und geprüft.
//! - Nur neue oder geänderte Dateien werden kopiert. In der Sicherung wird nie etwas gelöscht –
//!   auch Fotos, die in der Bibliothek schon endgültig gelöscht wurden, bleiben dort erhalten.
//! - Die Datenbank wird als in sich stimmiger Schnappschuss geschrieben (`VACUUM INTO`) und erst
//!   ganz am Ende eingesetzt. Bricht die Sicherung ab, bleibt die vorige Sicherung vollständig brauchbar.
//! - Vorschaubilder werden nicht gesichert (sie lassen sich jederzeit neu erzeugen).

use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::bibliothek::{Bibliothek, DATENBANK_NAME, FOTO_ORDNER};
use crate::fehler::{ist_platte_voll, Ergebnis, Fehler};
use crate::hinzufuegen::{kopieren_und_pruefen, sha256_datei};
use crate::protokoll;

/// Einstellung: Ordner, in den zuletzt gesichert wurde.
pub const ZIEL: &str = "sicherung_ziel";
/// Einstellung: Zeitpunkt der letzten Sicherung.
pub const ZULETZT: &str = "sicherung_zuletzt";
/// Name des Ordners, der im gewählten Ziel angelegt wird.
pub const SICHERUNG_ORDNER: &str = "Fotothek-Sicherung";

const LIESMICH: &str = "LIESMICH.txt";
const LIESMICH_TEXT: &str = "Dies ist eine Sicherung Ihrer Fotothek.\r\n\
\r\n\
Bitte nichts in diesem Ordner verändern, umbenennen oder löschen.\r\n\
\r\n\
Um die Fotos wiederherzustellen: Fotothek öffnen, \"Einstellungen\" wählen,\r\n\
bei \"Speicherort der Fotos\" auf \"Anderen Ort wählen\" klicken und diesen Ordner auswählen.\r\n";

#[derive(Debug, Clone, Serialize, Default)]
pub struct SicherungErgebnis {
    /// Ordner der Sicherung
    pub ordner: String,
    /// Zahl der Fotos in der Bibliothek
    pub fotos: usize,
    /// Davon diesmal neu kopiert (oder erneuert)
    pub kopiert: usize,
    /// Fotos, deren Datei in der Bibliothek fehlt oder nicht gelesen werden konnte
    pub fehlgeschlagen: usize,
    /// Zeitpunkt (Ortszeit)
    pub zeit: String,
}

/// Datei relativ zur Bibliothek, die gesichert (oder umgezogen) werden soll.
pub(crate) struct Eintrag {
    pub datei: String,
    pub groesse: u64,
    pub sha256: String,
}

/// Nur Pfade wie `library/2024/07/abc.jpg` – nichts, was aus dem Ordner herausführt.
pub(crate) fn sicherer_relativer_pfad(relativ: &str) -> bool {
    relativ.starts_with(&format!("{FOTO_ORDNER}/"))
        && Path::new(relativ).components().all(|c| matches!(c, Component::Normal(_)))
}

/// Relativen Pfad (mit '/') an einen Ordner hängen.
pub(crate) fn anhaengen(wurzel: &Path, relativ: &str) -> PathBuf {
    let mut p = wurzel.to_path_buf();
    for teil in relativ.split('/') {
        p.push(teil);
    }
    p
}

/// Vollständiger Pfad – auch für Ordner, die es noch nicht gibt (der vorhandene Teil wird aufgelöst).
fn vollstaendig(p: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut basis = p;
    loop {
        if let Ok(c) = fs::canonicalize(basis) {
            let mut v = c;
            for teil in rest.iter().rev() {
                v.push(teil);
            }
            return v;
        }
        match (basis.parent(), basis.file_name()) {
            (Some(eltern), Some(name)) => {
                rest.push(name.to_os_string());
                basis = eltern;
            }
            _ => return p.to_path_buf(),
        }
    }
}

/// Liegt einer der beiden Ordner im anderen (oder sind sie gleich)? Groß/klein zählt unter Windows nicht.
pub(crate) fn ueberschneiden(a: &Path, b: &Path) -> bool {
    let klein = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    let (a, b) = (vollstaendig(a), vollstaendig(b));
    let (a, b) = if cfg!(windows) { (klein(&a), klein(&b)) } else { (a, b) };
    a.starts_with(&b) || b.starts_with(&a)
}

/// Datei entfernen; „gibt es nicht“ ist kein Fehler.
pub(crate) fn entfernen(pfad: &Path) -> io::Result<()> {
    match fs::remove_file(pfad) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Unfertige Reste eines Abbruchs (`.<name>.neu`) in einem Ordnerbaum entfernen.
fn reste_entfernen(ordner: &Path) {
    let Ok(eintraege) = fs::read_dir(ordner) else { return };
    for e in eintraege.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => reste_entfernen(&p),
            Ok(t) if t.is_file() => {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with('.') && name.ends_with(".neu") {
                    let _ = fs::remove_file(&p);
                }
            }
            _ => {}
        }
    }
}

/// Eine Datei der Bibliothek als echte, geprüfte Kopie ins Ziel bringen.
/// Rückgabe: true = kopiert, false = war schon gleich vorhanden.
pub(crate) fn datei_sichern(quelle: &Path, ziel: &Path, groesse: u64) -> Ergebnis<bool> {
    if let Ok(m) = fs::metadata(ziel) {
        if m.is_file() && m.len() == groesse {
            return Ok(false); // Name = Inhalt (Fingerabdruck), gleiche Größe → schon gesichert
        }
    }
    let ordner = ziel.parent().ok_or_else(|| Fehler::Sonstiges("Zielordner fehlt".into()))?;
    fs::create_dir_all(ordner)?;
    let name = ziel.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let temp = ordner.join(format!(".{name}.neu"));
    entfernen(&temp)?; // nie überschreiben – erst weg, dann neu anlegen (create_new)
    let ergebnis = (|| -> Ergebnis<()> {
        let sha_gelesen = kopieren_und_pruefen(quelle, &temp)?;
        let (sha_kopie, _) = sha256_datei(&temp)?;
        if sha_gelesen != sha_kopie {
            return Err(Fehler::Sonstiges(format!("Kopie fehlerhaft: {}", ziel.display())));
        }
        fs::rename(&temp, ziel)?;
        Ok(())
    })();
    if ergebnis.is_err() {
        let _ = fs::remove_file(&temp);
    }
    ergebnis.map(|_| true)
}

/// Datenbank-Schnappschuss in `ziel` schreiben (darf noch nicht existieren).
/// Liefert gleichzeitig die Liste aller Fotodateien – beides aus demselben Stand.
pub(crate) fn schnappschuss(bib: &Bibliothek, ziel: &Path) -> Ergebnis<Vec<Eintrag>> {
    let db = bib.db();
    let mut q = db.prepare("SELECT datei, groesse, sha256 FROM fotos ORDER BY id")?;
    let eintraege = q
        .query_map([], |r| Ok(Eintrag { datei: r.get(0)?, groesse: r.get::<_, i64>(1)? as u64, sha256: r.get(2)? }))?
        .collect::<Result<Vec<_>, _>>()?;
    drop(q);
    db.execute("VACUUM INTO ?1", [ziel.to_string_lossy()])?;
    Ok(eintraege)
}

/// Die Kopie der Datenbank für die Sicherung herrichten: eine einzelne Datei, Vorschaubilder neu erzeugen.
fn schnappschuss_herrichten(pfad: &Path) -> Ergebnis<()> {
    let db = rusqlite::Connection::open(pfad)?;
    let _: String = db.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))?;
    db.execute("UPDATE fotos SET vorschau = 0 WHERE vorschau = 1", [])?;
    db.execute("DELETE FROM einstellungen WHERE schluessel IN (?1, ?2)", [ZIEL, ZULETZT])?;
    db.close().map_err(|(_, e)| Fehler::Datenbank(e))?;
    Ok(())
}

/// Welcher Ordner wird benutzt? Wählt man die vorhandene Sicherung selbst aus, wird sie weitergeführt.
pub fn sicherungsordner(ziel: &Path) -> PathBuf {
    let ist_sicherung = ziel.file_name().is_some_and(|n| n.eq_ignore_ascii_case(SICHERUNG_ORDNER))
        && ziel.join(DATENBANK_NAME).is_file();
    if ist_sicherung { ziel.to_path_buf() } else { ziel.join(SICHERUNG_ORDNER) }
}

/// Sicherung erstellen oder auf den neuesten Stand bringen.
/// `melden(erledigt, gesamt)` wird für den Fortschritt aufgerufen.
pub fn sicherung_erstellen(
    bib: &Bibliothek,
    ziel: &Path,
    mut melden: impl FnMut(usize, usize),
) -> Ergebnis<SicherungErgebnis> {
    if !ziel.is_dir() {
        return Err(Fehler::NichtGefunden);
    }
    let ordner = sicherungsordner(ziel);
    if ueberschneiden(&ordner, bib.wurzel()) {
        return Err(Fehler::SicherungInBibliothek);
    }
    fs::create_dir_all(ordner.join(FOTO_ORDNER))?;
    reste_entfernen(&ordner);
    protokoll::schreiben(&format!("Sicherung nach {}", ordner.display()));

    // 1. Stimmiger Schnappschuss der Datenbank (noch unter vorläufigem Namen)
    let db_neu = ordner.join(format!(".{DATENBANK_NAME}.neu"));
    entfernen(&db_neu)?;
    let eintraege = match schnappschuss(bib, &db_neu) {
        Ok(e) => e,
        Err(e) => {
            let _ = fs::remove_file(&db_neu);
            return Err(platte_voll_erkennen(e));
        }
    };

    // 2. Fotos kopieren (nur neue oder geänderte)
    let gesamt = eintraege.len();
    let mut erg = SicherungErgebnis { ordner: ordner.to_string_lossy().into_owned(), fotos: gesamt, ..Default::default() };
    melden(0, gesamt);
    for (i, e) in eintraege.iter().enumerate() {
        if !sicherer_relativer_pfad(&e.datei) {
            protokoll::schreiben(&format!("Sicherung: unerwarteter Ablageort {}", e.datei));
            erg.fehlgeschlagen += 1;
        } else {
            match datei_sichern(&bib.absolut(&e.datei), &anhaengen(&ordner, &e.datei), e.groesse) {
                Ok(true) => erg.kopiert += 1,
                Ok(false) => {}
                Err(f) => {
                    let f = platte_voll_erkennen(f);
                    if matches!(f, Fehler::PlatteVoll) {
                        let _ = fs::remove_file(&db_neu);
                        return Err(f);
                    }
                    protokoll::schreiben(&format!("Sicherung: {} – {f}", e.datei));
                    erg.fehlgeschlagen += 1;
                }
            }
        }
        melden(i + 1, gesamt);
    }

    // 3. Datenbank einsetzen – erst jetzt, wenn alle Fotos da sind
    let fertig = (|| -> Ergebnis<()> {
        schnappschuss_herrichten(&db_neu)?;
        let db = ordner.join(DATENBANK_NAME);
        // Reste einer früher geöffneten Sicherung dürfen nie auf die neue Datenbank angewendet werden
        entfernen(&ordner.join(format!("{DATENBANK_NAME}-wal")))?;
        entfernen(&ordner.join(format!("{DATENBANK_NAME}-shm")))?;
        fs::rename(&db_neu, &db)?;
        Ok(())
    })();
    if let Err(f) = fertig {
        let _ = fs::remove_file(&db_neu);
        return Err(platte_voll_erkennen(f));
    }
    let _ = fs::write(ordner.join(LIESMICH), LIESMICH_TEXT);

    erg.zeit = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    bib.einstellung_setzen(ZIEL, &ziel.to_string_lossy())?;
    bib.einstellung_setzen(ZULETZT, &erg.zeit)?;
    protokoll::schreiben(&format!(
        "Sicherung fertig: {} Fotos, {} kopiert, {} fehlgeschlagen",
        erg.fotos, erg.kopiert, erg.fehlgeschlagen
    ));
    Ok(erg)
}

/// „Festplatte voll“ als eigene Fehlerart, damit die Oberfläche es verständlich sagen kann.
pub(crate) fn platte_voll_erkennen(f: Fehler) -> Fehler {
    match f {
        Fehler::Datei(e) if ist_platte_voll(&e) => Fehler::PlatteVoll,
        Fehler::Datenbank(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::DiskFull => {
            Fehler::PlatteVoll
        }
        andere => andere,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_pfade_innerhalb_der_ablage() {
        assert!(sicherer_relativer_pfad("library/2024/07/abc.jpg"));
        assert!(!sicherer_relativer_pfad("library/../fotothek.db"));
        assert!(!sicherer_relativer_pfad("vorschau/ab/abc.jpg"));
        assert!(!sicherer_relativer_pfad("/library/x.jpg"));
    }

    #[test]
    fn ueberschneidung_wird_erkannt() {
        let o = tempfile::tempdir().unwrap();
        let a = o.path().join("a");
        let b = o.path().join("b");
        fs::create_dir_all(a.join("innen")).unwrap();
        fs::create_dir_all(&b).unwrap();
        assert!(ueberschneiden(&a, &a.join("innen")));
        assert!(ueberschneiden(&a.join("innen"), &a));
        assert!(!ueberschneiden(&a, &b));
        // Noch nicht vorhandene Ordner werden genauso erkannt
        assert!(ueberschneiden(&a, &a.join("neu").join("tiefer")));
        assert!(!ueberschneiden(&b.join("neu"), &a));
    }

    #[test]
    fn vorhandene_sicherung_wird_weitergefuehrt() {
        let o = tempfile::tempdir().unwrap();
        assert_eq!(sicherungsordner(o.path()), o.path().join(SICHERUNG_ORDNER));
        let s = o.path().join(SICHERUNG_ORDNER);
        fs::create_dir_all(&s).unwrap();
        fs::write(s.join(DATENBANK_NAME), b"").unwrap();
        assert_eq!(sicherungsordner(&s), s);
    }
}
