//! Fotothek – Programmkern.
//!
//! Datenschutz: Dieses Programm baut keine Netzwerkverbindungen auf. Es gibt keinen HTTP-Client,
//! keine Telemetrie und kein Auto-Update. Siehe CLAUDE.md und scripts/datenschutz-pruefung.mjs.

pub mod alben;
pub mod an_ort;
pub mod app_symbol;
pub mod bibliothek;
pub mod bildinfo;
pub mod db;
pub mod fehler;
pub mod handy;
#[cfg(target_os = "android")]
pub mod handy_bilder;
pub mod heif;
pub mod hinzufuegen;
pub mod kalender;
pub mod kartenpakete;
pub mod metadaten;
pub mod ordner;
pub mod orte;
pub mod papierkorb;
pub mod protokoll;
pub mod schlagwoerter;
pub mod sicherung;
pub mod sortierung;
pub mod speicher;
pub mod speicherkarte;
pub mod suche;
pub mod uebertragen;
pub mod umzug;
pub mod vorschau;
pub mod bearbeitung;
pub mod erinnerungen;
pub mod reisen;
pub mod von_hand;
pub mod video;
pub mod weitergeben;
pub mod wic;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

use alben::{Album, AlbumEintrag, ZuAlbenErgebnis};
use bibliothek::{Bibliothek, FotoDetails, FotoKurz};
use fehler::Fehler;
use hinzufuegen::{Phase, Zusammenfassung};
use vorschau::VorschauDienst;

// ---------------------------------------------------------------------------
// Programmeinstellungen außerhalb der Bibliothek (nur: wo liegt die Bibliothek?)
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize, Default)]
struct Grundeinstellungen {
    bibliothek: Option<PathBuf>,
}

fn grundeinstellungen_pfad(app: &AppHandle) -> Result<PathBuf, Fehler> {
    let ordner = app.path().app_config_dir().map_err(|e| Fehler::Sonstiges(e.to_string()))?;
    std::fs::create_dir_all(&ordner)?;
    Ok(ordner.join("einstellungen.json"))
}

fn grundeinstellungen_lesen(pfad: &Path) -> Grundeinstellungen {
    std::fs::read_to_string(pfad).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn grundeinstellungen_schreiben(pfad: &Path, e: &Grundeinstellungen) -> Result<(), Fehler> {
    let text = serde_json::to_string_pretty(e).map_err(|e| Fehler::Sonstiges(e.to_string()))?;
    let temp = pfad.with_extension("tmp");
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, pfad)?;
    Ok(())
}

fn standard_bibliothek(app: &AppHandle) -> Result<PathBuf, Fehler> {
    let bilder = app
        .path()
        .picture_dir()
        .or_else(|_| app.path().home_dir().map(|h| h.join("Pictures")))
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?;
    Ok(bilder.join("Fotothek"))
}

// ---------------------------------------------------------------------------
// Zustand
// ---------------------------------------------------------------------------

struct Kern {
    bib: Arc<Bibliothek>,
    vorschau: VorschauDienst,
    /// Immer nur ein Hinzufügen-Vorgang gleichzeitig.
    hinzufuegen_sperre: Arc<Mutex<()>>,
    /// Detailkarten im Ordner „Fotothek Karten“
    karten: Arc<kartenpakete::Kartenpakete>,
    /// Etappe Ü: gelesene Angaben (bis zur Rückfrage) und Stand vor der letzten Übernahme (für „Rückgängig“)
    angaben: Arc<Mutex<AngabenStand>>,
}

#[derive(Default)]
struct AngabenStand {
    wartend: Option<uebertragen::Angaben>,
    vorher: Option<uebertragen::UebernahmeVorher>,
}

struct Zustand {
    kern: Option<Kern>,
}

impl Zustand {
    fn kern(&self) -> Result<&Kern, Fehler> {
        self.kern.as_ref().ok_or_else(|| Fehler::Sonstiges("Bibliothek nicht geöffnet".into()))
    }
}

fn bibliothek_ordner(app: &AppHandle) -> Result<PathBuf, Fehler> {
    // Nur beim Entwickeln: Test-Bibliothek per Umgebungsvariable, damit echte Fotos unberührt bleiben.
    #[cfg(debug_assertions)]
    if let Some(p) = std::env::var_os("FOTOTHEK_BIBLIOTHEK") {
        protokoll::schreiben("Entwicklung: Test-Bibliothek aus FOTOTHEK_BIBLIOTHEK");
        return Ok(PathBuf::from(p));
    }
    let pfad = grundeinstellungen_pfad(app)?;
    let mut e = grundeinstellungen_lesen(&pfad);
    Ok(match &e.bibliothek {
        Some(p) => p.clone(),
        None => {
            let p = standard_bibliothek(app)?;
            e.bibliothek = Some(p.clone());
            grundeinstellungen_schreiben(&pfad, &e)?;
            p
        }
    })
}

fn kern_starten(app: &AppHandle) -> Result<Kern, Fehler> {
    let wurzel = bibliothek_ordner(app)?;
    protokoll::schreiben(&format!("Bibliothek: {}", wurzel.display()));
    let bib = Arc::new(Bibliothek::oeffnen(&wurzel)?);
    match bib.video_vorschauen_neu_versuchen() {
        Ok(0) => {}
        Ok(n) => protokoll::schreiben(&format!("{n} Videos ohne Vorschaubild werden noch einmal versucht")),
        Err(e) => protokoll::schreiben(&format!("Videos neu versuchen: {e}")),
    }

    let melder = app.clone();
    let vorschau = VorschauDienst::starten(bib.clone(), move |f| {
        let _ = melder.emit("vorschau-fortschritt", f);
    });

    // Kameradaten für ältere Fotos (oder nach Verbesserungen am Auslesen) im Hintergrund nachtragen
    let b = bib.clone();
    let _ = std::thread::Builder::new().name("kameradaten".into()).spawn(move || {
        metadaten::nachtragen(&b);
        // Danach: Orte aus den Koordinaten bestimmen (für Karte, Suche und Foto-Angaben)
        if let Err(e) = b.orte_nachtragen() {
            protokoll::schreiben(&format!("Orte bestimmen: {e}"));
        }
    });

    let karten = Arc::new(kartenpakete::Kartenpakete::default());
    karten.laden(&wurzel);
    Ok(Kern { bib, vorschau, hinzufuegen_sperre: Arc::new(Mutex::new(())), karten, angaben: Arc::default() })
}

// ---------------------------------------------------------------------------
// Befehle für die Oberfläche
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct StartInfo {
    anzahl_fotos: i64,
}

/// Gewähltes App-Symbol (nur Handy); auf dem PC `null`.
#[tauri::command]
async fn app_symbol_lesen(app: AppHandle) -> Result<Option<String>, Fehler> {
    app_symbol::lesen(&app)
}

#[tauri::command]
async fn app_symbol_setzen(app: AppHandle, name: String) -> Result<(), Fehler> {
    app_symbol::setzen(&app, &name)
}

#[tauri::command]
fn start_info(zustand: State<'_, Zustand>) -> Result<StartInfo, Fehler> {
    let k = zustand.kern()?;
    Ok(StartInfo { anzahl_fotos: k.bib.anzahl_fotos()? })
}

#[tauri::command]
fn alle_fotos(zustand: State<'_, Zustand>) -> Result<Vec<FotoKurz>, Fehler> {
    zustand.kern()?.bib.alle_fotos()
}

#[tauri::command]
fn foto_details(zustand: State<'_, Zustand>, id: i64) -> Result<FotoDetails, Fehler> {
    zustand.kern()?.bib.foto_details(id)
}

#[tauri::command]
fn bearbeitung(zustand: State<'_, Zustand>, id: i64) -> Result<Option<bearbeitung::Bearbeitung>, Fehler> {
    zustand.kern()?.bib.bearbeitung(id)
}

/// Bearbeitung speichern (`None` = Original wiederherstellen); liefert die vorherige (für „Rückgängig“)
#[tauri::command]
async fn bearbeitung_speichern(
    zustand: State<'_, Zustand>,
    id: i64,
    bearbeitung: Option<bearbeitung::Bearbeitung>,
) -> Result<Option<bearbeitung::Bearbeitung>, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || bib.bearbeitung_speichern(id, bearbeitung))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Werte für „Automatisch verbessern“ (aus dem unbearbeiteten Foto, verkleinert gelesen)
#[tauri::command]
async fn auto_verbessern(zustand: State<'_, Zustand>, id: i64) -> Result<(f64, f64, f64), Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let f = bib.foto_datei(id)?;
        let bild = vorschau::dekodieren(&f.datei, f.format).map_err(Fehler::Sonstiges)?;
        Ok(bearbeitung::automatische_werte(&bild.thumbnail(800, 800)))
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

#[tauri::command]
fn heute_vor_jahren(zustand: State<'_, Zustand>, monat_tag: String, jahr: i32) -> Result<Vec<erinnerungen::FruehererTag>, Fehler> {
    zustand.kern()?.bib.heute_vor_jahren(&monat_tag, jahr)
}

#[tauri::command]
fn jahresrueckblick(zustand: State<'_, Zustand>, jahr: i32) -> Result<Vec<FotoKurz>, Fehler> {
    zustand.kern()?.bib.jahresrueckblick(jahr)
}

/// Gewählte Diashow-Musik: nur der Dateiname zum Anzeigen
#[tauri::command]
fn musik(zustand: State<'_, Zustand>) -> Result<Option<String>, Fehler> {
    Ok(zustand.kern()?.bib.musik()?.and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())))
}

#[tauri::command]
fn musik_setzen(zustand: State<'_, Zustand>, pfad: Option<String>) -> Result<Option<String>, Fehler> {
    let bib = &zustand.kern()?.bib;
    bib.musik_setzen(pfad.as_deref().map(Path::new))?;
    Ok(bib.musik()?.and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())))
}

#[tauri::command]
fn beschreibung_setzen(zustand: State<'_, Zustand>, id: i64, text: String) -> Result<Option<String>, Fehler> {
    zustand.kern()?.bib.beschreibung_setzen(id, &text)
}

#[tauri::command]
fn datum_setzen(zustand: State<'_, Zustand>, fotos: Vec<i64>, datum: String, uhrzeit: Option<String>) -> Result<Vec<von_hand::DatumVorher>, Fehler> {
    zustand.kern()?.bib.datum_setzen(&fotos, &datum, uhrzeit.as_deref())
}

#[tauri::command]
fn datum_zuruecksetzen(zustand: State<'_, Zustand>, fotos: Vec<i64>) -> Result<Vec<von_hand::DatumVorher>, Fehler> {
    zustand.kern()?.bib.datum_zuruecksetzen(&fotos)
}

#[tauri::command]
fn daten_wiederherstellen(zustand: State<'_, Zustand>, liste: Vec<von_hand::DatumVorher>) -> Result<(), Fehler> {
    zustand.kern()?.bib.daten_wiederherstellen(&liste)
}

#[tauri::command]
fn ort_setzen(zustand: State<'_, Zustand>, fotos: Vec<i64>, breite: f64, laenge: f64) -> Result<Vec<von_hand::OrtVorher>, Fehler> {
    zustand.kern()?.bib.ort_setzen(&fotos, breite, laenge)
}

#[tauri::command]
fn ort_von_hand_entfernen(zustand: State<'_, Zustand>, fotos: Vec<i64>) -> Result<Vec<von_hand::OrtVorher>, Fehler> {
    zustand.kern()?.bib.ort_von_hand_entfernen(&fotos)
}

#[tauri::command]
fn orte_wiederherstellen(zustand: State<'_, Zustand>, liste: Vec<von_hand::OrtVorher>) -> Result<(), Fehler> {
    zustand.kern()?.bib.orte_wiederherstellen(&liste)
}

/// Orte nach Namen suchen (im mitgelieferten Verzeichnis, ohne Internet)
#[tauri::command]
fn ort_suchen(text: String, nahe: Option<(f64, f64)>) -> Vec<orte::OrtVorschlag> {
    orte::Verzeichnis::global().suchen(&text, nahe, 12)
}

/// Ort in Worten an einer Stelle (Nadel auf der Karte)
#[tauri::command]
fn ort_an(breite: f64, laenge: f64) -> orte::OrtName {
    orte::Verzeichnis::global().name_an(breite, laenge)
}

#[tauri::command]
fn orte_vom_selben_tag(zustand: State<'_, Zustand>, fotos: Vec<i64>) -> Result<Vec<orte::OrtVorschlag>, Fehler> {
    zustand.kern()?.bib.orte_vom_selben_tag(&fotos)
}

#[tauri::command]
fn alle_kameradaten(zustand: State<'_, Zustand>, id: i64) -> Result<Vec<metadaten::Feld>, Fehler> {
    zustand.kern()?.bib.alle_kameradaten(id)
}

#[tauri::command]
async fn histogramm(zustand: State<'_, Zustand>, id: i64) -> Result<vorschau::Histogramm, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || vorschau::histogramm_fuer(&bib, id))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
        .map_err(Fehler::Sonstiges)
}

#[derive(Clone, Serialize)]
struct HinzufuegenFortschritt {
    phase: Phase,
    erledigt: usize,
    gesamt: usize,
}

#[derive(Serialize)]
struct HinzufuegenAntwort {
    #[serde(flatten)]
    zusammenfassung: Zusammenfassung,
    /// Nur wenn direkt in ein Album hinzugefügt wurde
    album: Option<ZuAlbenErgebnis>,
    /// Nur wenn Ordner gleich in Alben einsortiert wurden
    ordner: Option<ordner::OrdnerAlbenErgebnis>,
}

/// Ordner vor dem Hinzufügen ansehen (Zahl der Fotos und Unterordner) – für die Rückfrage „In ein Album?“
#[tauri::command]
async fn ordner_ansehen(zustand: State<'_, Zustand>, pfade: Vec<String>) -> Result<Vec<ordner::OrdnerInfo>, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    let pfade: Vec<PathBuf> = pfade.into_iter().map(PathBuf::from).collect();
    tauri::async_runtime::spawn_blocking(move || ordner::ansehen(&bib, &pfade))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))
}

/// Fotos hinzufügen; mit `album` landen sie (auch schon vorhandene) zusätzlich in diesem Album.
#[tauri::command]
async fn fotos_hinzufuegen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    pfade: Vec<String>,
    album: Option<i64>,
    ordner_alben: Option<ordner::OrdnerAlben>,
) -> Result<HinzufuegenAntwort, Fehler> {
    let k = zustand.kern()?;
    let bib = k.bib.clone();
    let dienst = k.vorschau.clone();
    let sperre = k.hinzufuegen_sperre.clone();
    let pfade: Vec<PathBuf> = pfade.into_iter().map(PathBuf::from).collect();

    tauri::async_runtime::spawn_blocking(move || {
        let _g = sperre.lock().unwrap_or_else(|e| e.into_inner());
        let mut zuletzt = Instant::now() - Duration::from_secs(1);
        let (zusammenfassung, zuordnung) = hinzufuegen::hinzufuegen_mit_dateien(
            &bib,
            &pfade,
            |phase, erledigt, gesamt| {
                // Höchstens ~10 Meldungen pro Sekunde
                if zuletzt.elapsed() >= Duration::from_millis(100) || erledigt == gesamt {
                    zuletzt = Instant::now();
                    let _ = app.emit("hinzufuegen-fortschritt", HinzufuegenFortschritt { phase, erledigt, gesamt });
                }
            },
            || dienst.wecken(),
        );
        if let Err(e) = bib.orte_nachtragen() {
            protokoll::schreiben(&format!("Orte bestimmen: {e}"));
        }
        let nummern: Vec<i64> = zuordnung.iter().map(|(_, id)| *id).collect();
        let album = match album {
            Some(a) if !nummern.is_empty() => Some(bib.zu_alben_hinzufuegen(&[a], &nummern)?),
            _ => None,
        };
        let ordner = match &ordner_alben {
            Some(plan) if !zuordnung.is_empty() => Some(ordner::einsortieren(&bib, &pfade, &zuordnung, plan)?),
            _ => None,
        };
        Ok(HinzufuegenAntwort { zusammenfassung, album, ordner })
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

// ---------- Fotos auf dem Handy (an Ort und Stelle) ----------

#[derive(Serialize)]
struct HandyInfo {
    /// "alle", "teilweise" oder "keine"
    erlaubnis: String,
    /// Gewählte Ordner; `None`, solange noch nie gewählt wurde
    ordner: Option<Vec<String>>,
    /// Ordner, die zu einem Album gehören (neue Fotos kommen von selbst hinein)
    ordner_alben: Vec<an_ort::OrdnerAlbum>,
}

/// Stand auf dem Handy; `null` auf dem PC (dort gibt es diesen Teil nicht).
#[tauri::command]
async fn handy_info(app: AppHandle, zustand: State<'_, Zustand>) -> Result<Option<HandyInfo>, Fehler> {
    let Some(erlaubnis) = handy::erlaubnis(&app).await? else { return Ok(None) };
    let kern = zustand.kern()?;
    let ordner = kern.bib.an_ort_ordner()?.map(|l| l.into_iter().map(|p| p.to_string_lossy().into_owned()).collect());
    let ordner_alben = kern.bib.ordner_alben()?;
    Ok(Some(HandyInfo { erlaubnis, ordner, ordner_alben }))
}

#[tauri::command]
async fn handy_erlaubnis_erfragen(app: AppHandle) -> Result<String, Fehler> {
    handy::erfragen(&app).await
}

#[tauri::command]
async fn handy_einstellungen_oeffnen(app: AppHandle) -> Result<(), Fehler> {
    handy::einstellungen_oeffnen(&app).await
}

/// Gewählte Handy-Ordner in Alben einsortieren (wie „Ordner hinzufügen“ am PC)
#[tauri::command]
async fn handy_ordner_in_alben(
    zustand: State<'_, Zustand>,
    ordner: Vec<String>,
    plan: ordner::OrdnerAlben,
) -> Result<ordner::OrdnerAlbenErgebnis, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    let ordner: Vec<PathBuf> = ordner.into_iter().map(PathBuf::from).collect();
    tauri::async_runtime::spawn_blocking(move || an_ort::in_alben(&bib, &ordner, &plan))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Vollbild für Großansicht und Diashow: am PC das Fenster, auf dem Handy ohne Uhrzeit- und Gestenleiste
#[tauri::command]
async fn vollbild(app: AppHandle, fenster: tauri::WebviewWindow, an: bool) -> Result<(), Fehler> {
    #[cfg(target_os = "android")]
    {
        let _ = fenster;
        handy::vollbild(&app, an).await
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        fenster.set_fullscreen(an).map_err(|e| Fehler::Sonstiges(e.to_string()))
    }
}

#[tauri::command]
async fn handy_ordner_liste(app: AppHandle) -> Result<Vec<handy::HandyOrdner>, Fehler> {
    handy::ordner(&app).await
}

#[tauri::command]
fn handy_ordner_setzen(zustand: State<'_, Zustand>, ordner: Vec<String>) -> Result<(), Fehler> {
    zustand.kern()?.bib.an_ort_ordner_setzen(&ordner)
}

/// Die gewählten Ordner nach neuen, verschobenen, veränderten und gelöschten Fotos durchsehen.
/// Fortschritt wie beim Hinzufügen („hinzufuegen-fortschritt“).
#[tauri::command]
async fn handy_abgleichen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<an_ort::Abgleich, Fehler> {
    let k = zustand.kern()?;
    let bib = k.bib.clone();
    let dienst = k.vorschau.clone();
    let sperre = k.hinzufuegen_sperre.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let ordner = bib.an_ort_ordner()?.unwrap_or_default();
        if ordner.is_empty() {
            return Ok(an_ort::Abgleich::default());
        }
        let _g = sperre.lock().unwrap_or_else(|e| e.into_inner());
        let mut zuletzt = Instant::now() - Duration::from_secs(1);
        let erg = an_ort::abgleichen(
            &bib,
            &ordner,
            |phase, erledigt, gesamt| {
                if zuletzt.elapsed() >= Duration::from_millis(100) || erledigt == gesamt {
                    zuletzt = Instant::now();
                    let _ = app.emit("hinzufuegen-fortschritt", HinzufuegenFortschritt { phase, erledigt, gesamt });
                }
            },
            || dienst.wecken(),
        )?;
        if erg.aufgefrischt > 0 {
            metadaten::nachtragen(&bib);
        }
        if erg.neu + erg.aufgefrischt > 0 {
            if let Err(e) = bib.orte_nachtragen() {
                protokoll::schreiben(&format!("Orte bestimmen: {e}"));
            }
        }
        Ok(erg)
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

// ---------- Alben ----------

#[tauri::command]
fn alben(zustand: State<'_, Zustand>) -> Result<Vec<Album>, Fehler> {
    zustand.kern()?.bib.alben()
}

#[tauri::command]
fn album_anlegen(zustand: State<'_, Zustand>, name: String, eltern: Option<i64>) -> Result<i64, Fehler> {
    zustand.kern()?.bib.album_anlegen_in(eltern, &name)
}

#[tauri::command]
fn album_verschieben(zustand: State<'_, Zustand>, album: i64, eltern: Option<i64>) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_verschieben(album, eltern)
}

#[tauri::command]
fn album_unteralben_zeigen(zustand: State<'_, Zustand>, album: i64, zeigen: bool) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_unteralben_zeigen(album, zeigen)
}

#[tauri::command]
fn album_umbenennen(zustand: State<'_, Zustand>, album: i64, name: String) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_umbenennen(album, &name)
}

#[tauri::command]
fn album_loeschen(zustand: State<'_, Zustand>, album: i64) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_loeschen(album)
}

#[tauri::command]
fn album_wiederherstellen(zustand: State<'_, Zustand>, album: i64) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_wiederherstellen(album)
}

#[tauri::command]
fn album_fotos(zustand: State<'_, Zustand>, album: i64) -> Result<Vec<FotoKurz>, Fehler> {
    zustand.kern()?.bib.album_fotos(album)
}

#[tauri::command]
fn zu_alben_hinzufuegen(zustand: State<'_, Zustand>, alben: Vec<i64>, fotos: Vec<i64>) -> Result<ZuAlbenErgebnis, Fehler> {
    zustand.kern()?.bib.zu_alben_hinzufuegen(&alben, &fotos)
}

#[tauri::command]
fn aus_album_entfernen(
    zustand: State<'_, Zustand>,
    album: i64,
    fotos: Vec<i64>,
    mit_unteralben: bool,
) -> Result<Vec<AlbumEintrag>, Fehler> {
    let k = zustand.kern()?;
    if mit_unteralben {
        k.bib.aus_album_und_unteralben_entfernen(album, &fotos)
    } else {
        k.bib.aus_album_entfernen(album, &fotos)
    }
}

#[tauri::command]
fn album_eintraege_zurueck(zustand: State<'_, Zustand>, eintraege: Vec<AlbumEintrag>) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_eintraege_zurueck(&eintraege)
}

#[tauri::command]
fn album_reihenfolge_setzen(zustand: State<'_, Zustand>, album: i64, fotos: Vec<i64>) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_reihenfolge_setzen(album, &fotos)
}

#[tauri::command]
fn album_sortierung_setzen(
    zustand: State<'_, Zustand>,
    album: i64,
    nach: sortierung::Sortierung,
    umgekehrt: bool,
) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_sortierung_setzen(album, nach, umgekehrt)
}

#[tauri::command]
fn album_titelfoto_setzen(zustand: State<'_, Zustand>, album: i64, foto: Option<i64>) -> Result<(), Fehler> {
    zustand.kern()?.bib.album_titelfoto_setzen(album, foto)
}

// ---------------------------------------------------------------------------
// Einstellungen
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct EinstellungenInfo {
    /// Ordner der Bibliothek
    bibliothek: String,
    /// Wohin zuletzt gesichert wurde
    sicherung_ziel: Option<String>,
    /// Wann zuletzt gesichert wurde (Ortszeit)
    sicherung_zuletzt: Option<String>,
    /// Nur beim Entwickeln: Bibliothek fest vorgegeben (Speicherort ändern wirkt erst ohne Vorgabe)
    vorgegeben: bool,
}

#[tauri::command]
fn einstellungen_info(zustand: State<'_, Zustand>) -> Result<EinstellungenInfo, Fehler> {
    let bib = &zustand.kern()?.bib;
    Ok(EinstellungenInfo {
        bibliothek: bib.wurzel().to_string_lossy().into_owned(),
        sicherung_ziel: bib.einstellung(sicherung::ZIEL)?,
        sicherung_zuletzt: bib.einstellung(sicherung::ZULETZT)?,
        vorgegeben: vorgegeben(),
    })
}

/// Nur beim Entwickeln: Ist die Bibliothek per Umgebungsvariable fest vorgegeben?
fn vorgegeben() -> bool {
    cfg!(debug_assertions) && std::env::var_os("FOTOTHEK_BIBLIOTHEK").is_some()
}

/// Neuen Speicherort für den nächsten Start merken.
fn speicherort_merken(app: &AppHandle, ordner: &Path) -> Result<(), Fehler> {
    let pfad = grundeinstellungen_pfad(app)?;
    let mut e = grundeinstellungen_lesen(&pfad);
    e.bibliothek = Some(ordner.to_path_buf());
    grundeinstellungen_schreiben(&pfad, &e)?;
    protokoll::schreiben(&format!("Neuer Speicherort ab dem nächsten Start: {}", ordner.display()));
    Ok(())
}

/// Was passiert, wenn dieser Ordner als neuer Speicherort gewählt wird?
#[tauri::command]
async fn ziel_pruefen(zustand: State<'_, Zustand>, ziel: String) -> Result<umzug::Zielpruefung, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || umzug::ziel_pruefen(&bib, Path::new(&ziel)))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

#[derive(Clone, Serialize)]
struct UmzugFortschritt {
    erledigt: usize,
    gesamt: usize,
}

/// Alle Fotos in den (leeren) Ordner bringen und ihn ab dem nächsten Start benutzen.
#[tauri::command]
async fn bibliothek_umziehen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    ordner: String,
) -> Result<umzug::UmzugErgebnis, Fehler> {
    if vorgegeben() {
        return Err(Fehler::Sonstiges("Entwicklung: Speicherort fest vorgegeben".into()));
    }
    let k = zustand.kern()?;
    let bib = k.bib.clone();
    let sperre = k.hinzufuegen_sperre.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _g = sperre.lock().unwrap_or_else(|e| e.into_inner());
        let ordner = PathBuf::from(ordner);
        let mut zuletzt = Instant::now() - Duration::from_secs(1);
        let erg = umzug::umziehen(&bib, &ordner, |erledigt, gesamt| {
            if zuletzt.elapsed() >= Duration::from_millis(100) || erledigt == gesamt {
                zuletzt = Instant::now();
                let _ = app.emit("umzug-fortschritt", UmzugFortschritt { erledigt, gesamt });
            }
        })?;
        speicherort_merken(&app, &ordner)?;
        Ok(erg)
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Eine vorhandene Fotothek (z. B. eine Sicherung) ab dem nächsten Start benutzen.
#[tauri::command]
fn bibliothek_oeffnen(app: AppHandle, ordner: String) -> Result<(), Fehler> {
    if vorgegeben() {
        return Err(Fehler::Sonstiges("Entwicklung: Speicherort fest vorgegeben".into()));
    }
    let ordner = PathBuf::from(ordner);
    umzug::oeffnen_pruefen(&ordner)?;
    speicherort_merken(&app, &ordner)
}

#[tauri::command]
fn neu_starten(app: AppHandle) {
    protokoll::schreiben("Neustart nach Wechsel des Speicherorts");
    app.restart();
}

// ---------------------------------------------------------------------------
// Papierkorb
// ---------------------------------------------------------------------------

#[tauri::command]
fn in_papierkorb(zustand: State<'_, Zustand>, fotos: Vec<i64>) -> Result<Vec<i64>, Fehler> {
    zustand.kern()?.bib.in_papierkorb(&fotos)
}

#[tauri::command]
fn aus_papierkorb(zustand: State<'_, Zustand>, fotos: Vec<i64>) -> Result<usize, Fehler> {
    zustand.kern()?.bib.aus_papierkorb(&fotos)
}

#[tauri::command]
fn papierkorb(zustand: State<'_, Zustand>) -> Result<Vec<FotoKurz>, Fehler> {
    zustand.kern()?.bib.papierkorb()
}

#[tauri::command]
fn papierkorb_anzahl(zustand: State<'_, Zustand>) -> Result<i64, Fehler> {
    zustand.kern()?.bib.papierkorb_anzahl()
}

#[tauri::command]
async fn papierkorb_leeren(
    zustand: State<'_, Zustand>,
    fotos: Option<Vec<i64>>,
) -> Result<papierkorb::LeerenErgebnis, Fehler> {
    let k = zustand.kern()?;
    let bib = k.bib.clone();
    let sperre = k.hinzufuegen_sperre.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // Nicht gleichzeitig mit einer Sicherung, die diese Dateien gerade kopiert
        let _g = sperre.lock().unwrap_or_else(|e| e.into_inner());
        bib.papierkorb_leeren(fotos.as_deref())
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

// ---------------------------------------------------------------------------
// Sicherung
// ---------------------------------------------------------------------------

#[derive(Clone, Serialize)]
struct SicherungFortschritt {
    erledigt: usize,
    gesamt: usize,
}

#[tauri::command]
async fn sicherung_erstellen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    ziel: String,
) -> Result<sicherung::SicherungErgebnis, Fehler> {
    let k = zustand.kern()?;
    let bib = k.bib.clone();
    let sperre = k.hinzufuegen_sperre.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // Während der Sicherung wird nichts hinzugefügt oder endgültig gelöscht
        let _g = sperre.lock().unwrap_or_else(|e| e.into_inner());
        let mut zuletzt = Instant::now() - Duration::from_secs(1);
        sicherung::sicherung_erstellen(&bib, Path::new(&ziel), |erledigt, gesamt| {
            if zuletzt.elapsed() >= Duration::from_millis(100) || erledigt == gesamt {
                zuletzt = Instant::now();
                let _ = app.emit("sicherung-fortschritt", SicherungFortschritt { erledigt, gesamt });
            }
        })
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

#[derive(Clone, Serialize)]
struct WeitergabeFortschritt {
    erledigt: usize,
    gesamt: usize,
}

/// Fotos als Kopien (mit Bearbeitung, wahlweise verkleinert und mit Ort) in einen neuen Ordner legen
#[tauri::command]
async fn weitergeben(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    fotos: Vec<i64>,
    ziel: String,
    weitergabe: weitergeben::Weitergabe,
) -> Result<weitergeben::WeitergabeErgebnis, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || bib.weitergeben(&fotos, Path::new(&ziel), weitergabe, weitergabe_melder(app)))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Handy: die vorbereiteten Druckseiten mit dem Druckdienst von Android drucken (am PC: `window.print()`)
#[tauri::command]
async fn handy_drucken(app: AppHandle, titel: String) -> Result<(), Fehler> {
    handy::drucken(&app, &titel).await
}

/// Fortschritt beim Weitergeben an die Oberfläche (höchstens alle 100 ms)
fn weitergabe_melder(app: AppHandle) -> impl FnMut(usize, usize) {
    let mut zuletzt = Instant::now() - Duration::from_secs(1);
    move |erledigt, gesamt| {
        if zuletzt.elapsed() >= Duration::from_millis(100) || erledigt == gesamt {
            zuletzt = Instant::now();
            let _ = app.emit("weitergabe-fortschritt", WeitergabeFortschritt { erledigt, gesamt });
        }
    }
}

/// Handy: Kopien wie beim Weitergeben anlegen (im Teilen-Ordner der App) und über „Teilen“ von Android anbieten.
/// Die Kopien vom letzten Mal werden vorher gelöscht – nur dieser eigene Ordner der App, nie Fotos.
#[tauri::command]
async fn teilen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    fotos: Vec<i64>,
    weitergabe: weitergeben::Weitergabe,
    titel: String,
) -> Result<weitergeben::WeitergabeErgebnis, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    let ordner = app.path().app_cache_dir().map_err(|e| Fehler::Sonstiges(e.to_string()))?.join("teilen");
    let melder = weitergabe_melder(app.clone());
    let erg = tauri::async_runtime::spawn_blocking(move || {
        let _ = std::fs::remove_dir_all(&ordner);
        std::fs::create_dir_all(&ordner)?;
        bib.weitergeben(&fotos, &ordner, weitergabe, melder)
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))??;
    if erg.fertig > 0 {
        let mut dateien: Vec<String> =
            std::fs::read_dir(&erg.ordner)?.flatten().map(|e| e.path().to_string_lossy().into_owned()).collect();
        dateien.sort();
        handy::teilen(&app, dateien, &titel).await?;
    }
    Ok(erg)
}

// ---- Etappe Ü: Angaben mit einem anderen Gerät austauschen (nur Angaben, nie Fotos) ----

/// Angaben in die gewählte Datei schreiben (PC: Ziel aus „Speichern unter“)
#[tauri::command]
async fn angaben_weitergeben(zustand: State<'_, Zustand>, ziel: String) -> Result<uebertragen::Weitergegeben, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || bib.angaben_speichern(Path::new(&ziel)))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Handy: Angaben-Datei im eigenen Ordner der App anlegen und mit „Speichern unter“ von Android ablegen.
/// `None` = abgebrochen.
#[tauri::command]
async fn handy_angaben_weitergeben(
    app: AppHandle,
    zustand: State<'_, Zustand>,
) -> Result<Option<uebertragen::Weitergegeben>, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    let ordner = app.path().app_cache_dir().map_err(|e| Fehler::Sonstiges(e.to_string()))?.join("angaben");
    let name = uebertragen::dateiname();
    let datei = ordner.join(&name);
    let d = datei.clone();
    let zahlen = tauri::async_runtime::spawn_blocking(move || {
        let _ = std::fs::remove_dir_all(&ordner);
        std::fs::create_dir_all(&ordner)?;
        bib.angaben_speichern(&d)
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))??;
    let gespeichert = handy::angaben_ablegen(&app, &datei, &name).await;
    let _ = std::fs::remove_file(&datei);
    Ok(gespeichert?.then_some(zahlen))
}

/// Angaben-Datei lesen und ausrechnen, was sich ändern würde – es ändert sich noch nichts.
/// PC: `datei` aus der Dateiauswahl; Handy: ohne `datei` öffnet sich die Dateiauswahl von Android.
/// `None` = nichts gewählt.
#[tauri::command]
async fn angaben_lesen(
    app: AppHandle,
    zustand: State<'_, Zustand>,
    datei: Option<String>,
) -> Result<Option<uebertragen::Uebernahme>, Fehler> {
    let k = zustand.kern()?;
    let (bib, stand) = (k.bib.clone(), k.angaben.clone());
    let (pfad, kopie) = match datei {
        Some(d) => (PathBuf::from(d), false),
        None => {
            let ziel = app.path().app_cache_dir().map_err(|e| Fehler::Sonstiges(e.to_string()))?.join("angaben-eingang.fotothek");
            let _ = std::fs::remove_file(&ziel);
            if let Some(o) = ziel.parent() {
                std::fs::create_dir_all(o)?;
            }
            if !handy::angaben_holen(&app, &ziel).await? {
                return Ok(None);
            }
            (ziel, true)
        }
    };
    let erg = tauri::async_runtime::spawn_blocking(move || {
        let r = uebertragen::lesen(&pfad).and_then(|a| {
            let e = bib.angaben_pruefen(&a)?;
            stand.lock().unwrap_or_else(|e| e.into_inner()).wartend = Some(a);
            Ok(e)
        });
        if kopie {
            let _ = std::fs::remove_file(&pfad);
        }
        r
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))??;
    Ok(Some(erg))
}

/// Die zuletzt gelesenen Angaben übernehmen (nach der Rückfrage).
#[tauri::command]
async fn angaben_uebernehmen(zustand: State<'_, Zustand>) -> Result<uebertragen::Uebernahme, Fehler> {
    let k = zustand.kern()?;
    let (bib, stand, dienst, sperre) = (k.bib.clone(), k.angaben.clone(), k.vorschau.clone(), k.hinzufuegen_sperre.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let a = stand.lock().unwrap_or_else(|e| e.into_inner()).wartend.take().ok_or(Fehler::NichtGefunden)?;
        let _g = sperre.lock().unwrap_or_else(|e| e.into_inner());
        let (e, v) = bib.angaben_uebernehmen(&a)?;
        if v.vorschauen_neu() {
            dienst.wecken();
        }
        stand.lock().unwrap_or_else(|e| e.into_inner()).vorher = Some(v);
        Ok(e)
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Rückfrage abgelehnt: gelesene Angaben vergessen
#[tauri::command]
fn angaben_verwerfen(zustand: State<'_, Zustand>) -> Result<(), Fehler> {
    zustand.kern()?.angaben.lock().unwrap_or_else(|e| e.into_inner()).wartend = None;
    Ok(())
}

/// „Rückgängig“ nach dem Übernehmen
#[tauri::command]
async fn angaben_rueckgaengig(zustand: State<'_, Zustand>) -> Result<(), Fehler> {
    let k = zustand.kern()?;
    let (bib, stand, dienst) = (k.bib.clone(), k.angaben.clone(), k.vorschau.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let Some(v) = stand.lock().unwrap_or_else(|e| e.into_inner()).vorher.take() else { return Ok(()) };
        bib.angaben_rueckgaengig(&v)?;
        if v.vorschauen_neu() {
            dienst.wecken();
        }
        Ok(())
    })
    .await
    .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Vorschläge: erkannte Reisen (neueste zuerst)
#[tauri::command]
async fn reisen(zustand: State<'_, Zustand>) -> Result<Vec<reisen::Reise>, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || bib.reisen()).await.map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

#[tauri::command]
fn reise_ablehnen(zustand: State<'_, Zustand>, schluessel: String) -> Result<(), Fehler> {
    zustand.kern()?.bib.reise_ablehnen(&schluessel)
}

/// Reiseweg der Fotos (mit Ort, zeitlich)
#[tauri::command]
fn reiseweg(zustand: State<'_, Zustand>, fotos: Vec<i64>) -> Result<Vec<reisen::WegPunkt>, Fehler> {
    zustand.kern()?.bib.reiseweg(&fotos)
}

/// Auf Speicherkarten achten (ruft die Oberfläche auf, sobald sie auf die Meldungen hört)
#[tauri::command]
fn speicherkarten_beobachten(app: AppHandle) {
    speicherkarte::beobachten(move |k| {
        protokoll::schreiben(&format!("Speicherkarte {} mit {} Fotos erkannt", k.laufwerk, k.fotos));
        let _ = app.emit("speicherkarte", k);
    });
}

/// Ein Video mit dem Abspielprogramm von Windows öffnen (falls die Fotothek es nicht abspielen kann)
#[tauri::command]
fn video_mit_windows(zustand: State<'_, Zustand>, id: i64) -> Result<(), Fehler> {
    let f = zustand.kern()?.bib.foto_datei(id)?;
    if !f.format.ist_video() || !f.datei.is_file() {
        return Err(Fehler::NichtGefunden);
    }
    // Der Explorer öffnet Dateien mit dem dafür eingestellten Programm
    std::process::Command::new("explorer").arg(&f.datei).spawn()?;
    Ok(())
}

/// Speicherplatz der Fotothek (dauert bei vielen Fotos einige Sekunden)
#[tauri::command]
async fn speicherplatz(zustand: State<'_, Zustand>) -> Result<speicher::Speicherplatz, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || bib.speicherplatz()).await.map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Einen Ordner im Windows-Explorer zeigen (nur vorhandene Ordner)
#[tauri::command]
fn ordner_zeigen(pfad: String) -> Result<(), Fehler> {
    let p = PathBuf::from(pfad);
    if !p.is_dir() {
        return Err(Fehler::NichtGefunden);
    }
    std::process::Command::new("explorer").arg(&p).spawn()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Schlagwörter, Favoriten, Suche
// ---------------------------------------------------------------------------

#[tauri::command]
fn schlagwoerter(zustand: State<'_, Zustand>) -> Result<Vec<schlagwoerter::Schlagwort>, Fehler> {
    zustand.kern()?.bib.schlagwoerter()
}

#[tauri::command]
fn schlagwoerter_der_fotos(
    zustand: State<'_, Zustand>,
    fotos: Vec<i64>,
) -> Result<Vec<schlagwoerter::SchlagwortInAuswahl>, Fehler> {
    zustand.kern()?.bib.schlagwoerter_der_fotos(&fotos)
}

#[derive(Serialize)]
struct Vergeben {
    id: i64,
    neu: usize,
}

#[tauri::command]
fn schlagwort_vergeben(zustand: State<'_, Zustand>, fotos: Vec<i64>, name: String) -> Result<Vergeben, Fehler> {
    let (id, neu) = zustand.kern()?.bib.schlagwort_vergeben(&fotos, &name)?;
    Ok(Vergeben { id, neu })
}

#[tauri::command]
fn schlagwort_entfernen(
    zustand: State<'_, Zustand>,
    fotos: Vec<i64>,
    schlagwort: i64,
) -> Result<Vec<schlagwoerter::SchlagwortEintrag>, Fehler> {
    zustand.kern()?.bib.schlagwort_entfernen(&fotos, schlagwort)
}

#[tauri::command]
fn schlagwort_loeschen(zustand: State<'_, Zustand>, schlagwort: i64) -> Result<schlagwoerter::SchlagwortGeloescht, Fehler> {
    zustand.kern()?.bib.schlagwort_loeschen(schlagwort)
}

#[tauri::command]
fn schlagwort_wiederherstellen(
    zustand: State<'_, Zustand>,
    geloescht: schlagwoerter::SchlagwortGeloescht,
) -> Result<i64, Fehler> {
    zustand.kern()?.bib.schlagwort_wiederherstellen(&geloescht)
}

#[tauri::command]
fn schlagwort_anlegen(zustand: State<'_, Zustand>, name: String, eltern: Option<i64>) -> Result<i64, Fehler> {
    zustand.kern()?.bib.schlagwort_anlegen(&name, eltern)
}

#[tauri::command]
fn schlagwort_verschieben(zustand: State<'_, Zustand>, schlagwort: i64, eltern: Option<i64>) -> Result<(), Fehler> {
    zustand.kern()?.bib.schlagwort_verschieben(schlagwort, eltern)
}

#[tauri::command]
fn schlagwort_eintraege_zurueck(
    zustand: State<'_, Zustand>,
    eintraege: Vec<schlagwoerter::SchlagwortEintrag>,
) -> Result<(), Fehler> {
    zustand.kern()?.bib.schlagwort_eintraege_zurueck(&eintraege)
}

#[tauri::command]
fn schlagwort_umbenennen(zustand: State<'_, Zustand>, schlagwort: i64, name: String) -> Result<i64, Fehler> {
    zustand.kern()?.bib.schlagwort_umbenennen(schlagwort, &name)
}

#[tauri::command]
async fn karte(zustand: State<'_, Zustand>) -> Result<orte::KartenDaten, Fehler> {
    let bib = zustand.kern()?.bib.clone();
    tauri::async_runtime::spawn_blocking(move || bib.karte())
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

#[tauri::command]
fn kartenpakete(zustand: State<'_, Zustand>) -> Result<Vec<kartenpakete::PaketInfo>, Fehler> {
    Ok(zustand.kern()?.karten.liste())
}

#[tauri::command]
async fn kartenpakete_hinzufuegen(zustand: State<'_, Zustand>, pfade: Vec<String>) -> Result<kartenpakete::Uebernahme, Fehler> {
    let kern = zustand.kern()?;
    let (karten, bib) = (kern.karten.clone(), kern.bib.clone());
    let pfade: Vec<PathBuf> = pfade.into_iter().map(PathBuf::from).collect();
    tauri::async_runtime::spawn_blocking(move || karten.hinzufuegen(bib.wurzel(), &pfade, bib.verknuepfen_erlaubt()))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

/// Handy: Detailkarten über die Dateiauswahl von Android holen und übernehmen
#[tauri::command]
async fn handy_karten_holen(app: AppHandle, zustand: State<'_, Zustand>) -> Result<kartenpakete::Uebernahme, Fehler> {
    let kern = zustand.kern()?;
    let (karten, bib) = (kern.karten.clone(), kern.bib.clone());
    let ordner = kartenpakete::Kartenpakete::ordner(bib.wurzel());
    let eingang = handy::karten_holen(&app, &ordner).await?;
    tauri::async_runtime::spawn_blocking(move || karten.eingang_uebernehmen(bib.wurzel(), &eingang))
        .await
        .map_err(|e| Fehler::Sonstiges(e.to_string()))?
}

#[tauri::command]
fn kartenpaket_entfernen(zustand: State<'_, Zustand>, datei: String) -> Result<String, Fehler> {
    let kern = zustand.kern()?;
    kern.karten.entfernen(kern.bib.wurzel(), &datei)
}

#[tauri::command]
fn kartenpaket_zurueckholen(zustand: State<'_, Zustand>, datei: String) -> Result<(), Fehler> {
    let kern = zustand.kern()?;
    kern.karten.zurueckholen(kern.bib.wurzel(), &datei)
}

#[tauri::command]
fn kartenpakete_entfernt(zustand: State<'_, Zustand>) -> Result<Vec<kartenpakete::EntferntesPaket>, Fehler> {
    Ok(kartenpakete::Kartenpakete::entfernte(zustand.kern()?.bib.wurzel()))
}

#[tauri::command]
fn kartenpaket_loeschen(zustand: State<'_, Zustand>, datei: String) -> Result<(), Fehler> {
    kartenpakete::Kartenpakete::endgueltig_loeschen(zustand.kern()?.bib.wurzel(), &datei)
}

#[tauri::command]
fn kalender(zustand: State<'_, Zustand>) -> Result<Vec<kalender::KalenderTag>, Fehler> {
    zustand.kern()?.bib.kalender()
}

#[tauri::command]
fn favorit_setzen(zustand: State<'_, Zustand>, fotos: Vec<i64>, an: bool) -> Result<usize, Fehler> {
    zustand.kern()?.bib.favorit_setzen(&fotos, an)
}

#[tauri::command]
fn fotos_abfragen(zustand: State<'_, Zustand>, abfrage: suche::Abfrage) -> Result<Vec<FotoKurz>, Fehler> {
    zustand.kern()?.bib.fotos_abfragen(&abfrage)
}

#[tauri::command]
fn filter_auswahl(zustand: State<'_, Zustand>) -> Result<suche::FilterAuswahl, Fehler> {
    zustand.kern()?.bib.filter_auswahl()
}

#[tauri::command]
fn alle_sortierung(zustand: State<'_, Zustand>) -> Result<suche::AlleSortierung, Fehler> {
    zustand.kern()?.bib.alle_sortierung()
}

#[tauri::command]
fn alle_sortierung_setzen(zustand: State<'_, Zustand>, sortierung: suche::AlleSortierung) -> Result<(), Fehler> {
    zustand.kern()?.bib.alle_sortierung_setzen(sortierung)
}

// ---------------------------------------------------------------------------
// Lokales Bild-Protokoll „foto“: liefert Bilder nur über ihre Nummer aus,
// nie über beliebige Pfade.  v-<id> = Vorschaubild, o-<id> = Original
// ---------------------------------------------------------------------------

fn bild_antwort(app: &AppHandle, pfad: &str, bereich: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    let leer = |status: u16| tauri::http::Response::builder().status(status).body(Vec::new()).unwrap();

    let name = pfad.trim_start_matches('/');
    if let Some(rest) = name.strip_prefix("k/") {
        return kachel_antwort(app, rest);
    }
    let (art, id) = match name.split_once('-') {
        Some((a, n)) => match n.parse::<i64>() {
            Ok(id) => (a, id),
            Err(_) => return leer(400),
        },
        None => return leer(400),
    };
    let Some(zustand) = app.try_state::<Zustand>() else { return leer(503) };
    let Ok(kern) = zustand.kern() else { return leer(503) };
    // Musik für die Diashow („m-<Zahl>“; die Zahl ändert sich, wenn andere Musik gewählt wird)
    if art == "m" {
        return match kern.bib.musik() {
            Ok(Some(p)) => match std::fs::read(&p) {
                Ok(daten) => tauri::http::Response::builder()
                    .status(200)
                    .header("Content-Type", erinnerungen::musik_art(&p).unwrap_or("application/octet-stream"))
                    .header("Cache-Control", "no-store")
                    .body(daten)
                    .unwrap_or_else(|_| leer(500)),
                Err(_) => leer(404),
            },
            _ => leer(404),
        };
    }
    let Ok(f) = kern.bib.foto_datei(id) else { return leer(404) };

    // Der Film selbst („f“) – in Stücken, damit man spulen kann
    if art == "f" {
        return if f.format.ist_video() { video_antwort(&f.datei, f.format.mime(), bereich) } else { leer(404) };
    }

    // Bearbeitete Fotos: Großansicht aus dem berechneten Bild („u“ = unbearbeitet, für das Bearbeiten selbst)
    if art == "o" {
        if let Ok(Some(b)) = kern.bib.bearbeitung(id) {
            return match kern.bib.bearbeitetes_bild(&f, &b) {
                Ok(p) => datei_antwort(&p, "image/jpeg"),
                Err(e) => {
                    protokoll::schreiben(&format!("Bearbeitetes Bild für Foto {id}: {e}"));
                    leer(500)
                }
            };
        }
    }
    let art = if art == "u" { "o" } else { art };
    let (datei, mime) = match art {
        "v" => (kern.bib.vorschau_pfad(&f.sha256), "image/jpeg"),
        // iPhone-Fotos kann das Fenster nicht zeigen → einmal umgewandeltes großes JPEG.
        // Videos: großes Standbild (für Diashow, Drucken; abgespielt wird über „f“)
        "o" if f.format == bildinfo::Format::Heic || f.format.ist_video() => match vorschau::grossbild(&kern.bib, &f) {
            Ok(p) => (p, "image/jpeg"),
            Err(e) => {
                protokoll::schreiben(&format!("Großbild für Foto {id}: {e}"));
                return leer(500);
            }
        },
        "o" => (f.datei.clone(), f.format.mime()),
        _ => return leer(400),
    };
    datei_antwort(&datei, mime)
}

/// Video ausliefern. Das Fenster fragt nach Stücken („Range: bytes=…“); so liegt nie die ganze Datei
/// im Speicher und man kann an jede Stelle springen.
fn video_antwort(datei: &Path, mime: &str, bereich: Option<&str>) -> tauri::http::Response<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    /// Höchstens so viel auf einmal
    const STUECK: u64 = 4 * 1024 * 1024;
    let leer = |status: u16| tauri::http::Response::builder().status(status).body(Vec::new()).unwrap();
    let Ok(mut d) = std::fs::File::open(datei) else { return leer(404) };
    let Ok(gesamt) = d.metadata().map(|m| m.len()) else { return leer(500) };
    let Some(b) = bereich else {
        // Ohne Range (kommt beim Abspielen praktisch nicht vor): ganze Datei
        return match std::fs::read(datei) {
            Ok(daten) => tauri::http::Response::builder()
                .status(200)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .body(daten)
                .unwrap_or_else(|_| leer(500)),
            Err(_) => leer(404),
        };
    };
    let Some((von, bis)) = video::bereich(b, gesamt) else {
        return tauri::http::Response::builder()
            .status(416)
            .header("Content-Range", format!("bytes */{gesamt}"))
            .body(Vec::new())
            .unwrap_or_else(|_| leer(500));
    };
    let bis = bis.min(von + STUECK - 1);
    let mut daten = vec![0u8; (bis - von + 1) as usize];
    if d.seek(SeekFrom::Start(von)).and_then(|_| d.read_exact(&mut daten)).is_err() {
        return leer(500);
    }
    tauri::http::Response::builder()
        .status(206)
        .header("Content-Type", mime)
        .header("Accept-Ranges", "bytes")
        .header("Content-Range", format!("bytes {von}-{bis}/{gesamt}"))
        .header("Cache-Control", "no-store")
        .body(daten)
        .unwrap_or_else(|_| leer(500))
}

/// Bilddatei ausliefern. Die Oberfläche hängt nach dem Bearbeiten „?s=…“ an die Adresse – deshalb darf
/// das Fenster die Antwort für immer behalten.
fn datei_antwort(datei: &Path, mime: &str) -> tauri::http::Response<Vec<u8>> {
    let leer = |status: u16| tauri::http::Response::builder().status(status).body(Vec::new()).unwrap();
    match std::fs::read(datei) {
        Ok(daten) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", mime)
            .header("Cache-Control", "max-age=31536000, immutable")
            .body(daten)
            .unwrap_or_else(|_| leer(500)),
        Err(_) => leer(404),
    }
}

/// Kachel einer Detailkarte: „<paket>/<z>/<x>/<y>“ → entpackte Vektorkachel (leer, wenn dort nichts ist)
fn kachel_antwort(app: &AppHandle, pfad: &str) -> tauri::http::Response<Vec<u8>> {
    let leer = |status: u16| tauri::http::Response::builder().status(status).body(Vec::new()).unwrap();
    let teile: Vec<&str> = pfad.split('/').collect();
    let [nr, z, x, y] = teile[..] else { return leer(400) };
    let (Ok(nr), Ok(z), Ok(x), Ok(y)) = (nr.parse::<usize>(), z.parse::<u8>(), x.parse::<u32>(), y.parse::<u32>()) else {
        return leer(400);
    };
    let Some(zustand) = app.try_state::<Zustand>() else { return leer(503) };
    let Ok(kern) = zustand.kern() else { return leer(503) };
    let Some(paket) = kern.karten.paket(nr) else { return leer(404) };
    match paket.kachel(z, x, y) {
        Ok(daten) => tauri::http::Response::builder()
            .status(200)
            .header("Content-Type", "application/x-protobuf")
            // Die Karte holt Kacheln per fetch (auch aus ihrem Hilfsprozess) – dafür muss die Antwort das erlauben
            .header("Access-Control-Allow-Origin", "*")
            // Nummern der Pakete ändern sich beim Hinzufügen/Entfernen – nichts zwischenspeichern
            .header("Cache-Control", "no-store")
            .body(daten.unwrap_or_default())
            .unwrap_or_else(|_| leer(500)),
        Err(e) => {
            protokoll::schreiben(&format!("Kachel {pfad} nicht lesbar: {e}"));
            leer(500)
        }
    }
}

// ---------------------------------------------------------------------------
// Start
// ---------------------------------------------------------------------------

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(app_symbol::plugin())
        .plugin(handy::plugin());
    // Handy: HEIC-Fotos und Video-Standbilder über Android (am PC macht das Windows)
    #[cfg(target_os = "android")]
    let builder = builder.plugin(handy_bilder::plugin());
    builder
        .register_asynchronous_uri_scheme_protocol("foto", |ctx, anfrage, antwort| {
            let app = ctx.app_handle().clone();
            let pfad = anfrage.uri().path().to_string();
            let bereich = anfrage.headers().get("range").and_then(|w| w.to_str().ok()).map(str::to_string);
            tauri::async_runtime::spawn_blocking(move || {
                antwort.respond(bild_antwort(&app, &pfad, bereich.as_deref()));
            });
        })
        .setup(|app| {
            if let Ok(ordner) = app.path().app_log_dir() {
                protokoll::einrichten(ordner);
            }
            protokoll::schreiben(&format!("Fotothek {} startet", env!("CARGO_PKG_VERSION")));
            let kern = match kern_starten(app.handle()) {
                Ok(k) => Some(k),
                Err(e) => {
                    protokoll::schreiben(&format!("Start fehlgeschlagen: {e}"));
                    None
                }
            };
            app.manage(Zustand { kern });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_info,
            app_symbol_lesen,
            app_symbol_setzen,
            handy_info,
            handy_erlaubnis_erfragen,
            handy_einstellungen_oeffnen,
            handy_ordner_liste,
            vollbild,
            handy_ordner_in_alben,
            handy_ordner_setzen,
            handy_abgleichen,
            alle_fotos,
            foto_details,
            alle_kameradaten,
            bearbeitung,
            bearbeitung_speichern,
            auto_verbessern,
            heute_vor_jahren,
            jahresrueckblick,
            beschreibung_setzen,
            musik,
            musik_setzen,
            weitergeben,
            teilen,
            handy_drucken,
            angaben_weitergeben,
            handy_angaben_weitergeben,
            angaben_lesen,
            angaben_uebernehmen,
            angaben_verwerfen,
            angaben_rueckgaengig,
            ordner_zeigen,
            video_mit_windows,
            speicherplatz,
            reisen,
            reise_ablehnen,
            reiseweg,
            speicherkarten_beobachten,
            datum_setzen,
            datum_zuruecksetzen,
            daten_wiederherstellen,
            ort_setzen,
            ort_von_hand_entfernen,
            orte_wiederherstellen,
            ort_suchen,
            ort_an,
            orte_vom_selben_tag,
            histogramm,
            fotos_hinzufuegen,
            ordner_ansehen,
            alben,
            album_anlegen,
            album_verschieben,
            album_unteralben_zeigen,
            album_umbenennen,
            album_loeschen,
            album_wiederherstellen,
            album_fotos,
            zu_alben_hinzufuegen,
            aus_album_entfernen,
            album_eintraege_zurueck,
            album_reihenfolge_setzen,
            album_sortierung_setzen,
            album_titelfoto_setzen,
            schlagwoerter,
            schlagwoerter_der_fotos,
            schlagwort_vergeben,
            schlagwort_entfernen,
            schlagwort_loeschen,
            schlagwort_wiederherstellen,
            schlagwort_anlegen,
            schlagwort_verschieben,
            schlagwort_eintraege_zurueck,
            schlagwort_umbenennen,
            favorit_setzen,
            karte,
            kartenpakete,
            kartenpakete_hinzufuegen,
            handy_karten_holen,
            kartenpaket_entfernen,
            kartenpaket_zurueckholen,
            kartenpakete_entfernt,
            kartenpaket_loeschen,
            kalender,
            fotos_abfragen,
            filter_auswahl,
            alle_sortierung,
            alle_sortierung_setzen,
            in_papierkorb,
            aus_papierkorb,
            papierkorb,
            papierkorb_anzahl,
            papierkorb_leeren,
            einstellungen_info,
            sicherung_erstellen,
            ziel_pruefen,
            bibliothek_umziehen,
            bibliothek_oeffnen,
            neu_starten
        ])
        .run(tauri::generate_context!())
        .expect("Fotothek konnte nicht starten");
}
