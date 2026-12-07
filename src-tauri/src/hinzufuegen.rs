//! Fotos hinzufügen: Dateien und Ordner einsammeln, Duplikate am Inhalt erkennen,
//! Originale übernehmen (nie verschieben/ändern), absturzsicher ablegen, in die Datenbank eintragen.
//!
//! Übernehmen heißt: Liegt das Original auf derselben Festplatte wie die Bibliothek, wird es
//! VERKNÜPFT (Hardlink, kein zusätzlicher Platz; Nutzerentscheidung 3.12.2026). Sonst wird KOPIERT.
//! Bekannter Nachteil der Verknüpfung: Bearbeitet ein anderes Programm das Original direkt,
//! ändert sich auch das Foto in der Fotothek. Löschen des Originals schadet dagegen nicht.
//!
//! Ablauf je Datei:
//!   1. Format am Inhalt erkennen
//!   2. SHA-256 berechnen → schon vorhanden? → überspringen
//!   3. Eckdaten lesen (Datum, Ausrichtung, Größe)
//!   4. Verknüpfung oder Kopie in library/.unfertig/ anlegen, Inhalt erneut prüfen (Kopie: fsync)
//!   5. Kopie mit einem Schritt (rename) an den endgültigen Ort legen
//!   6. Datenbank-Eintrag in einer Transaktion
//!
//! Bricht der Vorgang irgendwo ab, bleibt höchstens eine unfertige Kopie (wird beim Start gelöscht)
//! oder eine fertige Datei ohne Eintrag (wird beim nächsten Hinzufügen desselben Fotos wiederverwendet).

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::bibliothek::{Bibliothek, NeuesFoto};
use crate::bildinfo::{self, BildFehler, BEKANNTE_ANDERE_BILDFORMATE, UNTERSTUETZTE_ENDUNGEN};
use crate::fehler::{ist_platte_voll, Fehler};
use crate::protokoll;

#[derive(Debug, Default, Clone, Serialize, PartialEq, Eq)]
pub struct Zusammenfassung {
    pub hinzugefuegt: usize,
    pub schon_vorhanden: usize,
    pub beschaedigt: usize,
    pub nicht_unterstuetzt: usize,
    pub nicht_lesbar: usize,
    /// iPhone-Fotos, die Windows ohne Erweiterung nicht öffnen kann
    pub heic_erweiterung_fehlt: usize,
    /// Kurze Filme zu iPhone-Live-Fotos – werden nicht übernommen (das Foto selbst schon)
    pub live_fotos: usize,
    /// iPhone-Videos (HEVC), die übernommen wurden, die Windows ohne Erweiterung aber nicht zeigen kann
    pub video_erweiterung_fehlt: usize,
    pub kein_platz: bool,
    /// Lagen im Papierkorb und wurden durch das erneute Hinzufügen zurückgeholt
    pub aus_papierkorb: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Suchen,
    Kopieren,
}

/// Wie eine Datei in die Fotothek kommt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ablage {
    /// Verknüpfung oder Kopie in `library/…` (PC)
    Uebernehmen,
    /// Datei bleibt, wo sie ist; die Fotothek merkt sich nur den Ort (Handy, siehe `an_ort.rs`)
    AnOrt,
}

/// Ergebnis für eine einzelne Datei.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Ausgang {
    Neu(i64),
    SchonDa(i64),
    Beschaedigt,
    NichtUnterstuetzt,
    NichtLesbar,
    PlatteVoll,
    /// iPhone-Foto, aber Windows fehlt die Erweiterung
    ErweiterungFehlt,
    /// Kurzer Film eines iPhone-Live-Fotos (wird ausgelassen)
    LiveFoto,
}

/// Sammelt alle Kandidaten. Ordner werden vollständig durchsucht; dabei werden nur Bilddateien
/// berücksichtigt. Der eigene Bibliotheksordner wird nie erneut hinzugefügt.
pub fn dateien_sammeln(pfade: &[PathBuf], bibliothek: &Path) -> Vec<PathBuf> {
    let bib_echt = fs::canonicalize(bibliothek).unwrap_or_else(|_| bibliothek.to_path_buf());
    let in_bibliothek = |p: &Path| fs::canonicalize(p).map(|c| c.starts_with(&bib_echt)).unwrap_or(false);

    let mut dateien = Vec::new();
    for pfad in pfade {
        if in_bibliothek(pfad) {
            continue;
        }
        if pfad.is_dir() {
            let gang = walkdir::WalkDir::new(pfad).follow_links(false).sort_by_file_name().into_iter();
            for eintrag in gang.filter_entry(|e| {
                if e.depth() == 0 || !e.file_type().is_dir() {
                    return true;
                }
                let name = e.file_name().to_string_lossy();
                let versteckt = name.starts_with('.')
                    || name.eq_ignore_ascii_case("$RECYCLE.BIN")
                    || name.eq_ignore_ascii_case("System Volume Information");
                !versteckt && !in_bibliothek(e.path())
            }) {
                let Ok(e) = eintrag else { continue };
                if !e.file_type().is_file() {
                    continue;
                }
                let endung = bildinfo::endung_klein(e.path());
                if UNTERSTUETZTE_ENDUNGEN.contains(&endung.as_str())
                    || BEKANNTE_ANDERE_BILDFORMATE.contains(&endung.as_str())
                {
                    dateien.push(e.into_path());
                }
            }
        } else {
            // Einzeln ausgewählte Dateien werden immer geprüft (auch ohne passende Endung).
            dateien.push(pfad.clone());
        }
    }
    dateien
}

/// Fügt Dateien und Ordner hinzu.
/// `melden(phase, erledigt, gesamt)` wird häufig aufgerufen (Aufrufer drosselt selbst).
/// `neu_eingetragen()` wird nach jedem neuen Foto aufgerufen (z. B. um die Vorschau-Erzeugung zu wecken).
pub fn hinzufuegen(
    bib: &Bibliothek,
    pfade: &[PathBuf],
    melden: impl FnMut(Phase, usize, usize),
    neu_eingetragen: impl FnMut(),
) -> Zusammenfassung {
    hinzufuegen_mit_nummern(bib, pfade, melden, neu_eingetragen).0
}

/// Wie `hinzufuegen`, liefert zusätzlich die Nummern aller betroffenen Fotos
/// (neue und schon vorhandene) – z. B. um sie gleich in ein Album zu legen.
pub fn hinzufuegen_mit_nummern(
    bib: &Bibliothek,
    pfade: &[PathBuf],
    melden: impl FnMut(Phase, usize, usize),
    neu_eingetragen: impl FnMut(),
) -> (Zusammenfassung, Vec<i64>) {
    let (z, zuordnung) = hinzufuegen_mit_dateien(bib, pfade, melden, neu_eingetragen);
    (z, zuordnung.into_iter().map(|(_, id)| id).collect())
}

/// Wie `hinzufuegen_mit_nummern`, aber mit der Datei zu jeder Nummer (z. B. um Unterordner in Unteralben zu legen).
pub fn hinzufuegen_mit_dateien(
    bib: &Bibliothek,
    pfade: &[PathBuf],
    mut melden: impl FnMut(Phase, usize, usize),
    mut neu_eingetragen: impl FnMut(),
) -> (Zusammenfassung, Vec<(PathBuf, i64)>) {
    melden(Phase::Suchen, 0, 0);
    let dateien = dateien_sammeln(pfade, bib.wurzel());
    let gesamt = dateien.len();
    let mut z = Zusammenfassung::default();
    let mut nummern = Vec::new();
    // Kann Windows HEVC-Videos zeigen? Wird nur einmal je Hinzufügen am ersten solchen Video geprüft
    let mut hevc_ok: Option<bool> = None;

    if fs::create_dir_all(bib.unfertig_ordner()).is_err() {
        protokoll::schreiben("Konnte Ordner für unfertige Kopien nicht anlegen");
    }

    for (i, datei) in dateien.iter().enumerate() {
        melden(Phase::Kopieren, i, gesamt);
        match eine_datei(bib, datei, Ablage::Uebernehmen, None) {
            Ausgang::Neu(id) => {
                z.hinzugefuegt += 1;
                if crate::video::ist_hevc(datei) && !*hevc_ok.get_or_insert_with(|| crate::video::abspielbar(datei)) {
                    z.video_erweiterung_fehlt += 1;
                }
                nummern.push((datei.clone(), id));
                neu_eingetragen();
            }
            Ausgang::SchonDa(id) => {
                z.schon_vorhanden += 1;
                nummern.push((datei.clone(), id));
            }
            Ausgang::Beschaedigt => z.beschaedigt += 1,
            Ausgang::NichtUnterstuetzt => z.nicht_unterstuetzt += 1,
            Ausgang::NichtLesbar => z.nicht_lesbar += 1,
            Ausgang::ErweiterungFehlt => z.heic_erweiterung_fehlt += 1,
            Ausgang::LiveFoto => z.live_fotos += 1,
            Ausgang::PlatteVoll => {
                z.kein_platz = true;
                break;
            }
        }
    }
    melden(Phase::Kopieren, gesamt, gesamt);
    // Wer ein Foto erneut hinzufügt, möchte es haben – auch wenn es im Papierkorb lag
    if z.schon_vorhanden > 0 {
        let ids: Vec<i64> = nummern.iter().map(|(_, id)| *id).collect();
        match bib.aus_papierkorb(&ids) {
            Ok(n) => z.aus_papierkorb = n,
            Err(e) => protokoll::schreiben(&format!("Aus dem Papierkorb holen: {e}")),
        }
    }
    protokoll::schreiben(&format!("Hinzufügen beendet: {z:?}"));
    (z, nummern)
}

/// Eine Datei verarbeiten. `fingerabdruck`: schon berechnet (SHA-256, Größe), sonst wird er hier gelesen.
pub(crate) fn eine_datei(bib: &Bibliothek, quelle: &Path, ablage: Ablage, fingerabdruck: Option<(String, u64)>) -> Ausgang {
    // 1. Format am Inhalt erkennen
    let kopf = match bildinfo::kopf_lesen(quelle) {
        Ok(k) => k,
        Err(e) => {
            protokoll::schreiben(&format!("Nicht lesbar {}: {e}", quelle.display()));
            return Ausgang::NichtLesbar;
        }
    };
    let Some(format) = bildinfo::Format::erkennen(&kopf) else {
        let endung = bildinfo::endung_klein(quelle);
        // Heißt wie ein Foto oder Video, ist aber keins → vermutlich beschädigt
        return if UNTERSTUETZTE_ENDUNGEN.contains(&endung.as_str()) {
            protokoll::schreiben(&format!("Kein gültiges Bild: {}", quelle.display()));
            Ausgang::Beschaedigt
        } else {
            Ausgang::NichtUnterstuetzt
        };
    };

    // iPhone-Fotos: kann Windows sie öffnen? (sonst gäbe es weder Vorschau noch Großansicht)
    if format == bildinfo::Format::Heic {
        match crate::wic::pruefen(quelle) {
            Ok(()) => {}
            Err(crate::wic::WicFehler::ErweiterungFehlt) => {
                protokoll::schreiben(&format!("HEIC ohne Windows-Erweiterung: {}", quelle.display()));
                return Ausgang::ErweiterungFehlt;
            }
            Err(crate::wic::WicFehler::Kaputt(grund)) => {
                protokoll::schreiben(&format!("Beschädigt {}: {grund}", quelle.display()));
                return Ausgang::Beschaedigt;
            }
        }
    }

    // 2. Fingerabdruck → Duplikat?
    let (sha, groesse) = match fingerabdruck.map(Ok).unwrap_or_else(|| sha256_datei(quelle)) {
        Ok(x) => x,
        Err(e) => {
            protokoll::schreiben(&format!("Nicht lesbar {}: {e}", quelle.display()));
            return Ausgang::NichtLesbar;
        }
    };
    match bib.id_von_sha(&sha) {
        Ok(Some(id)) => return Ausgang::SchonDa(id),
        Ok(None) => {}
        Err(e) => {
            protokoll::schreiben(&format!("Datenbank beim Prüfen: {e}"));
            return Ausgang::NichtLesbar;
        }
    }

    // 3. Eckdaten
    let info = match bildinfo::lesen(quelle) {
        Ok(i) => i,
        Err(BildFehler::NichtLesbar(e)) => {
            protokoll::schreiben(&format!("Nicht lesbar {}: {e}", quelle.display()));
            return Ausgang::NichtLesbar;
        }
        Err(BildFehler::NichtUnterstuetzt) => return Ausgang::NichtUnterstuetzt,
        Err(BildFehler::Beschaedigt(grund)) => {
            protokoll::schreiben(&format!("Beschädigt {}: {grund}", quelle.display()));
            return Ausgang::Beschaedigt;
        }
    };
    if info.live_foto {
        return Ausgang::LiveFoto;
    }
    let (zeit, aus_aufnahme) = match info.aufnahme {
        Some(t) => (bildinfo::zeit_text(&t), true),
        None => (bildinfo::zeit_text(&bildinfo::datei_zeit(quelle)), false),
    };
    let endung = format.endung();
    let relativ = match ablage {
        Ablage::Uebernehmen => {
            let relativ = Bibliothek::ablage_relativ(&zeit, &sha, endung);
            let ziel = bib.absolut(&relativ);
            // 4. + 5. Kopieren und ablegen
            if let Err(e) = ablegen(bib, quelle, &ziel, &sha, groesse) {
                protokoll::schreiben(&format!("Kopieren fehlgeschlagen {}: {e}", quelle.display()));
                return match e {
                    Fehler::Datei(io) if ist_platte_voll(&io) => Ausgang::PlatteVoll,
                    _ => Ausgang::NichtLesbar,
                };
            }
            relativ
        }
        // An Ort und Stelle: nichts kopieren, nur den (absoluten) Ort merken
        Ablage::AnOrt => match std::path::absolute(quelle) {
            Ok(p) if crate::an_ort::ist_an_ort(&p.to_string_lossy()) => p.to_string_lossy().into_owned(),
            _ => {
                protokoll::schreiben(&format!("Kein fester Ort: {}", quelle.display()));
                return Ausgang::NichtLesbar;
            }
        },
    };

    // 6. Eintragen
    let name = quelle.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let original_pfad = quelle.to_string_lossy();
    let neu = NeuesFoto {
        sha256: &sha,
        datei_relativ: &relativ,
        endung,
        groesse,
        breite: info.breite,
        hoehe: info.hoehe,
        ausrichtung: info.ausrichtung,
        aufnahme_zeit: &zeit,
        zeit_aus_aufnahme: aus_aufnahme,
        original_name: &name,
        original_pfad: &original_pfad,
        meta: &info.meta,
        datei_geaendert: Some(bildinfo::zeit_text(&bildinfo::datei_zeit(quelle))),
        dauer_ms: info.dauer_ms,
    };
    match bib.eintragen(&neu) {
        Ok(id) => Ausgang::Neu(id),
        Err(Fehler::Datenbank(rusqlite::Error::SqliteFailure(f, _)))
            if f.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            // Gleichzeitig schon eingetragen worden
            match bib.id_von_sha(&sha) {
                Ok(Some(id)) => Ausgang::SchonDa(id),
                _ => Ausgang::NichtLesbar,
            }
        }
        Err(e) => {
            protokoll::schreiben(&format!("Eintragen fehlgeschlagen: {e}"));
            Ausgang::NichtLesbar
        }
    }
}

/// Kopiert `quelle` absturzsicher nach `ziel`.
fn ablegen(bib: &Bibliothek, quelle: &Path, ziel: &Path, sha: &str, groesse: u64) -> Result<(), Fehler> {
    // Liegt die Datei schon fertig dort (z. B. nach einem Absturz kurz vor dem Eintragen)?
    if let Ok(m) = fs::metadata(ziel) {
        if m.len() == groesse && sha256_datei(ziel).map(|(s, _)| s == sha).unwrap_or(false) {
            return Ok(());
        }
    }

    let unfertig = bib.unfertig_ordner().join(format!("{sha}.tmp"));
    let ergebnis = (|| -> Result<(), Fehler> {
        // WICHTIG: Ein alter Rest an dieser Stelle könnte eine Verknüpfung zum Original sein.
        // Darum immer erst entfernen (löscht nur den Namen) und danach nur NEU anlegen, nie überschreiben.
        match fs::remove_file(&unfertig) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        // Auf derselben Festplatte: verknüpfen (kein zusätzlicher Platz). Sonst: kopieren.
        let kopie_sha = if bib.verknuepfen_erlaubt() && fs::hard_link(quelle, &unfertig).is_ok() {
            sha256_datei(&unfertig)?.0
        } else {
            kopieren_und_pruefen(quelle, &unfertig)?
        };
        if kopie_sha != sha {
            // Die Datei hat sich während des Lesens verändert (oder der Datenträger spinnt).
            return Err(Fehler::Sonstiges("Inhalt hat sich beim Kopieren verändert".into()));
        }
        if let Some(ordner) = ziel.parent() {
            fs::create_dir_all(ordner)?;
        }
        fs::rename(&unfertig, ziel)?;
        Ok(())
    })();
    if ergebnis.is_err() {
        let _ = fs::remove_file(&unfertig);
    }
    ergebnis
}

/// Kopiert Byte für Byte, berechnet dabei den Fingerabdruck der Kopie und zwingt sie auf die Platte.
pub(crate) fn kopieren_und_pruefen(quelle: &Path, ziel: &Path) -> Result<String, Fehler> {
    let mut ein = File::open(quelle)?; // nur lesen – das Original wird nie verändert
    // create_new: niemals eine vorhandene Datei (oder Verknüpfung zum Original!) überschreiben
    let mut aus = OpenOptions::new().write(true).create_new(true).open(ziel)?;
    let mut hasher = Sha256::new();
    let mut puffer = vec![0u8; 256 * 1024];
    loop {
        let n = match ein.read(&mut puffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        };
        hasher.update(&puffer[..n]);
        aus.write_all(&puffer[..n])?;
    }
    aus.sync_all()?;
    Ok(hex(&hasher.finalize()))
}

/// SHA-256 und Größe einer Datei.
pub fn sha256_datei(pfad: &Path) -> io::Result<(String, u64)> {
    let mut f = File::open(pfad)?;
    let mut hasher = Sha256::new();
    let mut puffer = vec![0u8; 256 * 1024];
    let mut groesse = 0u64;
    loop {
        let n = match f.read(&mut puffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        hasher.update(&puffer[..n]);
        groesse += n as u64;
    }
    Ok((hex(&hasher.finalize()), groesse))
}

fn hex(bytes: &[u8]) -> String {
    const ZEICHEN: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(ZEICHEN[(b >> 4) as usize] as char);
        s.push(ZEICHEN[(b & 0xF) as usize] as char);
    }
    s
}
