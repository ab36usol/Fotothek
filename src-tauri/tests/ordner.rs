//! Tests: ganze Ordner hinzufügen und gleich in Alben einsortieren (Unterordner → Unteralben).

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_dateien;
use fotothek_lib::ordner::{self, OrdnerAlben, OrdnerZiel};
use gemeinsam::*;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Umgebung {
    _o: TempDir,
    quelle: PathBuf,
    bib: Bibliothek,
}

/// quelle/Urlaub Italien/{a, Lucca/{b, c}, Genua/{d, Hafen/e}} und quelle/Ostsee/{f}
fn umgebung() -> Umgebung {
    let o = tempfile::tempdir().unwrap();
    let quelle = o.path().join("stick");
    let dateien = [
        ("Urlaub Italien/a.jpg", 1),
        ("Urlaub Italien/Lucca/b.jpg", 2),
        ("Urlaub Italien/Lucca/c.jpg", 3),
        ("Urlaub Italien/Genua/d.jpg", 4),
        ("Urlaub Italien/Genua/Hafen/e.jpg", 5),
        ("Urlaub Italien/Genua/notiz.txt", 0),
        ("Ostsee/f.jpg", 6),
    ];
    for (name, saat) in dateien {
        let daten = if saat == 0 { b"kein Bild".to_vec() } else { jpeg_mit_exif(24, 16, saat * 30, 1, "2024:07:01 10:00:00") };
        schreiben(&quelle, name, &daten);
    }
    let bib = Bibliothek::oeffnen(&o.path().join("Fotothek")).unwrap();
    Umgebung { _o: o, quelle, bib }
}

fn hinzu(u: &Umgebung, pfade: &[PathBuf], plan: &OrdnerAlben) -> ordner::OrdnerAlbenErgebnis {
    let (_, zuordnung) = hinzufuegen_mit_dateien(&u.bib, pfade, |_, _, _| {}, || {});
    ordner::einsortieren(&u.bib, pfade, &zuordnung, plan).unwrap()
}

/// Alben als „Weg: Anzahl Fotos“, sortiert
fn alben(u: &Umgebung) -> Vec<String> {
    let liste = u.bib.alben().unwrap();
    let name = |id: i64| liste.iter().find(|a| a.id == id).unwrap().name.clone();
    let mut aus: Vec<(Vec<String>, i64)> = liste
        .iter()
        .map(|a| {
            let mut weg = vec![a.name.clone()];
            let mut e = a.eltern;
            while let Some(id) = e {
                weg.insert(0, name(id));
                e = liste.iter().find(|x| x.id == id).unwrap().eltern;
            }
            (weg, a.anzahl)
        })
        .collect();
    aus.sort();
    aus.into_iter().map(|(weg, n)| format!("{}: {}", weg.join(" › "), n)).collect()
}

fn pfad(u: &Umgebung, rel: &str) -> PathBuf {
    u.quelle.join(rel)
}

#[test]
fn ordner_ansehen_zaehlt_fotos_und_unterordner() {
    let u = umgebung();
    let info = ordner::ansehen(&u.bib, &[pfad(&u, "Urlaub Italien"), pfad(&u, "Ostsee/f.jpg")]);
    assert_eq!(info.len(), 1, "einzelne Dateien werden übergangen");
    let i = &info[0];
    assert_eq!(i.name, "Urlaub Italien");
    assert_eq!(i.fotos, 5);
    assert_eq!(i.unterordner, 3); // Lucca, Genua, Genua/Hafen
    assert_eq!(i.beispiele, vec!["Genua", "Lucca"]);
    assert_eq!(ordner::ordner_name(Path::new("E:\\")), "E:");
}

#[test]
fn unterordner_werden_unteralben_und_nichts_doppelt() {
    let u = umgebung();
    let plan = OrdnerAlben { ziel: OrdnerZiel::Neu { name: None }, unteralben: true };
    let e = hinzu(&u, &[pfad(&u, "Urlaub Italien")], &plan);
    assert_eq!((e.alben_neu, e.fotos), (4, 5));
    let erwartet = vec![
        "Urlaub Italien: 1",
        "Urlaub Italien › Genua: 1",
        "Urlaub Italien › Genua › Hafen: 1",
        "Urlaub Italien › Lucca: 2",
    ];
    assert_eq!(alben(&u), erwartet);
    assert_eq!(e.album, u.bib.alben().unwrap().iter().find(|a| a.name == "Urlaub Italien").map(|a| a.id));

    // Gleichen Ordner noch einmal: keine neuen Alben, keine doppelten Fotos
    let e = hinzu(&u, &[pfad(&u, "Urlaub Italien")], &plan);
    assert_eq!(e.alben_neu, 0);
    assert_eq!(alben(&u), erwartet);
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 5);
}

#[test]
fn alles_in_ein_album_mit_eigenem_namen() {
    let u = umgebung();
    let plan = OrdnerAlben { ziel: OrdnerZiel::Neu { name: Some("Italien 2024".into()) }, unteralben: false };
    let e = hinzu(&u, &[pfad(&u, "Urlaub Italien")], &plan);
    assert_eq!((e.alben_neu, e.fotos), (1, 5));
    assert_eq!(alben(&u), vec!["Italien 2024: 5"]);
}

#[test]
fn in_vorhandenes_album_mit_unteralben() {
    let u = umgebung();
    let reisen = u.bib.album_anlegen("Reisen").unwrap();
    let plan = OrdnerAlben { ziel: OrdnerZiel::Vorhanden { album: reisen }, unteralben: true };
    let e = hinzu(&u, &[pfad(&u, "Urlaub Italien")], &plan);
    assert_eq!((e.album, e.alben_neu), (Some(reisen), 3));
    assert_eq!(alben(&u), vec!["Reisen: 1", "Reisen › Genua: 1", "Reisen › Genua › Hafen: 1", "Reisen › Lucca: 2"]);
}

#[test]
fn mehrere_ordner_je_ein_album_einzelne_dateien_ohne_album() {
    let u = umgebung();
    let plan = OrdnerAlben { ziel: OrdnerZiel::Neu { name: Some("wird nicht benutzt".into()) }, unteralben: false };
    let einzeln = schreiben(&u.quelle, "lose.jpg", &jpeg_mit_exif(24, 16, 222, 1, "2024:07:01 10:00:00"));
    let e = hinzu(&u, &[pfad(&u, "Urlaub Italien"), pfad(&u, "Ostsee"), einzeln], &plan);
    assert_eq!((e.alben_neu, e.fotos), (2, 6));
    assert_eq!(alben(&u), vec!["Ostsee: 1", "Urlaub Italien: 5"]);
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 7);
}
