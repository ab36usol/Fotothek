-- Version 13: Fotos „an Ort und Stelle“ (Handy, Entscheidung des Nutzers 7.12.2026).
-- Die Datei bleibt, wo sie ist (z. B. im Kamera-Ordner); `fotos.datei` ist dann ein absoluter Pfad
-- statt `library/…`. Die Fotothek liest sie nur – sie wird nie kopiert, verändert, verschoben oder gelöscht.
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern.

-- Jede beim Durchsehen gefundene Datei (auch doppelte), damit beim nächsten Mal nur Neues gelesen wird
CREATE TABLE fundstellen (
    datei     TEXT    PRIMARY KEY,   -- absoluter Pfad
    sha256    TEXT    NOT NULL,      -- Inhalts-Fingerabdruck
    groesse   INTEGER NOT NULL,      -- Bytes
    geaendert TEXT    NOT NULL       -- Änderungszeit der Datei (geändert → neu lesen)
);
CREATE INDEX fundstellen_sha ON fundstellen (sha256);

-- Fotos an Ort und Stelle, die aus der Fotothek entfernt wurden (Papierkorb geleert):
-- beim Durchsehen nicht wieder aufnehmen. Die Datei selbst bleibt immer unangetastet.
CREATE TABLE ausgeblendet (
    sha256 TEXT PRIMARY KEY,
    seit   TEXT NOT NULL
);

CREATE INDEX fotos_datei ON fotos (datei);
