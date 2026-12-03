-- Version 5: Alben können Unteralben haben (z. B. „Urlaub Italien“ → „Lucca“, „Genua“).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.
--
-- Unteralben sind wie alle Alben nur Verweise: Ein Foto wird nie doppelt gespeichert,
-- egal in wie vielen Alben und Unteralben es vorkommt.

-- Übergeordnetes Album; NULL = Album ganz oben. Wird das übergeordnete Album endgültig entfernt,
-- verschwinden seine Unteralben mit (die Fotos bleiben immer erhalten).
ALTER TABLE alben ADD COLUMN eltern_id INTEGER REFERENCES alben (id) ON DELETE CASCADE;
-- 1 = im Album auch die Fotos aller Unteralben zeigen
ALTER TABLE alben ADD COLUMN unteralben_zeigen INTEGER NOT NULL DEFAULT 0;

CREATE INDEX alben_eltern ON alben (eltern_id);
