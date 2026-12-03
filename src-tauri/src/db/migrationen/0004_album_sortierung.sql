-- Version 4: Jedes Album merkt sich, wie es angezeigt wird (eigene Reihenfolge oder nach einem Fotomerkmal).
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.
--
-- Die eigene (von Hand festgelegte) Reihenfolge steht weiterhin unverändert in album_fotos.position.
-- Eine Sortierung nach Datum, Name, Kamera … ist nur eine Ansicht darauf und ändert position nie –
-- deshalb ist die eigene Reihenfolge beim Zurückwechseln immer noch genau so da.

-- eigene | datum | name | hinzugefuegt | bewertung | kamera | objektiv | brennweite | blende | belichtungszeit | iso
ALTER TABLE alben ADD COLUMN sortiert_nach TEXT NOT NULL DEFAULT 'eigene';
-- 1 = umgekehrte Richtung (z. B. neueste zuerst, Z → A)
ALTER TABLE alben ADD COLUMN sortierung_umgekehrt INTEGER NOT NULL DEFAULT 0;
