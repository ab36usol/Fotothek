//! Tests für „Fotos weitergeben“: Kopien mit Bearbeitung, verkleinert, Ort nur auf Wunsch, Originale unverändert.

mod gemeinsam;

use fotothek_lib::bearbeitung::Bearbeitung;
use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::{hinzufuegen_mit_nummern, sha256_datei};
use fotothek_lib::weitergeben::Weitergabe;
use gemeinsam::*;

fn gps_von(datei: &std::path::Path) -> bool {
    let d = std::fs::read(datei).unwrap();
    exif::Reader::new()
        .read_from_container(&mut std::io::Cursor::new(&d))
        .map(|e| e.get_field(exif::Tag::GPSLatitude, exif::In::PRIMARY).is_some())
        .unwrap_or(false)
}

#[test]
fn kopien_mit_bearbeitung_verkleinert_und_ohne_ort() {
    let ordner = tempfile::tempdir().unwrap();
    let quelle = ordner.path().join("fotos");
    std::fs::create_dir_all(&quelle).unwrap();
    let ziel = ordner.path().join("ziel");
    std::fs::create_dir_all(&ziel).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.path().join("Fotothek")).unwrap();
    let a = schreiben(&quelle, "a.jpg", &jpeg_mit_exif(300, 200, 1, 1, "2019:07:14 18:05:09"));
    let b = schreiben(&quelle, "b.jpg", &jpeg_mit_exif(300, 200, 2, 1, "2019:07:14 18:05:09"));
    let (_, ids) = hinzufuegen_mit_nummern(&bib, &[a, b], |_, _, _| {}, || {});
    let vorher = sha256_datei(&bib.foto_datei(ids[0]).unwrap().datei).unwrap().0;
    // Erstes Foto gedreht, beide mit Ort
    bib.bearbeitung_speichern(ids[0], Some(Bearbeitung { drehung: 90, ..Default::default() })).unwrap();
    bib.ort_setzen(&ids, 43.84, 10.50).unwrap();

    let mut schritte = Vec::new();
    let erg = bib.weitergeben(&ids, &ziel, Weitergabe { groesse: 150, mit_ort: false }, |e, g| schritte.push((e, g))).unwrap();
    assert_eq!((erg.fertig, erg.fehlgeschlagen), (2, 0));
    assert_eq!(schritte.last(), Some(&(2, 2)));
    assert!(erg.name.starts_with("Fotos zum Weitergeben "));
    let mut dateien = dateien_in(&erg.ordner);
    dateien.sort();
    let namen: Vec<String> = dateien.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    // Gleiche Aufnahmezeit → zweiter Name mit „(2)“
    assert_eq!(namen, vec!["2019-07-14 18-05-09 (2).jpg", "2019-07-14 18-05-09.jpg"]);
    let gedreht = image::open(erg.ordner.join("2019-07-14 18-05-09.jpg")).unwrap();
    assert_eq!((gedreht.width(), gedreht.height()), (100, 150), "gedreht und verkleinert");
    let normal = image::open(erg.ordner.join("2019-07-14 18-05-09 (2).jpg")).unwrap();
    assert_eq!((normal.width(), normal.height()), (150, 100));
    assert!(!gps_von(&erg.ordner.join("2019-07-14 18-05-09.jpg")), "ohne Ort");

    // Zweites Mal: neuer Ordner, volle Größe, mit Ort
    let erg2 = bib.weitergeben(&ids[..1], &ziel, Weitergabe { groesse: 0, mit_ort: true }, |_, _| {}).unwrap();
    assert_ne!(erg2.ordner, erg.ordner);
    assert!(erg2.name.ends_with("(2)"));
    let datei = erg2.ordner.join("2019-07-14 18-05-09.jpg");
    assert_eq!(image::open(&datei).unwrap().height(), 300);
    assert!(gps_von(&datei), "mit Ort");

    // Original unverändert
    assert_eq!(sha256_datei(&bib.foto_datei(ids[0]).unwrap().datei).unwrap().0, vorher);
}
