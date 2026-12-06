//! Tests für „Reisen erkennen“: Vorschlag mit Namen, schon als Album vorhanden, ablehnen, Reiseweg.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use gemeinsam::*;

#[test]
fn reise_wird_erkannt_benannt_und_kann_abgelehnt_werden() {
    let ordner = tempfile::tempdir().unwrap();
    let quelle = ordner.path().join("fotos");
    std::fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.path().join("Fotothek")).unwrap();
    let mut pfade = Vec::new();
    // Zu Hause: 12 Tage im Juni
    for t in 1..=12u8 {
        pfade.push(schreiben(&quelle, &format!("h{t}.jpg"), &jpeg_mit_exif(16, 16, t, 1, &format!("2024:06:{t:02} 12:00:00"))));
    }
    // Toskana: 12 Fotos am 10., 11. und 13. Juli
    for (i, t) in [10u8, 10, 10, 10, 11, 11, 11, 11, 13, 13, 13, 13].iter().enumerate() {
        pfade.push(schreiben(&quelle, &format!("r{i}.jpg"), &jpeg_mit_exif(16, 16, 100 + i as u8, 1, &format!("2024:07:{t:02} {:02}:00:00", 8 + i))));
    }
    let (_, ids) = hinzufuegen_mit_nummern(&bib, &pfade, |_, _, _| {}, || {});
    assert_eq!(ids.len(), 24);
    let (heim, reise) = ids.split_at(12);
    bib.ort_setzen(heim, 48.137, 11.575).unwrap(); // München
    bib.ort_setzen(&reise[..4], 43.8437, 10.5045).unwrap(); // Lucca
    bib.ort_setzen(&reise[4..8], 43.7085, 10.4036).unwrap(); // Pisa
    bib.ort_setzen(&reise[8..], 43.7792, 11.2463).unwrap(); // Florenz

    let r = bib.reisen().unwrap();
    assert_eq!(r.len(), 1, "{r:?}");
    assert_eq!(r[0].name, "Toskana, Juli 2024");
    assert_eq!((r[0].von.as_str(), r[0].bis.as_str()), ("2024-07-10", "2024-07-13"));
    assert_eq!(r[0].anzahl, 12);
    assert_eq!(r[0].vorschau.len(), 4);

    // Reiseweg: zeitlich, gleiche Stellen nacheinander nur einmal
    let weg = bib.reiseweg(&r[0].ids).unwrap();
    assert_eq!(weg.len(), 3);
    assert!((weg[0].b - 43.8437).abs() < 1e-6 && (weg[2].l - 11.2463).abs() < 1e-6);

    // Liegt die Reise schon in einem Album, wird sie nicht mehr vorgeschlagen
    let album = bib.album_anlegen("Italien").unwrap();
    bib.zu_alben_hinzufuegen(&[album], &r[0].ids).unwrap();
    assert!(bib.reisen().unwrap().is_empty());
    bib.album_loeschen(album).unwrap();
    assert_eq!(bib.reisen().unwrap().len(), 1);

    // Abgelehnt → nicht mehr vorgeschlagen
    bib.reise_ablehnen(&r[0].schluessel).unwrap();
    assert!(bib.reisen().unwrap().is_empty());
}
