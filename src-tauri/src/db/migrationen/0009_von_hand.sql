-- Version 9: Datum und Ort von Hand (wenn die Kamera ein falsches Datum oder keinen Ort gespeichert hat).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.
--
-- Wie alles andere stehen diese Angaben nur in der Datenbank – die Fotodatei bleibt unverändert.

-- Ursprüngliches Aufnahmedatum, falls das Datum von Hand geändert wurde (NULL = nie geändert).
-- So lässt sich das ursprüngliche Datum jederzeit wiederherstellen.
ALTER TABLE fotos ADD COLUMN zeit_vorher TEXT;

-- Ort von Hand gesetzt (Ortssuche, von einem anderen Foto übernommen oder auf der Karte gesetzt).
-- Gilt vor den Koordinaten der Kamera; entfernt man ihn, gelten wieder die Koordinaten der Kamera.
CREATE TABLE foto_ort_von_hand (
    foto_id    INTEGER PRIMARY KEY REFERENCES fotos (id) ON DELETE CASCADE,
    breite     REAL NOT NULL,
    laenge     REAL NOT NULL,
    gesetzt_am TEXT NOT NULL
);
