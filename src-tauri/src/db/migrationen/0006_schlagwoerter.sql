-- Version 6: Schlagwörter vom Nutzer und automatische Schlagwörter (Stichwörter aus der Datei, z. B. aus Lightroom).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.
--
-- Schlagwörter und Favoriten sind wie Alben nur Angaben in der Datenbank – die Fotos bleiben unverändert.

-- 1 = automatisch aus den Stichwörtern der Datei übernommen, 0 = vom Nutzer vergeben
ALTER TABLE foto_schlagwoerter ADD COLUMN automatisch INTEGER NOT NULL DEFAULT 0;

-- Automatische Schlagwörter, die der Nutzer bei einem Foto entfernt hat. Sie werden beim erneuten Lesen
-- der Kameradaten nicht wieder vergeben. Nach Namen (klein geschrieben), weil das Schlagwort gelöscht sein kann.
CREATE TABLE schlagwoerter_abgewaehlt (
    foto_id INTEGER NOT NULL REFERENCES fotos (id) ON DELETE CASCADE,
    name    TEXT    NOT NULL,
    PRIMARY KEY (foto_id, name)
);
