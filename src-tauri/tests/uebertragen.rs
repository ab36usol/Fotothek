//! Tests für Etappe Ü: Angaben (Alben, Herzen, Schlagwörter, Beschreibung, Datum/Ort von Hand, Bearbeitung)
//! von einer Fotothek in eine andere übertragen – mit zwei Bibliotheken und denselben, selbst erzeugten
//! Testbildern an verschiedenen Orten und unter verschiedenen Namen.

mod gemeinsam;

use fotothek_lib::bearbeitung::Bearbeitung;
use fotothek_lib::bibliothek::Bibliothek;
use fotothek_lib::fehler::Fehler;
use fotothek_lib::hinzufuegen::hinzufuegen_mit_nummern;
use fotothek_lib::uebertragen::{self, Angaben};
use gemeinsam::*;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Geraet {
    quelle: PathBuf,
    bib: Bibliothek,
}

fn geraet(ordner: &Path, name: &str) -> Geraet {
    let quelle = ordner.join(format!("{name}-fotos"));
    std::fs::create_dir_all(&quelle).unwrap();
    let bib = Bibliothek::oeffnen(&ordner.join(format!("{name}-Fotothek"))).unwrap();
    Geraet { quelle, bib }
}

fn foto(g: &Geraet, name: &str, saat: u8) -> i64 {
    let p = schreiben(&g.quelle, name, &jpeg_mit_exif(24, 16, saat, 1, "2024:07:15 10:00:00"));
    let (z, ids) = hinzufuegen_mit_nummern(&g.bib, &[p], |_, _, _| {}, || {});
    assert_eq!(z.hinzugefuegt, 1);
    ids[0]
}

fn album_id(g: &Geraet, weg: &str) -> Option<i64> {
    let alben = g.bib.alben().unwrap();
    let mut eltern = None;
    let mut id = None;
    for teil in weg.split(" › ") {
        id = alben.iter().find(|a| a.eltern == eltern && a.name.to_lowercase() == teil.to_lowercase()).map(|a| a.id);
        eltern = Some(id?);
    }
    id
}

fn album_fotos(g: &Geraet, weg: &str) -> Vec<i64> {
    g.bib.album_fotos(album_id(g, weg).unwrap()).unwrap().into_iter().map(|f| f.id).collect()
}

fn woerter(g: &Geraet, id: i64) -> Vec<String> {
    g.bib.schlagwoerter_von_foto(id).unwrap().into_iter().map(|s| s.name).collect()
}

fn speichern_und_lesen(g: &Geraet, ordner: &Path) -> Angaben {
    let datei = ordner.join(uebertragen::dateiname());
    g.bib.angaben_speichern(&datei).unwrap();
    uebertragen::lesen(&datei).unwrap()
}

/// Alles außer dem Erstellzeitpunkt – zum Vergleichen zweier Stände.
fn stand(g: &Geraet) -> Angaben {
    let mut a = g.bib.angaben_sammeln().unwrap();
    a.erstellt.clear();
    a
}

#[test]
fn angaben_vom_pc_aufs_handy() {
    let ordner: TempDir = tempfile::tempdir().unwrap();
    let pc = geraet(ordner.path(), "pc");
    let handy = geraet(ordner.path(), "handy");

    // Gleiche Fotos, andere Namen; Foto 9 gibt es nur am PC, Foto 3 liegt auf dem Handy im Papierkorb
    let p1 = foto(&pc, "IMG_0001.jpg", 1);
    let p2 = foto(&pc, "IMG_0002.jpg", 2);
    let p3 = foto(&pc, "IMG_0003.jpg", 3);
    let p9 = foto(&pc, "nur-pc.jpg", 9);
    let p4 = foto(&pc, "papierkorb-pc.jpg", 4);
    let h1 = foto(&handy, "urlaub-a.jpg", 1);
    let h2 = foto(&handy, "urlaub-b.jpg", 2);
    let h3 = foto(&handy, "weg.jpg", 3);
    let h4 = foto(&handy, "auch.jpg", 4);
    handy.bib.in_papierkorb(&[h3]).unwrap();

    // Angaben am PC
    pc.bib.favorit_setzen(&[p1, p9], true).unwrap();
    let tiere = pc.bib.schlagwort_anlegen("Tiere", None).unwrap();
    let (hund, _) = pc.bib.schlagwort_vergeben(&[p1, p2], "Hund").unwrap();
    pc.bib.schlagwort_verschieben(hund, Some(tiere)).unwrap();
    pc.bib.schlagwort_anlegen("Ohne Fotos", None).unwrap();
    let urlaub = pc.bib.album_anlegen("Urlaub").unwrap();
    let lucca = pc.bib.album_anlegen_in(Some(urlaub), "Lucca").unwrap();
    pc.bib.zu_alben_hinzufuegen(&[lucca], &[p2, p9, p1]).unwrap();
    pc.bib.album_reihenfolge_setzen(lucca, &[p2, p9, p1]).unwrap();
    pc.bib.album_titelfoto_setzen(lucca, Some(p1)).unwrap();
    let familie = pc.bib.album_anlegen("Familie").unwrap();
    pc.bib.zu_alben_hinzufuegen(&[familie], &[p3]).unwrap();
    pc.bib.album_anlegen("Leer").unwrap();
    pc.bib.beschreibung_setzen(p2, "Am Dom").unwrap();
    pc.bib.datum_setzen(&[p1], "2020-05-01", Some("09:30")).unwrap();
    pc.bib.ort_setzen(&[p2], 43.8430, 10.5050).unwrap();
    let gedreht = Bearbeitung { drehung: 90, helligkeit: 20.0, ..Default::default() };
    pc.bib.bearbeitung_speichern(p1, Some(gedreht.clone())).unwrap();
    // Papierkorb wird nie übertragen
    pc.bib.favorit_setzen(&[p4], true).unwrap();
    pc.bib.in_papierkorb(&[p4]).unwrap();

    let a = speichern_und_lesen(&pc, ordner.path());
    assert_eq!(a.fotothek_angaben, uebertragen::FORMAT);
    let sha4 = pc.bib.foto_datei(p4).unwrap().sha256;
    assert!(a.fotos.iter().all(|f| f.sha != sha4), "Papierkorb-Foto darf nicht in der Datei stehen");
    // Keine Dateipfade und keine Dateinamen in der Datei
    let text = serde_json::to_string(&a).unwrap();
    assert!(!text.contains("IMG_0001") && !text.contains("library") && !text.contains(&*ordner.path().to_string_lossy()));

    let vorher = stand(&handy);
    let vorschau = handy.bib.angaben_pruefen(&a).unwrap();
    // Die Vorschau ändert nichts
    assert_eq!(stand(&handy), vorher);
    assert_eq!(vorschau.fotos_in_datei, 4); // p1, p2, p9 (Lucca), p3 (Familie)
    assert_eq!(vorschau.fotos_gefunden, 2); // p3 liegt hier im Papierkorb, p9 fehlt
    assert_eq!(vorschau.alben_neu, 4); // Urlaub, Lucca, Familie, Leer
    assert_eq!(vorschau.album_fotos, 2);
    assert_eq!(vorschau.herzen, 1);
    assert_eq!(vorschau.schlagwort_vergaben, 2);
    assert_eq!(vorschau.beschreibungen, 1);
    assert_eq!(vorschau.daten, 1);
    assert_eq!(vorschau.orte, 1);
    assert_eq!(vorschau.bearbeitungen, 1);

    let (erg, rueck) = handy.bib.angaben_uebernehmen(&a).unwrap();
    assert_eq!(erg, vorschau, "Vorschau und Übernahme müssen gleich rechnen");
    assert!(rueck.vorschauen_neu());

    // Alben mit Unteralbum, Reihenfolge und Titelbild
    assert_eq!(album_fotos(&handy, "Urlaub › Lucca"), vec![h2, h1]);
    assert_eq!(handy.bib.alben().unwrap().iter().find(|x| x.name == "Lucca").unwrap().titelfoto, Some(h1));
    assert!(album_fotos(&handy, "Familie").is_empty());
    assert!(album_id(&handy, "Leer").is_some());
    // Herzen, Schlagwörter mit Baum, Beschreibung, Datum, Ort, Bearbeitung
    let d1 = handy.bib.foto_details(h1).unwrap();
    assert!(d1.favorit);
    assert_eq!(d1.zeit, "2020-05-01T09:30:00");
    assert_eq!(handy.bib.von_hand(h1).unwrap().0.as_deref(), Some("2024-07-15T10:00:00"));
    assert_eq!(woerter(&handy, h1), vec!["Hund"]);
    assert_eq!(woerter(&handy, h2), vec!["Hund"]);
    let liste = handy.bib.schlagwoerter().unwrap();
    let hund_h = liste.iter().find(|s| s.name == "Hund").unwrap();
    let tiere_h = liste.iter().find(|s| s.name == "Tiere").unwrap();
    assert_eq!(hund_h.eltern, Some(tiere_h.id));
    assert!(liste.iter().any(|s| s.name == "Ohne Fotos"));
    assert_eq!(handy.bib.foto_details(h2).unwrap().beschreibung.as_deref(), Some("Am Dom"));
    assert!(handy.bib.von_hand(h2).unwrap().1);
    assert_eq!(handy.bib.bearbeitung(h1).unwrap(), Some(gedreht));
    assert!(!handy.bib.foto_details(h4).unwrap().favorit, "Papierkorb-Herz vom PC darf nicht ankommen");
    assert!(handy.bib.foto_details(h3).unwrap().alben.is_empty(), "Fotos im Papierkorb bekommen keine Angaben");

    // Zweimal dieselbe Datei: nichts Neues
    let nochmal = handy.bib.angaben_pruefen(&a).unwrap();
    assert!(nochmal.nichts_neues(), "{nochmal:?}");
    let nach = stand(&handy);
    let (zweit, _) = handy.bib.angaben_uebernehmen(&a).unwrap();
    assert!(zweit.nichts_neues());
    assert_eq!(stand(&handy), nach);

    // Rückgängig (der ersten Übernahme): alles wie vorher
    handy.bib.angaben_rueckgaengig(&rueck).unwrap();
    assert_eq!(stand(&handy), vorher);
    assert!(album_id(&handy, "Urlaub").is_none());
    assert!(handy.bib.schlagwoerter().unwrap().is_empty());
    assert_eq!(handy.bib.foto_details(h1).unwrap().zeit, "2024-07-15T10:00:00");
    assert_eq!(handy.bib.bearbeitung(h1).unwrap(), None);
}

#[test]
fn zusammenfuehren_ohne_etwas_zu_verlieren() {
    let ordner: TempDir = tempfile::tempdir().unwrap();
    let pc = geraet(ordner.path(), "pc");
    let handy = geraet(ordner.path(), "handy");
    let p1 = foto(&pc, "a.jpg", 1);
    let p2 = foto(&pc, "b.jpg", 2);
    let h1 = foto(&handy, "x.jpg", 1);
    let h2 = foto(&handy, "y.jpg", 2);
    let h3 = foto(&handy, "z.jpg", 3);

    // Gleiches Album (anders geschrieben) auf beiden Geräten → zusammenlegen, Handy-Reihenfolge bleibt vorn
    let alb_pc = pc.bib.album_anlegen("Sommer").unwrap();
    pc.bib.zu_alben_hinzufuegen(&[alb_pc], &[p1, p2]).unwrap();
    let alb_h = handy.bib.album_anlegen("sommer").unwrap();
    handy.bib.zu_alben_hinzufuegen(&[alb_h], &[h3, h2]).unwrap();
    handy.bib.album_reihenfolge_setzen(alb_h, &[h3, h2]).unwrap();
    // Schlagwörter addieren; ein hier selbst gewählter Platz im Baum bleibt
    pc.bib.schlagwort_vergeben(&[p1], "Strand").unwrap();
    let meer = pc.bib.schlagwort_anlegen("Meer", None).unwrap();
    let strand_pc = pc.bib.schlagwoerter().unwrap().into_iter().find(|s| s.name == "Strand").unwrap().id;
    pc.bib.schlagwort_verschieben(strand_pc, Some(meer)).unwrap();
    handy.bib.schlagwort_vergeben(&[h1], "Familie").unwrap();
    let (strand_h, _) = handy.bib.schlagwort_vergeben(&[h2], "strand").unwrap();
    let urlaub_h = handy.bib.schlagwort_anlegen("Urlaub", None).unwrap();
    handy.bib.schlagwort_verschieben(strand_h, Some(urlaub_h)).unwrap();

    // Beschreibungen: Handy jünger bei Foto 1, PC jünger bei Foto 2
    pc.bib.beschreibung_setzen(p1, "PC alt").unwrap();
    pc.bib.beschreibung_setzen(p2, "PC neu").unwrap();
    handy.bib.beschreibung_setzen(h1, "Handy neu").unwrap();
    handy.bib.beschreibung_setzen(h2, "Handy alt").unwrap();
    let setze = |g: &Geraet, id: i64, am: &str| {
        g.bib.db().execute("UPDATE fotos SET beschreibung_am = ?2 WHERE id = ?1", rusqlite::params![id, am]).unwrap();
    };
    setze(&pc, p1, "2026-01-01T10:00:00");
    setze(&handy, h1, "2026-02-01T10:00:00");
    setze(&pc, p2, "2026-03-01T10:00:00");
    setze(&handy, h2, "2026-02-01T10:00:00");
    // Datum von Hand: auf dem Handy jünger → bleibt
    pc.bib.datum_setzen(&[p1], "2019-01-01", None).unwrap();
    handy.bib.datum_setzen(&[h1], "2018-06-06", None).unwrap();
    handy.bib.db().execute("UPDATE fotos SET datum_am = '2099-01-01T00:00:00' WHERE id = ?1", [h1]).unwrap();
    // Ort von Hand: auf dem PC jünger → gewinnt
    handy.bib.ort_setzen(&[h2], 48.0, 11.0).unwrap();
    handy.bib.db().execute("UPDATE foto_ort_von_hand SET gesetzt_am = '2020-01-01T00:00:00' WHERE foto_id = ?1", [h2]).unwrap();
    pc.bib.ort_setzen(&[p2], 45.0, 9.0).unwrap();

    let a = speichern_und_lesen(&pc, ordner.path());
    let (e, rueck) = handy.bib.angaben_uebernehmen(&a).unwrap();
    assert_eq!(e.alben_neu, 0);
    assert_eq!(e.alben_ergaenzt, 1);
    assert_eq!(album_fotos(&handy, "Sommer"), vec![h3, h2, h1]);
    assert_eq!(handy.bib.alben().unwrap().len(), 1);
    // Schlagwörter: nichts verloren, „Strand“ bleibt unter „Urlaub“
    assert_eq!(woerter(&handy, h1), vec!["Familie", "strand"]);
    let liste = handy.bib.schlagwoerter().unwrap();
    assert_eq!(liste.iter().find(|s| s.id == strand_h).unwrap().eltern, Some(urlaub_h));
    assert!(liste.iter().any(|s| s.name == "Meer"));
    // Jüngere Änderung gewinnt
    assert_eq!(handy.bib.foto_details(h1).unwrap().beschreibung.as_deref(), Some("Handy neu"));
    assert_eq!(handy.bib.foto_details(h2).unwrap().beschreibung.as_deref(), Some("PC neu"));
    assert_eq!(handy.bib.foto_details(h1).unwrap().zeit, "2018-06-06T10:00:00");
    let lage: (f64, f64) = handy
        .bib
        .db()
        .query_row("SELECT breite, laenge FROM foto_ort_von_hand WHERE foto_id = ?1", [h2], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!(lage, (45.0, 9.0));

    // Und zurück: genau der Stand vorher
    handy.bib.angaben_rueckgaengig(&rueck).unwrap();
    assert_eq!(album_fotos(&handy, "Sommer"), vec![h3, h2]);
    assert_eq!(woerter(&handy, h1), vec!["Familie"]);
    assert_eq!(handy.bib.foto_details(h2).unwrap().beschreibung.as_deref(), Some("Handy alt"));
    let lage: (f64, f64) = handy
        .bib
        .db()
        .query_row("SELECT breite, laenge FROM foto_ort_von_hand WHERE foto_id = ?1", [h2], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!(lage, (48.0, 11.0));
    assert!(!handy.bib.schlagwoerter().unwrap().iter().any(|s| s.name == "Meer"));
}

#[test]
fn fremde_kaputte_und_neuere_dateien() {
    let ordner: TempDir = tempfile::tempdir().unwrap();
    let ungueltig = |e: Fehler| matches!(e, Fehler::Sonstiges(ref s) if s == "angaben_ungueltig");

    let p = schreiben(ordner.path(), "foto.fotothek", &jpeg(8, 8, 1));
    assert!(ungueltig(uebertragen::lesen(&p).unwrap_err()));
    let p = schreiben(ordner.path(), "fremd.fotothek", br#"{"name": "etwas anderes"}"#);
    assert!(ungueltig(uebertragen::lesen(&p).unwrap_err()));
    let p = schreiben(ordner.path(), "abgeschnitten.fotothek", br#"{"fotothek_angaben": 1, "fotos": [{"sha": "#);
    assert!(ungueltig(uebertragen::lesen(&p).unwrap_err()));
    let p = schreiben(ordner.path(), "neuer.fotothek", br#"{"fotothek_angaben": 99, "kuenftig": true}"#);
    assert!(matches!(uebertragen::lesen(&p).unwrap_err(), Fehler::NeuereVersion));
    // Unbekannte Felder aus derselben Version stören nicht; fehlende Teile sind leer
    let p = schreiben(ordner.path(), "knapp.fotothek", br#"{"fotothek_angaben": 1, "spaeter": 5}"#);
    let a = uebertragen::lesen(&p).unwrap();
    assert!(a.fotos.is_empty() && a.alben.is_empty());

    // Unsinnige Werte werden übergangen statt übernommen
    let g = geraet(ordner.path(), "handy");
    let id = foto(&g, "a.jpg", 1);
    let sha = g.bib.foto_datei(id).unwrap().sha256;
    let text = format!(
        r#"{{"fotothek_angaben": 1, "fotos": [{{"sha": "{}", "datum": "gestern", "ort": [200.0, 5.0],
             "bearbeitung": {{"drehung": 45, "ausschnitt": [0,0,1,1], "helligkeit": 0, "kontrast": 0, "farbe": 0, "waerme": 0}},
             "schlagwoerter": ["   "]}}],
            "alben": [{{"weg": ["  "], "fotos": ["{}"]}}]}}"#,
        sha.to_uppercase(),
        sha
    );
    let p = schreiben(ordner.path(), "unsinn.fotothek", text.as_bytes());
    let a = uebertragen::lesen(&p).unwrap();
    let e = g.bib.angaben_pruefen(&a).unwrap();
    assert_eq!(e.fotos_gefunden, 1, "Fingerabdruck groß geschrieben wird trotzdem erkannt");
    assert!(e.nichts_neues(), "{e:?}");
}

#[test]
fn speichern_ueberschreibt_nur_die_gewaehlte_datei() {
    let ordner: TempDir = tempfile::tempdir().unwrap();
    let g = geraet(ordner.path(), "pc");
    let id = foto(&g, "a.jpg", 1);
    g.bib.favorit_setzen(&[id], true).unwrap();
    let ziel = ordner.path().join("Angaben.fotothek");
    std::fs::write(&ziel, b"alt").unwrap();
    let z = g.bib.angaben_speichern(&ziel).unwrap();
    assert_eq!(z.fotos, 1);
    assert_eq!(uebertragen::lesen(&ziel).unwrap().fotos.len(), 1);
    assert!(!ordner.path().join("Angaben.fotothek.neu").exists());
}
