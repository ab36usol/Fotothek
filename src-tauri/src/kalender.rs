//! Kalender: Fotos je Aufnahmetag (ohne Papierkorb) – mit Anzahl und einem Titelbild je Tag.
//! Jahre und Monate rechnet die Oberfläche daraus zusammen; so bleibt es auch bei 20.000 Fotos eine kleine Liste.

use serde::Serialize;

use crate::bibliothek::Bibliothek;
use crate::fehler::Ergebnis;

/// Ein Tag mit Fotos.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct KalenderTag {
    /// „JJJJ-MM-TT“
    pub tag: String,
    pub anzahl: i64,
    /// Titelbild: das erste Herz-Foto des Tages, sonst das früheste
    pub foto: i64,
    /// Vorschau-Zustand des Titelbilds (wie `FotoKurz::v`)
    pub v: u8,
}

impl Bibliothek {
    /// Alle Tage mit Fotos, ältester zuerst.
    pub fn kalender(&self) -> Ergebnis<Vec<KalenderTag>> {
        let db = self.db();
        let mut st = db.prepare_cached(
            "SELECT tag, anzahl, id, vorschau FROM (
                 SELECT substr(aufnahme_zeit, 1, 10) AS tag,
                        COUNT(*) OVER (PARTITION BY substr(aufnahme_zeit, 1, 10)) AS anzahl,
                        ROW_NUMBER() OVER (PARTITION BY substr(aufnahme_zeit, 1, 10)
                                           ORDER BY favorit DESC, aufnahme_zeit, id) AS nr,
                        id, vorschau
                 FROM fotos WHERE im_papierkorb_seit IS NULL
             ) WHERE nr = 1 ORDER BY tag",
        )?;
        let z = st.query_map([], |r| Ok(KalenderTag { tag: r.get(0)?, anzahl: r.get(1)?, foto: r.get(2)?, v: r.get(3)? }))?;
        Ok(z.collect::<Result<_, _>>()?)
    }
}
