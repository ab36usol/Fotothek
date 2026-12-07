//! Tests für den Papierkorb: hineinlegen, überall ausblenden, zurückholen, endgültig leeren –
//! und vor allem: Das Original auf dem Computer bleibt immer unberührt.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use fotothek_lib::suche::Abfrage;
use gemeinsam::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

struct Umgebung {
    _o: TempDir,
    quelle: PathBuf,
    bib: Bibliothek,
}

fn umgebung() -> Umgebung {
    let o = tempfile::tempdir().unwrap();
    let quelle = o.path().join("bilder");
    fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&o.path().join("Fotothek")).unwrap();
    Umgebung { _o: o, quelle, bib }
}

fn foto(u: &Umgebung, name: &str, saat: u8) -> (i64, PathBuf) {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, "2024:07:01 10:00:00"));
    let (_, ids) = hinzufuegen_mit_nummern(&u.bib, std::slice::from_ref(&p), |_, _, _| {}, || {});
    (ids[0], p)
}

fn alle(u: &Umgebung) -> Vec<i64> {
    u.bib.alle_fotos().unwrap().into_iter().map(|f| f.id).collect()
}

fn bibliotheksdatei(u: &Umgebung, id: i64) -> PathBuf {
    let rel: String = u.bib.db().query_row("SELECT datei FROM fotos WHERE id = ?1", [id], |r| r.get(0)).unwrap();
    u.bib.absolut(&rel)
}

#[test]
fn papierkorb_blendet_aus_und_holt_alles_zurueck() {
    let u = umgebung();
    let (a, _) = foto(&u, "a.jpg", 10);
    let (b, _) = foto(&u, "b.jpg", 20);
    let album = u.bib.album_anlegen("Sommer").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[a, b]).unwrap();
    u.bib.schlagwort_vergeben(&[a], "Strand").unwrap();
    u.bib.favorit_setzen(&[a], true).unwrap();

    assert_eq!(u.bib.in_papierkorb(&[a, a]).unwrap(), vec![a]);
    assert!(u.bib.in_papierkorb(&[a]).unwrap().is_empty(), "liegt schon drin");

    // Überall ausgeblendet
    assert_eq!(alle(&u), vec![b]);
    assert_eq!(u.bib.album_fotos(album).unwrap().len(), 1);
    assert_eq!(u.bib.alben().unwrap()[0].anzahl, 1);
    assert!(u.bib.schlagwoerter().unwrap().is_empty());
    assert!(u.bib.fotos_abfragen(&Abfrage { nur_favoriten: true, ..Default::default() }).unwrap().is_empty());
    assert_eq!(u.bib.papierkorb().unwrap().iter().map(|f| f.id).collect::<Vec<_>>(), vec![a]);
    assert_eq!(u.bib.papierkorb_anzahl().unwrap(), 1);

    // Zurückholen: Album, Schlagwort, Herz sind wieder da
    assert_eq!(u.bib.aus_papierkorb(&[a]).unwrap(), 1);
    assert_eq!(u.bib.album_fotos(album).unwrap().len(), 2);
    assert_eq!(u.bib.schlagwoerter().unwrap()[0].anzahl, 1);
    assert!(u.bib.foto_details(a).unwrap().favorit);
    assert_eq!(u.bib.papierkorb_anzahl().unwrap(), 0);
}

#[test]
fn leeren_loescht_endgueltig_aber_nie_das_original() {
    let u = umgebung();
    let (a, original_a) = foto(&u, "a.jpg", 10);
    let (b, original_b) = foto(&u, "b.jpg", 20);
    let inhalt_a = fs::read(&original_a).unwrap();
    let album = u.bib.album_anlegen("Sommer").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[a, b]).unwrap();
    u.bib.album_titelfoto_setzen(album, Some(a)).unwrap();
    u.bib.schlagwort_vergeben(&[a], "Nur bei a").unwrap();
    let datei_a = bibliotheksdatei(&u, a);
    let vorschau_a = {
        let sha: String = u.bib.db().query_row("SELECT sha256 FROM fotos WHERE id = ?1", [a], |r| r.get(0)).unwrap();
        u.bib.vorschau_pfad(&sha)
    };
    fs::create_dir_all(vorschau_a.parent().unwrap()).unwrap();
    fs::write(&vorschau_a, b"vorschau").unwrap();

    u.bib.in_papierkorb(&[a, b]).unwrap();
    // Nur a endgültig löschen
    let e = u.bib.papierkorb_leeren(Some(&[a])).unwrap();
    assert_eq!((e.geloescht, e.fehlgeschlagen), (1, 0));
    assert!(!datei_a.exists(), "Datei in der Bibliothek ist weg");
    assert!(!vorschau_a.exists(), "Vorschau ist weg");
    assert_eq!(fs::read(&original_a).unwrap(), inhalt_a, "Original ist unverändert da");
    assert_eq!(u.bib.papierkorb().unwrap().iter().map(|f| f.id).collect::<Vec<_>>(), vec![b]);
    assert!(u.bib.foto_details(a).is_err());
    assert!(u.bib.schlagwoerter().unwrap().is_empty(), "Schlagwort ohne Fotos verschwindet");
    // Album bleibt, Verweis ist weg, Titelbild zurückgesetzt
    u.bib.aus_papierkorb(&[b]).unwrap();
    let al = &u.bib.alben().unwrap()[0];
    assert_eq!((al.anzahl, al.titelfoto), (1, Some(b)));

    // Alles leeren
    u.bib.in_papierkorb(&[b]).unwrap();
    assert_eq!(u.bib.papierkorb_leeren(None).unwrap().geloescht, 1);
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 0);
    assert!(original_b.exists());
}

#[test]
fn erneut_hinzufuegen_holt_aus_dem_papierkorb() {
    let u = umgebung();
    let (a, original) = foto(&u, "a.jpg", 10);
    u.bib.in_papierkorb(&[a]).unwrap();
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, std::slice::from_ref(&original), |_, _, _| {}, || {});
    assert_eq!((z.schon_vorhanden, z.aus_papierkorb, ids[0]), (1, 1, a));
    assert_eq!(alle(&u), vec![a]);

    // Nach dem endgültigen Löschen wird es ganz normal neu hinzugefügt
    u.bib.in_papierkorb(&[a]).unwrap();
    u.bib.papierkorb_leeren(None).unwrap();
    let (z, _) = hinzufuegen_mit_nummern(&u.bib, &[original], |_, _, _| {}, || {});
    assert_eq!((z.hinzugefuegt, z.aus_papierkorb), (1, 0));
    assert_eq!(u.bib.anzahl_fotos().unwrap(), 1);
}
