//! Bilder über Android entschlüsseln (nur Handy): iPhone-Fotos (HEIC) und Standbilder aus Videos.
//! Gegenstück zu `wic.rs` und `video.rs` (dort macht es Windows). Die Android-Seite steht in
//! `gen/android/app/src/main/java/de/fotothek/app/BilderPlugin.kt`: Sie liest die Datei nur und legt
//! die Pixel als Rohdaten (RGB) in eine Datei im Cache-Ordner der App, die hier gleich wieder gelöscht wird.
//! Keine Netzwerkfunktionen.

use std::path::Path;
use std::sync::OnceLock;

use image::{DynamicImage, RgbImage};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::Runtime;

use crate::wic::WicFehler;

/// Aufruf der Android-Seite – überall nutzbar, auch ohne Zugriff auf die App (Vorschau-Arbeiter).
type Aufruf = Box<dyn Fn(&str, serde_json::Value) -> Result<serde_json::Value, String> + Send + Sync>;
static AUFRUF: OnceLock<Aufruf> = OnceLock::new();

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("handy-bilder")
        .setup(|_app, api| {
            let griff = api.register_android_plugin("de.fotothek.app", "BilderPlugin")?;
            let _ = AUFRUF.set(Box::new(move |befehl, daten| {
                griff.run_mobile_plugin::<serde_json::Value>(befehl, daten).map_err(|e| e.to_string())
            }));
            Ok(())
        })
        .build()
}

fn aufrufen<T: DeserializeOwned>(befehl: &str, pfad: &Path, mehr: serde_json::Value) -> Result<T, WicFehler> {
    let aufruf = AUFRUF.get().ok_or(WicFehler::ErweiterungFehlt)?;
    let mut daten = serde_json::json!({ "pfad": pfad.to_string_lossy() });
    if let (Some(d), serde_json::Value::Object(m)) = (daten.as_object_mut(), mehr) {
        d.extend(m);
    }
    let antwort = aufruf(befehl, daten).map_err(|e| {
        // „fehlt: …“ = Android kann das Format grundsätzlich nicht (wie eine fehlende Windows-Erweiterung)
        if e.contains("fehlt:") {
            WicFehler::ErweiterungFehlt
        } else {
            WicFehler::Kaputt(e)
        }
    })?;
    serde_json::from_value(antwort).map_err(|e| WicFehler::Kaputt(e.to_string()))
}

#[derive(Deserialize)]
struct Roh {
    datei: String,
    breite: u32,
    hoehe: u32,
    #[serde(default)]
    drehung: i32,
}

impl Roh {
    fn bild(&self) -> Result<RgbImage, WicFehler> {
        let daten = std::fs::read(&self.datei);
        let _ = std::fs::remove_file(&self.datei);
        let daten = daten.map_err(|e| WicFehler::Kaputt(e.to_string()))?;
        RgbImage::from_raw(self.breite, self.hoehe, daten).ok_or_else(|| WicFehler::Kaputt("Pixel passen nicht".into()))
    }
}

/// Kann Android die Datei öffnen? (schnell, nur die Maße)
pub fn pruefen(pfad: &Path) -> Result<(), WicFehler> {
    let _: serde_json::Value = aufrufen("bildPruefen", pfad, serde_json::json!({}))?;
    Ok(())
}

/// Bild wie gespeichert (ohne Drehen); `kurze_kante`: gleich beim Entschlüsseln verkleinern.
pub fn dekodieren(pfad: &Path, kurze_kante: Option<u32>) -> Result<DynamicImage, WicFehler> {
    let r: Roh = aufrufen("bildLesen", pfad, serde_json::json!({ "kante": kurze_kante.unwrap_or(0) }))?;
    Ok(DynamicImage::ImageRgb8(r.bild()?))
}

/// Standbild an der Stelle `stelle_ms`, noch nicht gedreht (wie unter Windows – gedreht wird danach wie bei Fotos).
/// Android liefert das Bild schon gedreht; das wird hier zurückgenommen.
pub fn video_bild(pfad: &Path, stelle_ms: u64) -> Result<DynamicImage, WicFehler> {
    let r: Roh = aufrufen("videoBild", pfad, serde_json::json!({ "stelleMs": stelle_ms }))?;
    let bild = DynamicImage::ImageRgb8(r.bild()?);
    Ok(match r.drehung.rem_euclid(360) {
        90 => bild.rotate270(),
        180 => bild.rotate180(),
        270 => bild.rotate90(),
        _ => bild,
    })
}
