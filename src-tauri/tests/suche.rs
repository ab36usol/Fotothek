//! Tests für Etappe 3: Favoriten, Schlagwörter (auch automatische), Suche, Filter und Sortierung von „Alle Fotos“.
//! Nichts davon verändert ein Foto.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::fehler::Fehler;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use fotothek_lib::metadaten;
use fotothek_lib::sortierung::Sortierung;
use fotothek_lib::suche::{Abfrage, AlleSortierung, Brennweite};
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
    let quelle = ordner.path().join("karte");
    std::fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.path().join("Fotothek")).unwrap();
    Umgebung { _ordner: ordner, quelle, bib }
}

fn hinzu(u: &Umgebung, name: &str, daten: &[u8]) -> i64 {
    let p = schreiben(&u.quelle, name, daten);
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1, "{name} wurde nicht hinzugefügt");
    ids[0]
}

/// Einfaches Foto mit Aufnahmedatum „JJJJ:MM:TT hh:mm:ss“.
fn foto(u: &Umgebung, name: &str, saat: u8, datum: &str) -> i64 {
    hinzu(u, name, &jpeg_mit_exif(24, 16, saat, 1, datum))
}

struct Kamera {
    hersteller: &'static str,
    modell: &'static str,
    objektiv: &'static str,
    mm: u32,
    mm_kb: u16,
}

const CANON: Kamera = Kamera { hersteller: "Canon", modell: "Canon EOS R6", objektiv: "RF24-105mm F4 L IS USM", mm: 50, mm_kb: 50 };
const NIKON: Kamera = Kamera { hersteller: "NIKON CORPORATION", modell: "NIKON Z 6", objektiv: "NIKKOR Z 100-400mm", mm: 300, mm_kb: 300 };
/// Handy: kleine echte Brennweite, auf Kleinbild umgerechnet Weitwinkel
const HANDY: Kamera = Kamera { hersteller: "Google", modell: "Pixel 7", objektiv: "", mm: 7, mm_kb: 24 };

fn xmp(sterne: u8, stichwoerter: &[&str], titel: &str) -> String {
    let liste: String = stichwoerter.iter().map(|s| format!("<rdf:li>{s}</rdf:li>")).collect();
    format!(
        r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description xmp:Rating="{sterne}"><dc:subject><rdf:Bag>{liste}</rdf:Bag></dc:subject><dc:title><rdf:Alt><rdf:li xml:lang="x-default">{titel}</rdf:li></rdf:Alt></dc:title></rdf:Description></rdf:RDF></x:xmpmeta>"#
    )
}

fn kamera_foto(u: &Umgebung, name: &str, saat: u8, k: &Kamera, datum: &'static str, xmp: Option<&str>) -> i64 {
    let mut exif = vec![(0x9003, W::A(datum)), (0x920A, W::R(vec![(k.mm, 1)])), (0xA405, W::S(k.mm_kb))];
    if !k.objektiv.is_empty() {
        exif.push((0xA434, W::A(k.objektiv)));
    }
    let tiff = exif_bauen(vec![(0x010F, W::A(k.hersteller)), (0x0110, W::A(k.modell))], exif, vec![]);
    hinzu(u, name, &jpeg_mit_metadaten(40, 30, saat, &tiff, xmp))
}

fn ids(u: &Umgebung, a: &Abfrage) -> Vec<i64> {
    u.bib.fotos_abfragen(a).unwrap().into_iter().map(|f| f.id).collect()
}

fn suche(u: &Umgebung, text: &str) -> Vec<i64> {
    ids(u, &Abfrage { text: text.into(), ..Default::default() })
}

fn namen_der_schlagwoerter(u: &Umgebung) -> Vec<(String, i64)> {
    u.bib.schlagwoerter().unwrap().into_iter().map(|s| (s.name, s.anzahl)).collect()
}

#[test]
fn favoriten_setzen_und_filtern() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2024:01:01 10:00:00");
    let b = foto(&u, "b.jpg", 2, "2024:01:02 10:00:00");
    let c = foto(&u, "c.jpg", 3, "2024:01:03 10:00:00");

    assert_eq!(u.bib.favorit_setzen(&[a, c, c], true).unwrap(), 2);
    // Schon Favorit: nichts ändert sich
    assert_eq!(u.bib.favorit_setzen(&[a], true).unwrap(), 0);

    let alle = u.bib.alle_fotos().unwrap();
    let fav: Vec<i64> = alle.iter().filter(|f| f.fav).map(|f| f.id).collect();
    assert_eq!(fav, vec![c, a]);
    assert!(u.bib.foto_details(a).unwrap().favorit);
    assert!(!u.bib.foto_details(b).unwrap().favorit);

    assert_eq!(ids(&u, &Abfrage { nur_favoriten: true, ..Default::default() }), vec![c, a]);
    assert_eq!(u.bib.filter_auswahl().unwrap().favoriten, 2);

    assert_eq!(u.bib.favorit_setzen(&[a], false).unwrap(), 1);
    assert_eq!(ids(&u, &Abfrage { nur_favoriten: true, ..Default::default() }), vec![c]);
}

#[test]
fn schlagwoerter_vergeben_entfernen_und_rueckgaengig() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2024:01:01 10:00:00");
    let b = foto(&u, "b.jpg", 2, "2024:01:02 10:00:00");
    let c = foto(&u, "c.jpg", 3, "2024:01:03 10:00:00");

    let (strand, neu) = u.bib.schlagwort_vergeben(&[a, b], "  Strand ").unwrap();
    assert_eq!(neu, 2);
    // Gleiches Wort anders geschrieben = dasselbe Schlagwort; schon vorhandene zählen nicht doppelt
    let (nochmal, neu) = u.bib.schlagwort_vergeben(&[a, b, c], "STRAND").unwrap();
    assert_eq!((nochmal, neu), (strand, 1));
    let (aepfel, _) = u.bib.schlagwort_vergeben(&[a], "Äpfel").unwrap();
    assert_eq!(u.bib.schlagwort_vergeben(&[b], "äpfel").unwrap().0, aepfel);
    assert!(matches!(u.bib.schlagwort_vergeben(&[a], "   "), Err(Fehler::NameLeer)));

    assert_eq!(namen_der_schlagwoerter(&u), vec![("Äpfel".to_string(), 2), ("Strand".to_string(), 3)]);
    let von_a: Vec<String> = u.bib.schlagwoerter_von_foto(a).unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(von_a, vec!["Äpfel", "Strand"]);
    assert_eq!(u.bib.foto_details(a).unwrap().schlagwoerter.len(), 2);
    let auswahl: Vec<(String, i64)> =
        u.bib.schlagwoerter_der_fotos(&[a, c]).unwrap().into_iter().map(|s| (s.name, s.anzahl)).collect();
    assert_eq!(auswahl, vec![("Äpfel".to_string(), 1), ("Strand".to_string(), 2)]);

    // Filter nach Schlagwort
    assert_eq!(ids(&u, &Abfrage { schlagwort: Some(aepfel), ..Default::default() }), vec![b, a]);

    // Entfernen von zwei Fotos – und wieder zurück
    let weg = u.bib.schlagwort_entfernen(&[a, c], strand).unwrap();
    assert_eq!(weg.len(), 2);
    assert_eq!(namen_der_schlagwoerter(&u)[1], ("Strand".to_string(), 1));
    u.bib.schlagwort_eintraege_zurueck(&weg).unwrap();
    assert_eq!(namen_der_schlagwoerter(&u)[1], ("Strand".to_string(), 3));

    // Schlagwort ganz löschen – und wieder zurück (unter demselben Namen)
    let weg = u.bib.schlagwort_loeschen(strand).unwrap();
    assert_eq!(weg.eintraege.len(), 3);
    assert_eq!(namen_der_schlagwoerter(&u), vec![("Äpfel".to_string(), 2)]);
    u.bib.schlagwort_wiederherstellen(&weg).unwrap();
    assert_eq!(namen_der_schlagwoerter(&u), vec![("Äpfel".to_string(), 2), ("Strand".to_string(), 3)]);

    // Letztes Foto entfernt → Schlagwort verschwindet aus den Vorschlägen
    let (einmal, _) = u.bib.schlagwort_vergeben(&[c], "Einmalig").unwrap();
    u.bib.schlagwort_entfernen(&[c], einmal).unwrap();
    assert!(!namen_der_schlagwoerter(&u).iter().any(|(n, _)| n == "Einmalig"));

    // Fotos bleiben alle da
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 3);
}

#[test]
fn schlagwort_umbenennen_und_zusammenfuehren() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2024:01:01 10:00:00");
    let b = foto(&u, "b.jpg", 2, "2024:01:02 10:00:00");
    let c = foto(&u, "c.jpg", 3, "2024:01:03 10:00:00");
    let (straende, _) = u.bib.schlagwort_vergeben(&[a, b], "Strände").unwrap();
    let (strand, _) = u.bib.schlagwort_vergeben(&[b, c], "Strand").unwrap();

    // Nur anders schreiben
    assert_eq!(u.bib.schlagwort_umbenennen(strand, "STRAND").unwrap(), strand);
    // Zusammenführen
    assert_eq!(u.bib.schlagwort_umbenennen(straende, "strand").unwrap(), strand);
    assert_eq!(namen_der_schlagwoerter(&u), vec![("strand".to_string(), 3)]);
    assert!(matches!(u.bib.schlagwort_umbenennen(strand, " "), Err(Fehler::NameLeer)));
    assert!(matches!(u.bib.schlagwort_umbenennen(9999, "X"), Err(Fehler::NichtGefunden)));
}

#[test]
fn automatische_schlagwoerter_aus_den_stichwoertern() {
    let u = umgebung();
    let x = xmp(5, &["Alpen", "Sonnenaufgang"], "Morgen");
    let f = kamera_foto(&u, "berg.jpg", 1, &CANON, "2023:08:15 06:12:30", Some(&x));
    let k = u.bib.schlagwoerter_von_foto(f).unwrap();
    let liste: Vec<(String, bool)> = k.iter().map(|s| (s.name.clone(), s.automatisch)).collect();
    assert_eq!(liste, vec![("Alpen".to_string(), true), ("Sonnenaufgang".to_string(), true)]);
    assert!(u.bib.schlagwoerter().unwrap().iter().all(|s| s.automatisch));

    // Nutzer entfernt „Alpen“ – beim erneuten Lesen der Kameradaten kommt es nicht wieder
    let alpen = k[0].id;
    u.bib.schlagwort_entfernen(&[f], alpen).unwrap();
    u.bib.db().execute("UPDATE foto_kameradaten SET version = 1", []).unwrap();
    assert_eq!(metadaten::nachtragen(&u.bib), 1);
    let namen: Vec<String> = u.bib.schlagwoerter_von_foto(f).unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(namen, vec!["Sonnenaufgang"]);

    // Vergibt der Nutzer es selbst, ist es ein eigenes (nicht mehr automatisch)
    u.bib.schlagwort_vergeben(&[f], "alpen").unwrap();
    let k = u.bib.schlagwoerter_von_foto(f).unwrap();
    assert_eq!((k[0].name.as_str(), k[0].automatisch), ("alpen", false));

    // Umbenanntes automatisches Schlagwort kommt unter altem Namen nicht wieder
    let sonne = k[1].id;
    u.bib.schlagwort_umbenennen(sonne, "Morgensonne").unwrap();
    u.bib.db().execute("UPDATE foto_kameradaten SET version = 1", []).unwrap();
    assert_eq!(metadaten::nachtragen(&u.bib), 1);
    let namen: Vec<String> = u.bib.schlagwoerter_von_foto(f).unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(namen, vec!["alpen", "Morgensonne"]);
}

#[test]
fn stichwoerter_vorhandener_fotos_werden_einmalig_nachgetragen() {
    let o = tempfile::tempdir().unwrap();
    let wurzel = o.path().join("Fotothek");
    let quelle = o.path().join("karte");
    let f;
    {
        let u = Umgebung { _ordner: tempfile::tempdir().unwrap(), quelle: quelle.clone(), bib: Bibliothek::oeffnen(&wurzel).unwrap() };
        std::fs::create_dir_all(&quelle).unwrap();
        f = kamera_foto(&u, "berg.jpg", 1, &CANON, "2023:08:15 06:12:30", Some(&xmp(3, &["Alpen"], "")));
        // So, als wäre das Foto vor dieser Programmversion hinzugefügt worden
        let db = u.bib.db();
        db.execute("DELETE FROM foto_schlagwoerter", []).unwrap();
        db.execute("DELETE FROM schlagwoerter", []).unwrap();
        db.execute("DELETE FROM einstellungen WHERE schluessel = 'automatische_schlagwoerter'", []).unwrap();
    }
    let bib = Bibliothek::oeffnen(&wurzel).unwrap();
    let namen: Vec<String> = bib.schlagwoerter_von_foto(f).unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(namen, vec!["Alpen"]);
}

/// Kleine Bibliothek für die Suche:
/// a: Juli 2024, im Album „Urlaub Italien › Lucca“
/// b: Juli 2024, Schlagwort „Strand“, Favorit
/// c: Juli 2023
/// d: Januar 2024, Dateiname „Geburtstag_Oma.jpg“
/// e: Canon, 5 Sterne, Stichwörter Alpen; f: Nikon 300 mm; g: Handy
struct Beispiel {
    u: Umgebung,
    a: i64,
    b: i64,
    c: i64,
    d: i64,
    e: i64,
    f: i64,
    g: i64,
}

fn beispiel() -> Beispiel {
    let u = umgebung();
    let a = foto(&u, "IMG_0001.jpg", 1, "2024:07:03 10:00:00");
    let b = foto(&u, "IMG_0002.jpg", 2, "2024:07:10 10:00:00");
    let c = foto(&u, "IMG_0003.jpg", 3, "2023:07:01 10:00:00");
    let d = foto(&u, "Geburtstag_Oma.jpg", 4, "2024:01:05 10:00:00");
    let e = kamera_foto(&u, "e.jpg", 5, &CANON, "2022:03:01 10:00:00", Some(&xmp(5, &["Alpen"], "Gipfelglück")));
    let f = kamera_foto(&u, "f.jpg", 6, &NIKON, "2022:03:02 10:00:00", Some(&xmp(3, &[], "")));
    let g = kamera_foto(&u, "g.jpg", 7, &HANDY, "2022:03:03 10:00:00", None);
    let italien = u.bib.album_anlegen("Urlaub Italien").unwrap();
    let lucca = u.bib.album_anlegen_in(Some(italien), "Lucca").unwrap();
    u.bib.zu_alben_hinzufuegen(&[lucca], &[a]).unwrap();
    u.bib.schlagwort_vergeben(&[b], "Strand").unwrap();
    u.bib.favorit_setzen(&[b], true).unwrap();
    Beispiel { u, a, b, c, d, e, f, g }
}

#[test]
fn suche_nach_monat_jahr_album_schlagwort_und_kamera() {
    let Beispiel { u, a, b, c, d, e, f, g } = beispiel();

    assert_eq!(suche(&u, ""), vec![b, a, d, c, g, f, e]);
    assert_eq!(suche(&u, "Juli 2024"), vec![b, a]);
    assert_eq!(suche(&u, "2024"), vec![b, a, d]);
    assert_eq!(suche(&u, "juli"), vec![b, a, c]);
    assert_eq!(suche(&u, "Jan. 2024"), vec![d]);
    // Album – auch der Name des übergeordneten Albums findet Fotos aus dem Unteralbum
    assert_eq!(suche(&u, "lucca"), vec![a]);
    assert_eq!(suche(&u, "Italien"), vec![a]);
    assert_eq!(suche(&u, "italien juli"), vec![a]);
    assert!(suche(&u, "italien 2023").is_empty());
    // Schlagwörter (auch automatische), Dateiname, Titel
    assert_eq!(suche(&u, "STRAND"), vec![b]);
    assert_eq!(suche(&u, "alpen"), vec![e]);
    assert_eq!(suche(&u, "oma"), vec![d]);
    assert_eq!(suche(&u, "gipfelgluck"), vec![e]);
    // Kamera und Objektiv
    assert_eq!(suche(&u, "canon"), vec![e]);
    assert_eq!(suche(&u, "nikon"), vec![f]);
    assert_eq!(suche(&u, "rf24"), vec![e]);
    assert_eq!(suche(&u, "pixel"), vec![g]);
    assert!(suche(&u, "gibtsnicht").is_empty());

    // Gelöschte Fotos (Papierkorb) werden nicht gefunden
    u.bib.db().execute("UPDATE fotos SET im_papierkorb_seit = '2026-12-03 10:00:00' WHERE id = ?1", [b]).unwrap();
    assert_eq!(suche(&u, "Juli 2024"), vec![a]);
    assert!(suche(&u, "strand").is_empty());
}

#[test]
fn filter_kamera_objektiv_sterne_brennweite() {
    let Beispiel { u, b, e, f, g, .. } = beispiel();

    let auswahl = u.bib.filter_auswahl().unwrap();
    let kameras: Vec<(&str, i64)> = auswahl.kameras.iter().map(|k| (k.name.as_str(), k.anzahl)).collect();
    assert_eq!(kameras, vec![("Canon EOS R6", 1), ("Google Pixel 7", 1), ("NIKON Z 6", 1)]);
    let objektive: Vec<&str> = auswahl.objektive.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(objektive, vec!["NIKKOR Z 100-400mm", "RF24-105mm F4 L IS USM"]);
    assert_eq!(auswahl.sterne, [0, 2, 2, 2, 1, 1]);
    let bereiche: Vec<(Brennweite, i64)> = auswahl.brennweiten.iter().map(|b| (b.bereich, b.anzahl)).collect();
    assert_eq!(bereiche, vec![(Brennweite::Weitwinkel, 1), (Brennweite::Normal, 1), (Brennweite::Supertele, 1)]);
    assert_eq!(auswahl.favoriten, 1);

    let q = |a: Abfrage| ids(&u, &a);
    assert_eq!(q(Abfrage { kamera: Some("Canon EOS R6".into()), ..Default::default() }), vec![e]);
    assert_eq!(q(Abfrage { objektiv: Some("NIKKOR Z 100-400mm".into()), ..Default::default() }), vec![f]);
    assert_eq!(q(Abfrage { sterne_min: Some(3), ..Default::default() }), vec![f, e]);
    assert_eq!(q(Abfrage { sterne_min: Some(4), ..Default::default() }), vec![e]);
    // Handy: echte Brennweite 7 mm, aber auf Kleinbild 24 mm → Weitwinkel
    assert_eq!(q(Abfrage { brennweite: Some(Brennweite::Weitwinkel), ..Default::default() }), vec![g]);
    assert_eq!(q(Abfrage { brennweite: Some(Brennweite::Supertele), ..Default::default() }), vec![f]);
    assert!(q(Abfrage { brennweite: Some(Brennweite::Tele), ..Default::default() }).is_empty());
    // Mehrere Filter zusammen
    assert!(q(Abfrage { kamera: Some("Canon EOS R6".into()), sterne_min: Some(5), text: "2023".into(), ..Default::default() }).is_empty());
    assert_eq!(q(Abfrage { nur_favoriten: true, text: "juli".into(), ..Default::default() }), vec![b]);
}

#[test]
fn sortierung_von_alle_fotos() {
    let Beispiel { u, a, b, c, d, e, f, g } = beispiel();

    // Standard: neueste zuerst
    assert_eq!(u.bib.alle_sortierung().unwrap(), AlleSortierung { nach: Sortierung::Datum, umgekehrt: true });
    let neu = AlleSortierung { nach: Sortierung::Name, umgekehrt: false };
    u.bib.alle_sortierung_setzen(neu).unwrap();
    assert_eq!(u.bib.alle_sortierung().unwrap(), neu);
    // „Eigene Reihenfolge“ gibt es bei „Alle Fotos“ nicht → Standard
    u.bib.alle_sortierung_setzen(AlleSortierung { nach: Sortierung::Eigene, umgekehrt: false }).unwrap();
    assert_eq!(u.bib.alle_sortierung().unwrap(), AlleSortierung::default());

    let sortiert = |nach, umgekehrt| ids(&u, &Abfrage { sortiert_nach: nach, umgekehrt, ..Default::default() });
    assert_eq!(sortiert(Sortierung::Datum, false), vec![e, f, g, c, d, a, b]);
    assert_eq!(sortiert(Sortierung::Name, false), vec![e, f, g, d, a, b, c]);
    // Sterne: beste zuerst, ohne Sterne ans Ende
    assert_eq!(&sortiert(Sortierung::Bewertung, false)[..2], &[e, f]);
    // Brennweite kurz → lang: Handy (7 mm) vor Canon (50 mm) vor Nikon (300 mm)
    assert_eq!(&sortiert(Sortierung::Brennweite, false)[..3], &[g, e, f]);
}
