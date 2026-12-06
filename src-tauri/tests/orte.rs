//! Tests für Orte: Zuordnung aus den Koordinaten, Neuberechnung, Foto-Angaben und Suche nach Ortsnamen.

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
    let quelle = ordner.path().join("reise");
    std::fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.path().join("Fotothek")).unwrap();
    Umgebung { _ordner: ordner, quelle, bib }
}

fn foto(u: &Umgebung, name: &str, saat: u8) -> i64 {
    let p = schreiben(&u.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, "2024:07:06 08:00:00"));
    let (z, ids) = hinzufuegen_mit_nummern(&u.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

/// Koordinaten setzen, als stünden sie in der Datei
fn gps(u: &Umgebung, id: i64, breite: Option<f64>, laenge: Option<f64>) {
    u.bib
        .db()
        .execute(
            "UPDATE foto_kameradaten SET gps_breite = ?2, gps_laenge = ?3 WHERE foto_id = ?1",
            rusqlite::params![id, breite, laenge],
        )
        .unwrap();
}

fn ort(u: &Umgebung, id: i64) -> Option<(Option<String>, Option<String>, Option<String>)> {
    u.bib.ort_von_foto(id).unwrap().map(|o| (o.ort, o.region, o.land))
}

fn s(t: &str) -> Option<String> {
    Some(t.to_string())
}

#[test]
fn orte_werden_bestimmt_und_bei_aenderung_neu_berechnet() {
    let u = umgebung();
    let lucca = foto(&u, "lucca.jpg", 1);
    let ohne = foto(&u, "ohne.jpg", 2);
    let null = foto(&u, "null.jpg", 3);
    gps(&u, lucca, Some(43.8457), Some(10.5068));
    gps(&u, null, Some(0.0), Some(0.0)); // Kamera ohne Empfang

    assert_eq!(u.bib.orte_nachtragen().unwrap(), 1);
    assert_eq!(ort(&u, lucca), Some((s("Lucca"), s("Toskana"), s("Italien"))));
    assert_eq!(ort(&u, ohne), None);
    assert_eq!(ort(&u, null), None);
    // Nichts mehr zu tun
    assert_eq!(u.bib.orte_nachtragen().unwrap(), 0);

    // Andere Koordinaten → neu bestimmt
    gps(&u, lucca, Some(48.1374), Some(11.5755));
    assert_eq!(u.bib.orte_nachtragen().unwrap(), 1);
    assert_eq!(ort(&u, lucca), Some((s("München"), s("Bayern"), s("Deutschland"))));

    // Koordinaten weg → Ort weg
    gps(&u, lucca, None, None);
    u.bib.orte_nachtragen().unwrap();
    assert_eq!(ort(&u, lucca), None);
}

#[test]
fn foto_angaben_zeigen_den_ort() {
    let u = umgebung();
    let id = foto(&u, "split.jpg", 1);
    gps(&u, id, Some(43.5081), Some(16.4402));
    u.bib.orte_nachtragen().unwrap();
    let d = u.bib.foto_details(id).unwrap();
    let o = d.ort.expect("Ort fehlt");
    assert_eq!(o.ort.as_deref(), Some("Split"));
    assert_eq!(o.land.as_deref(), Some("Kroatien"));
}

#[test]
fn suche_findet_fotos_nach_ort_region_und_land() {
    let u = umgebung();
    let lucca = foto(&u, "a.jpg", 1);
    let florenz = foto(&u, "b.jpg", 2);
    let muenchen = foto(&u, "c.jpg", 3);
    gps(&u, lucca, Some(43.8457), Some(10.5068));
    gps(&u, florenz, Some(43.7731), Some(11.2560));
    gps(&u, muenchen, Some(48.1374), Some(11.5755));
    u.bib.orte_nachtragen().unwrap();

    let finde = |t: &str| {
        let mut ids: Vec<i64> =
            u.bib.fotos_abfragen(&Abfrage { text: t.into(), ..Default::default() }).unwrap().into_iter().map(|f| f.id).collect();
        ids.sort();
        ids
    };
    assert_eq!(finde("Lucca"), vec![lucca]);
    assert_eq!(finde("toskana"), vec![lucca, florenz]);
    assert_eq!(finde("Italien"), vec![lucca, florenz]);
    assert_eq!(finde("munchen"), vec![muenchen]);
}

#[test]
fn geloeschte_fotos_verlieren_ihren_ort() {
    let u = umgebung();
    let id = foto(&u, "a.jpg", 1);
    gps(&u, id, Some(43.8457), Some(10.5068));
    u.bib.orte_nachtragen().unwrap();
    u.bib.db().execute("DELETE FROM fotos WHERE id = ?1", [id]).unwrap();
    let n: i64 = u.bib.db().query_row("SELECT COUNT(*) FROM foto_orte", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
}

#[test]
fn karte_zeigt_fotos_mit_ort_ohne_papierkorb_und_zaehlt_den_rest() {
    let u = umgebung();
    let lucca = foto(&u, "a.jpg", 1);
    let florenz = foto(&u, "b.jpg", 2);
    let ohne = foto(&u, "c.jpg", 3);
    let weg = foto(&u, "d.jpg", 4);
    gps(&u, lucca, Some(43.8457), Some(10.5068));
    gps(&u, florenz, Some(43.7731), Some(11.2560));
    gps(&u, weg, Some(48.1374), Some(11.5755));
    u.bib.in_papierkorb(&[weg]).unwrap();

    let k = u.bib.karte().unwrap();
    let mut ids: Vec<i64> = k.fotos.iter().map(|f| f.id).collect();
    ids.sort();
    assert_eq!(ids, vec![lucca, florenz]);
    assert_eq!(k.ohne_ort, 1, "nur {ohne} hat keinen Ort (das Foto im Papierkorb zählt nicht)");
    let f = k.fotos.iter().find(|f| f.id == lucca).unwrap();
    assert_eq!(f.land.as_deref(), Some("IT"));
    assert_eq!(f.region.as_deref(), Some("IT.16"));
    assert_eq!(k.laender.get("IT").map(String::as_str), Some("Italien"));
    assert_eq!(k.regionen.get("IT.16").map(String::as_str), Some("Toskana"));
    assert_eq!(k.orte.get(&f.ort.unwrap()).map(|o| o.name.as_str()), Some("Lucca"));
}

#[test]
fn abfrage_nur_bestimmte_fotos() {
    let u = umgebung();
    let a = foto(&u, "a.jpg", 1);
    let _b = foto(&u, "b.jpg", 2);
    let c = foto(&u, "c.jpg", 3);
    let mut ids: Vec<i64> =
        u.bib.fotos_abfragen(&Abfrage { nur: Some(vec![a, c]), ..Default::default() }).unwrap().into_iter().map(|f| f.id).collect();
    ids.sort();
    assert_eq!(ids, vec![a, c]);
}
