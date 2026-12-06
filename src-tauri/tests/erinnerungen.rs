//! Tests für Erinnerungen: „Heute vor X Jahren“, Jahresrückblick und Beschreibung (auch in der Suche).

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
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
    let quelle = ordner.path().join("fotos");
    std::fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.path().join("Fotothek")).unwrap();
    Umgebung { _ordner: ordner, quelle, bib }
}

fn suche(u: &Umgebung, text: &str) -> Vec<i64> {
    u.bib.fotos_abfragen(&Abfrage { text: text.into(), ..Default::default() }).unwrap().iter().map(|f| f.id).collect()
}

fn foto(u: &Umgebung, name: &str, saat: u8, datum: &str) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, datum));
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

#[test]
fn heute_vor_jahren_findet_den_kalendertag_frueherer_jahre() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2019:07:14 10:00:00");
    let b = foto(&u, "b.jpg", 2, "2019:07:14 18:00:00");
    let c = foto(&u, "c.jpg", 3, "2022:07:14 09:00:00");
    let _anderer_tag = foto(&u, "d.jpg", 4, "2022:07:15 09:00:00");
    let _dieses_jahr = foto(&u, "e.jpg", 5, "2026:07:14 09:00:00");
    let papierkorb = foto(&u, "f.jpg", 6, "2020:07:14 09:00:00");
    u.bib.in_papierkorb(&[papierkorb]).unwrap();
    u.bib.favorit_setzen(&[b], true).unwrap();

    let tage = u.bib.heute_vor_jahren("07-14", 2026).unwrap();
    assert_eq!(tage.iter().map(|t| t.jahr).collect::<Vec<_>>(), vec![2022, 2019]);
    assert_eq!(tage[0].fotos.iter().map(|f| f.id).collect::<Vec<_>>(), vec![c]);
    assert_eq!(tage[1].tag, "2019-07-14");
    assert_eq!(tage[1].anzahl, 2);
    // Vorschau: Favorit zuerst; Diashow: zeitlich
    assert_eq!(tage[1].fotos.iter().map(|f| f.id).collect::<Vec<_>>(), vec![b, a]);
    assert_eq!(tage[1].alle.iter().map(|f| f.id).collect::<Vec<_>>(), vec![a, b]);

    assert!(u.bib.heute_vor_jahren("12-24", 2026).unwrap().is_empty());
    assert!(u.bib.heute_vor_jahren("7-14", 2026).is_err());
}

#[test]
fn jahresrueckblick_waehlt_favoriten_und_je_tag_ein_foto() {
    let u = umgebung();
    let a1 = foto(&u, "a1.jpg", 1, "2023:03:01 10:00:00");
    let a2 = foto(&u, "a2.jpg", 2, "2023:03:01 11:00:00");
    let _a3 = foto(&u, "a3.jpg", 3, "2023:03:01 12:00:00");
    let b1 = foto(&u, "b1.jpg", 4, "2023:08:20 10:00:00");
    let _anderes_jahr = foto(&u, "c.jpg", 5, "2024:01:01 10:00:00");
    u.bib.favorit_setzen(&[a1], true).unwrap();
    let ids: Vec<i64> = u.bib.jahresrueckblick(2023).unwrap().iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![a1, b1]);
    u.bib.favorit_setzen(&[a1], false).unwrap();
    let ids: Vec<i64> = u.bib.jahresrueckblick(2023).unwrap().iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![a2, b1]);
    assert!(u.bib.jahresrueckblick(1990).unwrap().is_empty());
}

#[test]
fn beschreibung_setzen_rueckgaengig_und_suchen() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2023:03:01 10:00:00");
    let _b = foto(&u, "b.jpg", 2, "2023:03:02 10:00:00");
    assert_eq!(u.bib.foto_details(a).unwrap().beschreibung, None);

    let vorher = u.bib.beschreibung_setzen(a, "  Omas 80. Geburtstag im Garten  ").unwrap();
    assert_eq!(vorher, None);
    assert_eq!(u.bib.foto_details(a).unwrap().beschreibung.as_deref(), Some("Omas 80. Geburtstag im Garten"));

    // Gefunden über die Suche (auch ohne Großschreibung)
    let treffer = suche(&u, "geburtstag");
    assert_eq!(treffer, vec![a]);

    // Ändern liefert die vorherige; leer = keine Beschreibung
    let vorher = u.bib.beschreibung_setzen(a, "Garten").unwrap();
    assert_eq!(vorher.as_deref(), Some("Omas 80. Geburtstag im Garten"));
    u.bib.beschreibung_setzen(a, "   ").unwrap();
    assert_eq!(u.bib.foto_details(a).unwrap().beschreibung, None);
    assert!(suche(&u, "garten").is_empty());
}
