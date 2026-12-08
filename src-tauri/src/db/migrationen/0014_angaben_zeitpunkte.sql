-- Version 14: Zeitpunkt der letzten Änderung von Beschreibung und Datum von Hand (Etappe Ü, 8.12.2026).
-- Beim Übertragen von Angaben zwischen zwei Geräten gewinnt bei Unterschieden die jüngere Änderung.
-- Ort von Hand (`gesetzt_am`) und Bearbeitung (`geaendert_am`) haben ihren Zeitpunkt schon.
-- NULL = vor dieser Version geändert (gilt als älter als jede Änderung mit Zeitpunkt).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.

ALTER TABLE fotos ADD COLUMN beschreibung_am TEXT;
ALTER TABLE fotos ADD COLUMN datum_am TEXT;
