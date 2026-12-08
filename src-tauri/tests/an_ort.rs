//! Tests für Fotos „an Ort und Stelle“ (Handy): aufnehmen ohne Kopie, schnell erneut durchsehen,
//! verschoben/verändert/gelöscht erkennen – und vor allem: Die Dateien werden nie angefasst.

mod gemeinsam;

use fotothek_lib::an_ort::{abgleichen, Abgleich};
use fotothek_lib::bibliothek::Bibliothek;
use gemeinsam::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Umgebung {
    _o: TempDir,
    /// „Handy“: Kamera-Ordner
    kamera: PathBuf,
    bib: Bibliothek,
}

fn umgebung() -> Umgebung {
    let o = tempfile::tempdir().unwrap();
    let kamera = o.path().join("DCIM").join("Camera");
    fs::create_dir_all(&kamera).unwrap();
    let bib = Bibliothek::oeffnen(&o.path().join("Fotothek")).unwrap();
    Umgebung { _o: o, kamera, bib }
}

fn foto(ordner: &Path, name: &str, saat: u8) -> PathBuf {
    schreiben(ordner, name, &jpeg_mit_exif(24, 16, saat, 1, "2025:07:01 10:00:00"))
}

fn durchsehen(u: &Umgebung) -> Abgleich {
    abgleichen(&u.bib, std::slice::from_ref(&u.kamera), |_, _, _| {}, || {}).unwrap()
}

fn alle(u: &Umgebung) -> Vec<i64> {
    u.bib.alle_fotos().unwrap().into_iter().map(|f| f.id).collect()
}

fn datei_von(u: &Umgebung, id: i64) -> String {
    u.bib.db().query_row("SELECT datei FROM fotos WHERE id = ?1", [id], |r| r.get(0)).unwrap()
}

/// Alle Dateien im Fotoordner der Bibliothek (dort darf bei Handy-Fotos nichts landen)
fn dateien_in_bibliothek(u: &Umgebung) -> usize {
    let ordner = u.bib.wurzel().join("library");
    if !ordner.exists() {
        return 0;
    }
    walkdir::WalkDir::new(ordner).into_iter().flatten().filter(|e| e.file_type().is_file()).count()
}

#[test]
fn nimmt_fotos_auf_ohne_zu_kopieren() {
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    let b = foto(&u.kamera, "IMG_2.jpg", 20);
    let vorher_a = fs::read(&a).unwrap();

    let erg = durchsehen(&u);
    assert_eq!(erg.neu, 2);
    let ids = alle(&u);
    assert_eq!(ids.len(), 2);

    // Die Fotothek merkt sich nur den Ort – keine Kopie, kein doppelter Platz
    assert_eq!(dateien_in_bibliothek(&u), 0);
    let orte: Vec<String> = ids.iter().map(|&id| datei_von(&u, id)).collect();
    assert!(orte.contains(&a.to_string_lossy().into_owned()));
    assert!(orte.contains(&b.to_string_lossy().into_owned()));
    // Großansicht/Vorschau lesen die Datei an ihrem Ort
    for &id in &ids {
        assert!(u.bib.foto_datei(id).unwrap().datei.starts_with(&u.kamera));
    }
    // Original unverändert
    assert_eq!(fs::read(&a).unwrap(), vorher_a);
}

#[test]
fn erneutes_durchsehen_liest_nur_neues() {
    let u = umgebung();
    foto(&u.kamera, "IMG_1.jpg", 10);
    assert_eq!(durchsehen(&u).neu, 1);

    // Nichts Neues: nichts wird gelesen
    let mut gelesen = 0;
    abgleichen(&u.bib, std::slice::from_ref(&u.kamera), |p, _, g| {
        if p == fotothek_lib::hinzufuegen::Phase::Kopieren {
            gelesen = g;
        }
    }, || {})
    .unwrap();
    assert_eq!(gelesen, 0);

    foto(&u.kamera, "IMG_2.jpg", 20);
    let erg = durchsehen(&u);
    assert_eq!(erg.neu, 1);
    assert_eq!(alle(&u).len(), 2);
}

#[test]
fn doppelte_nur_einmal() {
    let u = umgebung();
    let whatsapp = u.kamera.parent().unwrap().parent().unwrap().join("WhatsApp");
    fs::create_dir_all(&whatsapp).unwrap();
    foto(&u.kamera, "IMG_1.jpg", 10);
    foto(&whatsapp, "IMG-WA0001.jpg", 10); // gleicher Inhalt
    let erg = abgleichen(&u.bib, &[u.kamera.clone(), whatsapp], |_, _, _| {}, || {}).unwrap();
    assert_eq!(erg.neu, 1);
    assert_eq!(alle(&u).len(), 1);
}

#[test]
fn verschobenes_foto_wird_wiedergefunden_und_behaelt_alben() {
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    durchsehen(&u);
    let id = alle(&u)[0];
    let album = u.bib.album_anlegen("Urlaub").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[id]).unwrap();
    u.bib.favorit_setzen(&[id], true).unwrap();

    // In der Galerie in einen anderen Ordner verschoben
    let neu_ordner = u.kamera.join("Urlaub");
    fs::create_dir_all(&neu_ordner).unwrap();
    let neu = neu_ordner.join("IMG_1.jpg");
    fs::rename(&a, &neu).unwrap();

    let erg = durchsehen(&u);
    assert_eq!(erg.wiedergefunden, 1);
    assert_eq!(erg.neu, 0);
    assert_eq!(erg.fehlen, 0);
    assert_eq!(alle(&u), vec![id], "dasselbe Foto, kein neues");
    assert_eq!(datei_von(&u, id), neu.to_string_lossy());
    assert_eq!(u.bib.album_fotos(album).unwrap().len(), 1);
}

#[test]
fn geloeschte_datei_fehlt_aber_foto_bleibt() {
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    durchsehen(&u);
    let id = alle(&u)[0];
    let album = u.bib.album_anlegen("Urlaub").unwrap();
    u.bib.zu_alben_hinzufuegen(&[album], &[id]).unwrap();

    fs::remove_file(&a).unwrap(); // in der Galerie gelöscht
    let erg = durchsehen(&u);
    assert_eq!(erg.fehlen, 1);
    assert_eq!(alle(&u), vec![id], "Alben usw. bleiben erhalten");
    assert_eq!(u.bib.fundstellen().unwrap().len(), 0, "Fundstelle vergessen");
}

#[test]
fn papierkorb_leeren_loescht_nie_die_datei_und_blendet_aus() {
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    let b = foto(&u.kamera, "IMG_2.jpg", 20);
    durchsehen(&u);
    let id_a = alle(&u).into_iter().find(|&id| datei_von(&u, id) == a.to_string_lossy()).unwrap();
    let vorher = fs::read(&a).unwrap();

    u.bib.in_papierkorb(&[id_a]).unwrap();
    let erg = u.bib.papierkorb_leeren(None).unwrap();
    assert_eq!(erg.geloescht, 1);
    assert_eq!(erg.fehlgeschlagen, 0);

    // Die Datei auf dem Handy ist unangetastet
    assert_eq!(fs::read(&a).unwrap(), vorher);
    assert!(b.exists());
    assert_eq!(alle(&u).len(), 1);

    // … und kommt beim nächsten Durchsehen nicht wieder – auch nicht an anderem Ort
    assert_eq!(durchsehen(&u).neu, 0);
    let kopie_ordner = u.kamera.join("Kopie");
    fs::create_dir_all(&kopie_ordner).unwrap();
    fs::copy(&a, kopie_ordner.join("IMG_1.jpg")).unwrap();
    assert_eq!(durchsehen(&u).neu, 0);
    assert_eq!(alle(&u).len(), 1);
}

#[test]
fn veraenderter_inhalt_wird_aufgefrischt() {
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    durchsehen(&u);
    let id = alle(&u)[0];
    u.bib.favorit_setzen(&[id], true).unwrap();
    let sha_vorher: String = u.bib.db().query_row("SELECT sha256 FROM fotos WHERE id = ?1", [id], |r| r.get(0)).unwrap();

    // In der Galerie bearbeitet und an gleicher Stelle gespeichert (andere Größe)
    fs::write(&a, jpeg_mit_exif(40, 30, 99, 1, "2025:07:01 10:00:00")).unwrap();
    let erg = durchsehen(&u);
    assert_eq!(erg.aufgefrischt, 1);
    assert_eq!(erg.aufgefrischte, vec![id]);
    assert_eq!(erg.neu, 0);
    assert_eq!(alle(&u), vec![id], "dasselbe Foto mit Herz");
    let (sha, breite, vorschau): (String, u32, i64) = u
        .bib
        .db()
        .query_row("SELECT sha256, breite, vorschau FROM fotos WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap();
    assert_ne!(sha, sha_vorher);
    assert_eq!(breite, 40);
    assert_eq!(vorschau, 0, "Vorschau wird neu erzeugt");
}

#[test]
fn bibliotheks_fotos_bleiben_unberuehrt() {
    // Ein Foto, das schon (als Kopie) in der Bibliothek liegt, wird beim Durchsehen nicht doppelt aufgenommen
    let u = umgebung();
    let pc = u.kamera.parent().unwrap().parent().unwrap().join("PC");
    fs::create_dir_all(&pc).unwrap();
    let p = foto(&pc, "alt.jpg", 10);
    fotothek_lib::hinzufuegen::hinzufuegen(&u.bib, &[p], |_, _, _| {}, || {});
    foto(&u.kamera, "IMG_1.jpg", 10);
    let erg = durchsehen(&u);
    assert_eq!(erg.neu, 0);
    assert_eq!(erg.wiedergefunden, 0);
    assert_eq!(alle(&u).len(), 1);
    assert!(datei_von(&u, alle(&u)[0]).starts_with("library/"));
}

#[test]
fn androids_papierkorb_zaehlt_nicht() {
    // Android legt gelöschte Fotos als „.trashed-…“ in denselben Ordner – sie dürfen nicht (wieder) auftauchen
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    foto(&u.kamera, ".pending-1700000000-IMG_3.jpg", 30);
    assert_eq!(durchsehen(&u).neu, 1);
    let id = alle(&u)[0];

    fs::rename(&a, u.kamera.join(".trashed-1700000000-IMG_1.jpg")).unwrap();
    let erg = durchsehen(&u);
    assert_eq!(erg.wiedergefunden, 0, "nicht im Papierkorb der Galerie „wiederfinden“");
    assert_eq!(erg.neu, 0);
    assert_eq!(erg.fehlen, 1);
    assert_eq!(datei_von(&u, id), a.to_string_lossy());
}

#[test]
fn gewaehlte_ordner_werden_gemerkt() {
    let u = umgebung();
    assert_eq!(u.bib.an_ort_ordner().unwrap(), None, "noch nie gewählt");
    let k = u.kamera.to_string_lossy().into_owned();
    u.bib.an_ort_ordner_setzen(&[k.clone(), k.clone(), "nicht/absolut".into()]).unwrap();
    assert_eq!(u.bib.an_ort_ordner().unwrap(), Some(vec![u.kamera.clone()]));
    u.bib.an_ort_ordner_setzen(&[]).unwrap();
    assert_eq!(u.bib.an_ort_ordner().unwrap(), Some(vec![]), "bewusst keine Ordner");
}

#[test]
fn speicherplatz_zaehlt_handy_fotos_extra() {
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    let b = foto(&u.kamera, "IMG_2.jpg", 20);
    durchsehen(&u);
    let id_b = alle(&u).into_iter().find(|&id| datei_von(&u, id) == b.to_string_lossy()).unwrap();
    u.bib.in_papierkorb(&[id_b]).unwrap();

    let s = u.bib.speicherplatz().unwrap();
    // Handy-Fotos liegen nicht in der Fotothek – sie zählen nicht zu ihrem Platz …
    assert_eq!(s.fotos.anzahl, 0);
    assert_eq!(s.papierkorb.anzahl, 0);
    // … werden aber extra genannt (Papierkorb blendet nur aus und zählt nicht)
    assert_eq!(s.handy_fotos.anzahl, 1);
    assert_eq!(s.handy_fotos.bytes, fs::metadata(&a).unwrap().len());
    assert_eq!(s.nach_jahr.len(), 1);
    assert_eq!(s.nach_jahr[0].name, "2025");
    assert_eq!(s.nach_herkunft.len(), 1);
    assert_eq!(s.nach_herkunft[0].name, "Camera");
}

#[test]
fn ordner_wird_wie_am_pc_zum_album() {
    use fotothek_lib::ordner::{OrdnerAlben, OrdnerZiel};
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    foto(&u.kamera, "IMG_2.jpg", 20);
    let urlaub = u.kamera.parent().unwrap().join("Urlaub");
    fs::create_dir_all(&urlaub).unwrap();
    foto(&urlaub, "IMG_3.jpg", 30);
    abgleichen(&u.bib, &[u.kamera.clone(), urlaub.clone()], |_, _, _| {}, || {}).unwrap();
    let vorher = fs::read(&a).unwrap();
    // Ein Foto im Papierkorb kommt nicht ins Album
    let id_a = alle(&u).into_iter().find(|&id| datei_von(&u, id) == a.to_string_lossy()).unwrap();
    u.bib.in_papierkorb(&[id_a]).unwrap();

    let plan = OrdnerAlben { ziel: OrdnerZiel::Neu { name: Some("Kamera".into()) }, unteralben: true };
    let erg = fotothek_lib::an_ort::in_alben(&u.bib, std::slice::from_ref(&u.kamera), &plan).unwrap();
    assert_eq!(erg.alben_neu, 1);
    assert_eq!(erg.fotos, 1, "nur das Foto aus „Camera“, ohne Papierkorb");
    let album = erg.album.unwrap();
    let alben = u.bib.alben().unwrap();
    assert_eq!(alben.iter().find(|x| x.id == album).unwrap().name, "Kamera");
    assert_eq!(u.bib.album_fotos(album).unwrap().len(), 1);

    // Nur Verweise: nichts kopiert, Datei unverändert
    assert_eq!(dateien_in_bibliothek(&u), 0);
    assert_eq!(fs::read(&a).unwrap(), vorher);
}

#[test]
fn neuer_leser_liest_uebergangene_dateien_noch_einmal() {
    use fotothek_lib::an_ort::{LESER, LESER_STAND};
    let u = umgebung();
    let a = foto(&u.kamera, "IMG_1.jpg", 10);
    foto(&u.kamera, "IMG_2.jpg", 20);
    assert_eq!(durchsehen(&u).neu, 2);
    // So, als hätte ein älterer Leser IMG_1 nicht aufnehmen können (z. B. HEIC vor Etappe A5):
    // Fundstelle gemerkt, aber kein Foto
    u.bib.db().execute("DELETE FROM fotos WHERE datei = ?1", [a.to_string_lossy()]).unwrap();
    u.bib.einstellung_setzen(LESER, "1").unwrap();
    assert_eq!(durchsehen(&u).neu, 1, "übergangene Datei wird mit dem neuen Leser nachgeholt");
    assert_eq!(u.bib.einstellung(LESER).unwrap().as_deref(), Some(LESER_STAND));
    // … aber nur einmal: danach wieder nur Neues
    assert_eq!(durchsehen(&u).neu, 0);
}

#[test]
fn ordner_album_waechst_mit_neuen_fotos_mit() {
    use fotothek_lib::ordner::{OrdnerAlben, OrdnerZiel};
    let u = umgebung();
    let urlaub = u.kamera.parent().unwrap().join("Urlaub");
    fs::create_dir_all(urlaub.join("Tag1")).unwrap();
    let k1 = foto(&u.kamera, "IMG_1.jpg", 10);
    let u2 = foto(&urlaub, "IMG_2.jpg", 20);
    foto(&urlaub.join("Tag1"), "IMG_3.jpg", 30);
    let ordner = [u.kamera.clone(), urlaub.clone()];
    let durch = || abgleichen(&u.bib, &ordner, |_, _, _| {}, || {}).unwrap();
    let id_von = |p: &Path| alle(&u).into_iter().find(|&id| datei_von(&u, id) == p.to_string_lossy()).unwrap();
    let anzahl = |album: i64| u.bib.album_fotos(album).unwrap().len();
    let unteralbum = |eltern: i64, name: &str| {
        u.bib.alben().unwrap().into_iter().find(|a| a.eltern == Some(eltern) && a.name == name).map(|a| a.id)
    };
    assert_eq!(durch().neu, 3);
    let wahl: Vec<String> = ordner.iter().map(|o| o.to_string_lossy().into_owned()).collect();
    u.bib.an_ort_ordner_setzen(&wahl).unwrap();

    let plan = OrdnerAlben { ziel: OrdnerZiel::Neu { name: Some("Urlaub".into()) }, unteralben: true };
    let album = fotothek_lib::an_ort::in_alben(&u.bib, std::slice::from_ref(&urlaub), &plan).unwrap().album.unwrap();
    assert_eq!(anzahl(album), 1);
    let tag1 = unteralbum(album, "Tag1").unwrap();
    assert_eq!(anzahl(tag1), 1);
    assert_eq!(u.bib.ordner_alben().unwrap().len(), 1, "Verbindung gemerkt");

    // Neue Fotos im Ordner (auch in einem neuen Unterordner) kommen von selbst ins Album
    foto(&urlaub, "IMG_4.jpg", 40);
    fs::create_dir_all(urlaub.join("Tag2")).unwrap();
    foto(&urlaub.join("Tag2"), "IMG_5.jpg", 50);
    foto(&u.kamera, "IMG_6.jpg", 60);
    let e = durch();
    assert_eq!((e.neu, e.in_alben), (3, 2), "das Kamera-Foto bleibt draußen");
    assert_eq!(anzahl(album), 2);
    assert_eq!(anzahl(unteralbum(album, "Tag2").unwrap()), 1);

    // Von Hand herausgenommen und im Ordner nur umgezogen → kommt nicht zurück
    u.bib.aus_album_entfernen(album, &[id_von(&u2)]).unwrap();
    let u2_neu = urlaub.join("Tag2").join("IMG_2.jpg");
    fs::rename(&u2, &u2_neu).unwrap();
    let e = durch();
    assert_eq!((e.wiedergefunden, e.in_alben), (1, 0));
    // Aus einem anderen Ordner hierher verschoben → kommt hinein
    fs::rename(&k1, urlaub.join("IMG_1.jpg")).unwrap();
    let e = durch();
    assert_eq!((e.wiedergefunden, e.in_alben), (1, 1));
    assert_eq!(anzahl(album), 2);

    // Album gelöscht (noch rückgängig zu machen): nichts einsortieren, Verbindung bleibt
    u.bib.album_loeschen(album).unwrap();
    foto(&urlaub, "IMG_7.jpg", 70);
    assert_eq!(durch().in_alben, 0);
    assert_eq!(u.bib.ordner_alben().unwrap().len(), 1);
    u.bib.album_wiederherstellen(album).unwrap();
    foto(&urlaub, "IMG_8.jpg", 80);
    assert_eq!(durch().in_alben, 1);

    // Endgültig gelöscht → Verbindung weg, auch wenn ein neues Album dieselbe Nummer bekommt
    u.bib.album_loeschen(album).unwrap();
    u.bib.geloeschte_alben_entfernen().unwrap();
    let (neu, _) = u.bib.album_finden_oder_anlegen(None, "Anderes").unwrap();
    foto(&urlaub, "IMG_9.jpg", 90);
    assert_eq!(durch().in_alben, 0);
    assert_eq!(anzahl(neu), 0);
    assert!(u.bib.ordner_alben().unwrap().is_empty());

    // Abgewählter Ordner: Verbindung weg
    let album2 = fotothek_lib::an_ort::in_alben(&u.bib, std::slice::from_ref(&urlaub), &plan).unwrap().album.unwrap();
    assert!(album2 > 0);
    u.bib.an_ort_ordner_setzen(&wahl[..1]).unwrap();
    assert!(u.bib.ordner_alben().unwrap().is_empty());
    // Dateien wurden nur gelesen
    assert_eq!(dateien_in_bibliothek(&u), 0);
}
