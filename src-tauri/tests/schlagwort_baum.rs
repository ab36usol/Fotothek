//! Tests für Ober- und Unter-Schlagwörter („Tiere“ → „Hund“, „Katze“) und die erweiterten Filter:
//! mehrere Schlagwörter (mindestens eines / alle), Schlagwörter ausschließen, Alben ausschließen.
//! Nichts davon verändert ein Foto.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::fehler::Fehler;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use fotothek_lib::schlagwoerter::Schlagwort;
use fotothek_lib::suche::Abfrage;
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

/// Foto mit Aufnahmedatum am Tag `tag` (je größer, desto neuer).
fn foto(u: &Umgebung, name: &str, tag: u8) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, tag, 1, &format!("2024:03:{tag:02} 10:00:00")));
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

fn ids(u: &Umgebung, a: &Abfrage) -> Vec<i64> {
    let mut v: Vec<i64> = u.bib.fotos_abfragen(a).unwrap().into_iter().map(|f| f.id).collect();
    v.sort();
    v
}

fn sortiert(mut v: Vec<i64>) -> Vec<i64> {
    v.sort();
    v
}

fn wort(u: &Umgebung, name: &str) -> Schlagwort {
    u.bib.schlagwoerter().unwrap().into_iter().find(|s| s.name == name).unwrap_or_else(|| panic!("{name} fehlt"))
}

fn gibt_es(u: &Umgebung, name: &str) -> bool {
    u.bib.schlagwoerter().unwrap().iter().any(|s| s.name == name)
}

/// Tiere › Hund, Tiere › Katze, Tiere › Vögel › Amsel; dazu „Urlaub“ lose.
struct Beispiel {
    u: Umgebung,
    tiere: i64,
    hund: i64,
    katze: i64,
    voegel: i64,
    amsel: i64,
    urlaub: i64,
    /// Fotos: nur Hund, Hund+Katze, Amsel, Urlaub, ohne alles
    f_hund: i64,
    f_hund_katze: i64,
    f_amsel: i64,
    f_urlaub: i64,
    f_nichts: i64,
}

fn beispiel() -> Beispiel {
    let u = umgebung();
    let f_hund = foto(&u, "hund.jpg", 1);
    let f_hund_katze = foto(&u, "hund-katze.jpg", 2);
    let f_amsel = foto(&u, "amsel.jpg", 3);
    let f_urlaub = foto(&u, "urlaub.jpg", 4);
    let f_nichts = foto(&u, "nichts.jpg", 5);
    let tiere = u.bib.schlagwort_anlegen("Tiere", None).unwrap();
    let voegel = u.bib.schlagwort_anlegen("Vögel", Some(tiere)).unwrap();
    let (hund, _) = u.bib.schlagwort_vergeben(&[f_hund, f_hund_katze], "Hund").unwrap();
    let (katze, _) = u.bib.schlagwort_vergeben(&[f_hund_katze], "Katze").unwrap();
    let (amsel, _) = u.bib.schlagwort_vergeben(&[f_amsel], "Amsel").unwrap();
    let (urlaub, _) = u.bib.schlagwort_vergeben(&[f_urlaub, f_hund], "Urlaub").unwrap();
    u.bib.schlagwort_verschieben(hund, Some(tiere)).unwrap();
    u.bib.schlagwort_verschieben(katze, Some(tiere)).unwrap();
    u.bib.schlagwort_verschieben(amsel, Some(voegel)).unwrap();
    Beispiel { u, tiere, hund, katze, voegel, amsel, urlaub, f_hund, f_hund_katze, f_amsel, f_urlaub, f_nichts }
}

#[test]
fn baum_anlegen_zaehlen_und_verschieben() {
    let b = beispiel();
    let u = &b.u;
    let t = wort(u, "Tiere");
    assert_eq!((t.eltern, t.anzahl, t.gesamt), (None, 0, 3));
    assert_eq!(wort(u, "Vögel").eltern, Some(b.tiere));
    assert_eq!(wort(u, "Vögel").gesamt, 1);
    assert_eq!(wort(u, "Amsel").eltern, Some(b.voegel));
    assert_eq!((wort(u, "Hund").anzahl, wort(u, "Hund").gesamt), (2, 2));
    assert!(!t.automatisch);

    // Namen sind im ganzen Programm eindeutig (auch anders geschrieben)
    assert!(matches!(u.bib.schlagwort_anlegen("hund", None), Err(Fehler::NameVorhanden)));
    assert!(matches!(u.bib.schlagwort_anlegen("  ", None), Err(Fehler::NameLeer)));
    assert!(matches!(u.bib.schlagwort_anlegen("Fisch", Some(9999)), Err(Fehler::NichtGefunden)));

    // Nicht in sich selbst oder darunter verschieben
    assert!(matches!(u.bib.schlagwort_verschieben(b.tiere, Some(b.tiere)), Err(Fehler::ZielUngueltig)));
    assert!(matches!(u.bib.schlagwort_verschieben(b.tiere, Some(b.amsel)), Err(Fehler::ZielUngueltig)));
    // Mit allem darunter woanders hin und wieder nach oben
    u.bib.schlagwort_verschieben(b.voegel, Some(b.urlaub)).unwrap();
    assert_eq!(wort(u, "Urlaub").gesamt, 3);
    assert_eq!(wort(u, "Tiere").gesamt, 2);
    u.bib.schlagwort_verschieben(b.voegel, None).unwrap();
    assert_eq!(wort(u, "Vögel").eltern, None);
}

#[test]
fn schlagwoerter_im_baum_bleiben_auch_ohne_fotos() {
    let b = beispiel();
    let u = &b.u;
    // „Katze“ verliert sein letztes Foto, steht aber im Baum → bleibt
    u.bib.schlagwort_entfernen(&[b.f_hund_katze], b.katze).unwrap();
    assert!(gibt_es(u, "Katze"));
    // Selbst angelegtes leeres Schlagwort bleibt
    u.bib.schlagwort_anlegen("Pflanzen", None).unwrap();
    let (lose, _) = u.bib.schlagwort_vergeben(&[b.f_nichts], "Lose").unwrap();
    u.bib.schlagwort_entfernen(&[b.f_nichts], lose).unwrap();
    assert!(gibt_es(u, "Pflanzen"));
    // Ein loses Schlagwort ohne Fotos verschwindet wie bisher
    assert!(!gibt_es(u, "Lose"));
}

#[test]
fn loeschen_laesst_untere_nach_oben_ruecken_und_rueckgaengig_stellt_alles_her() {
    let b = beispiel();
    let u = &b.u;
    let g = u.bib.schlagwort_loeschen(b.voegel).unwrap();
    assert_eq!(g.kinder, vec![b.amsel]);
    assert!(!gibt_es(u, "Vögel"));
    // Amsel rückt eine Ebene nach oben (unter „Tiere“), das Foto behält es
    assert_eq!(wort(u, "Amsel").eltern, Some(b.tiere));
    assert_eq!(ids(u, &Abfrage { schlagwort: Some(b.tiere), ..Default::default() }), sortiert(vec![b.f_hund, b.f_hund_katze, b.f_amsel]));

    let neu = u.bib.schlagwort_wiederherstellen(&g).unwrap();
    assert_eq!(wort(u, "Vögel").eltern, Some(b.tiere));
    assert_eq!(wort(u, "Amsel").eltern, Some(neu));

    // Löschen ganz oben: Unter-Schlagwörter kommen nach ganz oben
    let g = u.bib.schlagwort_loeschen(b.tiere).unwrap();
    assert_eq!(wort(u, "Hund").eltern, None);
    assert_eq!(wort(u, "Vögel").eltern, None);
    // Wurde ein Unter-Schlagwort inzwischen woanders einsortiert, bleibt es dort
    u.bib.schlagwort_verschieben(b.hund, Some(b.urlaub)).unwrap();
    let tiere = u.bib.schlagwort_wiederherstellen(&g).unwrap();
    assert_eq!(wort(u, "Hund").eltern, Some(b.urlaub));
    assert_eq!(wort(u, "Katze").eltern, Some(tiere));
    // Fotos bleiben immer alle da
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 5);
}

#[test]
fn zusammenfuehren_nimmt_die_unteren_mit() {
    let b = beispiel();
    let u = &b.u;
    // „Vögel“ in „Urlaub“ umbenennen → zusammengeführt; „Amsel“ hängt jetzt unter „Urlaub“
    assert_eq!(u.bib.schlagwort_umbenennen(b.voegel, "urlaub").unwrap(), b.urlaub);
    assert_eq!(wort(u, "Amsel").eltern, Some(b.urlaub));
    // Ober-Schlagwort mit einem eigenen Unter-Schlagwort zusammenführen: kein Kreis
    assert_eq!(u.bib.schlagwort_umbenennen(b.tiere, "Hund").unwrap(), b.hund);
    let hund = wort(u, "Hund");
    assert_eq!(hund.eltern, None);
    assert_eq!(wort(u, "Katze").eltern, None);
    assert_eq!(hund.gesamt, 2);
}

#[test]
fn ansicht_und_suche_umfassen_die_unteren() {
    let b = beispiel();
    let u = &b.u;
    // Ansicht „Tiere“: auch Hund, Katze, Amsel (jedes Foto einmal)
    assert_eq!(ids(u, &Abfrage { schlagwort: Some(b.tiere), ..Default::default() }), sortiert(vec![b.f_hund, b.f_hund_katze, b.f_amsel]));
    assert_eq!(ids(u, &Abfrage { schlagwort: Some(b.voegel), ..Default::default() }), vec![b.f_amsel]);
    // Suchfeld: „Tiere“ findet Fotos mit „Hund“; „Vogel“ findet die Amsel
    assert_eq!(ids(u, &Abfrage { text: "tiere".into(), ..Default::default() }), sortiert(vec![b.f_hund, b.f_hund_katze, b.f_amsel]));
    assert_eq!(ids(u, &Abfrage { text: "Vogel".into(), ..Default::default() }), vec![b.f_amsel]);
}

#[test]
fn filter_mit_mehreren_schlagwoertern() {
    let b = beispiel();
    let u = &b.u;
    // Mindestens eines: Katze oder Urlaub
    let a = Abfrage { schlagwoerter_mit: vec![b.katze, b.urlaub], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_hund_katze, b.f_urlaub, b.f_hund]));
    // Alle: Hund und Urlaub
    let a = Abfrage { schlagwoerter_mit: vec![b.hund, b.urlaub], schlagwoerter_alle: true, ..Default::default() };
    assert_eq!(ids(u, &a), vec![b.f_hund]);
    // Ober-Schlagwort zählt mit allem darunter: „Tiere“ und „Urlaub“ zugleich
    let a = Abfrage { schlagwoerter_mit: vec![b.tiere, b.urlaub], schlagwoerter_alle: true, ..Default::default() };
    assert_eq!(ids(u, &a), vec![b.f_hund]);
}

#[test]
fn filter_ohne_schlagwoerter_und_ohne_alben() {
    let b = beispiel();
    let u = &b.u;
    // Alles außer Tiere (samt Hund, Katze, Vögel, Amsel)
    let a = Abfrage { schlagwoerter_ohne: vec![b.tiere], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_urlaub, b.f_nichts]));
    // Alles außer Katze und Urlaub
    let a = Abfrage { schlagwoerter_ohne: vec![b.katze, b.urlaub], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_amsel, b.f_nichts]));
    // Mit und ohne zusammen: Tiere, aber nicht Katze
    let a = Abfrage { schlagwoerter_mit: vec![b.tiere], schlagwoerter_ohne: vec![b.katze], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_hund, b.f_amsel]));

    // Alben ausblenden – mit Unteralben
    let reise = u.bib.album_anlegen("Reise").unwrap();
    let tag1 = u.bib.album_anlegen_in(Some(reise), "Tag 1").unwrap();
    let arbeit = u.bib.album_anlegen("Arbeit").unwrap();
    u.bib.zu_alben_hinzufuegen(&[tag1], &[b.f_urlaub]).unwrap();
    u.bib.zu_alben_hinzufuegen(&[arbeit], &[b.f_nichts, b.f_amsel]).unwrap();
    let a = Abfrage { alben_ohne: vec![reise], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_hund, b.f_hund_katze, b.f_amsel, b.f_nichts]));
    let a = Abfrage { alben_ohne: vec![reise, arbeit], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_hund, b.f_hund_katze]));
    // Zusammen mit Schlagwort-Filter
    let a = Abfrage { alben_ohne: vec![arbeit], schlagwoerter_mit: vec![b.tiere], ..Default::default() };
    assert_eq!(ids(u, &a), sortiert(vec![b.f_hund, b.f_hund_katze]));
    // Unbekannte Nummern stören nicht
    let a = Abfrage { alben_ohne: vec![9999], schlagwoerter_ohne: vec![9999], ..Default::default() };
    assert_eq!(ids(u, &a).len(), 5);
}

#[test]
fn papierkorb_leeren_laesst_den_baum_stehen() {
    let b = beispiel();
    let u = &b.u;
    u.bib.in_papierkorb(&[b.f_amsel]).unwrap();
    // Amsel hat kein sichtbares Foto mehr, steht aber im Baum
    assert_eq!(wort(u, "Amsel").gesamt, 0);
    u.bib.papierkorb_leeren(None).unwrap();
    assert!(gibt_es(u, "Amsel"));
    assert!(gibt_es(u, "Vögel"));
}
