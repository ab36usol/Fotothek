-- Version 3: Alben können gelöscht und für kurze Zeit wiederhergestellt werden („Rückgängig“).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.

-- Zeitpunkt des Löschens; NULL = Album ist sichtbar. Gelöschte Alben werden beim nächsten Start endgültig entfernt.
-- Die Fotos selbst sind davon nie betroffen (album_fotos sind nur Verweise).
ALTER TABLE alben ADD COLUMN geloescht_am TEXT;

-- Fotos eines Albums schnell in ihrer Reihenfolge lesen
CREATE INDEX album_fotos_reihenfolge ON album_fotos (album_id, position);
