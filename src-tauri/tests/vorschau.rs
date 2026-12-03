//! Tests für Vorschaubilder: Größe, Ausrichtung, kaputte Dateien, Hintergrund-Dienst.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::bildinfo::Format;
use fotothek_lib::hinzufuegen::hinzufuegen;
use fotothek_lib::vorschau::{erzeugen, VorschauDienst, KANTE};
use gemeinsam::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn grosses_foto_wird_verkleinert() {
    let o = tempfile::tempdir().unwrap();
    let q = schreiben(o.path(), "gross.jpg", &jpeg(1600, 1000, 1));
    let z = o.path().join("v.jpg");
    erzeugen(&q, Format::Jpeg, 1, &z).unwrap();
    let (b, h) = image::image_dimensions(&z).unwrap();
    assert_eq!(h, KANTE);
    assert_eq!(b, 640);
}

#[test]
fn kleines_foto_bleibt_klein() {
    let o = tempfile::tempdir().unwrap();
    let q = schreiben(o.path(), "klein.png", &png(50, 30, 2));
    let z = o.path().join("v.jpg");
    erzeugen(&q, Format::Png, 1, &z).unwrap();
    assert_eq!(image::image_dimensions(&z).unwrap(), (50, 30));
}

#[test]
fn ausrichtung_wird_angewendet() {
    let o = tempfile::tempdir().unwrap();
    let q = schreiben(o.path(), "quer.jpg", &jpeg_mit_exif(900, 450, 3, 6, "2020:01:01 00:00:00"));
    let z = o.path().join("v.jpg");
    erzeugen(&q, Format::Jpeg, 6, &z).unwrap();
    let (b, h) = image::image_dimensions(&z).unwrap();
    assert!(h > b, "Vorschau sollte hochkant sein, ist {b}×{h}");
    assert_eq!(b, KANTE);
}

#[test]
fn alle_formate_ergeben_eine_vorschau() {
    let o = tempfile::tempdir().unwrap();
    for (name, daten, f) in [
        ("a.webp", webp(40, 40, 4), Format::Webp),
        ("a.gif", gif(40, 40, 5), Format::Gif),
        ("a.png", png(40, 40, 6), Format::Png),
    ] {
        let q = schreiben(o.path(), name, &daten);
        let z = o.path().join(format!("{name}.jpg"));
        erzeugen(&q, f, 1, &z).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(z.is_file());
    }
}

#[test]
fn kaputtes_bild_ergibt_fehler_statt_absturz() {
    let o = tempfile::tempdir().unwrap();
    let mut d = jpeg(200, 200, 7);
    d.truncate(d.len() / 3);
    let q = schreiben(o.path(), "kaputt.jpg", &d);
    let z = o.path().join("v.jpg");
    // Entweder eine (teilweise) Vorschau oder ein Fehler – aber kein Absturz und keine Reste.
    if erzeugen(&q, Format::Jpeg, 1, &z).is_err() {
        assert!(!z.exists());
        assert!(!o.path().join("v.tmp").exists());
    }
    let q2 = schreiben(o.path(), "unsinn.jpg", b"\xFF\xD8\xFFunsinn");
    assert!(erzeugen(&q2, Format::Jpeg, 1, &o.path().join("v2.jpg")).is_err());
}

#[test]
fn hintergrund_dienst_erzeugt_alle_vorschauen() {
    let o = tempfile::tempdir().unwrap();
    let quelle = o.path().join("quelle");
    for i in 0..12u8 {
        schreiben(&quelle, &format!("f{i}.jpg"), &jpeg(500, 300, i));
    }
    schreiben(&quelle, "kaputt.jpg", &{
        let mut d = jpeg(300, 300, 99);
        d.truncate(200);
        d
    });
    let bib = Arc::new(Bibliothek::oeffnen(&o.path().join("bib")).unwrap());
    let meldungen = Arc::new(Mutex::new(Vec::new()));
    let m = meldungen.clone();
    let dienst = VorschauDienst::starten(bib.clone(), move |f| m.lock().unwrap().push(f));

    hinzufuegen(&bib, &[quelle], |_, _, _| {}, || dienst.wecken());

    let start = Instant::now();
    while bib.anzahl_offene_vorschauen().unwrap() > 0 {
        assert!(start.elapsed() < Duration::from_secs(60), "Vorschauen wurden nicht fertig");
        std::thread::sleep(Duration::from_millis(50));
    }
    let alle = bib.alle_fotos().unwrap();
    let fertig = alle.iter().filter(|f| f.v == 1).count();
    assert!(fertig >= 12, "nur {fertig} Vorschauen fertig");
    for f in alle.iter().filter(|f| f.v == 1) {
        let d = bib.foto_datei(f.id).unwrap();
        assert!(bib.vorschau_pfad(&d.sha256).is_file());
    }
    // Es gab mindestens eine Fortschrittsmeldung mit neuen Vorschauen
    std::thread::sleep(Duration::from_millis(200));
    assert!(meldungen.lock().unwrap().iter().any(|f| !f.neu.is_empty()));
}
