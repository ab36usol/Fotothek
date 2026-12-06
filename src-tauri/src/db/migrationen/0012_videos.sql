-- Version 12: Videos (MOV, MP4). Sie stehen wie Fotos in „fotos“ (Endung mov | mp4).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.

-- Länge in Millisekunden; NULL = Foto
ALTER TABLE fotos ADD COLUMN dauer_ms INTEGER;
