//! Fotos auf dem Handy (nur Android): Erlaubnis erfragen und Ordner mit Fotos auflisten.
//! Die Android-Seite steht in `gen/android/app/src/main/java/de/fotothek/app/FotosPlugin.kt`;
//! das Durchsehen der gewählten Ordner macht `an_ort::abgleichen` (gleich auf PC und Handy).
//! Auf dem PC liefert `erlaubnis` `None` – dort gibt es diesen Teil der Oberfläche nicht.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Runtime};

use crate::fehler::Fehler;

/// Ein Ordner mit Fotos auf dem Handy (z. B. „Camera“)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandyOrdner {
    pub pfad: String,
    pub name: String,
    pub anzahl: u32,
}

#[cfg(target_os = "android")]
struct Fotos<R: Runtime>(tauri::plugin::PluginHandle<R>);

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("handy-fotos")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let griff = _api.register_android_plugin("de.fotothek.app", "FotosPlugin")?;
                _app.manage(Fotos(griff));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
async fn aufrufen<R: Runtime, T: serde::de::DeserializeOwned>(
    app: &AppHandle<R>,
    befehl: &str,
    daten: serde_json::Value,
) -> Result<T, Fehler> {
    use tauri::Manager;
    let griff = app.state::<Fotos<R>>();
    griff.0.run_mobile_plugin_async(befehl, daten).await.map_err(|e| Fehler::Sonstiges(e.to_string()))
}

#[derive(Deserialize)]
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
struct Erlaubnis {
    erlaubnis: String,
}

/// "alle", "teilweise" oder "keine"; `None` auf dem PC.
pub async fn erlaubnis<R: Runtime>(app: &AppHandle<R>) -> Result<Option<String>, Fehler> {
    #[cfg(target_os = "android")]
    {
        let a: Erlaubnis = aufrufen(app, "erlaubnis", serde_json::Value::Null).await?;
        Ok(Some(a.erlaubnis))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(None)
    }
}

/// Fragt (falls nötig) nach der Erlaubnis und gibt den neuen Stand zurück.
pub async fn erfragen<R: Runtime>(app: &AppHandle<R>) -> Result<String, Fehler> {
    #[cfg(target_os = "android")]
    {
        let a: Erlaubnis = aufrufen(app, "erfragen", serde_json::Value::Null).await?;
        crate::protokoll::schreiben(&format!("Handy-Fotos: Erlaubnis {}", a.erlaubnis));
        Ok(a.erlaubnis)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err(nur_handy())
    }
}

/// Seite der Fotothek in den Handy-Einstellungen öffnen (wenn Android nicht mehr selbst fragt).
pub async fn einstellungen_oeffnen<R: Runtime>(app: &AppHandle<R>) -> Result<(), Fehler> {
    #[cfg(target_os = "android")]
    {
        let _: serde_json::Value = aufrufen(app, "einstellungenOeffnen", serde_json::Value::Null).await?;
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err(nur_handy())
    }
}

/// Detailkarten über die Dateiauswahl von Android holen: Android kopiert sie nach `ziel` (Kartenordner).
/// Rückgabe: (kopierte Datei, Name der gewählten Datei); leer, wenn nichts gewählt wurde.
pub async fn karten_holen<R: Runtime>(app: &AppHandle<R>, ziel: &Path) -> Result<Vec<(PathBuf, String)>, Fehler> {
    #[cfg(target_os = "android")]
    {
        #[derive(Deserialize)]
        struct Datei {
            pfad: PathBuf,
            name: String,
        }
        #[derive(Deserialize)]
        struct Antwort {
            dateien: Vec<Datei>,
        }
        use tauri::Manager;
        let griff = app.state::<Fotos<R>>();
        let a: Antwort = griff
            .0
            .run_mobile_plugin_async("kartenHolen", serde_json::json!({ "ziel": ziel }))
            .await
            .map_err(|e| {
                let text = e.to_string();
                if text.contains("platz:") { Fehler::PlatteVoll } else { Fehler::Sonstiges(text) }
            })?;
        Ok(a.dateien.into_iter().map(|d| (d.pfad, d.name)).collect())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, ziel);
        Err(nur_handy())
    }
}

/// Die vorbereiteten Druckseiten mit dem Druckdienst von Android drucken; kehrt zurück, wenn Android fertig ist.
pub async fn drucken<R: Runtime>(app: &AppHandle<R>, titel: &str) -> Result<(), Fehler> {
    #[cfg(target_os = "android")]
    {
        let _: serde_json::Value = aufrufen(app, "drucken", serde_json::json!({ "titel": titel })).await?;
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, titel);
        Err(nur_handy())
    }
}

/// Fertige Kopien über „Teilen“ von Android anbieten (die gewählte App verschickt sie, nicht die Fotothek).
pub async fn teilen<R: Runtime>(app: &AppHandle<R>, dateien: Vec<String>, titel: &str) -> Result<(), Fehler> {
    #[cfg(target_os = "android")]
    {
        let _: serde_json::Value = aufrufen(app, "teilen", serde_json::json!({ "dateien": dateien, "titel": titel })).await?;
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, dateien, titel);
        Err(nur_handy())
    }
}

/// Angaben-Datei mit „Speichern unter“ von Android ablegen (z. B. in „Downloads“ oder auf dem PC per Kabel).
/// `quelle` ist die fertige Datei im eigenen Ordner der Fotothek. Rückgabe: gespeichert (false = abgebrochen).
pub async fn angaben_ablegen<R: Runtime>(app: &AppHandle<R>, quelle: &Path, name: &str) -> Result<bool, Fehler> {
    #[cfg(target_os = "android")]
    {
        #[derive(Deserialize)]
        struct Antwort {
            gespeichert: bool,
        }
        let a: Antwort = aufrufen(app, "angabenAblegen", serde_json::json!({ "quelle": quelle, "name": name })).await?;
        Ok(a.gespeichert)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, quelle, name);
        Err(nur_handy())
    }
}

/// Eine Angaben-Datei über die Dateiauswahl von Android holen; Android kopiert sie nach `ziel`.
/// Rückgabe: false = nichts gewählt.
pub async fn angaben_holen<R: Runtime>(app: &AppHandle<R>, ziel: &Path) -> Result<bool, Fehler> {
    #[cfg(target_os = "android")]
    {
        #[derive(Deserialize)]
        struct Antwort {
            gewaehlt: bool,
        }
        let a: Antwort = aufrufen(app, "angabenHolen", serde_json::json!({ "ziel": ziel })).await?;
        Ok(a.gewaehlt)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, ziel);
        Err(nur_handy())
    }
}

/// Alle Ordner mit Fotos oder Videos, die meisten zuerst.
pub async fn ordner<R: Runtime>(app: &AppHandle<R>) -> Result<Vec<HandyOrdner>, Fehler> {
    #[cfg(target_os = "android")]
    {
        #[derive(Deserialize)]
        struct Antwort {
            ordner: Vec<HandyOrdner>,
        }
        let a: Antwort = aufrufen(app, "ordner", serde_json::Value::Null).await?;
        Ok(a.ordner)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err(nur_handy())
    }
}

/// Vollbild auf dem Handy: Uhrzeit- und Gestenleiste aus- bzw. wieder einblenden.
#[cfg(target_os = "android")]
pub async fn vollbild<R: Runtime>(app: &AppHandle<R>, an: bool) -> Result<(), Fehler> {
    let _: serde_json::Value = aufrufen(app, "vollbild", serde_json::json!({ "an": an })).await?;
    Ok(())
}

#[cfg(not(target_os = "android"))]
fn nur_handy() -> Fehler {
    Fehler::Sonstiges("Nur auf dem Handy".into())
}
