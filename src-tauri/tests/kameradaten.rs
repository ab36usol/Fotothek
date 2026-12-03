//! Tests für Kameradaten: alles wird erfasst, gespeichert, nachgetragen; Histogramm.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen;
use fotothek_lib::metadaten;
use fotothek_lib::vorschau;
use gemeinsam::*;
use std::path::PathBuf;

const XMP: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description xmp:Rating="5" xmp:Label="Grün">
<dc:subject><rdf:Bag><rdf:li>Alpen</rdf:li><rdf:li>Sonnenaufgang</rdf:li></rdf:Bag></dc:subject>
<dc:title><rdf:Alt><rdf:li xml:lang="x-default">Morgenstimmung</rdf:li></rdf:Alt></dc:title>
</rdf:Description></rdf:RDF></x:xmpmeta>"#;

fn profi_foto() -> Vec<u8> {
    let tiff = exif_bauen(
        vec![
            (0x010F, W::A("Canon")),                 // Make
            (0x0110, W::A("Canon EOS R6")),          // Model
            (0x0112, W::S(1)),                       // Orientation
            (0x0131, W::A("Lightroom Classic 14")),  // Software
            (0x013B, W::A("Erika Muster")),          // Artist
            (0x8298, W::A("(c) Erika Muster")),      // Copyright
        ],
        vec![
            (0x829A, W::R(vec![(1, 250)])),          // ExposureTime 1/250
            (0x829D, W::R(vec![(40, 10)])),          // FNumber 4.0
            (0x8822, W::S(3)),                       // ExposureProgram: Zeitautomatik
            (0x8827, W::S(400)),                     // ISO
            (0x9003, W::A("2023:08:15 06:12:30")),   // DateTimeOriginal
            (0x9011, W::A("+02:00")),                // OffsetTimeOriginal
            (0x9204, W::SR(-1, 3)),                  // ExposureBias -1/3
            (0x9207, W::S(5)),                       // MeteringMode Mehrfeld
            (0x9209, W::S(16)),                      // Flash: nicht ausgelöst
            (0x920A, W::R(vec![(50, 1)])),           // FocalLength 50
            (0xA405, W::S(50)),                      // FocalLengthIn35mm
            (0xA403, W::S(0)),                       // WhiteBalance auto
            (0xA431, W::A("012345678")),             // BodySerialNumber
            (0xA434, W::A("RF24-105mm F4 L IS USM")), // LensModel
        ],
        vec![
            (0x0001, W::A("N")),
            (0x0002, W::R(vec![(47, 1), (25, 1), (3000, 100)])), // 47° 25' 30"
            (0x0003, W::A("E")),
            (0x0004, W::R(vec![(10, 1), (59, 1), (0, 1)])),
            (0x0005, W::B(0)),
            (0x0006, W::R(vec![(2962, 1)])),         // Zugspitze ;-)
        ],
    );
    jpeg_mit_metadaten(60, 40, 1, &tiff, Some(XMP))
}

#[test]
fn alle_wichtigen_kameradaten_werden_gelesen() {
    let o = tempfile::tempdir().unwrap();
    let p = schreiben(o.path(), "profi.jpg", &profi_foto());
    let g = metadaten::lesen(&p);
    let k = &g.kamera;

    assert_eq!(k.hersteller.as_deref(), Some("Canon"));
    assert_eq!(k.modell.as_deref(), Some("Canon EOS R6"));
    assert_eq!(k.objektiv.as_deref(), Some("RF24-105mm F4 L IS USM"));
    assert_eq!(k.seriennummer.as_deref(), Some("012345678"));
    assert_eq!(k.blende, Some(4.0));
    assert_eq!(k.belichtungszeit, Some(1.0 / 250.0));
    assert_eq!(k.iso, Some(400));
    assert_eq!(k.brennweite, Some(50.0));
    assert_eq!(k.brennweite_kb, Some(50));
    assert!((k.belichtungskorrektur.unwrap() + 1.0 / 3.0).abs() < 1e-9);
    assert_eq!(k.blitz, Some(16));
    assert_eq!(k.belichtungsprogramm, Some(3));
    assert_eq!(k.messmethode, Some(5));
    assert_eq!(k.weissabgleich, Some(0));
    assert_eq!(k.software.as_deref(), Some("Lightroom Classic 14"));
    assert_eq!(k.fotograf.as_deref(), Some("Erika Muster"));
    assert_eq!(k.copyright.as_deref(), Some("(c) Erika Muster"));
    assert_eq!(k.zeitzone.as_deref(), Some("+02:00"));
    assert!((k.gps_breite.unwrap() - 47.425).abs() < 1e-6);
    assert!((k.gps_laenge.unwrap() - (10.0 + 59.0 / 60.0)).abs() < 1e-6);
    assert_eq!(k.gps_hoehe, Some(2962.0));

    // XMP (z. B. aus Lightroom)
    assert_eq!(k.bewertung, Some(5));
    assert_eq!(k.farbmarkierung.as_deref(), Some("Grün"));
    assert_eq!(k.stichwoerter, vec!["Alpen", "Sonnenaufgang"]);
    assert_eq!(k.titel.as_deref(), Some("Morgenstimmung"));
    assert!(g.xmp.as_deref().unwrap().contains("Sonnenaufgang"));

    // Experten-Liste enthält alle Felder
    assert!(g.alle_felder.len() >= 20, "nur {} Felder", g.alle_felder.len());
    assert!(g.alle_felder.iter().any(|f| f.name == "LensModel" && f.wert == "RF24-105mm F4 L IS USM"));
    assert!(g.alle_felder.iter().any(|f| f.name == "ExposureProgram" && f.roh == Some(3)));
    assert!(g.alle_felder.iter().any(|f| f.name == "GPSAltitudeRef" && f.roh == Some(0)), "Höhe über dem Meer");
    let korrektur = g.alle_felder.iter().find(|f| f.name == "ExposureBiasValue").unwrap();
    assert!((korrektur.zahl.unwrap() + 1.0 / 3.0).abs() < 1e-9);
    assert!(g.alle_felder.iter().any(|f| f.gruppe == "ort"));
}

#[test]
fn kameradaten_werden_beim_hinzufuegen_gespeichert() {
    let o = tempfile::tempdir().unwrap();
    let quelle = schreiben(o.path(), "q/profi.jpg", &profi_foto());
    let bib = Bibliothek::oeffnen(&o.path().join("bib")).unwrap();
    hinzufuegen(&bib, &[quelle], |_, _, _| {}, || {});

    let foto = &bib.alle_fotos().unwrap()[0];
    assert_eq!(foto.zeit, "2023-08-15T06:12:30");
    let d = bib.foto_details(foto.id).unwrap();
    let k = d.kamera.expect("keine Kameradaten gespeichert");
    assert_eq!(k.modell.as_deref(), Some("Canon EOS R6"));
    assert_eq!(k.iso, Some(400));
    assert_eq!(k.bewertung, Some(5));
    assert_eq!(k.stichwoerter, vec!["Alpen", "Sonnenaufgang"]);
    assert!(k.datei_geaendert.is_some());
    assert!(bib.alle_kameradaten(foto.id).unwrap().len() >= 20);
}

#[test]
fn fotos_ohne_kameradaten_werden_nachgetragen() {
    let o = tempfile::tempdir().unwrap();
    let quelle: Vec<PathBuf> = vec![
        schreiben(o.path(), "q/profi.jpg", &profi_foto()),
        schreiben(o.path(), "q/schlicht.png", &png(10, 10, 9)),
    ];
    let bib = Bibliothek::oeffnen(&o.path().join("bib")).unwrap();
    hinzufuegen(&bib, &quelle, |_, _, _| {}, || {});

    // Wie bei einer Bibliothek aus Version 1: Kameradaten fehlen
    bib.db().execute("DELETE FROM foto_kameradaten", []).unwrap();
    assert_eq!(bib.fotos_fuer_kameradaten(100).unwrap().len(), 2);

    assert_eq!(metadaten::nachtragen(&bib), 2);
    assert_eq!(bib.fotos_fuer_kameradaten(100).unwrap().len(), 0);
    let profi = bib.alle_fotos().unwrap().into_iter().find(|f| f.zeit.starts_with("2023")).unwrap();
    assert_eq!(bib.foto_details(profi.id).unwrap().kamera.unwrap().objektiv.as_deref(), Some("RF24-105mm F4 L IS USM"));
    // Zweiter Lauf hat nichts mehr zu tun
    assert_eq!(metadaten::nachtragen(&bib), 0);
}

#[test]
fn texte_mit_umlauten_und_copyright_zeichen() {
    let o = tempfile::tempdir().unwrap();
    // UTF-8 (heute üblich) muss ohne Anführungszeichen und mit ©/Umlauten ankommen
    let tiff = exif_bauen(vec![(0x013B, W::A("Jörg Müller")), (0x8298, W::A("© 2024"))], vec![], vec![]);
    let p = schreiben(o.path(), "a.jpg", &jpeg_mit_metadaten(10, 10, 1, &tiff, None));
    let g = metadaten::lesen(&p);
    assert_eq!(g.kamera.fotograf.as_deref(), Some("Jörg Müller"));
    assert_eq!(g.kamera.copyright.as_deref(), Some("© 2024"));
    assert!(g.alle_felder.iter().any(|f| f.wert == "© 2024"));
}

#[test]
fn veraltete_kameradaten_werden_neu_gelesen() {
    let o = tempfile::tempdir().unwrap();
    let quelle = schreiben(o.path(), "q/profi.jpg", &profi_foto());
    let bib = Bibliothek::oeffnen(&o.path().join("bib")).unwrap();
    hinzufuegen(&bib, &[quelle], |_, _, _| {}, || {});
    bib.db().execute("UPDATE foto_kameradaten SET version = 1, modell = NULL", []).unwrap();
    assert_eq!(metadaten::nachtragen(&bib), 1);
    let id = bib.alle_fotos().unwrap()[0].id;
    let k = bib.foto_details(id).unwrap().kamera.unwrap();
    assert_eq!(k.modell.as_deref(), Some("Canon EOS R6"));
    assert!(k.datei_geaendert.is_some(), "Änderungsdatum der Originaldatei ging beim Nachlesen verloren");
}

#[test]
fn foto_ohne_kameradaten_ist_kein_problem() {
    let o = tempfile::tempdir().unwrap();
    let p = schreiben(o.path(), "a.gif", &gif(10, 10, 3));
    let g = metadaten::lesen(&p);
    assert_eq!(g.kamera, metadaten::Kameradaten::default());
    assert_eq!(g.ausrichtung, 1);
}

#[test]
fn histogramm_zaehlt_alle_bildpunkte() {
    let bild = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(10, 10, |x, _| {
        if x < 5 { image::Rgb([0, 0, 0]) } else { image::Rgb([255, 255, 255]) }
    }));
    let h = vorschau::histogramm(&bild);
    assert_eq!(h.l[0], 50);
    assert_eq!(h.l[255], 50);
    assert_eq!(h.r.iter().sum::<u32>(), 100);
}
