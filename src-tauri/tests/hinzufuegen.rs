//! Tests für das Hinzufügen: Ablage, Duplikate, Originale unverändert, Formate, kaputte Dateien, Absturz.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::bildinfo;
use fotothek_lib::hinzufuegen::{hinzufuegen, sha256_datei, Zusammenfassung};
use gemeinsam::*;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Umgebung {
    _ordner: TempDir,
    quelle: PathBuf,
    wurzel: PathBuf,
    bib: Bibliothek,
}

fn umgebung() -> Umgebung {
    let ordner = tempfile::tempdir().unwrap();
    let quelle = ordner.path().join("usb-stick");
    let wurzel = ordner.path().join("Bilder").join("Fotothek");
    fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    Umgebung { _ordner: ordner, quelle, wurzel, bib }
}

fn rein(bib: &Bibliothek, pfade: &[&Path]) -> Zusammenfassung {
    let pfade: Vec<PathBuf> = pfade.iter().map(|p| p.to_path_buf()).collect();
    hinzufuegen(bib, &pfade, |_, _, _| {}, || {})
}

fn fotos_in_bibliothek(wurzel: &Path) -> Vec<PathBuf> {
    dateien_in(&wurzel.join("library"))
}

#[test]
fn foto_wird_nach_aufnahmedatum_abgelegt_und_eingetragen() {
    let u = umgebung();
    let datei = schreiben(&u.quelle, "Urlaub.JPG", &jpeg_mit_exif(40, 20, 1, 1, "2019:05:17 08:30:00"));
    let (sha, _) = sha256_datei(&datei).unwrap();

    let z = rein(&u.bib, &[&datei]);
    assert_eq!(z, Zusammenfassung { hinzugefuegt: 1, ..Default::default() });

    let erwartet = u.wurzel.join("library").join("2019").join("05").join(format!("{sha}.jpg"));
    assert!(erwartet.is_file(), "Foto liegt nicht unter {}", erwartet.display());
    assert_eq!(fs::read(&erwartet).unwrap(), fs::read(&datei).unwrap(), "Kopie ist nicht identisch");

    let alle = u.bib.alle_fotos().unwrap();
    assert_eq!(alle.len(), 1);
    assert_eq!(alle[0].zeit, "2019-05-17T08:30:00");
    let d = u.bib.foto_details(alle[0].id).unwrap();
    assert!(d.zeit_aus_aufnahme);
    assert_eq!(d.original_name, "Urlaub.JPG");
}

#[test]
fn original_bleibt_unveraendert_am_alten_ort() {
    let u = umgebung();
    let datei = schreiben(&u.quelle, "a.jpg", &jpeg(32, 32, 2));
    let vorher_inhalt = fs::read(&datei).unwrap();
    let vorher_zeit = fs::metadata(&datei).unwrap().modified().unwrap();

    rein(&u.bib, &[&datei]);

    assert!(datei.is_file(), "Original wurde verschoben oder gelöscht");
    assert_eq!(fs::read(&datei).unwrap(), vorher_inhalt, "Original wurde verändert");
    assert_eq!(fs::metadata(&datei).unwrap().modified().unwrap(), vorher_zeit);
}

#[test]
fn doppelte_fotos_werden_am_inhalt_erkannt() {
    let u = umgebung();
    let daten = jpeg(30, 30, 3);
    let a = schreiben(&u.quelle, "a.jpg", &daten);
    let kopie = schreiben(&u.quelle, "unterordner/anderer-name.jpeg", &daten);

    let z1 = rein(&u.bib, &[&a]);
    assert_eq!(z1.hinzugefuegt, 1);

    // Dasselbe Foto noch einmal, und eine Kopie unter anderem Namen
    let z2 = rein(&u.bib, &[&a, &kopie]);
    assert_eq!(z2, Zusammenfassung { schon_vorhanden: 2, ..Default::default() });

    // Gleiches Foto zweimal in derselben Auswahl
    let b = schreiben(&u.quelle, "b.jpg", &jpeg(30, 30, 4));
    let z3 = rein(&u.bib, &[&b, &b]);
    assert_eq!(z3.hinzugefuegt, 1);
    assert_eq!(z3.schon_vorhanden, 1);

    assert_eq!(fotos_in_bibliothek(&u.wurzel).len(), 2, "Foto wurde doppelt gespeichert");
    assert_eq!(u.bib.alle_fotos().unwrap().len(), 2);
}

#[test]
fn alle_formate_werden_unterstuetzt_auch_mit_falscher_endung() {
    let u = umgebung();
    let p = schreiben(&u.quelle, "bild.png", &png(20, 10, 5));
    let w = schreiben(&u.quelle, "bild.webp", &webp(20, 10, 6));
    let g = schreiben(&u.quelle, "bild.gif", &gif(20, 10, 7));
    let j = schreiben(&u.quelle, "eigentlich-png.jpg", &png(20, 10, 8)); // falsche Endung

    let z = rein(&u.bib, &[&p, &w, &g, &j]);
    assert_eq!(z.hinzugefuegt, 4, "{z:?}");

    let mut endungen: Vec<String> = fotos_in_bibliothek(&u.wurzel)
        .iter()
        .map(|f| bildinfo::endung_klein(f))
        .collect();
    endungen.sort();
    assert_eq!(endungen, ["gif", "png", "png", "webp"]);
}

#[test]
fn ohne_kameradaten_gilt_das_aenderungsdatum() {
    let u = umgebung();
    let datei = schreiben(&u.quelle, "ohne.jpg", &jpeg(16, 16, 9));
    let erwartet = bildinfo::zeit_text(&bildinfo::datei_zeit(&datei));

    rein(&u.bib, &[&datei]);
    let alle = u.bib.alle_fotos().unwrap();
    assert_eq!(alle[0].zeit, erwartet);
    assert!(!u.bib.foto_details(alle[0].id).unwrap().zeit_aus_aufnahme);
    let ordner = u.wurzel.join("library").join(&erwartet[0..4]).join(&erwartet[5..7]);
    assert!(ordner.is_dir());
}

#[test]
fn ausrichtung_aus_kameradaten_dreht_die_masse() {
    let u = umgebung();
    // 6 = um 90° gedreht → angezeigt wird hochkant
    let datei = schreiben(&u.quelle, "hochkant.jpg", &jpeg_mit_exif(60, 20, 10, 6, "2021:01:02 03:04:05"));
    rein(&u.bib, &[&datei]);
    let id = u.bib.alle_fotos().unwrap()[0].id;
    let d = u.bib.foto_details(id).unwrap();
    assert_eq!((d.breite, d.hoehe), (20, 60));
}

#[test]
fn kaputte_und_fremde_dateien_werden_freundlich_gezaehlt() {
    let u = umgebung();
    let kaputt = schreiben(&u.quelle, "kaputt.jpg", b"das ist kein bild");
    let mut abgeschnitten = jpeg(20, 20, 11);
    abgeschnitten.truncate(8); // Kopf ok, Rest fehlt
    let halb = schreiben(&u.quelle, "halb.jpg", &abgeschnitten);
    let text = schreiben(&u.quelle, "notiz.txt", b"Einkaufsliste");
    let fehlt = u.quelle.join("gibt-es-nicht.jpg");
    let gut = schreiben(&u.quelle, "gut.jpg", &jpeg(20, 20, 12));

    let z = rein(&u.bib, &[&kaputt, &halb, &text, &fehlt, &gut]);
    assert_eq!(
        z,
        Zusammenfassung { hinzugefuegt: 1, beschaedigt: 2, nicht_unterstuetzt: 1, nicht_lesbar: 1, ..Default::default() }
    );
    assert_eq!(fotos_in_bibliothek(&u.wurzel).len(), 1);
}

#[test]
fn ordner_werden_mit_unterordnern_durchsucht() {
    let u = umgebung();
    schreiben(&u.quelle, "2020/Sommer/a.jpg", &jpeg(10, 10, 20));
    schreiben(&u.quelle, "2020/Winter/b.png", &png(10, 10, 21));
    schreiben(&u.quelle, "c.webp", &webp(10, 10, 22));
    schreiben(&u.quelle, "Liesmich.txt", b"wird still ignoriert");
    schreiben(&u.quelle, "kamera.dng", b"Rohformat, noch nicht unterstuetzt");
    schreiben(&u.quelle, "iphone.heic", b"kein echtes iPhone-Foto");
    schreiben(&u.quelle, ".versteckt/d.jpg", &jpeg(10, 10, 23));

    let z = rein(&u.bib, &[&u.quelle]);
    assert_eq!(z, Zusammenfassung { hinzugefuegt: 3, nicht_unterstuetzt: 1, beschaedigt: 1, ..Default::default() });
}

/// Echte iPhone-Fotos (nur von Hand, braucht die Windows-Erweiterungen):
/// `$env:FOTOTHEK_TESTHEIC="D:\Bilder\test_HEIC_datein"; cargo test --test hinzufuegen iphone -- --ignored --nocapture`
#[test]
#[ignore]
fn iphone_fotos_werden_aufgenommen_und_richtig_herum_gezeigt() {
    use fotothek_lib::vorschau;
    let ordner = std::env::var("FOTOTHEK_TESTHEIC").expect("FOTOTHEK_TESTHEIC setzen");
    let u = umgebung();
    // Nur lesen: Kopien in den Testordner, die Originale bleiben unberührt
    let mut n = 0;
    for e in fs::read_dir(ordner).unwrap().flatten() {
        fs::copy(e.path(), u.quelle.join(e.file_name())).unwrap();
        n += 1;
    }
    let z = rein(&u.bib, &[&u.quelle]);
    assert_eq!(z, Zusammenfassung { hinzugefuegt: n, ..Default::default() });
    // nochmal → alles schon da
    assert_eq!(rein(&u.bib, &[&u.quelle]).schon_vorhanden, n);

    for k in u.bib.alle_fotos().unwrap() {
        let d = u.bib.foto_details(k.id).unwrap();
        let f = u.bib.foto_datei(k.id).unwrap();
        assert_eq!(f.format, bildinfo::Format::Heic);
        assert_eq!(f.ausrichtung, 1, "Windows dreht selbst – die Fotothek darf nicht noch einmal drehen");
        let ziel = u.wurzel.join(format!("v{}.jpg", k.id));
        vorschau::erzeugen(&f.datei, f.format, f.ausrichtung, &ziel).unwrap();
        let v = image::open(&ziel).unwrap();
        let g = image::open(vorschau::grossbild(&u.bib, &f).unwrap()).unwrap();
        assert!(d.zeit_aus_aufnahme, "Aufnahmedatum aus den Kameradaten des iPhones");
        assert!(d.kamera.is_some());
        println!("{:?} {:?}", d.kamera, d.ort);
        println!("{}×{} gespeichert, Vorschau {}×{}, Großbild {}×{}", d.breite, d.hoehe, v.width(), v.height(), g.width(), g.height());
        assert_eq!((g.width(), g.height()), (d.breite, d.hoehe));
        assert_eq!(v.width() < v.height(), d.breite < d.hoehe);
        assert_eq!(v.width().min(v.height()), vorschau::KANTE);
    }
}

#[test]
fn die_eigene_bibliothek_wird_nicht_erneut_hinzugefuegt() {
    let u = umgebung();
    let a = schreiben(&u.quelle, "a.jpg", &jpeg(10, 10, 30));
    rein(&u.bib, &[&a]);

    // Nutzer wählt versehentlich den Bilder-Ordner, in dem die Fotothek liegt
    let bilder = u.wurzel.parent().unwrap();
    let z = rein(&u.bib, &[bilder]);
    assert_eq!(z, Zusammenfassung::default());
    let z = rein(&u.bib, &[&u.wurzel]);
    assert_eq!(z, Zusammenfassung::default());
    assert_eq!(fotos_in_bibliothek(&u.wurzel).len(), 1);
}

#[test]
fn nach_einem_absturz_ist_nichts_kaputt() {
    let u = umgebung();
    let daten = jpeg_mit_exif(24, 24, 40, 1, "2018:03:04 05:06:07");
    let datei = schreiben(&u.quelle, "a.jpg", &daten);
    let (sha, _) = sha256_datei(&datei).unwrap();

    // Absturz-Fall 1: halbfertige Kopie liegt noch herum
    let unfertig = u.bib.unfertig_ordner();
    fs::create_dir_all(&unfertig).unwrap();
    fs::write(unfertig.join(format!("{sha}.tmp")), &daten[..10]).unwrap();
    // Absturz-Fall 2: Datei wurde schon abgelegt, aber nicht mehr eingetragen
    let ziel = u.wurzel.join("library/2018/03").join(format!("{sha}.jpg"));
    fs::create_dir_all(ziel.parent().unwrap()).unwrap();
    fs::write(&ziel, &daten).unwrap();
    // Absturz-Fall 3: an derselben Stelle liegt eine kaputte, halbe Datei
    let b = schreiben(&u.quelle, "b.jpg", &jpeg_mit_exif(24, 24, 41, 1, "2018:03:04 05:06:07"));
    let (sha_b, _) = sha256_datei(&b).unwrap();
    let ziel_b = u.wurzel.join("library/2018/03").join(format!("{sha_b}.jpg"));
    fs::write(&ziel_b, b"halb").unwrap();

    // Programm startet neu
    let wurzel = u.wurzel.clone();
    drop(u.bib);
    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    assert_eq!(fs::read_dir(bib.unfertig_ordner()).unwrap().count(), 0, "Reste nicht aufgeräumt");

    let z = rein(&bib, &[&datei, &b]);
    assert_eq!(z.hinzugefuegt, 2, "{z:?}");
    assert_eq!(fs::read(&ziel).unwrap(), daten);
    assert_eq!(fs::read(&ziel_b).unwrap(), fs::read(&b).unwrap(), "halbe Datei wurde nicht ersetzt");
    assert_eq!(fotos_in_bibliothek(&wurzel).len(), 2);
}

#[test]
fn bibliothek_ueberlebt_neu_oeffnen() {
    let u = umgebung();
    let a = schreiben(&u.quelle, "a.jpg", &jpeg(10, 10, 50));
    rein(&u.bib, &[&a]);
    let wurzel = u.wurzel.clone();
    drop(u.bib);
    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    assert_eq!(bib.alle_fotos().unwrap().len(), 1);
    assert_eq!(rein(&bib, &[&a]).schon_vorhanden, 1);
}

#[test]
fn auf_derselben_festplatte_wird_verknuepft_statt_kopiert() {
    let u = umgebung();
    let datei = schreiben(&u.quelle, "a.jpg", &jpeg(20, 20, 70));
    let original = fs::read(&datei).unwrap();
    rein(&u.bib, &[&datei]);
    let in_bib = &fotos_in_bibliothek(&u.wurzel)[0];

    // Beweis für die Verknüpfung: beide Namen zeigen auf denselben Inhalt.
    // (Genau das ist der bekannte Nachteil: wird das Original direkt bearbeitet, ändert sich die Fotothek mit.)
    fs::OpenOptions::new().append(true).open(&datei).unwrap().write_all(b"x").unwrap();
    assert_eq!(fs::read(in_bib).unwrap().len(), original.len() + 1, "keine Verknüpfung angelegt");
}

#[test]
fn original_loeschen_laesst_das_foto_in_der_fotothek() {
    let u = umgebung();
    let daten = jpeg(20, 20, 71);
    let datei = schreiben(&u.quelle, "a.jpg", &daten);
    rein(&u.bib, &[&datei]);
    fs::remove_file(&datei).unwrap();
    let in_bib = &fotos_in_bibliothek(&u.wurzel)[0];
    assert_eq!(fs::read(in_bib).unwrap(), daten);
}

#[test]
fn ohne_verknuepfen_wird_echt_kopiert() {
    // So verhält es sich auch bei USB-Stick, Speicherkarte oder anderer Festplatte.
    let u = umgebung();
    u.bib.verknuepfen_setzen(false);
    let daten = jpeg(20, 20, 72);
    let datei = schreiben(&u.quelle, "a.jpg", &daten);
    rein(&u.bib, &[&datei]);
    fs::OpenOptions::new().append(true).open(&datei).unwrap().write_all(b"x").unwrap();
    assert_eq!(fs::read(&fotos_in_bibliothek(&u.wurzel)[0]).unwrap(), daten, "Kopie hängt am Original");
}

#[test]
fn alte_verknuepfung_im_unfertig_ordner_beschaedigt_nie_das_original() {
    // Gefährlicher Fall: Ein Rest im .unfertig-Ordner ist eine Verknüpfung zum Original.
    // Ein anschließendes Kopieren darf NICHT durch diese Verknüpfung hindurch das Original überschreiben.
    let u = umgebung();
    u.bib.verknuepfen_setzen(false);
    let daten = jpeg(20, 20, 73);
    let datei = schreiben(&u.quelle, "a.jpg", &daten);
    let (sha, _) = sha256_datei(&datei).unwrap();
    let unfertig = u.bib.unfertig_ordner();
    fs::create_dir_all(&unfertig).unwrap();
    fs::hard_link(&datei, unfertig.join(format!("{sha}.tmp"))).unwrap();

    assert_eq!(rein(&u.bib, &[&datei]).hinzugefuegt, 1);
    assert_eq!(fs::read(&datei).unwrap(), daten, "Original wurde verändert!");
}

#[test]
fn fortschritt_wird_gemeldet() {
    let u = umgebung();
    for i in 0..5 {
        schreiben(&u.quelle, &format!("f{i}.jpg"), &jpeg(10, 10, 60 + i));
    }
    let mut meldungen = Vec::new();
    let mut neu = 0;
    hinzufuegen(&u.bib, std::slice::from_ref(&u.quelle), |p, e, g| meldungen.push((p, e, g)), || neu += 1);
    assert_eq!(neu, 5);
    assert_eq!(meldungen.last().map(|m| (m.1, m.2)), Some((5, 5)));
}
