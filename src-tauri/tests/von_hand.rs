//! Tests für Datum und Ort von Hand: setzen, ursprünglichen Stand wiederherstellen, „Rückgängig“,
//! Ort von Hand vor dem Ort der Kamera, Ortssuche und Vorschläge vom selben Tag. Die Fotodatei bleibt unverändert.

mod gemeinsam;

use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::hinzufuegen::{hinzufuegen_mit_nummern, sha256_datei};
use fotothek_lib::orte::Verzeichnis;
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

/// Foto mit Aufnahmedatum „JJJJ:MM:TT HH:MM:SS“
fn foto(u: &Umgebung, name: &str, saat: u8, datum: &str) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, datum));
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

fn gps(u: &Umgebung, id: i64, breite: f64, laenge: f64) {
    u.bib
        .db()
        .execute("UPDATE foto_kameradaten SET gps_breite = ?2, gps_laenge = ?3 WHERE foto_id = ?1", rusqlite::params![id, breite, laenge])
        .unwrap();
    u.bib.orte_nachtragen().unwrap();
}

fn zeit(u: &Umgebung, id: i64) -> String {
    u.bib.foto_details(id).unwrap().zeit
}

fn ortsname(u: &Umgebung, id: i64) -> Option<String> {
    u.bib.ort_von_foto(id).unwrap().and_then(|o| o.ort)
}

fn datei_fingerabdruck(u: &Umgebung, id: i64) -> String {
    sha256_datei(&u.bib.foto_datei(id).unwrap().datei).unwrap().0
}

#[test]
fn datum_aendern_und_wiederherstellen() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2003:01:01 00:00:00");
    let b = foto(&u, "b.jpg", 2, "2003:01:01 14:30:15");
    let vorher_a = datei_fingerabdruck(&u, a);

    // Ohne Uhrzeit: jedes Foto behält seine eigene
    let vorher = u.bib.datum_setzen(&[a, b], "1998-08-14", None).unwrap();
    assert_eq!(vorher.len(), 2);
    assert_eq!(zeit(&u, a), "1998-08-14T00:00:00");
    assert_eq!(zeit(&u, b), "1998-08-14T14:30:15");
    let d = u.bib.foto_details(b).unwrap();
    assert_eq!(d.zeit_vorher.as_deref(), Some("2003-01-01T14:30:15"));

    // Zweites Ändern merkt sich weiterhin das allererste Datum
    u.bib.datum_setzen(&[b], "1998-08-15", Some("10:05")).unwrap();
    assert_eq!(zeit(&u, b), "1998-08-15T10:05:00");
    assert_eq!(u.bib.foto_details(b).unwrap().zeit_vorher.as_deref(), Some("2003-01-01T14:30:15"));

    // Sortierung (neueste zuerst) folgt dem neuen Datum
    let c = foto(&u, "c.jpg", 3, "2000:05:05 12:00:00");
    let reihe: Vec<i64> = u.bib.alle_fotos().unwrap().iter().map(|f| f.id).collect();
    assert_eq!(reihe, vec![c, b, a]);

    // Ursprüngliches Datum wiederherstellen
    let zurueck = u.bib.datum_zuruecksetzen(&[a, b, c]).unwrap();
    assert_eq!(zurueck.len(), 2, "c war nie geändert");
    assert_eq!(zeit(&u, a), "2003-01-01T00:00:00");
    assert_eq!(zeit(&u, b), "2003-01-01T14:30:15");
    assert_eq!(u.bib.foto_details(b).unwrap().zeit_vorher, None);

    // „Rückgängig“ des Wiederherstellens → wieder das Datum von Hand
    u.bib.daten_wiederherstellen(&zurueck).unwrap();
    assert_eq!(zeit(&u, b), "1998-08-15T10:05:00");
    assert_eq!(u.bib.foto_details(b).unwrap().zeit_vorher.as_deref(), Some("2003-01-01T14:30:15"));

    // Wieder auf genau das ursprüngliche Datum gesetzt → gilt als nicht mehr geändert
    u.bib.datum_setzen(&[a], "2004-01-01", None).unwrap();
    u.bib.datum_setzen(&[a], "2003-01-01", None).unwrap();
    assert_eq!(u.bib.foto_details(a).unwrap().zeit_vorher, None);
    u.bib.datum_zuruecksetzen(&[b]).unwrap();

    // Unsinn wird abgelehnt, nichts geändert
    assert!(u.bib.datum_setzen(&[a], "2024-02-30", None).is_err());
    assert!(u.bib.datum_setzen(&[a], "gestern", None).is_err());
    assert_eq!(zeit(&u, a), "2003-01-01T00:00:00");

    // Die Fotodatei selbst bleibt unverändert
    assert_eq!(datei_fingerabdruck(&u, a), vorher_a);
}

#[test]
fn datum_rueckgaengig_stellt_genau_den_alten_stand_her() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2010:03:04 05:06:07");
    let vorher = u.bib.datum_setzen(&[a], "2011-01-01", Some("08:00")).unwrap();
    u.bib.daten_wiederherstellen(&vorher).unwrap();
    let d = u.bib.foto_details(a).unwrap();
    assert_eq!(d.zeit, "2010-03-04T05:06:07");
    assert_eq!(d.zeit_vorher, None);
}

#[test]
fn ort_von_hand_gilt_vor_der_kamera() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1, "2024:07:06 08:00:00");
    let b = foto(&u, "b.jpg", 2, "2024:07:06 09:00:00");
    let vorher_a = datei_fingerabdruck(&u, a);
    gps(&u, b, 48.1374, 11.5755); // München

    // Ohne Ort → Ort von Hand (Lucca)
    let vorher = u.bib.ort_setzen(&[a, b], 43.8457, 10.5068).unwrap();
    assert_eq!(vorher.len(), 2);
    assert!(vorher.iter().all(|v| v.lage.is_none()));
    assert_eq!(ortsname(&u, a).as_deref(), Some("Lucca"));
    assert_eq!(ortsname(&u, b).as_deref(), Some("Lucca"), "von Hand gilt vor der Kamera");
    let d = u.bib.foto_details(a).unwrap();
    assert!(d.ort_von_hand);
    assert_eq!(d.lage, Some((43.8457, 10.5068)));
    assert_eq!(u.bib.karte().unwrap().fotos.len(), 2);

    // Entfernen → b hat wieder München, a keinen Ort
    let weg = u.bib.ort_von_hand_entfernen(&[a, b]).unwrap();
    assert_eq!(weg.len(), 2);
    assert_eq!(ortsname(&u, a), None);
    assert_eq!(ortsname(&u, b).as_deref(), Some("München"));
    assert!(!u.bib.foto_details(b).unwrap().ort_von_hand);

    // Rückgängig → wieder Lucca
    u.bib.orte_wiederherstellen(&weg).unwrap();
    assert_eq!(ortsname(&u, a).as_deref(), Some("Lucca"));
    // Rückgängig des ersten Setzens → wie ganz am Anfang
    u.bib.orte_wiederherstellen(&vorher).unwrap();
    assert_eq!(ortsname(&u, a), None);
    assert_eq!(ortsname(&u, b).as_deref(), Some("München"));

    // Länge über die Datumsgrenze hinaus wird umgerechnet; Unsinn abgelehnt
    u.bib.ort_setzen(&[a], -16.80, 179.99 + 360.0).unwrap();
    let (_, l) = u.bib.foto_details(a).unwrap().lage.unwrap();
    assert!((l - 179.99).abs() < 1e-9);
    assert!(u.bib.ort_setzen(&[a], 95.0, 0.0).is_err());
    assert!(u.bib.ort_setzen(&[a], f64::NAN, 0.0).is_err());

    // Die Fotodatei selbst bleibt unverändert
    assert_eq!(datei_fingerabdruck(&u, a), vorher_a);

    // Gelöschtes Foto nimmt seinen Ort von Hand mit
    u.bib.db().execute("DELETE FROM fotos WHERE id = ?1", [a]).unwrap();
    let n: i64 = u.bib.db().query_row("SELECT COUNT(*) FROM foto_ort_von_hand", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
}

#[test]
fn orte_vom_selben_tag_als_vorschlag() {
    let u = umgebung();
    let ohne = foto(&u, "ohne.jpg", 1, "2024:07:06 08:00:00");
    let l1 = foto(&u, "l1.jpg", 2, "2024:07:06 10:00:00");
    let l2 = foto(&u, "l2.jpg", 3, "2024:07:06 11:00:00");
    let f = foto(&u, "f.jpg", 4, "2024:07:06 18:00:00");
    let anderer_tag = foto(&u, "x.jpg", 5, "2024:07:07 10:00:00");
    gps(&u, l1, 43.8457, 10.5068);
    gps(&u, l2, 43.8430, 10.5040);
    gps(&u, f, 43.7731, 11.2560);
    gps(&u, anderer_tag, 48.1374, 11.5755);

    let v = u.bib.orte_vom_selben_tag(&[ohne]).unwrap();
    let namen: Vec<(Option<String>, i64)> = v.iter().map(|o| (o.name.ort.clone(), o.fotos)).collect();
    assert_eq!(namen, vec![(Some("Lucca".into()), 2), (Some("Florenz".into()), 1)]);
    // Stelle eines echten Fotos
    assert_eq!((v[0].b, v[0].l), (43.8457, 10.5068));
    // Die gewählten Fotos selbst zählen nicht mit
    assert_eq!(u.bib.orte_vom_selben_tag(&[f]).unwrap().len(), 1);
}

#[test]
fn ortssuche_im_verzeichnis() {
    let v = Verzeichnis::global();
    let erster = |t: &str| v.suchen(t, None, 5).into_iter().next().map(|o| (o.name.ort.unwrap_or_default(), o.name.land.unwrap_or_default()));
    assert_eq!(erster("Lucca"), Some(("Lucca".into(), "Italien".into())));
    assert_eq!(erster("münchen"), Some(("München".into(), "Deutschland".into())));
    assert_eq!(erster("munchen"), Some(("München".into(), "Deutschland".into())));
    // Anfang reicht, große Orte zuerst
    assert_eq!(erster("Flor").map(|o| o.0), Some("Florenz".into()));
    // Mit Komma: Land oder Region einschränken
    let neustadt = v.suchen("Neustadt, Bayern", None, 20);
    assert!(!neustadt.is_empty());
    assert!(neustadt.iter().all(|o| o.name.region.as_deref() == Some("Bayern")));
    // Nahe am Kartenausschnitt zuerst: „Neustadt“ bei Coburg ist ein anderes als bei Weinstraße
    let bei_coburg = &v.suchen("Neustadt", Some((50.33, 11.12)), 1)[0];
    assert!((bei_coburg.b - 50.33).abs() < 0.3 && (bei_coburg.l - 11.12).abs() < 0.3, "{bei_coburg:?}");
    assert!(v.suchen("x", None, 5).is_empty());
    assert!(v.suchen("Qqqqzzz", None, 5).is_empty());
    // Mittelpunkt liegt beim Ort
    let l = &v.suchen("Lucca", None, 1)[0];
    assert!((l.b - 43.84).abs() < 0.1 && (l.l - 10.50).abs() < 0.1);
    assert_eq!(v.name_an(l.b, l.l).ort.as_deref(), Some("Lucca"));
}
