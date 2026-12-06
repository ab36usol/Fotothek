//! Tests für den Kalender: Fotos je Aufnahmetag, Titelbild, Papierkorb, Fotos eines Tages.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use fotothek_lib::sortierung::Sortierung;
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

fn foto(u: &Umgebung, name: &str, saat: u8, datum: &str) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, datum));
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

#[test]
fn tage_mit_anzahl_und_titelbild() {
    let u = umgebung();
    let frueh = foto(&u, "a.jpg", 1, "2024:07:06 08:00:00");
    let spaet = foto(&u, "b.jpg", 2, "2024:07:06 19:30:00");
    let mittag = foto(&u, "c.jpg", 3, "2024:07:06 12:00:00");
    let anderer = foto(&u, "d.jpg", 4, "2023:12:24 18:00:00");

    let k = u.bib.kalender().unwrap();
    let tage: Vec<(&str, i64, i64)> = k.iter().map(|t| (t.tag.as_str(), t.anzahl, t.foto)).collect();
    // Ältester Tag zuerst; Titelbild = frühestes Foto des Tages
    assert_eq!(tage, vec![("2023-12-24", 1, anderer), ("2024-07-06", 3, frueh)]);

    // Ein Herz-Foto wird zum Titelbild
    u.bib.favorit_setzen(&[spaet], true).unwrap();
    assert_eq!(u.bib.kalender().unwrap()[1].foto, spaet);

    // Fotos im Papierkorb zählen nicht; ein leerer Tag verschwindet
    u.bib.in_papierkorb(&[anderer, spaet]).unwrap();
    let k = u.bib.kalender().unwrap();
    assert_eq!(k.len(), 1);
    assert_eq!((k[0].anzahl, k[0].foto), (2, frueh));
    let _ = mittag;
}

#[test]
fn fotos_eines_tages_in_zeitfolge() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2024:07:06 19:00:00");
    let b = foto(&u, "b.jpg", 2, "2024:07:06 07:00:00");
    foto(&u, "c.jpg", 3, "2024:07:07 07:00:00");
    foto(&u, "d.jpg", 4, "2024:06:06 07:00:00");
    let abfrage = Abfrage { tag: Some("2024-07-06".into()), sortiert_nach: Sortierung::Datum, umgekehrt: false, ..Default::default() };
    let ids: Vec<i64> = u.bib.fotos_abfragen(&abfrage).unwrap().into_iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![b, a]);
    // Tag ohne Fotos
    let abfrage = Abfrage { tag: Some("2020-01-01".into()), ..Default::default() };
    assert!(u.bib.fotos_abfragen(&abfrage).unwrap().is_empty());
}
