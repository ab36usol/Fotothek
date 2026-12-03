//! Tests für „Sicherung erstellen“: vollständige, echte Kopie; beim zweiten Mal nur Neues;
//! in der Sicherung wird nie etwas gelöscht; die Sicherung lässt sich wieder als Bibliothek öffnen.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::fehler::Fehler;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use fotothek_lib::sicherung::{self, sicherung_erstellen, SICHERUNG_ORDNER};
use gemeinsam::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

struct Umgebung {
    o: TempDir,
    quelle: PathBuf,
    ziel: PathBuf,
    bib: Bibliothek,
}

fn umgebung() -> Umgebung {
    let o = tempfile::tempdir().unwrap();
    let quelle = o.path().join("bilder");
    let ziel = o.path().join("USB-Stick");
    fs::create_dir_all(&quelle).unwrap();
    fs::create_dir_all(&ziel).unwrap();
    let bib = Bibliothek::oeffnen(&o.path().join("Fotothek")).unwrap();
    Umgebung { o, quelle, ziel, bib }
}

fn foto(u: &Umgebung, name: &str, saat: u8) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, "2024:07:01 10:00:00"));
    let (_, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    ids[0]
}

fn fotodateien(ordner: &std::path::Path) -> usize {
    dateien_in(&ordner.join("library")).len()
}

#[test]
fn sicherung_ist_vollstaendig_und_wieder_oeffenbar() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 10);
    let b = foto(&u, "b.jpg", 20);
    let album = u.bib.album_anlegen("Sommer").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[a, b]).unwrap();
    u.bib.vorschau_status_setzen(&[(a, 1), (b, 1)]).unwrap();

    let mut meldungen = Vec::new();
    let erg = sicherung_erstellen(&u.bib, &u.ziel, |e, g| meldungen.push((e, g))).unwrap();
    assert_eq!((erg.fotos, erg.kopiert, erg.fehlgeschlagen), (2, 2, 0));
    assert_eq!(meldungen.last(), Some(&(2, 2)));

    let s = u.ziel.join(SICHERUNG_ORDNER);
    assert_eq!(erg.ordner, s.to_string_lossy());
    assert_eq!(fotodateien(&s), 2);
    assert!(s.join("LIESMICH.txt").is_file());
    assert!(!s.join("vorschau").exists(), "Vorschaubilder werden nicht gesichert");
    // Keine Reste unter vorläufigem Namen
    assert!(dateien_in(&s).iter().all(|p| !p.to_string_lossy().ends_with(".neu")));

    // Die Bibliothek merkt sich Ziel und Zeitpunkt
    assert_eq!(u.bib.einstellung(sicherung::ZIEL).unwrap(), Some(u.ziel.to_string_lossy().into_owned()));
    assert_eq!(u.bib.einstellung(sicherung::ZULETZT).unwrap(), Some(erg.zeit.clone()));

    // Die Sicherung ist eine vollständige Bibliothek
    let kopie = Bibliothek::oeffnen(&s).unwrap();
    assert_eq!(kopie.anzahl_fotos().unwrap(), 2);
    let alben = kopie.alben().unwrap();
    assert_eq!(alben.len(), 1);
    assert_eq!(alben[0].name, "Sommer");
    assert_eq!(alben[0].anzahl, 2);
    assert_eq!(kopie.anzahl_offene_vorschauen().unwrap(), 2, "Vorschaubilder werden dort neu erzeugt");
    for f in kopie.alle_fotos().unwrap() {
        let d = kopie.foto_datei(f.id).unwrap();
        assert!(d.datei.starts_with(&s), "Datei liegt in der Sicherung");
        let (sha, _) = fotothek_lib::hinzufuegen::sha256_datei(&d.datei).unwrap();
        assert_eq!(sha, d.sha256);
    }
    assert_eq!(kopie.einstellung(sicherung::ZIEL).unwrap(), None);
}

#[test]
fn zweite_sicherung_kopiert_nur_neues_und_loescht_nichts() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 10);
    foto(&u, "b.jpg", 20);
    sicherung_erstellen(&u.bib, &u.ziel, |_, _| {}).unwrap();

    // Ein Foto endgültig löschen, ein neues hinzufügen
    u.bib.in_papierkorb(&[a]).unwrap();
    u.bib.papierkorb_leeren(None).unwrap();
    foto(&u, "c.jpg", 30);

    let erg = sicherung_erstellen(&u.bib, &u.ziel, |_, _| {}).unwrap();
    assert_eq!((erg.fotos, erg.kopiert), (2, 1), "nur das neue Foto wird kopiert");
    let s = u.ziel.join(SICHERUNG_ORDNER);
    assert_eq!(fotodateien(&s), 3, "das gelöschte Foto bleibt in der Sicherung erhalten");

    // Wählt man den Sicherungsordner selbst aus, wird er weitergeführt (kein Ordner im Ordner)
    let erg = sicherung_erstellen(&u.bib, &s, |_, _| {}).unwrap();
    assert_eq!(erg.kopiert, 0);
    assert!(!s.join(SICHERUNG_ORDNER).exists());
}

#[test]
fn beschaedigte_kopie_in_der_sicherung_wird_erneuert() {
    let u = umgebung();
    foto(&u, "a.jpg", 10);
    sicherung_erstellen(&u.bib, &u.ziel, |_, _| {}).unwrap();
    let s = u.ziel.join(SICHERUNG_ORDNER);
    let datei = dateien_in(&s.join("library")).pop().unwrap();
    fs::write(&datei, b"kaputt").unwrap();

    let erg = sicherung_erstellen(&u.bib, &u.ziel, |_, _| {}).unwrap();
    assert_eq!(erg.kopiert, 1);
    let kopie = Bibliothek::oeffnen(&s).unwrap();
    let d = kopie.foto_datei(kopie.alle_fotos().unwrap()[0].id).unwrap();
    assert_eq!(fotothek_lib::hinzufuegen::sha256_datei(&d.datei).unwrap().0, d.sha256);
}

#[test]
fn fehlende_datei_bricht_die_sicherung_nicht_ab() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 10);
    foto(&u, "b.jpg", 20);
    fs::remove_file(u.bib.foto_datei(a).unwrap().datei).unwrap();

    let erg = sicherung_erstellen(&u.bib, &u.ziel, |_, _| {}).unwrap();
    assert_eq!((erg.fotos, erg.kopiert, erg.fehlgeschlagen), (2, 1, 1));
}

#[test]
fn sicherung_nicht_in_der_bibliothek_selbst() {
    let u = umgebung();
    foto(&u, "a.jpg", 10);
    let innen = u.bib.wurzel().join("library");
    assert!(matches!(sicherung_erstellen(&u.bib, &innen, |_, _| {}), Err(Fehler::SicherungInBibliothek)));
    assert!(matches!(sicherung_erstellen(&u.bib, u.bib.wurzel(), |_, _| {}), Err(Fehler::SicherungInBibliothek)));
    // Ordner, in dem die Bibliothek liegt: Sicherung käme nach …/Fotothek-Sicherung, das ist erlaubt
    assert!(sicherung_erstellen(&u.bib, u.o.path(), |_, _| {}).is_ok());
    // Nicht vorhandenes Ziel (z. B. USB-Stick abgezogen)
    assert!(matches!(sicherung_erstellen(&u.bib, &u.o.path().join("weg"), |_, _| {}), Err(Fehler::NichtGefunden)));
}
