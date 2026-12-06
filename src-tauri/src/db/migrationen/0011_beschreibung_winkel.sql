-- Version 11: eigene Beschreibung je Foto und „Gerade richten“ beim Bearbeiten.
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.

-- Eigene Beschreibung („Omas 80. Geburtstag im Garten“); durchsuchbar. Die Fotodatei bleibt unverändert.
ALTER TABLE fotos ADD COLUMN beschreibung TEXT;

-- Feines Drehen zum Geraderichten in Grad (−10 … 10, im Uhrzeigersinn), zusätzlich zur Vierteldrehung
ALTER TABLE foto_bearbeitung ADD COLUMN winkel REAL NOT NULL DEFAULT 0;
