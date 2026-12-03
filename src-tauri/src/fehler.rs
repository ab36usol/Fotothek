//! Fehlerarten des Programmkerns. Technische Details landen nur im Protokoll,
//! die Oberfläche zeigt eigene, freundliche Texte.

use std::fmt;

#[derive(Debug)]
pub enum Fehler {
    Datei(std::io::Error),
    Datenbank(rusqlite::Error),
    /// Die Bibliothek wurde mit einer neueren Programmversion angelegt.
    NeuereVersion,
    NichtGefunden,
    /// Albumname ist leer.
    NameLeer,
    /// Es gibt schon ein Album mit diesem Namen.
    NameVorhanden,
    /// Ein Album kann nicht in sich selbst oder in eines seiner Unteralben verschoben werden.
    ZielUngueltig,
    /// Auf der Festplatte (oder dem USB-Stick) ist kein Platz mehr.
    PlatteVoll,
    /// Sicherung bzw. neuer Speicherort läge in der Bibliothek selbst (oder umgekehrt).
    SicherungInBibliothek,
    /// Der gewählte Ordner ist nicht leer und auch keine Fotothek.
    OrdnerNichtLeer,
    Sonstiges(String),
}

pub type Ergebnis<T> = Result<T, Fehler>;

impl fmt::Display for Fehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fehler::Datei(e) => write!(f, "Dateifehler: {e}"),
            Fehler::Datenbank(e) => write!(f, "Datenbankfehler: {e}"),
            Fehler::NeuereVersion => write!(f, "Bibliothek stammt aus einer neueren Programmversion"),
            Fehler::NichtGefunden => write!(f, "nicht gefunden"),
            Fehler::NameLeer => write!(f, "Albumname leer"),
            Fehler::NameVorhanden => write!(f, "Albumname schon vorhanden"),
            Fehler::ZielUngueltig => write!(f, "Album kann nicht in sich selbst verschoben werden"),
            Fehler::PlatteVoll => write!(f, "Festplatte voll"),
            Fehler::SicherungInBibliothek => write!(f, "Ziel liegt in der Bibliothek oder umgekehrt"),
            Fehler::OrdnerNichtLeer => write!(f, "Ordner ist nicht leer und keine Fotothek"),
            Fehler::Sonstiges(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for Fehler {}

impl From<std::io::Error> for Fehler {
    fn from(e: std::io::Error) -> Self {
        Fehler::Datei(e)
    }
}

impl From<rusqlite::Error> for Fehler {
    fn from(e: rusqlite::Error) -> Self {
        match e {
            rusqlite::Error::QueryReturnedNoRows => Fehler::NichtGefunden,
            andere => Fehler::Datenbank(andere),
        }
    }
}

/// Für Tauri-Befehle: Details protokollieren, nach außen nur ein kurzes Kennwort.
impl serde::Serialize for Fehler {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        crate::protokoll::schreiben(&format!("Fehler: {self}"));
        let kennung = match self {
            Fehler::NeuereVersion => "neuere_version",
            Fehler::NichtGefunden => "nicht_gefunden",
            Fehler::NameLeer => "name_leer",
            Fehler::NameVorhanden => "name_vorhanden",
            Fehler::ZielUngueltig => "ziel_ungueltig",
            Fehler::PlatteVoll => "platte_voll",
            Fehler::SicherungInBibliothek => "in_bibliothek",
            Fehler::OrdnerNichtLeer => "nicht_leer",
            Fehler::Datei(e) if ist_platte_voll(e) => "platte_voll",
            Fehler::Datei(e) if e.kind() == std::io::ErrorKind::PermissionDenied => "kein_zugriff",
            _ => "allgemein",
        };
        s.serialize_str(kennung)
    }
}

/// Ist das ein „Festplatte voll“-Fehler?
pub fn ist_platte_voll(e: &std::io::Error) -> bool {
    // Windows: ERROR_HANDLE_DISK_FULL (39), ERROR_DISK_FULL (112); Unix: ENOSPC (28)
    matches!(e.raw_os_error(), Some(39) | Some(112)) || (cfg!(unix) && e.raw_os_error() == Some(28))
        || e.kind() == std::io::ErrorKind::StorageFull
}
