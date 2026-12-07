//! Tests für Alben: anlegen, umbenennen, Fotos hinzufügen/entfernen, Reihenfolge, Titelbild,
//! Löschen mit „Rückgängig“ – und vor allem: Nichts davon löscht oder verändert ein Foto.

mod gemeinsam;

use fotothek_lib::alben::ZuAlbenErgebnis;
use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::fehler::Fehler;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use gemeinsam::*;
use std::fs;
use std::path::PathBuf;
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
    let wurzel = ordner.path().join("Fotothek");
    fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    Umgebung { _ordner: ordner, quelle, wurzel, bib }
}

/// Legt Fotos mit den angegebenen Aufnahmedaten an und gibt ihre Nummern (in derselben Reihenfolge) zurück.
fn fotos(u: &Umgebung, daten: &[&str]) -> Vec<i64> {
    daten
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let p = schreiben(&u.quelle, &format!("bild{i}-{}.jpg", d.replace([':', ' '], "")), &jpeg_mit_exif(24, 16, (i * 37 % 250) as u8 + 1, 1, d));
            let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
            assert_eq!(z.hinzugefuegt + z.schon_vorhanden, 1);
            ids[0]
        })
        .collect()
}

fn ids_im_album(u: &Umgebung, album: i64) -> Vec<i64> {
    u.bib.album_fotos(album).unwrap().into_iter().map(|f| f.id).collect()
}

fn anzahl_fotos(u: &Umgebung) -> i64 {
    u.bib.anzahl_fotos().unwrap()
}

#[test]
fn album_anlegen_und_umbenennen() {
    let u = umgebung();
    let a = u.bib.album_anlegen("  Urlaub   Ostsee ").unwrap();
    let b = u.bib.album_anlegen("Ärger mit dem Rasen").unwrap();
    let alben = u.bib.alben().unwrap();
    assert_eq!(alben.len(), 2);
    assert_eq!(alben[0].name, "Urlaub Ostsee");
    assert_eq!(alben[0].anzahl, 0);
    assert_eq!(alben[0].titelfoto, None);

    // Gleicher Name (auch anders geschrieben groß/klein, mit Umlaut) ist nicht erlaubt
    assert!(matches!(u.bib.album_anlegen("urlaub ostsee"), Err(Fehler::NameVorhanden)));
    assert!(matches!(u.bib.album_anlegen("ÄRGER MIT DEM RASEN"), Err(Fehler::NameVorhanden)));
    assert!(matches!(u.bib.album_anlegen("   "), Err(Fehler::NameLeer)));
    assert!(matches!(u.bib.album_umbenennen(b, "Urlaub Ostsee"), Err(Fehler::NameVorhanden)));

    // Eigenen Namen nur anders schreiben ist erlaubt
    u.bib.album_umbenennen(a, "URLAUB Ostsee").unwrap();
    u.bib.album_umbenennen(b, "Garten").unwrap();
    let namen: Vec<String> = u.bib.alben().unwrap().into_iter().map(|a| a.name).collect();
    assert_eq!(namen, vec!["URLAUB Ostsee", "Garten"]);
}

#[test]
fn neue_fotos_kommen_nach_aufnahmezeit_ans_ende_und_nie_doppelt() {
    let u = umgebung();
    let f = fotos(&u, &["2024:07:03 10:00:00", "2024:07:01 10:00:00", "2024:07:02 10:00:00", "2023:01:01 08:00:00"]);
    let a = u.bib.album_anlegen("Sommer").unwrap();

    let e = u.bib.zu_alben_hinzufuegen(&[a], &[f[0], f[1], f[2]]).unwrap();
    assert_eq!(e, ZuAlbenErgebnis { neu: 3, schon_drin: 0 });
    assert_eq!(ids_im_album(&u, a), vec![f[1], f[2], f[0]], "älteste zuerst");

    // Nochmal dieselben plus ein älteres: nur das neue kommt hinzu – und zwar ans Ende
    let e = u.bib.zu_alben_hinzufuegen(&[a], &[f[2], f[3], f[3], f[0]]).unwrap();
    assert_eq!(e, ZuAlbenErgebnis { neu: 1, schon_drin: 2 });
    assert_eq!(ids_im_album(&u, a), vec![f[1], f[2], f[0], f[3]]);
    assert_eq!(u.bib.alben().unwrap()[0].anzahl, 4);

    // Unbekannte Foto-Nummern werden ignoriert
    let e = u.bib.zu_alben_hinzufuegen(&[a], &[999_999]).unwrap();
    assert_eq!(e, ZuAlbenErgebnis::default());
}

#[test]
fn ein_foto_kann_in_vielen_alben_sein() {
    let u = umgebung();
    let f = fotos(&u, &["2024:05:01 12:00:00", "2024:05:02 12:00:00"]);
    let a = u.bib.album_anlegen("Familie").unwrap();
    let b = u.bib.album_anlegen("Beste Fotos").unwrap();
    let e = u.bib.zu_alben_hinzufuegen(&[a, b], &f).unwrap();
    assert_eq!(e, ZuAlbenErgebnis { neu: 4, schon_drin: 0 });
    assert_eq!(ids_im_album(&u, a), f);
    assert_eq!(ids_im_album(&u, b), f);

    let namen: Vec<String> = u.bib.foto_details(f[0]).unwrap().alben.into_iter().map(|a| a.name).collect();
    assert_eq!(namen, vec!["Beste Fotos", "Familie"], "alphabetisch");
}

#[test]
fn aus_album_entfernen_loescht_nie_ein_foto_und_rueckgaengig_stellt_die_stelle_wieder_her() {
    let u = umgebung();
    let f = fotos(&u, &["2024:01:01 10:00:00", "2024:01:02 10:00:00", "2024:01:03 10:00:00"]);
    let a = u.bib.album_anlegen("Winter").unwrap();
    let b = u.bib.album_anlegen("Auch Winter").unwrap();
    u.bib.zu_alben_hinzufuegen(&[a, b], &f).unwrap();
    let dateien_vorher = dateien_in(&u.wurzel.join("library"));

    let weg = u.bib.aus_album_entfernen(a, &[f[1], 424242]).unwrap();
    assert_eq!(weg.len(), 1);
    assert_eq!(ids_im_album(&u, a), vec![f[0], f[2]]);
    // Foto ist weiter in der Fotothek und im anderen Album, Datei unverändert vorhanden
    assert_eq!(anzahl_fotos(&u), 3);
    assert_eq!(ids_im_album(&u, b), f);
    assert_eq!(dateien_in(&u.wurzel.join("library")), dateien_vorher);

    // Rückgängig: wieder in der Mitte
    u.bib.album_eintraege_zurueck(&weg).unwrap();
    assert_eq!(ids_im_album(&u, a), f);
    // Zweimal Rückgängig schadet nicht
    u.bib.album_eintraege_zurueck(&weg).unwrap();
    assert_eq!(ids_im_album(&u, a), f);
}

#[test]
fn album_loeschen_laesst_alle_fotos_und_kann_rueckgaengig_gemacht_werden() {
    let u = umgebung();
    let f = fotos(&u, &["2022:06:01 09:00:00", "2022:06:02 09:00:00"]);
    let a = u.bib.album_anlegen("Hochzeit").unwrap();
    u.bib.zu_alben_hinzufuegen(&[a], &f).unwrap();

    u.bib.album_loeschen(a).unwrap();
    assert!(u.bib.alben().unwrap().is_empty());
    assert!(matches!(u.bib.album_fotos(a), Err(Fehler::NichtGefunden)));
    assert!(u.bib.foto_details(f[0]).unwrap().alben.is_empty());
    assert_eq!(anzahl_fotos(&u), 2);

    // Name ist wieder frei …
    let neu = u.bib.album_anlegen("Hochzeit").unwrap();
    // … also bekommt das zurückgeholte Album einen Zusatz
    u.bib.album_wiederherstellen(a).unwrap();
    let alben = u.bib.alben().unwrap();
    let zurueck = alben.iter().find(|x| x.id == a).unwrap();
    assert_eq!(zurueck.name, "Hochzeit (2)");
    assert_eq!(zurueck.anzahl, 2);
    assert_eq!(ids_im_album(&u, a), f);
    assert!(alben.iter().any(|x| x.id == neu));
}

#[test]
fn geloeschte_alben_verschwinden_beim_naechsten_start_endgueltig() {
    let u = umgebung();
    let f = fotos(&u, &["2021:03:01 09:00:00"]);
    let a = u.bib.album_anlegen("Weg damit").unwrap();
    let b = u.bib.album_anlegen("Bleibt").unwrap();
    u.bib.zu_alben_hinzufuegen(&[a, b], &f).unwrap();
    u.bib.album_loeschen(a).unwrap();
    let Umgebung { _ordner, wurzel, bib, .. } = u;
    drop(bib);

    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    assert!(matches!(bib.album_wiederherstellen(a), Err(Fehler::NichtGefunden)));
    let alben = bib.alben().unwrap();
    assert_eq!(alben.len(), 1);
    assert_eq!(alben[0].name, "Bleibt");
    assert_eq!(bib.anzahl_fotos().unwrap(), 1, "das Foto ist noch da");
    let verweise: i64 = bib.db().query_row("SELECT COUNT(*) FROM album_fotos", [], |r| r.get(0)).unwrap();
    assert_eq!(verweise, 1, "nur der Verweis des gelöschten Albums ist weg");
}

#[test]
fn reihenfolge_aendern() {
    let u = umgebung();
    let f = fotos(&u, &["2020:01:01 10:00:00", "2020:01:02 10:00:00", "2020:01:03 10:00:00", "2020:01:04 10:00:00"]);
    let a = u.bib.album_anlegen("Reise").unwrap();
    u.bib.zu_alben_hinzufuegen(&[a], &f).unwrap();

    u.bib.album_reihenfolge_setzen(a, &[f[3], f[0], f[2], f[1]]).unwrap();
    assert_eq!(ids_im_album(&u, a), vec![f[3], f[0], f[2], f[1]]);

    // Unvollständige Liste: Fehlende bleiben in alter Reihenfolge dahinter; Unbekanntes und Doppeltes zählt nicht
    u.bib.album_reihenfolge_setzen(a, &[f[1], 777, f[1]]).unwrap();
    assert_eq!(ids_im_album(&u, a), vec![f[1], f[3], f[0], f[2]]);

    // Danach hinzugefügte Fotos kommen ans Ende
    let g = fotos(&u, &["2019:01:01 10:00:00"]);
    u.bib.zu_alben_hinzufuegen(&[a], &g).unwrap();
    assert_eq!(*ids_im_album(&u, a).last().unwrap(), g[0]);
}

#[test]
fn titelbild_waehlen() {
    let u = umgebung();
    let f = fotos(&u, &["2018:08:01 10:00:00", "2018:08:02 10:00:00", "2018:08:03 10:00:00"]);
    let a = u.bib.album_anlegen("Garten").unwrap();
    u.bib.zu_alben_hinzufuegen(&[a], &f[..2]).unwrap();
    let titel = |u: &Umgebung| u.bib.alben().unwrap()[0].titelfoto;

    assert_eq!(titel(&u), Some(f[0]), "ohne Wahl: erstes Foto");
    u.bib.album_titelfoto_setzen(a, Some(f[1])).unwrap();
    assert_eq!(titel(&u), Some(f[1]));

    // Foto außerhalb des Albums geht nicht
    assert!(matches!(u.bib.album_titelfoto_setzen(a, Some(f[2])), Err(Fehler::NichtGefunden)));

    // Titelfoto aus dem Album genommen → wieder das erste
    u.bib.aus_album_entfernen(a, &[f[1]]).unwrap();
    assert_eq!(titel(&u), Some(f[0]));
    u.bib.aus_album_entfernen(a, &[f[0]]).unwrap();
    assert_eq!(titel(&u), None, "leeres Album hat kein Titelbild");
}

#[test]
fn hinzufuegen_liefert_auch_schon_vorhandene_fotos_fuer_das_album() {
    let u = umgebung();
    let p1 = schreiben(&u.quelle, "a.jpg", &jpeg_mit_exif(24, 16, 3, 1, "2017:01:01 10:00:00"));
    let p2 = schreiben(&u.quelle, "b.jpg", &jpeg_mit_exif(24, 16, 4, 1, "2017:01:02 10:00:00"));
    let (_, erst) = hinzufuegen_mit_nummern(&u.bib, std::slice::from_ref(&p1), |_, _, _| {}, || {});
    let (z, alle) = hinzufuegen_mit_nummern(&u.bib, std::slice::from_ref(&u.quelle), |_, _, _| {}, || {});
    assert_eq!((z.hinzugefuegt, z.schon_vorhanden), (1, 1));
    assert_eq!(alle.len(), 2);
    assert!(alle.contains(&erst[0]), "das schon vorhandene Foto ist dabei");
    let _ = p2;
}

// ---------------------------------------------------------------- Sortieren

use fotothek_lib::sortierung::Sortierung;

/// Foto mit Dateiname und Kameradaten (Kamera, Objektiv, Brennweite mm, Blende ×10, ISO, Belichtungszeit 1/x, Sterne).
#[allow(clippy::too_many_arguments)]
fn profi(
    u: &Umgebung,
    datei: &str,
    datum: &'static str,
    kamera: Option<(&'static str, &'static str)>,
    objektiv: &'static str,
    mm: u32,
    blende10: u32,
    iso: u16,
    zeit_nenner: u32,
    sterne: Option<u8>,
    saat: u8,
) -> i64 {
    let mut ifd0 = Vec::new();
    let mut exif = vec![(0x9003, W::A(datum))];
    if let Some((make, model)) = kamera {
        ifd0.push((0x010F, W::A(make)));
        ifd0.push((0x0110, W::A(model)));
        exif.push((0x829A, W::R(vec![(1, zeit_nenner)])));
        exif.push((0x829D, W::R(vec![(blende10, 10)])));
        exif.push((0x8827, W::S(iso)));
        exif.push((0x920A, W::R(vec![(mm, 1)])));
        exif.push((0xA434, W::A(objektiv)));
    }
    let xmp = sterne.map(|s| {
        format!(r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description xmp:Rating="{s}"/></rdf:RDF></x:xmpmeta>"#)
    });
    let tiff = exif_bauen(ifd0, exif, vec![]);
    let p = schreiben(&u.quelle, datei, &jpeg_mit_metadaten(24, 16, saat, &tiff, xmp.as_deref()));
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1, "{datei}");
    ids[0]
}

fn sortiert(u: &Umgebung, album: i64, nach: Sortierung, umgekehrt: bool) -> Vec<i64> {
    u.bib.album_sortierung_setzen(album, nach, umgekehrt).unwrap();
    ids_im_album(u, album)
}

#[test]
fn eigene_reihenfolge_bleibt_beim_sortieren_immer_erhalten() {
    let u = umgebung();
    let a = profi(&u, "IMG_10.jpg", "2024:05:03 10:00:00", None, "", 0, 0, 0, 0, None, 11);
    let b = profi(&u, "IMG_2.jpg", "2024:05:01 10:00:00", None, "", 0, 0, 0, 0, None, 12);
    let c = profi(&u, "Abend.jpg", "2024:05:04 10:00:00", None, "", 0, 0, 0, 0, None, 13);
    let d = profi(&u, "IMG_1.jpg", "2024:05:02 10:00:00", None, "", 0, 0, 0, 0, None, 14);
    let album = u.bib.album_anlegen("Sortiertest").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[a, b, c, d]).unwrap();
    let eigene = vec![c, a, d, b];
    u.bib.album_reihenfolge_setzen(album, &eigene).unwrap();
    assert_eq!(u.bib.alben().unwrap()[0].sortiert_nach, Sortierung::Eigene, "neue Alben: eigene Reihenfolge");

    assert_eq!(sortiert(&u, album, Sortierung::Datum, false), vec![b, d, a, c]);
    assert_eq!(sortiert(&u, album, Sortierung::Datum, true), vec![c, a, d, b]);
    assert_eq!(sortiert(&u, album, Sortierung::Name, false), vec![c, d, b, a], "Abend, IMG_1, IMG_2, IMG_10");
    assert_eq!(sortiert(&u, album, Sortierung::Name, true), vec![a, b, d, c]);

    // Die Wahl wird gespeichert …
    let alben = u.bib.alben().unwrap();
    assert_eq!((alben[0].sortiert_nach, alben[0].umgekehrt), (Sortierung::Name, true));
    // … und auch nach einem Neustart
    let Umgebung { _ordner, wurzel, bib, quelle } = u;
    drop(bib);
    let u = Umgebung { _ordner, bib: Bibliothek::oeffnen(&wurzel).unwrap(), wurzel, quelle };
    assert_eq!(ids_im_album(&u, album), vec![a, b, d, c]);

    // Zurück zur eigenen Reihenfolge: genau wie vorher
    assert_eq!(sortiert(&u, album, Sortierung::Eigene, false), eigene);
    // „umgekehrt“ hat bei der eigenen Reihenfolge keine Wirkung und wird nicht gespeichert
    assert_eq!(sortiert(&u, album, Sortierung::Eigene, true), eigene);
    assert!(!u.bib.alben().unwrap()[0].umgekehrt);
}

#[test]
fn sortieren_nach_kameradaten_fotos_ohne_angaben_stehen_am_ende() {
    let u = umgebung();
    let canon = profi(&u, "c.jpg", "2024:01:01 10:00:00", Some(("Canon", "Canon EOS R6")), "RF24-105mm", 105, 40, 400, 250, Some(3), 21);
    let nikon = profi(&u, "n.jpg", "2024:01:02 10:00:00", Some(("NIKON CORPORATION", "NIKON Z 6_2")), "NIKKOR Z 70-200mm", 200, 28, 3200, 1000, Some(5), 22);
    let fuji = profi(&u, "f.jpg", "2024:01:03 10:00:00", Some(("FUJIFILM", "X-T5")), "XF35mmF1.4", 35, 14, 125, 60, None, 23);
    let ohne = profi(&u, "o.jpg", "2024:01:04 10:00:00", None, "", 0, 0, 0, 0, None, 24);
    let album = u.bib.album_anlegen("Kameras").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[ohne, fuji, nikon, canon]).unwrap();

    // Kamera A → Z: Canon, FUJIFILM X-T5, NIKON; ohne Kameradaten ans Ende – auch umgekehrt
    assert_eq!(sortiert(&u, album, Sortierung::Kamera, false), vec![canon, fuji, nikon, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Kamera, true), vec![nikon, fuji, canon, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Objektiv, false), vec![nikon, canon, fuji, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Brennweite, false), vec![fuji, canon, nikon, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Brennweite, true), vec![nikon, canon, fuji, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Blende, false), vec![fuji, nikon, canon, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Iso, false), vec![fuji, canon, nikon, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Belichtungszeit, false), vec![nikon, canon, fuji, ohne]);
    // Sterne: beste zuerst, ohne Bewertung (nach Datum) dahinter
    assert_eq!(sortiert(&u, album, Sortierung::Bewertung, false), vec![nikon, canon, fuji, ohne]);
    assert_eq!(sortiert(&u, album, Sortierung::Bewertung, true), vec![canon, nikon, fuji, ohne]);
}

#[test]
fn sortieren_nach_zeitpunkt_des_hinzufuegens() {
    let u = umgebung();
    let f = fotos(&u, &["2010:01:01 10:00:00", "2011:01:01 10:00:00", "2012:01:01 10:00:00"]);
    let album = u.bib.album_anlegen("Reihenfolge des Einsammelns").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[f[2]]).unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[f[0], f[1]]).unwrap();
    assert_eq!(sortiert(&u, album, Sortierung::Hinzugefuegt, false), vec![f[2], f[0], f[1]]);
    assert_eq!(sortiert(&u, album, Sortierung::Hinzugefuegt, true), vec![f[1], f[0], f[2]]);
}

// ---------------------------------------------------------------- Unteralben

/// „Urlaub Italien“ mit „Lucca“ (darin „Altstadt“) und „Genua“.
struct Italien {
    italien: i64,
    lucca: i64,
    altstadt: i64,
    genua: i64,
}

fn italien(u: &Umgebung) -> Italien {
    let italien = u.bib.album_anlegen("Urlaub Italien").unwrap();
    let lucca = u.bib.album_anlegen_in(Some(italien), "Lucca").unwrap();
    let altstadt = u.bib.album_anlegen_in(Some(lucca), "Altstadt").unwrap();
    let genua = u.bib.album_anlegen_in(Some(italien), "Genua").unwrap();
    Italien { italien, lucca, altstadt, genua }
}

fn album(u: &Umgebung, id: i64) -> fotothek_lib::alben::Album {
    u.bib.alben().unwrap().into_iter().find(|a| a.id == id).expect("Album fehlt")
}

#[test]
fn unteralben_namen_muessen_nur_nebeneinander_eindeutig_sein() {
    let u = umgebung();
    let it = italien(&u);
    let spanien = u.bib.album_anlegen("Urlaub Spanien").unwrap();
    // „Strand“ darf es in Italien und in Spanien geben – aber nicht zweimal in Italien
    let strand_it = u.bib.album_anlegen_in(Some(it.italien), "Strand").unwrap();
    u.bib.album_anlegen_in(Some(spanien), "Strand").unwrap();
    assert!(matches!(u.bib.album_anlegen_in(Some(it.italien), "STRAND"), Err(Fehler::NameVorhanden)));
    assert!(matches!(u.bib.album_umbenennen(it.genua, "strand"), Err(Fehler::NameVorhanden)));
    u.bib.album_umbenennen(it.genua, "Lucca").map(|_| ()).unwrap_err();
    // Ganz oben gibt es noch kein „Lucca“
    u.bib.album_anlegen("Lucca").unwrap();
    assert!(matches!(u.bib.album_anlegen_in(Some(424242), "Gibt es nicht"), Err(Fehler::NichtGefunden)));

    assert_eq!(album(&u, it.lucca).eltern, Some(it.italien));
    assert_eq!(album(&u, it.altstadt).eltern, Some(it.lucca));
    assert_eq!(album(&u, strand_it).eltern, Some(it.italien));
    assert_eq!(album(&u, it.italien).eltern, None);
}

#[test]
fn album_zeigt_auf_wunsch_auch_die_fotos_der_unteralben_jedes_nur_einmal() {
    let u = umgebung();
    let f = fotos(&u, &["2023:05:01 10:00:00", "2023:05:02 10:00:00", "2023:05:03 10:00:00", "2023:05:04 10:00:00", "2023:05:05 10:00:00"]);
    let it = italien(&u);
    u.bib.zu_alben_hinzufuegen(&[it.italien], &[f[0], f[1]]).unwrap();
    u.bib.zu_alben_hinzufuegen(&[it.lucca], &[f[2], f[1]]).unwrap(); // f1 ist auch direkt in Italien
    u.bib.zu_alben_hinzufuegen(&[it.altstadt], &[f[4]]).unwrap();
    u.bib.zu_alben_hinzufuegen(&[it.genua], &[f[3]]).unwrap();
    u.bib.album_reihenfolge_setzen(it.italien, &[f[1], f[0]]).unwrap();

    // Standard: nur die Fotos direkt im Album
    assert_eq!(ids_im_album(&u, it.italien), vec![f[1], f[0]]);
    let a = album(&u, it.italien);
    assert!(!a.unteralben_zeigen);
    assert_eq!(a.anzahl, 2);
    assert_eq!(a.anzahl_gesamt, 5, "alle Fotos aus Italien und den Unteralben, jedes einmal");
    assert_eq!(album(&u, it.lucca).anzahl_gesamt, 3);

    // Mit Unteralben: erst die eigenen, dann Genua, dann Lucca (mit Altstadt) – f1 nur einmal
    u.bib.album_unteralben_zeigen(it.italien, true).unwrap();
    assert!(album(&u, it.italien).unteralben_zeigen);
    assert_eq!(ids_im_album(&u, it.italien), vec![f[1], f[0], f[3], f[2], f[4]]);
    u.bib.album_sortierung_setzen(it.italien, fotothek_lib::sortierung::Sortierung::Datum, false).unwrap();
    assert_eq!(ids_im_album(&u, it.italien), f);

    // Nichts wurde doppelt gespeichert
    assert_eq!(anzahl_fotos(&u), 5);
    let dateien = fs::read_dir(u.wurzel.join("library").join("2023").join("05")).unwrap().count();
    assert_eq!(dateien, 5);

    // Wieder aus: nur die eigenen
    u.bib.album_unteralben_zeigen(it.italien, false).unwrap();
    u.bib.album_sortierung_setzen(it.italien, fotothek_lib::sortierung::Sortierung::Eigene, false).unwrap();
    assert_eq!(ids_im_album(&u, it.italien), vec![f[1], f[0]]);
}

#[test]
fn album_mit_unteralben_loeschen_und_rueckgaengig() {
    let u = umgebung();
    let f = fotos(&u, &["2022:08:01 10:00:00", "2022:08:02 10:00:00"]);
    let it = italien(&u);
    u.bib.zu_alben_hinzufuegen(&[it.lucca], &f).unwrap();
    u.bib.zu_alben_hinzufuegen(&[it.altstadt], &[f[0]]).unwrap();

    // Genua vorher einzeln gelöscht – kommt beim Rückgängig von Italien nicht mit zurück
    u.bib.album_loeschen(it.genua).unwrap();
    u.bib.album_loeschen(it.italien).unwrap();
    assert!(u.bib.alben().unwrap().is_empty(), "Unteralben sind mit verschwunden");
    assert!(matches!(u.bib.album_fotos(it.lucca), Err(Fehler::NichtGefunden)));

    u.bib.album_wiederherstellen(it.italien).unwrap();
    let mut ids: Vec<i64> = u.bib.alben().unwrap().iter().map(|a| a.id).collect();
    ids.sort();
    assert_eq!(ids, vec![it.italien, it.lucca, it.altstadt]);
    assert_eq!(album(&u, it.altstadt).eltern, Some(it.lucca));
    assert_eq!(ids_im_album(&u, it.lucca), f);

    // Löschen und Neustart: endgültig weg, die Fotos bleiben
    u.bib.album_loeschen(it.italien).unwrap();
    let Umgebung { _ordner, wurzel, bib, .. } = u;
    drop(bib);
    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    assert!(bib.alben().unwrap().is_empty());
    assert_eq!(bib.anzahl_fotos().unwrap(), 2);
    let verweise: i64 = bib.db().query_row("SELECT COUNT(*) FROM album_fotos", [], |r| r.get(0)).unwrap();
    assert_eq!(verweise, 0);
}

#[test]
fn unteralbum_wiederherstellen_wenn_das_obere_album_weg_ist() {
    let u = umgebung();
    let it = italien(&u);
    u.bib.album_loeschen(it.genua).unwrap();
    u.bib.album_loeschen(it.italien).unwrap();
    // Genua zurückholen, obwohl Italien gelöscht ist → Genua kommt nach ganz oben
    u.bib.album_wiederherstellen(it.genua).unwrap();
    let alben = u.bib.alben().unwrap();
    assert_eq!(alben.len(), 1);
    assert_eq!(alben[0].id, it.genua);
    assert_eq!(alben[0].eltern, None);
}

#[test]
fn alben_verschieben() {
    let u = umgebung();
    let it = italien(&u);
    // Genua nach ganz oben, dann wieder zurück
    u.bib.album_verschieben(it.genua, None).unwrap();
    assert_eq!(album(&u, it.genua).eltern, None);
    u.bib.album_verschieben(it.genua, Some(it.italien)).unwrap();
    assert_eq!(album(&u, it.genua).eltern, Some(it.italien));
    // Altstadt (mit allem) nach Genua
    u.bib.album_verschieben(it.altstadt, Some(it.genua)).unwrap();
    assert_eq!(album(&u, it.altstadt).eltern, Some(it.genua));

    // Nicht in sich selbst oder in die eigenen Unteralben
    assert!(matches!(u.bib.album_verschieben(it.italien, Some(it.italien)), Err(Fehler::ZielUngueltig)));
    assert!(matches!(u.bib.album_verschieben(it.italien, Some(it.altstadt)), Err(Fehler::ZielUngueltig)));
    assert!(matches!(u.bib.album_verschieben(it.italien, Some(424242)), Err(Fehler::NichtGefunden)));

    // Namensgleichheit am Ziel
    let lucca_oben = u.bib.album_anlegen("Lucca").unwrap();
    assert!(matches!(u.bib.album_verschieben(lucca_oben, Some(it.italien)), Err(Fehler::NameVorhanden)));
    assert_eq!(album(&u, lucca_oben).eltern, None, "bei einem Fehler bleibt alles, wie es war");
}

#[test]
fn aus_album_und_unteralben_entfernen_mit_rueckgaengig() {
    let u = umgebung();
    let f = fotos(&u, &["2020:01:01 10:00:00", "2020:01:02 10:00:00", "2020:01:03 10:00:00"]);
    let it = italien(&u);
    u.bib.zu_alben_hinzufuegen(&[it.italien], &f).unwrap();
    u.bib.zu_alben_hinzufuegen(&[it.lucca], &[f[2], f[1]]).unwrap();
    u.bib.zu_alben_hinzufuegen(&[it.genua], &[f[0]]).unwrap();

    // Nur aus Italien: Lucca behält f1
    let weg = u.bib.aus_album_entfernen(it.italien, &[f[1]]).unwrap();
    assert_eq!(weg.len(), 1);
    assert_eq!(ids_im_album(&u, it.lucca), vec![f[1], f[2]]);
    u.bib.album_eintraege_zurueck(&weg).unwrap();

    // Aus Italien und allen Unteralben
    let weg = u.bib.aus_album_und_unteralben_entfernen(it.italien, &[f[1], f[0]]).unwrap();
    assert_eq!(weg.len(), 4);
    assert_eq!(ids_im_album(&u, it.italien), vec![f[2]]);
    assert_eq!(ids_im_album(&u, it.lucca), vec![f[2]]);
    assert!(ids_im_album(&u, it.genua).is_empty());
    assert_eq!(anzahl_fotos(&u), 3, "kein Foto gelöscht");

    // Rückgängig: alles wieder an seiner Stelle
    u.bib.album_eintraege_zurueck(&weg).unwrap();
    assert_eq!(ids_im_album(&u, it.italien), f);
    assert_eq!(ids_im_album(&u, it.lucca), vec![f[1], f[2]]);
    assert_eq!(ids_im_album(&u, it.genua), vec![f[0]]);
}

#[test]
fn titelbild_und_wege_bei_unteralben() {
    let u = umgebung();
    let f = fotos(&u, &["2019:06:01 10:00:00", "2019:06:02 10:00:00"]);
    let it = italien(&u);
    u.bib.zu_alben_hinzufuegen(&[it.altstadt], &[f[0]]).unwrap();
    u.bib.zu_alben_hinzufuegen(&[it.genua], &[f[1]]).unwrap();

    // Italien und Lucca haben keine eigenen Fotos → Titelbild aus dem ersten Unteralbum mit Fotos
    assert_eq!(album(&u, it.italien).titelfoto, Some(f[1]), "Genua kommt vor Lucca");
    assert_eq!(album(&u, it.lucca).titelfoto, Some(f[0]));

    // Titelbild für Italien selbst wählen – aus einem Unteralbum
    u.bib.album_titelfoto_setzen(it.italien, Some(f[0])).unwrap();
    assert_eq!(album(&u, it.italien).titelfoto, Some(f[0]));
    // Ein Foto, das nirgends im Album steckt, geht nicht
    let fremd = fotos(&u, &["2019:07:01 10:00:00"]);
    assert!(matches!(u.bib.album_titelfoto_setzen(it.genua, Some(fremd[0])), Err(Fehler::NichtGefunden)));

    // „In den Alben“ zeigt den ganzen Weg
    let d = u.bib.foto_details(f[0]).unwrap();
    let namen: Vec<String> = d.alben.into_iter().map(|a| a.name).collect();
    assert_eq!(namen, vec!["Urlaub Italien › Lucca › Altstadt"]);
}
