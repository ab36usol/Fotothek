//! Kartenpakete lesen: winzige, selbst gebaute PMTiles-Dateien.

use std::io::Write;

use fotothek_lib::kartenpakete::{kachel_id, Kartenpakete, Paket, PaketFehler, ORDNER};

fn gz(daten: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    e.write_all(daten).unwrap();
    e.finish().unwrap()
}

fn varints(zahlen: &[u64]) -> Vec<u8> {
    let mut aus = Vec::new();
    for &z in zahlen {
        let mut x = z;
        while x >= 128 {
            aus.push((x as u8 & 0x7f) | 0x80);
            x >>= 7;
        }
        aus.push(x as u8);
    }
    aus
}

/// Einträge (id, lauf, off, len) → gepacktes Verzeichnis
fn verzeichnis(e: &[(u64, u64, u64, u64)]) -> Vec<u8> {
    let mut z = vec![e.len() as u64];
    let mut letzte = 0;
    for x in e {
        z.push(x.0 - letzte);
        letzte = x.0;
    }
    z.extend(e.iter().map(|x| x.1));
    z.extend(e.iter().map(|x| x.3));
    z.extend(e.iter().map(|x| x.2 + 1));
    gz(&varints(&z))
}

fn meta(name: &str) -> serde_json::Value {
    serde_json::json!({
        "name": format!("Fotothek-Karte {name}"),
        "fotothek": {
            "art": "kartenpaket", "version": 1, "name": name, "stand": "2026-12-06",
            "grenzen": [5.8, 47.2, 15.1, 55.1],
            "gebiet": { "type": "MultiPolygon", "coordinates": [[[[5.8, 47.2], [15.1, 47.2], [15.1, 55.1], [5.8, 47.2]]]] }
        }
    })
}

/// Kopf | Wurzel | Metadaten | Blätter | Kacheln
fn paket_bytes(wurzel: Vec<u8>, blaetter: Vec<u8>, meta: &serde_json::Value, kacheln: Vec<u8>) -> Vec<u8> {
    let meta = gz(serde_json::to_string(meta).unwrap().as_bytes());
    let mut k = vec![0u8; 127];
    k[0..7].copy_from_slice(b"PMTiles");
    k[7] = 3;
    let mut setzen = |o: usize, v: u64| k[o..o + 8].copy_from_slice(&v.to_le_bytes());
    let wurzel_off = 127u64;
    let meta_off = wurzel_off + wurzel.len() as u64;
    let blatt_off = meta_off + meta.len() as u64;
    let daten_off = blatt_off + blaetter.len() as u64;
    setzen(8, wurzel_off);
    setzen(16, wurzel.len() as u64);
    setzen(24, meta_off);
    setzen(32, meta.len() as u64);
    setzen(40, blatt_off);
    setzen(48, blaetter.len() as u64);
    setzen(56, daten_off);
    setzen(64, kacheln.len() as u64);
    k[97] = 2;
    k[98] = 2;
    k[99] = 1;
    k[100] = 0;
    k[101] = 14;
    let mut aus = k;
    aus.extend(wurzel);
    aus.extend(meta);
    aus.extend(blaetter);
    aus.extend(kacheln);
    aus
}

#[test]
fn kacheln_lesen_mit_wiederholung_und_luecken() {
    let a = gz(b"Kachel A");
    let b = gz(b"Kachel B");
    let mut daten = a.clone();
    daten.extend(&b);
    // 0/0/0 = A; 1/0/0 und 1/0/1 (Nummern 1 und 2) = B (Lauf 2); 1/1/1 (Nummer 3) fehlt
    let wurzel = verzeichnis(&[(0, 1, 0, a.len() as u64), (1, 2, a.len() as u64, b.len() as u64)]);
    let ordner = tempfile::tempdir().unwrap();
    let pfad = ordner.path().join("Test.pmtiles");
    std::fs::write(&pfad, paket_bytes(wurzel, Vec::new(), &meta("Test"), daten)).unwrap();

    let p = Paket::oeffnen(&pfad, 0).unwrap();
    assert_eq!(p.info.name, "Test");
    assert_eq!(p.info.stand, "2026-12-06");
    assert_eq!(p.info.max_zoom, 14);
    assert_eq!(p.info.grenzen, [5.8, 47.2, 15.1, 55.1]);
    assert_eq!(p.kachel(0, 0, 0).unwrap().as_deref(), Some(&b"Kachel A"[..]));
    assert_eq!(p.kachel(1, 0, 0).unwrap().as_deref(), Some(&b"Kachel B"[..]));
    assert_eq!(p.kachel(1, 0, 1).unwrap().as_deref(), Some(&b"Kachel B"[..]));
    assert_eq!(p.kachel(1, 1, 1).unwrap(), None);
    assert_eq!(p.kachel(5, 3, 3).unwrap(), None);
    // Außerhalb der Welt
    assert_eq!(p.kachel(1, 2, 0).unwrap(), None);
    assert_eq!(p.kachel(40, 0, 0).unwrap(), None);
}

#[test]
fn blattverzeichnisse() {
    // Drei Kacheln auf Zoom 12, Verzeichnis in zwei Blättern
    let ids = [kachel_id(12, 2200, 1400), kachel_id(12, 2201, 1400), kachel_id(12, 2201, 1401)];
    let mut sortiert = ids;
    sortiert.sort();
    let inhalte: Vec<Vec<u8>> = sortiert.iter().map(|i| gz(format!("Kachel {i}").as_bytes())).collect();
    let mut daten = Vec::new();
    let mut eintraege = Vec::new();
    for (i, c) in sortiert.iter().zip(&inhalte) {
        eintraege.push((*i, 1, daten.len() as u64, c.len() as u64));
        daten.extend(c);
    }
    let blatt1 = verzeichnis(&eintraege[..2]);
    let blatt2 = verzeichnis(&eintraege[2..]);
    let wurzel = verzeichnis(&[(sortiert[0], 0, 0, blatt1.len() as u64), (sortiert[2], 0, blatt1.len() as u64, blatt2.len() as u64)]);
    let mut blaetter = blatt1;
    blaetter.extend(blatt2);
    let ordner = tempfile::tempdir().unwrap();
    let pfad = ordner.path().join("Blatt.pmtiles");
    std::fs::write(&pfad, paket_bytes(wurzel, blaetter, &meta("Blatt"), daten)).unwrap();

    let p = Paket::oeffnen(&pfad, 0).unwrap();
    for (z, x, y) in [(12, 2200, 1400), (12, 2201, 1400), (12, 2201, 1401)] {
        let erwartet = format!("Kachel {}", kachel_id(z, x, y));
        assert_eq!(p.kachel(z, x, y).unwrap().unwrap(), erwartet.as_bytes());
    }
    assert_eq!(p.kachel(12, 2200, 1401).unwrap(), None);
}

#[test]
fn fremde_dateien_werden_abgelehnt() {
    let ordner = tempfile::tempdir().unwrap();
    // Gar keine Karte
    let foto = ordner.path().join("Urlaub.pmtiles");
    std::fs::write(&foto, b"\xFF\xD8\xFF\xE0 kein Paket, sondern ein Foto ...................................................................................................................").unwrap();
    assert!(matches!(Paket::oeffnen(&foto, 0), Err(PaketFehler::KeinPaket(_))));
    // PMTiles, aber nicht für die Fotothek erzeugt
    let fremd = ordner.path().join("Fremd.pmtiles");
    let wurzel = verzeichnis(&[(0, 1, 0, 3)]);
    std::fs::write(&fremd, paket_bytes(wurzel, Vec::new(), &serde_json::json!({ "name": "irgendwas" }), gz(b"x"))).unwrap();
    assert!(matches!(Paket::oeffnen(&fremd, 0), Err(PaketFehler::KeinPaket(_))));
}

#[test]
fn ordner_der_bibliothek_einlesen() {
    let bib = tempfile::tempdir().unwrap();
    // Ohne Ordner: keine Pakete, kein Fehler
    let k = Kartenpakete::default();
    k.laden(bib.path());
    assert!(k.liste().is_empty());

    let ordner = bib.path().join(ORDNER);
    std::fs::create_dir_all(&ordner).unwrap();
    let a = gz(b"A");
    for name in ["Kroatien", "Österreich"] {
        let wurzel = verzeichnis(&[(0, 1, 0, a.len() as u64)]);
        std::fs::write(ordner.join(format!("{name}.pmtiles")), paket_bytes(wurzel, Vec::new(), &meta(name), a.clone())).unwrap();
    }
    std::fs::write(ordner.join("kaputt.pmtiles"), b"nichts").unwrap();
    std::fs::write(ordner.join("Notiz.txt"), b"nichts").unwrap();

    k.laden(bib.path());
    let liste = k.liste();
    let namen: Vec<&str> = liste.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(namen, ["Kroatien", "Österreich"]);
    assert_eq!(liste[1].nr, 1);
    assert_eq!(liste[1].datei, "Österreich.pmtiles");
    assert_eq!(k.paket(1).unwrap().kachel(0, 0, 0).unwrap().unwrap(), b"A");
    assert!(k.paket(2).is_none());
}

/// Ein kleines Paket mit Namen und Stand als Datei
fn paket_datei(pfad: &std::path::Path, name: &str, stand: &str, inhalt: &[u8]) {
    let mut m = meta(name);
    m["fotothek"]["stand"] = serde_json::json!(stand);
    let k = gz(inhalt);
    let wurzel = verzeichnis(&[(0, 1, 0, k.len() as u64)]);
    std::fs::write(pfad, paket_bytes(wurzel, Vec::new(), &m, k)).unwrap();
}

fn namen(k: &Kartenpakete) -> Vec<String> {
    k.liste().into_iter().map(|p| p.name).collect()
}

#[test]
fn hinzufuegen_ersetzen_entfernen_zurueckholen() {
    let bib = tempfile::tempdir().unwrap();
    let woanders = tempfile::tempdir().unwrap();
    let k = Kartenpakete::default();
    k.laden(bib.path());

    let kroatien = woanders.path().join("kroatien-download.pmtiles");
    paket_datei(&kroatien, "Kroatien", "2026-12-06", b"alt");
    let foto = woanders.path().join("urlaub.pmtiles");
    std::fs::write(&foto, b"kein Paket").unwrap();

    // Als Kopie (Verknüpfen aus) – Datei heißt dann nach der Gegend
    let e = k.hinzufuegen(bib.path(), &[kroatien.clone(), foto.clone()], false).unwrap();
    assert_eq!(e.hinzugefuegt, ["Kroatien"]);
    assert_eq!(e.unpassend, ["urlaub.pmtiles"]);
    assert_eq!(namen(&k), ["Kroatien"]);
    let ziel = bib.path().join(ORDNER).join("Kroatien.pmtiles");
    assert_eq!(std::fs::read(&ziel).unwrap(), std::fs::read(&kroatien).unwrap());
    assert!(kroatien.is_file(), "die ausgewählte Datei bleibt erhalten");

    // Noch einmal dieselbe → schon da
    let e = k.hinzufuegen(bib.path(), std::slice::from_ref(&kroatien), true).unwrap();
    assert_eq!(e.schon_da, ["Kroatien"]);

    // Neuere Fassung → ersetzt (als Verknüpfung, wenn möglich)
    let neu = woanders.path().join("Kroatien neu.pmtiles");
    paket_datei(&neu, "Kroatien", "2027-01-15", b"neu und laenger");
    let e = k.hinzufuegen(bib.path(), std::slice::from_ref(&neu), true).unwrap();
    assert_eq!(e.ersetzt, ["Kroatien"]);
    assert_eq!(k.liste()[0].stand, "2027-01-15");
    assert_eq!(k.paket(0).unwrap().kachel(0, 0, 0).unwrap().unwrap(), b"neu und laenger");
    // Keine Reste
    let reste: Vec<_> = std::fs::read_dir(bib.path().join(ORDNER)).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name()).collect();
    assert_eq!(reste.len(), 1, "{reste:?}");

    // Entfernen → im Unterordner „Entfernt“, aus der Liste verschwunden
    let im_papierkorb = k.entfernen(bib.path(), "Kroatien.pmtiles").unwrap();
    assert!(namen(&k).is_empty());
    let entfernt = Kartenpakete::entfernte(bib.path());
    assert_eq!(entfernt.len(), 1);
    assert_eq!(entfernt[0].name, "Kroatien");
    assert_eq!(entfernt[0].datei, im_papierkorb);

    // Zurückholen
    k.zurueckholen(bib.path(), &im_papierkorb).unwrap();
    assert_eq!(namen(&k), ["Kroatien"]);
    assert!(Kartenpakete::entfernte(bib.path()).is_empty());

    // Zweimal entfernen → zwei Namen im Papierkorb; endgültig löschen
    let a = k.entfernen(bib.path(), "Kroatien.pmtiles").unwrap();
    k.hinzufuegen(bib.path(), std::slice::from_ref(&neu), true).unwrap();
    let b = k.entfernen(bib.path(), "Kroatien.pmtiles").unwrap();
    assert_ne!(a, b);
    assert_eq!(Kartenpakete::entfernte(bib.path()).len(), 2);
    Kartenpakete::endgueltig_loeschen(bib.path(), &a).unwrap();
    assert_eq!(Kartenpakete::entfernte(bib.path()).len(), 1);
    assert!(neu.is_file(), "die ursprüngliche Datei bleibt immer erhalten");

    // Keine Wege aus dem Ordner heraus
    assert!(k.entfernen(bib.path(), "../fotothek.db").is_err());
    assert!(Kartenpakete::endgueltig_loeschen(bib.path(), r"..\x.pmtiles").is_err());
}

#[test]
fn beim_umzug_mitnehmen() {
    let alt = tempfile::tempdir().unwrap();
    let neu = tempfile::tempdir().unwrap();
    let ordner = alt.path().join(ORDNER);
    std::fs::create_dir_all(ordner.join("Entfernt")).unwrap();
    paket_datei(&ordner.join("Österreich.pmtiles"), "Österreich", "2026-12-06", b"A");
    paket_datei(&ordner.join("Entfernt").join("Toskana.pmtiles"), "Toskana", "2026-12-06", b"T");
    std::fs::write(ordner.join("Notiz.txt"), b"bleibt").unwrap();
    for verknuepfen in [false, true] {
        let ziel = neu.path().join(format!("v{verknuepfen}"));
        assert_eq!(Kartenpakete::mitnehmen(alt.path(), &ziel, verknuepfen).unwrap(), 2);
        let k = Kartenpakete::default();
        k.laden(&ziel);
        assert_eq!(namen(&k), ["Österreich"]);
        assert_eq!(Kartenpakete::entfernte(&ziel)[0].name, "Toskana");
    }
}

#[test]
fn reste_eines_abbruchs_werden_weggeraeumt() {
    let bib = tempfile::tempdir().unwrap();
    let ordner = bib.path().join(ORDNER);
    std::fs::create_dir_all(&ordner).unwrap();
    std::fs::write(ordner.join(".Deutschland.pmtiles.neu"), b"halb").unwrap();
    let k = Kartenpakete::default();
    k.laden(bib.path());
    assert!(!ordner.join(".Deutschland.pmtiles.neu").exists());
}

/// Echtes Paket prüfen (nur von Hand): `$env:FOTOTHEK_TESTPAKET="…\Kroatien.pmtiles"; cargo test --test kartenpakete -- --ignored`
#[test]
#[ignore]
fn echtes_paket() {
    let pfad = std::env::var("FOTOTHEK_TESTPAKET").expect("FOTOTHEK_TESTPAKET setzen");
    let p = Paket::oeffnen(std::path::Path::new(&pfad), 0).unwrap();
    println!("{} – Stand {} – Zoom {}–{} – {} MB", p.info.name, p.info.stand, p.info.min_zoom, p.info.max_zoom, p.info.bytes / 1_000_000);
    // Mitte des Pakets auf jeder Zoomstufe
    let [w, s, o, n] = p.info.grenzen;
    let (l, b) = ((w + o) / 2.0, (s + n) / 2.0);
    for z in p.info.min_zoom..=p.info.max_zoom {
        let zahl = f64::from(1u32 << z);
        let x = ((l + 180.0) / 360.0 * zahl) as u32;
        let br = b.to_radians();
        let y = ((1.0 - (br.tan() + 1.0 / br.cos()).ln() / std::f64::consts::PI) / 2.0 * zahl) as u32;
        let t = std::time::Instant::now();
        let k = p.kachel(z, x, y).unwrap();
        println!("z{z} {x}/{y}: {:?} Bytes in {:?}", k.as_ref().map(|k| k.len()), t.elapsed());
        if let Some(k) = k {
            assert_eq!(k[0], 0x1a, "Vektorkachel beginnt mit einer Ebene");
        }
    }
}

/// Handy: Android hat die gewählten Dateien schon in den Kartenordner kopiert – nur noch prüfen und umbenennen
#[test]
fn handy_eingang_wird_uebernommen() {
    let bib = tempfile::tempdir().unwrap();
    let k = Kartenpakete::default();
    let ordner = bib.path().join(ORDNER);
    std::fs::create_dir_all(&ordner).unwrap();
    k.laden(bib.path());
    let eingang = |n: &str| ordner.join(format!(".eingang-{n}.neu"));

    paket_datei(&eingang("a"), "Kroatien", "2026-12-06", b"alt");
    std::fs::write(eingang("b"), b"kein Paket").unwrap();
    let e = k
        .eingang_uebernehmen(bib.path(), &[(eingang("a"), "kroatien.pmtiles".into()), (eingang("b"), "urlaub.jpg".into())])
        .unwrap();
    assert_eq!(e.hinzugefuegt, ["Kroatien"]);
    assert_eq!(e.unpassend, ["urlaub.jpg"], "der Name der gewählten Datei, nicht der Eingangsname");
    assert_eq!(namen(&k), ["Kroatien"]);

    // Dieselbe noch einmal → schon da, Eingang wieder weg
    paket_datei(&eingang("c"), "Kroatien", "2026-12-06", b"alt");
    let e = k.eingang_uebernehmen(bib.path(), &[(eingang("c"), "kroatien.pmtiles".into())]).unwrap();
    assert_eq!(e.schon_da, ["Kroatien"]);
    // Neuere Fassung → ersetzt
    paket_datei(&eingang("d"), "Kroatien", "2027-01-15", b"neu und laenger");
    let e = k.eingang_uebernehmen(bib.path(), &[(eingang("d"), "kroatien2.pmtiles".into())]).unwrap();
    assert_eq!(e.ersetzt, ["Kroatien"]);
    assert_eq!(k.liste()[0].stand, "2027-01-15");

    // Dateien außerhalb des Eingangs werden nie angefasst (nur gelöscht, wenn es eigene Eingangsdateien sind)
    let fremd = bib.path().join("fremd.pmtiles");
    paket_datei(&fremd, "Toskana", "2026-12-06", b"x");
    let e = k.eingang_uebernehmen(bib.path(), &[(fremd.clone(), "fremd.pmtiles".into())]).unwrap();
    assert!(e.hinzugefuegt.is_empty());
    assert!(fremd.is_file(), "fremde Datei bleibt unberührt");
    // Keine Reste im Kartenordner
    let reste: Vec<_> = std::fs::read_dir(&ordner).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name()).collect();
    assert_eq!(reste, ["Kroatien.pmtiles"], "{reste:?}");
}
