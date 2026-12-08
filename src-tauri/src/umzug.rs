//! Speicherort ändern: die Bibliothek in einen anderen Ordner umziehen – oder eine vorhandene
//! Fotothek (zum Beispiel eine Sicherung) öffnen.
//!
//! Umzug:
//! - Gleiche Festplatte → Verknüpfung (kein doppelter Platz), sonst echte, geprüfte Kopie.
//! - Datenbank als stimmiger Schnappschuss (`VACUUM INTO`), erst ganz am Ende eingesetzt.
//! - Der bisherige Ordner bleibt unverändert erhalten.
//! - Geht etwas schief, wird der neue Ordner wieder geleert (er war vorher leer) – die Bibliothek
//!   bleibt dann einfach am alten Ort.

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use crate::bibliothek::{Bibliothek, DATENBANK_NAME, FOTO_ORDNER, VORSCHAU_ORDNER};
use crate::fehler::{Ergebnis, Fehler};
use crate::protokoll;
use crate::sicherung::{anhaengen, datei_sichern, entfernen, platte_voll_erkennen, schnappschuss, sicherer_relativer_pfad, ueberschneiden};

/// Name des Ordners, der angelegt wird, wenn der gewählte Ordner nicht leer ist (z. B. „D:\“).
pub const BIBLIOTHEK_ORDNER: &str = "Fotothek";

/// Was passiert, wenn dieser Ordner gewählt wird?
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum Zielpruefung {
    /// Das ist schon der Speicherort.
    Gleich,
    /// Die Fotos werden in diesen (leeren) Ordner gebracht.
    Umziehen { ordner: String },
    /// Dort liegt schon eine Fotothek (z. B. eine Sicherung) – sie kann geöffnet werden.
    Oeffnen { ordner: String, fotos: i64 },
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct UmzugErgebnis {
    pub ordner: String,
    pub fotos: usize,
    /// Fotos, deren Datei am alten Ort fehlte oder nicht gelesen werden konnte
    pub fehlgeschlagen: usize,
}

fn ist_fotothek(ordner: &Path) -> bool {
    ordner.join(DATENBANK_NAME).is_file()
}

/// Leer oder noch nicht vorhanden?
fn ist_leer(ordner: &Path) -> bool {
    match fs::read_dir(ordner) {
        Ok(mut e) => e.next().is_none(),
        Err(_) => !ordner.exists(),
    }
}

/// Eine vorhandene Fotothek ansehen, ohne etwas zu verändern: Zahl der Fotos.
pub fn fotothek_ansehen(ordner: &Path) -> Ergebnis<i64> {
    let db = Connection::open_with_flags(ordner.join(DATENBANK_NAME), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let version: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > crate::db::schema_version_aktuell() {
        return Err(Fehler::NeuereVersion);
    }
    if version == 0 {
        return Ok(0); // leer angelegt, noch nie benutzt
    }
    Ok(db.query_row("SELECT COUNT(*) FROM fotos WHERE im_papierkorb_seit IS NULL", [], |r| r.get(0))?)
}

/// Welcher Ordner wird tatsächlich benutzt – und was passiert dort?
pub fn ziel_pruefen(bib: &Bibliothek, ziel: &Path) -> Ergebnis<Zielpruefung> {
    if !ziel.is_dir() {
        return Err(Fehler::NichtGefunden);
    }
    let ordner = if ist_fotothek(ziel) || ist_leer(ziel) {
        ziel.to_path_buf()
    } else {
        // Nicht leer (z. B. ein ganzes Laufwerk): darin einen Ordner „Fotothek“ benutzen
        let unter = ziel.join(BIBLIOTHEK_ORDNER);
        if !ist_fotothek(&unter) && !ist_leer(&unter) {
            return Err(Fehler::OrdnerNichtLeer);
        }
        unter
    };
    if ueberschneiden(&ordner, bib.wurzel()) {
        let gleich = fs::canonicalize(&ordner).ok() == fs::canonicalize(bib.wurzel()).ok();
        return if gleich { Ok(Zielpruefung::Gleich) } else { Err(Fehler::SicherungInBibliothek) };
    }
    let text = ordner.to_string_lossy().into_owned();
    if ist_fotothek(&ordner) {
        Ok(Zielpruefung::Oeffnen { ordner: text, fotos: fotothek_ansehen(&ordner)? })
    } else {
        Ok(Zielpruefung::Umziehen { ordner: text })
    }
}

/// Neuen Ordner nach einem Fehlschlag wieder leeren (er war vorher leer oder nicht vorhanden).
/// Verknüpfungen darin sind nur Namen – die Fotos selbst bleiben am alten Ort unberührt.
fn aufraeumen(ordner: &Path, neu_angelegt: bool) {
    if neu_angelegt {
        let _ = fs::remove_dir_all(ordner);
        return;
    }
    if let Ok(eintraege) = fs::read_dir(ordner) {
        for e in eintraege.flatten() {
            let p = e.path();
            let _ = if e.file_type().map(|t| t.is_dir()).unwrap_or(false) { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
        }
    }
}

fn vorschau_im(ordner: &Path, sha256: &str) -> PathBuf {
    ordner.join(VORSCHAU_ORDNER).join(&sha256[0..2]).join(format!("{sha256}.jpg"))
}

/// Vorschaubild mitnehmen (klein; bei Problemen wird es später einfach neu erzeugt).
fn vorschau_mitnehmen(quelle: &Path, ziel: &Path) {
    if !quelle.is_file() {
        return;
    }
    let Some(o) = ziel.parent() else { return };
    if fs::create_dir_all(o).is_err() {
        return;
    }
    if fs::copy(quelle, ziel).is_err() {
        let _ = fs::remove_file(ziel);
    }
}

/// Alle Fotos, Alben und Einstellungen in den leeren Ordner `ordner` bringen.
/// `melden(erledigt, gesamt)` für den Fortschritt. Danach muss die Fotothek neu starten.
pub fn umziehen(bib: &Bibliothek, ordner: &Path, mut melden: impl FnMut(usize, usize)) -> Ergebnis<UmzugErgebnis> {
    if ueberschneiden(ordner, bib.wurzel()) {
        return Err(Fehler::SicherungInBibliothek);
    }
    if !ist_leer(ordner) {
        return Err(Fehler::OrdnerNichtLeer);
    }
    let neu_angelegt = !ordner.exists();
    protokoll::schreiben(&format!("Umzug der Bibliothek nach {}", ordner.display()));
    let ergebnis = umziehen_innen(bib, ordner, &mut melden);
    match ergebnis {
        Ok(erg) => {
            protokoll::schreiben(&format!("Umzug fertig: {} Fotos, {} fehlgeschlagen", erg.fotos, erg.fehlgeschlagen));
            Ok(erg)
        }
        Err(f) => {
            protokoll::schreiben(&format!("Umzug abgebrochen: {f}"));
            aufraeumen(ordner, neu_angelegt);
            Err(platte_voll_erkennen(f))
        }
    }
}

fn umziehen_innen(bib: &Bibliothek, ordner: &Path, melden: &mut impl FnMut(usize, usize)) -> Ergebnis<UmzugErgebnis> {
    fs::create_dir_all(ordner.join(FOTO_ORDNER))?;
    fs::create_dir_all(ordner.join(VORSCHAU_ORDNER))?;

    let db_neu = ordner.join(format!(".{DATENBANK_NAME}.neu"));
    entfernen(&db_neu)?;
    let eintraege = schnappschuss(bib, &db_neu)?;

    let gesamt = eintraege.len();
    let mut erg = UmzugErgebnis { ordner: ordner.to_string_lossy().into_owned(), fotos: gesamt, ..Default::default() };
    melden(0, gesamt);
    for (i, e) in eintraege.iter().enumerate() {
        let quelle = bib.absolut(&e.datei);
        if crate::an_ort::ist_an_ort(&e.datei) {
            // Handy-Foto an Ort und Stelle: bleibt, wo es ist (die neue Bibliothek merkt sich denselben Ort)
            vorschau_mitnehmen(&bib.vorschau_pfad(&e.sha256), &vorschau_im(ordner, &e.sha256));
        } else if !sicherer_relativer_pfad(&e.datei) || !quelle.is_file() {
            protokoll::schreiben(&format!("Umzug: Datei fehlt oder unerwarteter Ablageort: {}", e.datei));
            erg.fehlgeschlagen += 1;
        } else {
            let ziel = anhaengen(ordner, &e.datei);
            if let Some(o) = ziel.parent() {
                fs::create_dir_all(o)?;
            }
            // Gleiche Festplatte: Verknüpfung (gleiches Foto, kein doppelter Platz); sonst geprüfte Kopie
            let verknuepft = bib.verknuepfen_erlaubt() && fs::hard_link(&quelle, &ziel).is_ok();
            if !verknuepft {
                match datei_sichern(&quelle, &ziel, e.groesse) {
                    Ok(_) => {}
                    Err(f) => {
                        let f = platte_voll_erkennen(f);
                        if matches!(f, Fehler::PlatteVoll) {
                            return Err(f);
                        }
                        protokoll::schreiben(&format!("Umzug: {} – {f}", e.datei));
                        erg.fehlgeschlagen += 1;
                    }
                }
            }
            vorschau_mitnehmen(&bib.vorschau_pfad(&e.sha256), &vorschau_im(ordner, &e.sha256));
        }
        melden(i + 1, gesamt);
    }

    // Detailkarten mitnehmen (gleiche Festplatte: Verknüpfung, sonst geprüfte Kopie)
    if let Err(f) = crate::kartenpakete::Kartenpakete::mitnehmen(bib.wurzel(), ordner, bib.verknuepfen_erlaubt()) {
        let f = platte_voll_erkennen(f);
        if matches!(f, Fehler::PlatteVoll) {
            return Err(f);
        }
        protokoll::schreiben(&format!("Umzug: Detailkarten nicht mitgenommen – {f}"));
    }

    // Datenbank herrichten: eine Datei; Vorschaubilder, die nicht mitkamen, neu erzeugen lassen
    {
        let db = Connection::open(&db_neu)?;
        let _: String = db.query_row("PRAGMA journal_mode = DELETE", [], |r| r.get(0))?;
        let fertige: Vec<(i64, String)> = {
            let mut q = db.prepare("SELECT id, sha256 FROM fotos WHERE vorschau = 1")?;
            let z = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            z.collect::<Result<Vec<_>, _>>()?
        };
        let tx = db.unchecked_transaction()?;
        for (id, sha) in fertige {
            if !vorschau_im(ordner, &sha).is_file() {
                tx.execute("UPDATE fotos SET vorschau = 0 WHERE id = ?1", [id])?;
            }
        }
        tx.commit()?;
        db.close().map_err(|(_, e)| Fehler::Datenbank(e))?;
    }
    fs::rename(&db_neu, ordner.join(DATENBANK_NAME))?;
    Ok(erg)
}

/// Prüfen, ob in diesem Ordner eine Fotothek liegt, die geöffnet werden kann.
pub fn oeffnen_pruefen(ordner: &Path) -> Ergebnis<i64> {
    if !ist_fotothek(ordner) {
        return Err(Fehler::NichtGefunden);
    }
    fotothek_ansehen(ordner)
}
