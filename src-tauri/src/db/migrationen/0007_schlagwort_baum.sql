-- Version 7: Schlagwörter können Unter-Schlagwörter haben (z. B. „Tiere“ → „Hund“, „Katze“, „Vögel“), beliebig tief.
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.
--
-- Namen bleiben im ganzen Programm eindeutig: „Hund“ gibt es nur einmal, egal wo es einsortiert ist.

-- Übergeordnetes Schlagwort; NULL = ganz oben. Beim Löschen rücken die Unter-Schlagwörter eine Ebene
-- nach oben (das erledigt das Programm); SET NULL ist nur die Rückfallebene.
ALTER TABLE schlagwoerter ADD COLUMN eltern_id INTEGER REFERENCES schlagwoerter (id) ON DELETE SET NULL;

-- 1 = vom Nutzer selbst angelegt oder einsortiert. Solche Schlagwörter bleiben auch ohne Fotos erhalten
-- (z. B. „Tiere“, das nur Unter-Schlagwörter hat). Lose Schlagwörter ohne Fotos verschwinden wie bisher.
ALTER TABLE schlagwoerter ADD COLUMN angelegt INTEGER NOT NULL DEFAULT 0;

CREATE INDEX schlagwoerter_eltern ON schlagwoerter (eltern_id);
