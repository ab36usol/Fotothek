//! Tests fürs Bearbeiten ohne Originalverlust: Drehen, Zuschneiden, Farben, Original wiederherstellen,
//! Vorschaubild und großes Bild, Aufräumen beim Löschen.

mod gemeinsam;

use fotothek_lib::bearbeitung::Bearbeitung;
use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::{hinzufuegen_mit_nummern, sha256_datei};
use gemeinsam::*;
use std::path::PathBuf;
use tempfile::TempDir;

struct Umgebung {
    _ordner: TempDir,
    quelle: PathBuf,
    bib: Bibliothek,
}

fn umgebung() -> Umgebung {
    let ordner = tempfile::tempdir().unwrap();
    let quelle = ordner.path().join("fotos");
    std::fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.path().join("Fotothek")).unwrap();
    Umgebung { _ordner: ordner, quelle, bib }
}

fn foto(u: &Umgebung, name: &str, daten: &[u8]) -> i64 {
    let p = schreiben(&u.quelle, name, daten);
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

fn groesse(p: &std::path::Path) -> (u32, u32) {
    image::image_dimensions(p).unwrap()
}

fn vorschau(u: &Umgebung, id: i64) -> PathBuf {
    let f = u.bib.foto_datei(id).unwrap();
    let p = u.bib.vorschau_pfad(&f.sha256);
    if !p.exists() {
        u.bib.vorschau_neu(&f, u.bib.bearbeitung(id).unwrap().as_ref()).unwrap();
    }
    p
}

#[test]
fn drehen_zuschneiden_und_original_wiederherstellen() {
    let u = umgebung();
    let id = foto(&u, "quer.jpg", &jpeg(800, 400, 1));
    let f = u.bib.foto_datei(id).unwrap();
    let original = sha256_datei(&f.datei).unwrap().0;
    assert_eq!(groesse(&vorschau(&u, id)), (800, 400));

    // Nach rechts drehen → hochkant
    let b = Bearbeitung { drehung: 90, ..Default::default() };
    assert_eq!(u.bib.bearbeitung_speichern(id, Some(b.clone())).unwrap(), None);
    assert!(u.bib.foto_details(id).unwrap().bearbeitet);
    assert_eq!(groesse(&vorschau(&u, id)), (400, 800));
    let gross = u.bib.bearbeitetes_bild(&f, &b).unwrap();
    assert_eq!(groesse(&gross), (400, 800));

    // Zusätzlich obere Hälfte ausschneiden → quadratisch
    let b2 = Bearbeitung { drehung: 90, ausschnitt: [0.0, 0.0, 1.0, 0.5], helligkeit: 20.0, ..Default::default() };
    assert_eq!(u.bib.bearbeitung_speichern(id, Some(b2.clone())).unwrap(), Some(b.clone()));
    assert!(!gross.exists(), "altes großes Bild wird gelöscht");
    assert_eq!(groesse(&u.bib.bearbeitetes_bild(&f, &b2).unwrap()), (400, 400));
    assert_eq!(groesse(&vorschau(&u, id)), (400, 400));

    // Original wiederherstellen
    assert_eq!(u.bib.bearbeitung_speichern(id, None).unwrap(), Some(b2.clone()));
    assert!(!u.bib.foto_details(id).unwrap().bearbeitet);
    assert_eq!(u.bib.bearbeitung(id).unwrap(), None);
    assert_eq!(groesse(&vorschau(&u, id)), (800, 400));

    // Eine leere Bearbeitung gilt als Original
    u.bib.bearbeitung_speichern(id, Some(Bearbeitung::default())).unwrap();
    assert_eq!(u.bib.bearbeitung(id).unwrap(), None);

    // Unsinn wird abgelehnt
    assert!(u.bib.bearbeitung_speichern(id, Some(Bearbeitung { drehung: 45, ..Default::default() })).is_err());

    // Die Fotodatei ist nie verändert worden
    assert_eq!(sha256_datei(&f.datei).unwrap().0, original);
}

#[test]
fn bearbeitung_beachtet_die_ausrichtung_der_kamera() {
    let u = umgebung();
    // Gespeichert 60×20, Kamera sagt „um 90° gedreht“ → angezeigt 20×60
    let id = foto(&u, "kamera.jpg", &jpeg_mit_exif(60, 20, 2, 6, "2021:01:02 03:04:05"));
    let f = u.bib.foto_datei(id).unwrap();
    let b = Bearbeitung { ausschnitt: [0.0, 0.0, 1.0, 0.5], ..Default::default() };
    u.bib.bearbeitung_speichern(id, Some(b.clone())).unwrap();
    assert_eq!(groesse(&u.bib.bearbeitetes_bild(&f, &b).unwrap()), (20, 30));
}

#[test]
fn vorschau_wird_im_hintergrund_mit_bearbeitung_neu_erzeugt() {
    let u = umgebung();
    let id = foto(&u, "a.png", &png(300, 100, 3));
    u.bib.bearbeitung_speichern(id, Some(Bearbeitung { drehung: 270, ..Default::default() })).unwrap();
    // Vorschau-Ordner gelöscht (z. B. Platz geschaffen) → neu erzeugt, wieder gedreht
    let p = vorschau(&u, id);
    std::fs::remove_file(&p).unwrap();
    let f = u.bib.foto_datei(id).unwrap();
    u.bib.vorschau_neu(&f, u.bib.bearbeitung(id).unwrap().as_ref()).unwrap();
    assert_eq!(groesse(&p), (100, 300));
}

#[test]
fn papierkorb_leeren_raeumt_berechnete_bilder_weg() {
    let u = umgebung();
    let id = foto(&u, "a.jpg", &jpeg(200, 100, 4));
    let f = u.bib.foto_datei(id).unwrap();
    let b = Bearbeitung { kontrast: 30.0, ..Default::default() };
    u.bib.bearbeitung_speichern(id, Some(b.clone())).unwrap();
    let gross = u.bib.bearbeitetes_bild(&f, &b).unwrap();
    assert!(gross.exists());
    u.bib.in_papierkorb(&[id]).unwrap();
    u.bib.papierkorb_leeren(Some(&[id])).unwrap();
    assert!(!gross.exists());
    let n: i64 = u.bib.db().query_row("SELECT COUNT(*) FROM foto_bearbeitung", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
}
