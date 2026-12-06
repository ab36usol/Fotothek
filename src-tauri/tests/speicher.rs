//! Tests für die Speicherplatz-Übersicht: Summen, Jahre, Herkunftsordner, Papierkorb, Verknüpfungen, Daten.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen;
use fotothek_lib::video::testdatei::mov;
use gemeinsam::*;
use std::fs;
use std::path::PathBuf;

#[test]
fn speicherplatz_wird_nach_bereichen_jahren_und_herkunft_gezaehlt() {
    let t = tempfile::tempdir().unwrap();
    let bib = Bibliothek::oeffnen(&t.path().join("Fotothek")).unwrap();
    let urlaub = t.path().join("Urlaub 2019");
    let handy = t.path().join("Handy");
    fs::create_dir_all(&urlaub).unwrap();
    fs::create_dir_all(&handy).unwrap();
    schreiben(&urlaub, "a.jpg", &jpeg_mit_exif(64, 48, 1, 1, "2019:07:01 10:00:00"));
    schreiben(&urlaub, "b.jpg", &jpeg_mit_exif(64, 48, 2, 1, "2019:07:02 10:00:00"));
    schreiben(&handy, "c.jpg", &jpeg_mit_exif(64, 48, 3, 1, "2024:03:01 10:00:00"));
    schreiben(&handy, "film.mov", &mov(0, 9, &[("com.apple.quicktime.creationdate", "2024-03-02T10:00:00+0100")]));
    hinzufuegen(&bib, &[PathBuf::from(&urlaub), PathBuf::from(&handy)], |_, _, _| {}, || {});
    // Ein Foto in den Papierkorb
    let c = bib.alle_fotos().unwrap().into_iter().find(|f| f.zeit.starts_with("2024-03-01")).unwrap();
    bib.in_papierkorb(&[c.id]).unwrap();

    let s = bib.speicherplatz().unwrap();
    assert_eq!(s.fotos.anzahl, 2);
    assert_eq!(s.videos.anzahl, 1);
    assert_eq!(s.papierkorb.anzahl, 1);
    assert!(s.daten > 0);
    assert_eq!(
        s.gesamt,
        s.fotos.bytes + s.videos.bytes + s.papierkorb.bytes + s.vorschau + s.daten + s.karten + s.sonstiges,
        "alles gezählt"
    );
    // Jahre (ohne Papierkorb), neueste zuerst
    let jahre: Vec<(&str, u64)> = s.nach_jahr.iter().map(|j| (j.name.as_str(), j.anzahl)).collect();
    assert_eq!(jahre, vec![("2024", 1), ("2019", 2)]);
    assert_eq!(s.nach_jahr.iter().map(|j| j.bytes).sum::<u64>(), s.fotos.bytes + s.videos.bytes);
    // Herkunft: größter Ordner zuerst, mit vollem Pfad
    assert_eq!(s.nach_herkunft[0].name, "Urlaub 2019");
    assert_eq!(s.nach_herkunft[0].anzahl, 2);
    assert_eq!(s.nach_herkunft[0].pfad.as_deref(), Some(urlaub.to_string_lossy().as_ref()));
    // Gleiche Festplatte → verknüpft, teilt sich den Platz
    assert_eq!(s.geteilt, s.fotos.bytes + s.videos.bytes + s.papierkorb.bytes);
    // Fotothek-Daten aufgeteilt; die Summe passt zur Datei
    let namen: Vec<&str> = s.daten_teile.iter().map(|d| d.name.as_str()).collect();
    assert!(namen.contains(&"kameradaten") && namen.contains(&"fotoliste"), "{namen:?}");
    assert!(s.daten_teile.iter().map(|d| d.bytes).sum::<u64>() >= s.daten);
    assert!(s.laufwerk.as_ref().is_some_and(|l| l.gesamt >= l.frei && l.gesamt > 0));
}
