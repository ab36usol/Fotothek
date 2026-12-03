//! Ganze Ordner hinzufügen und dabei gleich in Alben einsortieren.
//!
//! - Vorher ansehen: wie viele Fotos, wie viele Unterordner mit Fotos (für die Rückfrage in der Oberfläche).
//! - Danach einsortieren: jeder Ordner wird ein Album (oder ein vorhandenes Album wird gewählt);
//!   auf Wunsch werden Unterordner zu Unteralben („Urlaub Italien“ → „Lucca“, „Genua“).
//! - Gibt es ein Album mit dem Namen an dieser Stelle schon, kommen die Fotos dazu (nichts doppelt).
//! - Wie immer nur Verweise: kein Foto wird doppelt gespeichert, die Originale bleiben unverändert.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::bibliothek::Bibliothek;
use crate::bildinfo::UNTERSTUETZTE_ENDUNGEN;
use crate::fehler::Ergebnis;
use crate::hinzufuegen::dateien_sammeln;

/// Was in einem Ordner steckt.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct OrdnerInfo {
    pub pfad: String,
    /// Name des Ordners (bei einem Laufwerk z. B. „E:“)
    pub name: String,
    /// Fotos, die die Fotothek öffnen kann (mit allen Unterordnern)
    pub fotos: usize,
    /// Unterordner (beliebig tief), in denen Fotos liegen
    pub unterordner: usize,
    /// Einige Unterordner der ersten Ebene als Beispiel
    pub beispiele: Vec<String>,
}

/// Wohin die Fotos der Ordner kommen.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "art", rename_all = "snake_case")]
pub enum OrdnerZiel {
    /// Neues Album je Ordner, ganz oben. `name` nur bei einem einzigen Ordner (sonst der Ordnername).
    Neu { name: Option<String> },
    /// In ein vorhandenes Album
    Vorhanden { album: i64 },
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrdnerAlben {
    pub ziel: OrdnerZiel,
    /// Unterordner als Unteralben anlegen
    pub unteralben: bool,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct OrdnerAlbenErgebnis {
    /// Das Album des ersten Ordners (zum Öffnen)
    pub album: Option<i64>,
    /// Neu angelegte Alben (mit Unteralben)
    pub alben_neu: usize,
    /// Fotos, die in ein Album gekommen sind
    pub fotos: usize,
}

/// Name eines Ordners für ein Album.
pub fn ordner_name(pfad: &Path) -> String {
    match pfad.file_name() {
        Some(n) => n.to_string_lossy().into_owned(),
        // Laufwerk wie „E:\“
        None => pfad.to_string_lossy().trim_end_matches(['\\', '/']).to_string(),
    }
}

/// Ordner ansehen (Dateien werden nicht geöffnet, nur gezählt). Dateien in `pfade` werden übergangen.
pub fn ansehen(bib: &Bibliothek, pfade: &[PathBuf]) -> Vec<OrdnerInfo> {
    let mut aus = Vec::new();
    for pfad in pfade.iter().filter(|p| p.is_dir()) {
        let dateien = dateien_sammeln(std::slice::from_ref(pfad), bib.wurzel());
        let mut ordner: BTreeSet<PathBuf> = BTreeSet::new();
        let mut erste: BTreeSet<String> = BTreeSet::new();
        let mut fotos = 0;
        for d in &dateien {
            let endung = crate::bildinfo::endung_klein(d);
            if !UNTERSTUETZTE_ENDUNGEN.contains(&endung.as_str()) {
                continue;
            }
            fotos += 1;
            if let Some(rel) = d.parent().and_then(|p| p.strip_prefix(pfad).ok()) {
                if let Some(c) = rel.components().next() {
                    erste.insert(c.as_os_str().to_string_lossy().into_owned());
                    // alle Ebenen dazwischen zählen mit
                    let mut weg = PathBuf::new();
                    for c in rel.components() {
                        weg.push(c);
                        ordner.insert(weg.clone());
                    }
                }
            }
        }
        let mut beispiele: Vec<String> = erste.into_iter().collect();
        beispiele.sort_by(|a, b| crate::sortierung::natuerlich(a, b));
        beispiele.truncate(3);
        aus.push(OrdnerInfo {
            pfad: pfad.to_string_lossy().into_owned(),
            name: ordner_name(pfad),
            fotos,
            unterordner: ordner.len(),
            beispiele,
        });
    }
    aus
}

/// Hinzugefügte Fotos (Datei → Nummer) in Alben einsortieren.
/// `pfade` sind die Pfade, die hinzugefügt wurden (Ordner und einzelne Dateien).
pub fn einsortieren(
    bib: &Bibliothek,
    pfade: &[PathBuf],
    zuordnung: &[(PathBuf, i64)],
    plan: &OrdnerAlben,
) -> Ergebnis<OrdnerAlbenErgebnis> {
    let wurzeln: Vec<&PathBuf> = pfade.iter().filter(|p| p.is_dir()).collect();
    let mut erg = OrdnerAlbenErgebnis::default();
    // Album → Fotos (in der Reihenfolge des Hinzufügens)
    let mut je_album: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    // (Eltern-Album, Name klein) → Album, damit jeder Unterordner nur einmal nachgeschlagen wird
    let mut bekannt: HashMap<(i64, String), i64> = HashMap::new();
    let mut wurzel_alben: Vec<i64> = Vec::new();

    for wurzel in &wurzeln {
        let album = match &plan.ziel {
            OrdnerZiel::Vorhanden { album } => {
                crate::alben::album_da(bib, *album)?;
                *album
            }
            OrdnerZiel::Neu { name } => {
                let name = match name {
                    Some(n) if wurzeln.len() == 1 && !n.trim().is_empty() => n.clone(),
                    _ => ordner_name(wurzel),
                };
                let (id, neu) = bib.album_finden_oder_anlegen(None, &name)?;
                erg.alben_neu += usize::from(neu);
                id
            }
        };
        wurzel_alben.push(album);
    }
    erg.album = wurzel_alben.first().copied().or(match plan.ziel {
        OrdnerZiel::Vorhanden { album } => Some(album),
        OrdnerZiel::Neu { .. } => None,
    });

    for (datei, id) in zuordnung {
        // Zu welchem Ordner gehört die Datei? (der längste passende, falls Ordner ineinander liegen)
        let treffer = wurzeln
            .iter()
            .enumerate()
            .filter(|(_, w)| datei.starts_with(w))
            .max_by_key(|(_, w)| w.components().count());
        let ziel = match treffer {
            Some((i, wurzel)) => {
                let mut album = wurzel_alben[i];
                if plan.unteralben {
                    let rel = datei.parent().and_then(|p| p.strip_prefix(wurzel).ok()).map(Path::to_path_buf).unwrap_or_default();
                    for teil in rel.components() {
                        let name = teil.as_os_str().to_string_lossy().into_owned();
                        let schluessel = (album, name.to_lowercase());
                        album = match bekannt.get(&schluessel) {
                            Some(&a) => a,
                            None => {
                                let (a, neu) = bib.album_finden_oder_anlegen(Some(album), &name)?;
                                erg.alben_neu += usize::from(neu);
                                bekannt.insert(schluessel, a);
                                a
                            }
                        };
                    }
                }
                Some(album)
            }
            // Einzelne Dateien: nur wenn es genau ein Ziel gibt
            None if wurzel_alben.len() == 1 => Some(wurzel_alben[0]),
            None => match plan.ziel {
                OrdnerZiel::Vorhanden { album } => Some(album),
                OrdnerZiel::Neu { .. } => None,
            },
        };
        if let Some(a) = ziel {
            je_album.entry(a).or_default().push(*id);
        }
    }

    let mut alle: BTreeSet<i64> = BTreeSet::new();
    for (album, fotos) in &je_album {
        bib.zu_alben_hinzufuegen(&[*album], fotos)?;
        alle.extend(fotos.iter().copied());
    }
    erg.fotos = alle.len();
    Ok(erg)
}
