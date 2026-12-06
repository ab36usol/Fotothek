//! Tests für Videos: Erkennen, Ablage, Datum/Ort/Länge, Duplikate, Live-Foto-Filme werden ausgelassen.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen;
use fotothek_lib::metadaten;
use fotothek_lib::video::testdatei::mov;
use gemeinsam::*;
use std::fs;
use std::path::PathBuf;

const MUENCHEN: &[(&str, &str)] = &[
    ("com.apple.quicktime.creationdate", "2019-07-24T11:25:40+0300"),
    ("com.apple.quicktime.location.ISO6709", "+48.1374+011.5755+519.000/"),
    ("com.apple.quicktime.make", "Apple"),
    ("com.apple.quicktime.model", "iPhone 12"),
];

#[test]
fn video_wird_mit_datum_ort_und_laenge_aufgenommen() {
    let t = tempfile::tempdir().unwrap();
    let quelle = t.path().join("iphone");
    fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&t.path().join("Fotothek")).unwrap();

    let video = schreiben(&quelle, "IMG_0001.MOV", &mov(90, 12, MUENCHEN));
    // Dasselbe Video noch einmal unter anderem Namen
    fs::copy(&video, quelle.join("Kopie.mov")).unwrap();
    // Kurzer Film eines Live-Fotos
    let mut live = MUENCHEN.to_vec();
    live.push(("com.apple.quicktime.content.identifier", "1F2E3D4C-0000"));
    schreiben(&quelle, "IMG_0002.MOV", &mov(0, 3, &live));
    // Ein Foto daneben
    schreiben(&quelle, "IMG_0003.JPG", &jpeg(40, 30, 7));
    // Datei mit Video-Endung, aber kaputt
    schreiben(&quelle, "kaputt.mp4", b"kein Video");
    let original = fs::read(&video).unwrap();

    let z = hinzufuegen(&bib, &[PathBuf::from(&quelle)], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 2, "{z:?}");
    assert_eq!(z.schon_vorhanden, 1, "{z:?}");
    assert_eq!(z.live_fotos, 1, "{z:?}");
    assert_eq!(z.beschaedigt, 1, "{z:?}");
    assert_eq!(fs::read(&video).unwrap(), original, "Original unverändert");

    let alle = bib.alle_fotos().unwrap();
    assert_eq!(alle.len(), 2);
    let v = alle.iter().find(|f| f.dauer.is_some()).expect("Video in der Liste");
    assert_eq!(v.dauer, Some(12_000));
    assert_eq!(v.zeit, "2019-07-24T11:25:40");
    assert!(alle.iter().any(|f| f.dauer.is_none()), "Foto ohne Länge");

    let d = bib.foto_details(v.id).unwrap();
    assert_eq!((d.breite, d.hoehe), (1080, 1920), "hochkant gedreht");
    assert_eq!(d.endung, "mov");
    assert!(d.zeit_aus_aufnahme);
    assert_eq!(d.dauer, Some(12_000));
    let k = d.kamera.unwrap();
    assert_eq!(k.modell.as_deref(), Some("iPhone 12"));
    assert_eq!(k.gps_breite, Some(48.1374));
    assert_eq!(k.zeitzone.as_deref(), Some("+03:00"));

    // Abgelegt nach Aufnahmedatum, Ausrichtung = Drehung (für das Vorschaubild)
    let f = bib.foto_datei(v.id).unwrap();
    assert!(f.format.ist_video());
    assert_eq!(f.ausrichtung, 6);
    let rel = f.datei.strip_prefix(bib.wurzel()).unwrap().to_string_lossy().replace('\\', "/");
    assert!(rel.starts_with("library/2019/07/") && rel.ends_with(".mov"), "{rel}");

    // Ort wird wie bei Fotos bestimmt
    bib.orte_nachtragen().unwrap();
    assert!(bib.lage_von_foto(v.id).unwrap().is_some());

    // Erneutes Auslesen der Kameradaten (z. B. nach einer neueren Version) behält die Video-Angaben
    let g = metadaten::lesen(&f.datei);
    assert_eq!(g.kamera.gps_laenge, Some(11.5755));
    assert_eq!(g.aufnahme.unwrap().to_string(), "2019-07-24 11:25:40");
}

#[test]
fn video_ohne_bilddaten_bekommt_keine_vorschau_aber_bleibt() {
    let t = tempfile::tempdir().unwrap();
    let bib = Bibliothek::oeffnen(&t.path().join("Fotothek")).unwrap();
    let video = schreiben(t.path(), "film.mov", &mov(0, 5, &[]));
    let z = hinzufuegen(&bib, &[video], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    let f = bib.foto_datei(bib.alle_fotos().unwrap()[0].id).unwrap();
    // Kein Bild im Mini-Video → Vorschau „nicht möglich“, das Video selbst bleibt in der Fotothek
    let ziel = bib.vorschau_pfad(&f.sha256);
    assert!(fotothek_lib::vorschau::erzeugen(&f.datei, f.format, f.ausrichtung, &ziel).is_err());
    assert_eq!(bib.anzahl_fotos().unwrap(), 1);
}

#[test]
fn videos_werden_unveraendert_weitergegeben_ort_nur_auf_wunsch() {
    use fotothek_lib::weitergeben::Weitergabe;
    let t = tempfile::tempdir().unwrap();
    let bib = Bibliothek::oeffnen(&t.path().join("Fotothek")).unwrap();
    let video = schreiben(t.path(), "IMG_0001.MOV", &mov(0, 12, MUENCHEN));
    let original = fs::read(&video).unwrap();
    hinzufuegen(&bib, std::slice::from_ref(&video), |_, _, _| {}, || {});
    let id = bib.alle_fotos().unwrap()[0].id;
    let ziel = t.path().join("Stick");
    fs::create_dir_all(&ziel).unwrap();

    let ohne = bib.weitergeben(&[id], &ziel, Weitergabe { groesse: 640, mit_ort: false }, |_, _| {}).unwrap();
    assert_eq!((ohne.fertig, ohne.fehlgeschlagen), (1, 0));
    let kopie = ohne.ordner.join("2019-07-24 11-25-40.mov");
    let v = fotothek_lib::video::lesen(&kopie).unwrap();
    assert!(v.lage.is_none(), "kein Ort");
    assert_eq!(v.dauer_ms, 12_000, "nicht verkleinert, sonst gleich");
    assert_eq!(fs::metadata(&kopie).unwrap().len(), original.len() as u64);

    let mit = bib.weitergeben(&[id], &ziel, Weitergabe { groesse: 0, mit_ort: true }, |_, _| {}).unwrap();
    let kopie = mit.ordner.join("2019-07-24 11-25-40.mov");
    assert_eq!(fs::read(&kopie).unwrap(), original, "mit Ort: genaue Kopie");

    // Original und Bibliothek unverändert
    assert_eq!(fs::read(&video).unwrap(), original);
    assert_eq!(fs::read(bib.foto_datei(id).unwrap().datei).unwrap(), original);
}

#[test]
fn videos_ohne_vorschaubild_werden_beim_start_neu_versucht() {
    let t = tempfile::tempdir().unwrap();
    let bib = Bibliothek::oeffnen(&t.path().join("Fotothek")).unwrap();
    let video = schreiben(t.path(), "film.mov", &mov(0, 5, &[]));
    let foto = schreiben(t.path(), "bild.jpg", &jpeg(40, 30, 3));
    hinzufuegen(&bib, &[video, foto], |_, _, _| {}, || {});
    let ids: Vec<(i64, u8)> = bib.alle_fotos().unwrap().iter().map(|f| (f.id, 2)).collect();
    bib.vorschau_status_setzen(&ids).unwrap();
    // Nur das Video wird noch einmal versucht (das Foto bleibt „nicht möglich“)
    assert_eq!(bib.video_vorschauen_neu_versuchen().unwrap(), 1);
    let offen: Vec<_> = bib.alle_fotos().unwrap().into_iter().filter(|f| f.v == 0).collect();
    assert_eq!(offen.len(), 1);
    assert!(offen[0].dauer.is_some());
}
