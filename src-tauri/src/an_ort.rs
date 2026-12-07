//! Fotos „an Ort und Stelle“ – für das Handy (Entscheidung des Nutzers, 7.12.2026).
//!
//! Die Fotos bleiben, wo sie sind (Kamera-Ordner, WhatsApp …) und sind weiter in der Galerie zu sehen.
//! Die Fotothek liest sie nur und merkt sich in `fotos.datei` den absoluten Pfad – kein doppelter Platz.
//! Sie verändert, verschiebt oder löscht eine solche Datei NIE:
//!   - „Papierkorb leeren“ entfernt das Foto nur aus der Fotothek und blendet es aus (Tabelle `ausgeblendet`),
//!     damit es beim nächsten Durchsehen nicht wiederkommt.
//!   - Umzug und Sicherung lassen solche Dateien, wo sie sind.
//!
//! Durchsehen (`abgleichen`) der gewählten Ordner:
//!   - Jede gefundene Datei steht in `fundstellen` (Pfad, Fingerabdruck, Größe, Änderungszeit). Unveränderte Dateien
//!     werden beim nächsten Mal nicht erneut gelesen – das hält den Start schnell.
//!   - Neue Datei → neues Foto (doppelte am Inhalt erkannt wie beim PC).
//!   - Foto verschoben (alter Ort fehlt, gleicher Inhalt an neuem Ort) → neuer Ort wird gemerkt; Alben usw. bleiben.
//!   - Inhalt an gleicher Stelle geändert (z. B. in der Galerie bearbeitet) → Foto wird aufgefrischt, Alben usw. bleiben.
//!   - Datei gelöscht → das Foto bleibt mit Alben usw. in der Fotothek; gezählt als „fehlt“.
//!   - Versteckte Dateien (Name beginnt mit „.“) zählen nicht: So legt Android Fotos in seinen Papierkorb
//!     (`.trashed-…`) und halb gespeicherte Fotos ab (`.pending-…`).
//!
//! Welche Ordner durchgesehen werden, steht in der Einstellung `handy_ordner` (Liste der Pfade).

use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::bibliothek::Bibliothek;
use crate::fehler::Ergebnis;
use crate::hinzufuegen::{self, Ablage, Ausgang, Phase};
use crate::protokoll;
use crate::ordner::{OrdnerAlben, OrdnerAlbenErgebnis};

/// Einstellung: die gewählten Ordner (JSON-Liste der Pfade)
pub const ORDNER: &str = "handy_ordner";

/// Einstellung: mit welchem Stand der Leser die Ordner zuletzt durchgesehen wurden.
pub const LESER: &str = "handy_leser";
/// Erhöhen, wenn die Fotothek neue Formate lesen kann (2 = HEIC und Video-Standbilder auf dem Handy, Etappe A5):
/// Dateien, die bisher nicht aufgenommen werden konnten, werden dann einmal neu gelesen.
pub const LESER_STAND: &str = "2";

/// Liegt das Foto an Ort und Stelle (absoluter Pfad) statt in `library/…`?
pub fn ist_an_ort(datei: &str) -> bool {
    Path::new(datei).is_absolute()
}

#[derive(Debug, Default, Clone, Serialize, PartialEq, Eq)]
pub struct Abgleich {
    /// Neu aufgenommen
    pub neu: usize,
    /// Verschoben und am neuen Ort wiedergefunden
    pub wiedergefunden: usize,
    /// An gleicher Stelle verändert (z. B. in der Galerie bearbeitet) und aufgefrischt
    pub aufgefrischt: usize,
    /// Nummern der aufgefrischten Fotos (die Oberfläche lädt ihre Bilder neu)
    pub aufgefrischte: Vec<i64>,
    /// Fotos, deren Datei es nicht mehr gibt (bleiben mit Alben usw. in der Fotothek)
    pub fehlen: usize,
    pub beschaedigt: usize,
    pub nicht_lesbar: usize,
}

/// Größe und Änderungszeit – ändert sich eins davon, wird die Datei neu gelesen.
fn kennung(pfad: &Path) -> Option<(u64, String)> {
    let m = fs::metadata(pfad).ok()?;
    let zeit = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((m.len(), format!("{}.{:09}", zeit.as_secs(), zeit.subsec_nanos())))
}

/// Die gewählten Ordner durchsehen und die Fotothek auf den Stand bringen (siehe Modulbeschreibung).
/// `melden(phase, erledigt, gesamt)` und `neu_eingetragen()` wie beim Hinzufügen.
pub fn abgleichen(
    bib: &Bibliothek,
    ordner: &[PathBuf],
    mut melden: impl FnMut(Phase, usize, usize),
    mut neu_eingetragen: impl FnMut(),
) -> Ergebnis<Abgleich> {
    melden(Phase::Suchen, 0, 0);
    bib.uebergangene_vergessen()?;
    let dateien = hinzufuegen::dateien_sammeln(ordner, bib.wurzel());
    let bekannt = bib.fundstellen()?;
    let mut gefunden = HashSet::new();
    // Nur neue oder veränderte Dateien werden gelesen
    let mut offen = Vec::new();
    for d in dateien {
        if d.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
            continue; // Androids Papierkorb (.trashed-…) und halb gespeicherte Fotos (.pending-…)
        }
        let Some((groesse, geaendert)) = kennung(&d) else { continue };
        let schluessel = d.to_string_lossy().into_owned();
        let alt = bekannt.get(&schluessel);
        let unveraendert = alt.is_some_and(|(_, g, z)| *g == groesse && *z == geaendert);
        gefunden.insert(schluessel.clone());
        if !unveraendert {
            offen.push((d, schluessel, geaendert, alt.map(|(sha, _, _)| sha.clone())));
        }
    }

    let mut erg = Abgleich::default();
    let gesamt = offen.len();
    for (i, (datei, schluessel, geaendert, alter_sha)) in offen.into_iter().enumerate() {
        melden(Phase::Kopieren, i, gesamt);
        let (sha, groesse) = match hinzufuegen::sha256_datei(&datei) {
            Ok(x) => x,
            Err(e) => {
                protokoll::schreiben(&format!("Nicht lesbar {}: {e}", datei.display()));
                erg.nicht_lesbar += 1;
                continue;
            }
        };
        bib.fundstelle_setzen(&schluessel, &sha, groesse, &geaendert)?;

        // Inhalt an gleicher Stelle verändert → das Foto dort auffrischen
        if let Some(alt) = alter_sha.filter(|a| *a != sha) {
            if let Some(id) = bib.an_ort_auffrischen(&schluessel, &alt, &sha, groesse)? {
                erg.aufgefrischt += 1;
                erg.aufgefrischte.push(id);
                neu_eingetragen();
                continue;
            }
        }
        if bib.ist_ausgeblendet(&sha)? {
            continue;
        }
        if let Some(id) = bib.id_von_sha(&sha)? {
            // Schon in der Fotothek. War es an Ort und Stelle und liegt dort nicht mehr? → verschoben
            if bib.an_ort_wiedergefunden(id, &schluessel)? {
                erg.wiedergefunden += 1;
            }
            continue;
        }
        match hinzufuegen::eine_datei(bib, &datei, Ablage::AnOrt, Some((sha, groesse))) {
            Ausgang::Neu(_) => {
                erg.neu += 1;
                neu_eingetragen();
            }
            Ausgang::SchonDa(_) | Ausgang::NichtUnterstuetzt | Ausgang::LiveFoto => {}
            Ausgang::Beschaedigt => erg.beschaedigt += 1,
            Ausgang::NichtLesbar | Ausgang::PlatteVoll | Ausgang::ErweiterungFehlt => erg.nicht_lesbar += 1,
        }
    }
    melden(Phase::Kopieren, gesamt, gesamt);

    // Fundstellen von Dateien, die es nicht mehr gibt, vergessen (Dateien in abgewählten Ordnern bleiben gemerkt)
    for schluessel in bekannt.keys().filter(|k| !gefunden.contains(*k)) {
        if !Path::new(schluessel).exists() {
            bib.fundstelle_entfernen(schluessel)?;
        }
    }
    erg.fehlen = bib.an_ort_fehlend()?;
    protokoll::schreiben(&format!("Handy-Fotos abgeglichen: {erg:?}"));
    Ok(erg)
}

/// Gewählte Handy-Ordner wie am PC in Alben einsortieren (nach dem Durchsehen aufrufen, damit alle Fotos da sind).
/// Nur Verweise in der Datenbank – die Dateien bleiben, wo sie sind. Fotos im Papierkorb bleiben draußen.
pub fn in_alben(bib: &Bibliothek, ordner: &[PathBuf], plan: &OrdnerAlben) -> Ergebnis<OrdnerAlbenErgebnis> {
    let zuordnung: Vec<(PathBuf, i64)> = {
        let db = bib.db();
        let mut st = db.prepare(
            "SELECT datei, id FROM fotos WHERE im_papierkorb_seit IS NULL ORDER BY aufnahme_zeit, id",
        )?;
        let z = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        z.collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|(d, _)| ist_an_ort(d))
            .map(|(d, id)| (PathBuf::from(d), id))
            .filter(|(d, _)| ordner.iter().any(|o| d.starts_with(o)))
            .collect()
    };
    let erg = crate::ordner::einsortieren(bib, ordner, &zuordnung, plan)?;
    protokoll::schreiben(&format!("Handy-Ordner in Alben: {erg:?}"));
    Ok(erg)
}

impl Bibliothek {
    /// Die gewählten Ordner; `None`, solange noch nie gewählt wurde (dann schlägt die Oberfläche „Kamera“ vor).
    pub fn an_ort_ordner(&self) -> Ergebnis<Option<Vec<PathBuf>>> {
        Ok(self.einstellung(ORDNER)?.map(|w| {
            serde_json::from_str::<Vec<String>>(&w).unwrap_or_default().into_iter().map(PathBuf::from).collect()
        }))
    }

    pub fn an_ort_ordner_setzen(&self, ordner: &[String]) -> Ergebnis<()> {
        let mut liste: Vec<&String> = ordner.iter().filter(|o| Path::new(o).is_absolute()).collect();
        liste.sort();
        liste.dedup();
        let wert = serde_json::to_string(&liste).map_err(|e| crate::fehler::Fehler::Sonstiges(e.to_string()))?;
        self.einstellung_setzen(ORDNER, &wert)?;
        protokoll::schreiben(&format!("Handy-Ordner gewählt: {}", liste.len()));
        Ok(())
    }

    /// Alle Fundstellen: Pfad → (Fingerabdruck, Größe, Änderungszeit)
    pub fn fundstellen(&self) -> Ergebnis<HashMap<String, (String, u64, String)>> {
        let db = self.db();
        let mut st = db.prepare("SELECT datei, sha256, groesse, geaendert FROM fundstellen")?;
        let z = st.query_map([], |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get::<_, i64>(2)? as u64, r.get(3)?))))?;
        Ok(z.collect::<Result<_, _>>()?)
    }

    fn fundstelle_setzen(&self, datei: &str, sha256: &str, groesse: u64, geaendert: &str) -> Ergebnis<()> {
        self.db().execute(
            "INSERT INTO fundstellen (datei, sha256, groesse, geaendert) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(datei) DO UPDATE SET sha256 = excluded.sha256, groesse = excluded.groesse, geaendert = excluded.geaendert",
            params![datei, sha256, groesse as i64, geaendert],
        )?;
        Ok(())
    }

    fn fundstelle_entfernen(&self, datei: &str) -> Ergebnis<()> {
        self.db().execute("DELETE FROM fundstellen WHERE datei = ?1", [datei])?;
        Ok(())
    }

    /// Neuer Leser-Stand: Fundstellen von Dateien vergessen, die nicht in der Fotothek sind (und nicht ausgeblendet),
    /// damit sie beim Durchsehen noch einmal gelesen werden – einmal je Stand.
    fn uebergangene_vergessen(&self) -> Ergebnis<()> {
        if self.einstellung(LESER)?.as_deref() == Some(LESER_STAND) {
            return Ok(());
        }
        let n = self.db().execute(
            "DELETE FROM fundstellen
             WHERE sha256 NOT IN (SELECT sha256 FROM fotos) AND sha256 NOT IN (SELECT sha256 FROM ausgeblendet)",
            [],
        )?;
        self.einstellung_setzen(LESER, LESER_STAND)?;
        protokoll::schreiben(&format!("Handy-Leser Stand {LESER_STAND}: {n} übergangene Dateien werden neu gelesen"));
        Ok(())
    }

    pub fn ist_ausgeblendet(&self, sha256: &str) -> Ergebnis<bool> {
        let db = self.db();
        Ok(db.query_row("SELECT 1 FROM ausgeblendet WHERE sha256 = ?1", [sha256], |_| Ok(())).optional()?.is_some())
    }

    /// Foto an Ort und Stelle aus der Fotothek entfernt (Papierkorb geleert): beim Durchsehen nicht wieder aufnehmen.
    pub(crate) fn ausblenden(tx: &rusqlite::Transaction, sha256: &str) -> Ergebnis<()> {
        tx.execute(
            "INSERT OR IGNORE INTO ausgeblendet (sha256, seit) VALUES (?1, ?2)",
            params![sha256, crate::alben::jetzt_genau()],
        )?;
        Ok(())
    }

    /// Liegt das Foto an Ort und Stelle und fehlt seine Datei, wird `neuer_ort` gemerkt. Rückgabe: umgemerkt?
    fn an_ort_wiedergefunden(&self, id: i64, neuer_ort: &str) -> Ergebnis<bool> {
        let db = self.db();
        let datei: String = db.query_row("SELECT datei FROM fotos WHERE id = ?1", [id], |r| r.get(0))?;
        if !ist_an_ort(&datei) || datei == neuer_ort || Path::new(&datei).exists() {
            return Ok(false);
        }
        db.execute("UPDATE fotos SET datei = ?2 WHERE id = ?1", params![id, neuer_ort])?;
        protokoll::schreiben(&format!("Foto {id} wiedergefunden"));
        Ok(true)
    }

    /// Die Datei an `datei` hat jetzt anderen Inhalt (in der Galerie bearbeitet o. Ä.): Das Foto dort übernimmt
    /// den neuen Inhalt, Alben, Herz, Schlagwörter usw. bleiben. Rückgabe: Nummer des aufgefrischten Fotos
    fn an_ort_auffrischen(&self, datei: &str, alter_sha: &str, neuer_sha: &str, groesse: u64) -> Ergebnis<Option<i64>> {
        let id: Option<i64> = {
            let db = self.db();
            db.query_row("SELECT id FROM fotos WHERE datei = ?1 AND sha256 = ?2", params![datei, alter_sha], |r| r.get(0))
                .optional()?
        };
        let Some(id) = id else { return Ok(None) };
        // Gibt es den neuen Inhalt schon als eigenes Foto, bleibt alles, wie es ist
        if self.id_von_sha(neuer_sha)?.is_some() {
            return Ok(None);
        }
        let info = crate::bildinfo::lesen(Path::new(datei)).ok();
        let mut db = self.db();
        let tx = db.transaction()?;
        tx.execute(
            "UPDATE fotos SET sha256 = ?2, groesse = ?3, vorschau = 0 WHERE id = ?1",
            params![id, neuer_sha, groesse as i64],
        )?;
        if let Some(i) = info {
            tx.execute(
                "UPDATE fotos SET breite = ?2, hoehe = ?3, ausrichtung = ?4 WHERE id = ?1",
                params![id, i.breite, i.hoehe, i.ausrichtung],
            )?;
        }
        // Kameradaten werden im Hintergrund neu gelesen
        tx.execute("DELETE FROM foto_kameradaten WHERE foto_id = ?1", [id])?;
        tx.commit()?;
        protokoll::schreiben(&format!("Foto {id} an Ort und Stelle verändert – aufgefrischt"));
        Ok(Some(id))
    }

    /// Wie viele Fotos an Ort und Stelle (nicht im Papierkorb) haben keine Datei mehr?
    pub fn an_ort_fehlend(&self) -> Ergebnis<usize> {
        let dateien: Vec<String> = {
            let db = self.db();
            let mut st = db.prepare("SELECT datei FROM fotos WHERE im_papierkorb_seit IS NULL")?;
            let z = st.query_map([], |r| r.get(0))?;
            z.collect::<Result<_, _>>()?
        };
        Ok(dateien.iter().filter(|d| ist_an_ort(d) && !Path::new(d).exists()).count())
    }
}
