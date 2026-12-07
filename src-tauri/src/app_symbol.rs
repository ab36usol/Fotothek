//! App-Symbol wählen – nur auf dem Handy (Android): „Sofortbild“ (Standard) oder „Fotostapel“.
//! Android kennt dafür je Symbol einen eigenen Eingang (activity-alias); umgeschaltet wird in
//! `gen/android/app/src/main/java/de/fotothek/app/SymbolPlugin.kt`. Auf dem PC gibt es nur ein Symbol.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Runtime};

use crate::fehler::Fehler;

/// Die wählbaren Symbole (Namen wie in AndroidManifest.xml und SymbolPlugin.kt).
pub const NAMEN: [&str; 2] = ["Sofortbild", "Fotostapel"];

#[cfg(target_os = "android")]
struct Symbol<R: Runtime>(tauri::plugin::PluginHandle<R>);

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("app-symbol")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                use tauri::Manager;
                let griff = _api.register_android_plugin("de.fotothek.app", "SymbolPlugin")?;
                _app.manage(Symbol(griff));
            }
            Ok(())
        })
        .build()
}

/// Gewähltes Symbol; `None` auf dem PC (dort gibt es keine Wahl).
pub fn lesen<R: Runtime>(app: &AppHandle<R>) -> Result<Option<String>, Fehler> {
    #[cfg(target_os = "android")]
    {
        use tauri::Manager;
        #[derive(serde::Deserialize)]
        struct Antwort {
            name: String,
        }
        let griff = app.state::<Symbol<R>>();
        let a: Antwort = griff.0.run_mobile_plugin("lesen", ()).map_err(|e| Fehler::Sonstiges(e.to_string()))?;
        Ok(Some(a.name))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(None)
    }
}

pub fn setzen<R: Runtime>(app: &AppHandle<R>, name: &str) -> Result<(), Fehler> {
    if !NAMEN.contains(&name) {
        return Err(Fehler::Sonstiges(format!("Unbekanntes App-Symbol: {name}")));
    }
    #[cfg(target_os = "android")]
    {
        use tauri::Manager;
        let griff = app.state::<Symbol<R>>();
        let _: serde_json::Value = griff
            .0
            .run_mobile_plugin("setzen", serde_json::json!({ "name": name }))
            .map_err(|e| Fehler::Sonstiges(e.to_string()))?;
        protokoll_schreiben(name);
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Err(Fehler::Sonstiges("App-Symbol lässt sich nur auf dem Handy wählen".into()))
    }
}

#[cfg(target_os = "android")]
fn protokoll_schreiben(name: &str) {
    crate::protokoll::schreiben(&format!("App-Symbol: {name}"));
}
