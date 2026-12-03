//! Sortieren von Fotos nach Merkmalen (Datum, Dateiname, Kamera, Brennweite …).
//!
//! Sortieren ist immer nur eine Ansicht: Die eigene Reihenfolge eines Albums (`album_fotos.position`)
//! wird dabei nie verändert. Fotos ohne das jeweilige Merkmal (z. B. ohne Kameradaten) stehen immer
//! am Ende – auch bei umgekehrter Richtung. Bei Gleichstand entscheidet das Aufnahmedatum,
//! danach die eigene Reihenfolge, damit die Anzeige stabil bleibt.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

use crate::bibliothek::FotoKurz;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sortierung {
    /// Von Hand festgelegt (nur in Alben)
    #[default]
    Eigene,
    /// Aufnahmedatum, älteste zuerst
    Datum,
    /// Ursprünglicher Dateiname, A → Z (IMG_2 vor IMG_10)
    Name,
    /// Zeitpunkt des Hinzufügens zum Album, zuerst hinzugefügte zuerst
    Hinzugefuegt,
    /// Sterne, beste zuerst
    Bewertung,
    /// Kamera A → Z
    Kamera,
    /// Objektiv A → Z
    Objektiv,
    /// Brennweite, kurz → lang
    Brennweite,
    /// Blende, offen (kleine Zahl) → geschlossen
    Blende,
    /// Belichtungszeit, kurz → lang
    Belichtungszeit,
    /// ISO, niedrig → hoch
    Iso,
}

impl Sortierung {
    pub const ALLE: [Sortierung; 11] = [
        Sortierung::Eigene,
        Sortierung::Datum,
        Sortierung::Name,
        Sortierung::Hinzugefuegt,
        Sortierung::Bewertung,
        Sortierung::Kamera,
        Sortierung::Objektiv,
        Sortierung::Brennweite,
        Sortierung::Blende,
        Sortierung::Belichtungszeit,
        Sortierung::Iso,
    ];

    /// Kennwort für die Datenbank (gleich wie in der Oberfläche).
    pub fn als_text(self) -> &'static str {
        match self {
            Sortierung::Eigene => "eigene",
            Sortierung::Datum => "datum",
            Sortierung::Name => "name",
            Sortierung::Hinzugefuegt => "hinzugefuegt",
            Sortierung::Bewertung => "bewertung",
            Sortierung::Kamera => "kamera",
            Sortierung::Objektiv => "objektiv",
            Sortierung::Brennweite => "brennweite",
            Sortierung::Blende => "blende",
            Sortierung::Belichtungszeit => "belichtungszeit",
            Sortierung::Iso => "iso",
        }
    }

    /// Unbekanntes (z. B. aus einer neueren Programmversion) wird zur eigenen Reihenfolge.
    pub fn aus_text(s: &str) -> Sortierung {
        Sortierung::ALLE.into_iter().find(|x| x.als_text() == s).unwrap_or_default()
    }
}

/// Alles, wonach sortiert werden kann.
#[derive(Debug, Clone)]
pub struct SortierFoto {
    pub kurz: FotoKurz,
    /// Stelle in der eigenen Reihenfolge
    pub position: i64,
    pub name: String,
    pub hinzugefuegt: String,
    pub kamera: Option<String>,
    pub objektiv: Option<String>,
    pub brennweite: Option<f64>,
    pub blende: Option<f64>,
    pub belichtungszeit: Option<f64>,
    pub iso: Option<i64>,
    pub bewertung: Option<i64>,
}

/// „Canon EOS R6“ – Hersteller nicht doppelt nennen (wie in der Oberfläche).
pub fn kamera_name(hersteller: Option<&str>, modell: Option<&str>) -> Option<String> {
    let h = hersteller.map(str::trim).filter(|s| !s.is_empty());
    let m = modell.map(str::trim).filter(|s| !s.is_empty());
    match (h, m) {
        (None, None) => None,
        (Some(h), None) => Some(h.to_string()),
        (None, Some(m)) => Some(m.to_string()),
        (Some(h), Some(m)) => {
            let erstes = h.split_whitespace().next().unwrap_or("").to_lowercase();
            if m.to_lowercase().starts_with(&erstes) {
                Some(m.to_string())
            } else {
                Some(format!("{h} {m}"))
            }
        }
    }
}

fn falten(c: char) -> char {
    match c {
        'ä' | 'á' | 'à' | 'â' => 'a',
        'ö' | 'ó' | 'ò' | 'ô' => 'o',
        'ü' | 'ú' | 'ù' | 'û' => 'u',
        'é' | 'è' | 'ê' => 'e',
        'ß' => 's',
        andere => andere,
    }
}

/// Vergleich wie im Explorer: Groß/klein egal, Umlaute wie Grundbuchstaben, Zahlen nach ihrem Wert
/// („IMG_2“ vor „IMG_10“).
pub fn natuerlich(a: &str, b: &str) -> Ordering {
    let a: Vec<char> = a.chars().flat_map(char::to_lowercase).map(falten).collect();
    let b: Vec<char> = b.chars().flat_map(char::to_lowercase).map(falten).collect();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let si = i;
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            let sj = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let za: String = a[si..i].iter().collect();
            let zb: String = b[sj..j].iter().collect();
            let (ka, kb) = (za.trim_start_matches('0'), zb.trim_start_matches('0'));
            let o = ka.len().cmp(&kb.len()).then_with(|| ka.cmp(kb));
            if o != Ordering::Equal {
                return o;
            }
        } else {
            if a[i] != b[j] {
                return a[i].cmp(&b[j]);
            }
            i += 1;
            j += 1;
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

/// Vergleicht zwei vielleicht fehlende Werte; Fehlendes kommt immer ans Ende.
fn mit_luecken<T>(a: &Option<T>, b: &Option<T>, umgekehrt: bool, f: impl Fn(&T, &T) -> Ordering) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => {
            let o = f(x, y);
            if umgekehrt {
                o.reverse()
            } else {
                o
            }
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn zahl(a: &f64, b: &f64) -> Ordering {
    a.partial_cmp(b).unwrap_or(Ordering::Equal)
}

fn text(a: &String, b: &String) -> Ordering {
    natuerlich(a, b)
}

/// Sortiert die Fotos. `umgekehrt` dreht die Richtung (bei der eigenen Reihenfolge ohne Wirkung).
pub fn sortieren(fotos: &mut [SortierFoto], nach: Sortierung, umgekehrt: bool) {
    let r = umgekehrt;
    fotos.sort_by(|a, b| {
        let haupt = match nach {
            Sortierung::Eigene => Ordering::Equal,
            Sortierung::Datum => {
                let o = a.kurz.zeit.cmp(&b.kurz.zeit);
                if r {
                    o.reverse()
                } else {
                    o
                }
            }
            Sortierung::Name => {
                let o = natuerlich(&a.name, &b.name);
                if r {
                    o.reverse()
                } else {
                    o
                }
            }
            Sortierung::Hinzugefuegt => {
                let o = a.hinzugefuegt.cmp(&b.hinzugefuegt).then(a.position.cmp(&b.position));
                if r {
                    o.reverse()
                } else {
                    o
                }
            }
            // Beste zuerst; „abgelehnt“ (−1) ganz hinten vor „ohne Bewertung“
            Sortierung::Bewertung => mit_luecken(&a.bewertung, &b.bewertung, r, |x, y| y.cmp(x)),
            Sortierung::Kamera => mit_luecken(&a.kamera, &b.kamera, r, text),
            Sortierung::Objektiv => mit_luecken(&a.objektiv, &b.objektiv, r, text),
            Sortierung::Brennweite => mit_luecken(&a.brennweite, &b.brennweite, r, zahl),
            Sortierung::Blende => mit_luecken(&a.blende, &b.blende, r, zahl),
            Sortierung::Belichtungszeit => mit_luecken(&a.belichtungszeit, &b.belichtungszeit, r, zahl),
            Sortierung::Iso => mit_luecken(&a.iso, &b.iso, r, |x, y| x.cmp(y)),
        };
        let datum_danach = if nach == Sortierung::Eigene { Ordering::Equal } else { a.kurz.zeit.cmp(&b.kurz.zeit) };
        haupt
            .then(datum_danach)
            .then(a.position.cmp(&b.position))
            .then(a.kurz.id.cmp(&b.kurz.id))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natuerliche_reihenfolge_wie_im_explorer() {
        let mut namen = vec!["IMG_10.jpg", "img_2.jpg", "IMG_1.jpg", "Äpfel.jpg", "Birne.jpg", "IMG_002.jpg", "apfel.jpg"];
        namen.sort_by(|a, b| natuerlich(a, b).then(a.cmp(b)));
        assert_eq!(namen, vec!["apfel.jpg", "Äpfel.jpg", "Birne.jpg", "IMG_1.jpg", "IMG_002.jpg", "img_2.jpg", "IMG_10.jpg"]);
    }

    #[test]
    fn kennwoerter_hin_und_zurueck() {
        for s in Sortierung::ALLE {
            assert_eq!(Sortierung::aus_text(s.als_text()), s);
        }
        assert_eq!(Sortierung::aus_text("gibt_es_nicht"), Sortierung::Eigene);
    }

    #[test]
    fn kameraname_ohne_doppelten_hersteller() {
        assert_eq!(kamera_name(Some("Canon"), Some("Canon EOS R6")).as_deref(), Some("Canon EOS R6"));
        assert_eq!(kamera_name(Some("NIKON CORPORATION"), Some("NIKON Z 6_2")).as_deref(), Some("NIKON Z 6_2"));
        assert_eq!(kamera_name(Some("FUJIFILM"), Some("X-T5")).as_deref(), Some("FUJIFILM X-T5"));
        assert_eq!(kamera_name(Some(" "), None), None);
    }
}
