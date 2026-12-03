//! Tests für „Speicherort ändern“: Umzug in einen leeren Ordner, Prüfung des gewählten Ordners,
//! Öffnen einer vorhandenen Fotothek (z. B. einer Sicherung). Der alte Ort bleibt immer unverändert.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::fehler::Fehler;
use fotothek_lib::hinzufuegen::{hinzufuegen_mit_nummern, sha256_datei};
use fotothek_lib::sicherung::{sicherung_erstellen, SICHERUNG_ORDNER};
use fotothek_lib::umzug::{oeffnen_pruefen, umziehen, ziel_pruefen, Zielpruefung, BIBLIOTHEK_ORDNER};
use gemeinsam::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Umgebung {
    o: TempDir,
    quelle: PathBuf,
    bib: Bibliothek,
}

fn umgebung() -> Umgebung {
    let o = tempfile::tempdir().unwrap();
    let quelle = o.path().join("bilder");
    fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&o.path().join("Fotothek")).unwrap();
    Umgebung { o, quelle, bib }
}

fn foto(u: &Umgebung, name: &str, saat: u8) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, "2024:07:01 10:00:00"));
    let (_, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    ids[0]
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn umzug_pruefen(verknuepfen: bool) {
    let u = umgebung();
    u.bib.verknuepfen_setzen(verknuepfen);
    let a = foto(&u, "a.jpg", 10);
    let b = foto(&u, "b.jpg", 20);
    let album = u.bib.album_anlegen("Sommer").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[a, b]).unwrap();
    // Foto a hat ein Vorschaubild, b ist als fertig vermerkt, aber das Bild fehlt
    let sha_a = u.bib.foto_datei(a).unwrap().sha256;
    let v = u.bib.vorschau_pfad(&sha_a);
    fs::create_dir_all(v.parent().unwrap()).unwrap();
    fs::write(&v, b"vorschau").unwrap();
    u.bib.vorschau_status_setzen(&[(a, 1), (b, 1)]).unwrap();
    let alt_dateien = dateien_in(u.bib.wurzel()).len();

    let neu = u.o.path().join("Neuer Ort");
    let mut meldungen = Vec::new();
    let erg = umziehen(&u.bib, &neu, |e, g| meldungen.push((e, g))).unwrap();
    assert_eq!((erg.fotos, erg.fehlgeschlagen), (2, 0));
    assert_eq!(meldungen.last(), Some(&(2, 2)));
    assert!(dateien_in(&neu).iter().all(|p| !p.to_string_lossy().ends_with(".neu")));

    // Alter Ort unverändert
    assert_eq!(dateien_in(u.bib.wurzel()).len(), alt_dateien);
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 2);

    // Neuer Ort ist eine vollständige Bibliothek
    let n = Bibliothek::oeffnen(&neu).unwrap();
    assert_eq!(n.anzahl_fotos().unwrap(), 2);
    assert_eq!(n.alben().unwrap()[0].anzahl, 2);
    for f in n.alle_fotos().unwrap() {
        let d = n.foto_datei(f.id).unwrap();
        assert!(d.datei.starts_with(&neu));
        assert_eq!(sha256_datei(&d.datei).unwrap().0, d.sha256);
    }
    assert_eq!(fs::read(n.vorschau_pfad(&sha_a)).unwrap(), b"vorschau");
    assert_eq!(n.anzahl_offene_vorschauen().unwrap(), 1, "fehlendes Vorschaubild wird neu erzeugt");
}

#[test]
fn umzug_mit_verknuepfung() {
    umzug_pruefen(true);
}

#[test]
fn umzug_mit_kopie() {
    umzug_pruefen(false);
}

#[test]
fn ziel_wird_richtig_eingeordnet() {
    let u = umgebung();
    foto(&u, "a.jpg", 10);

    // Leerer Ordner → dorthin umziehen
    let leer = u.o.path().join("leer");
    fs::create_dir_all(&leer).unwrap();
    assert_eq!(ziel_pruefen(&u.bib, &leer).unwrap(), Zielpruefung::Umziehen { ordner: text(&leer) });

    // Ordner mit anderen Dateien (z. B. ein ganzes Laufwerk) → Unterordner „Fotothek“
    let voll = u.o.path().join("voll");
    schreiben(&voll, "brief.txt", b"Hallo");
    assert_eq!(
        ziel_pruefen(&u.bib, &voll).unwrap(),
        Zielpruefung::Umziehen { ordner: text(&voll.join(BIBLIOTHEK_ORDNER)) }
    );
    // … ist dieser Unterordner selbst schon mit Fremdem belegt → ablehnen
    schreiben(&voll.join(BIBLIOTHEK_ORDNER), "anderes.txt", b"x");
    assert!(matches!(ziel_pruefen(&u.bib, &voll), Err(Fehler::OrdnerNichtLeer)));

    // Der jetzige Ort – direkt oder über den Ordner darüber
    assert_eq!(ziel_pruefen(&u.bib, u.bib.wurzel()).unwrap(), Zielpruefung::Gleich);
    assert_eq!(ziel_pruefen(&u.bib, u.o.path()).unwrap(), Zielpruefung::Gleich);
    // In der Bibliothek selbst
    assert!(matches!(ziel_pruefen(&u.bib, &u.bib.wurzel().join("library")), Err(Fehler::SicherungInBibliothek)));
    // Nicht vorhanden
    assert!(matches!(ziel_pruefen(&u.bib, &u.o.path().join("weg")), Err(Fehler::NichtGefunden)));
}

#[test]
fn sicherung_kann_geoeffnet_werden() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 10);
    foto(&u, "b.jpg", 20);
    foto(&u, "c.jpg", 30);
    u.bib.in_papierkorb(&[a]).unwrap();
    let stick = u.o.path().join("stick");
    fs::create_dir_all(&stick).unwrap();
    sicherung_erstellen(&u.bib, &stick, |_, _| {}).unwrap();

    let s = stick.join(SICHERUNG_ORDNER);
    assert_eq!(ziel_pruefen(&u.bib, &s).unwrap(), Zielpruefung::Oeffnen { ordner: text(&s), fotos: 2 });
    assert_eq!(oeffnen_pruefen(&s).unwrap(), 2);
    assert!(matches!(oeffnen_pruefen(&stick), Err(Fehler::NichtGefunden)));
}

#[test]
fn umzug_in_belegten_ordner_wird_abgelehnt() {
    let u = umgebung();
    foto(&u, "a.jpg", 10);
    let voll = u.o.path().join("voll");
    schreiben(&voll, "brief.txt", b"Hallo");
    assert!(matches!(umziehen(&u.bib, &voll, |_, _| {}), Err(Fehler::OrdnerNichtLeer)));
    assert_eq!(dateien_in(&voll).len(), 1, "nichts verändert");
    assert!(matches!(
        umziehen(&u.bib, &u.bib.wurzel().join("library").join("neu"), |_, _| {}),
        Err(Fehler::SicherungInBibliothek)
    ));
}

#[test]
fn fehlende_datei_wird_gezaehlt_aber_umzug_klappt() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 10);
    foto(&u, "b.jpg", 20);
    fs::remove_file(u.bib.foto_datei(a).unwrap().datei).unwrap();
    let neu = u.o.path().join("neu");
    let erg = umziehen(&u.bib, &neu, |_, _| {}).unwrap();
    assert_eq!((erg.fotos, erg.fehlgeschlagen), (2, 1));
    assert_eq!(Bibliothek::oeffnen(&neu).unwrap().anzahl_fotos().unwrap(), 2);
}
