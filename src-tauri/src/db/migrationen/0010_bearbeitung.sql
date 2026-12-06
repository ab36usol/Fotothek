-- Version 10: Fotos bearbeiten ohne Originalverlust (Drehen, Zuschneiden, Helligkeit, Kontrast, Farbstärke, Wärme).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.
--
-- Nur die Angaben stehen hier; die Fotodatei bleibt unverändert. Anzeige und Vorschaubild werden daraus berechnet.
-- Ohne Eintrag (oder nach „Original wiederherstellen“) gilt das Original.

CREATE TABLE foto_bearbeitung (
    foto_id      INTEGER PRIMARY KEY REFERENCES fotos (id) ON DELETE CASCADE,
    drehung      INTEGER NOT NULL DEFAULT 0,   -- im Uhrzeigersinn: 0, 90, 180, 270
    ausschnitt_x REAL    NOT NULL DEFAULT 0,   -- Ausschnitt im gedrehten Foto als Anteile (0–1)
    ausschnitt_y REAL    NOT NULL DEFAULT 0,
    ausschnitt_b REAL    NOT NULL DEFAULT 1,
    ausschnitt_h REAL    NOT NULL DEFAULT 1,
    helligkeit   REAL    NOT NULL DEFAULT 0,   -- Schieberegler −100 … 100
    kontrast     REAL    NOT NULL DEFAULT 0,
    farbe        REAL    NOT NULL DEFAULT 0,
    waerme       REAL    NOT NULL DEFAULT 0,
    geaendert_am TEXT    NOT NULL
);
