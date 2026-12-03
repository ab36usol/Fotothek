-- Version 2: Kameradaten (EXIF/XMP) je Foto – zum Anzeigen, Sortieren und Filtern.
-- Vollständige Quelle bleibt immer die Originaldatei in der Bibliothek; `version` erlaubt späteres Nachlesen.

CREATE TABLE foto_kameradaten (
    foto_id               INTEGER PRIMARY KEY REFERENCES fotos (id) ON DELETE CASCADE,
    version               INTEGER NOT NULL,   -- Stand des Auslesens (bei Verbesserungen wird neu gelesen)

    hersteller            TEXT,               -- Make
    modell                TEXT,               -- Model
    seriennummer          TEXT,               -- BodySerialNumber
    objektiv              TEXT,               -- LensModel
    objektiv_hersteller   TEXT,               -- LensMake
    objektiv_seriennummer TEXT,               -- LensSerialNumber

    brennweite            REAL,               -- mm
    brennweite_kb         INTEGER,            -- mm, auf Kleinbild umgerechnet
    blende                REAL,               -- f-Zahl
    belichtungszeit       REAL,               -- Sekunden
    iso                   INTEGER,
    belichtungskorrektur  REAL,               -- EV
    blitz                 INTEGER,            -- EXIF-Flash-Wert (Bit 0 = ausgelöst)
    belichtungsprogramm   INTEGER,
    messmethode           INTEGER,
    weissabgleich         INTEGER,
    farbraum              INTEGER,

    software              TEXT,
    fotograf              TEXT,               -- Artist / dc:creator
    copyright             TEXT,
    titel                 TEXT,               -- dc:title
    beschreibung          TEXT,               -- ImageDescription / dc:description
    bewertung             INTEGER,            -- xmp:Rating (0–5, -1 = abgelehnt)
    farbmarkierung        TEXT,               -- xmp:Label
    stichwoerter          TEXT,               -- JSON-Liste (dc:subject)

    gps_breite            REAL,
    gps_laenge            REAL,
    gps_hoehe             REAL,
    zeitzone              TEXT,               -- OffsetTimeOriginal, z. B. +02:00

    datei_geaendert       TEXT,               -- Änderungsdatum der Originaldatei (falls bekannt)
    alle_felder           TEXT,               -- JSON: [{gruppe, name, wert}] aller lesbaren Felder
    xmp                   TEXT                -- rohes XMP (gekürzt auf 64 KB)
);

CREATE INDEX kameradaten_modell    ON foto_kameradaten (modell);
CREATE INDEX kameradaten_objektiv  ON foto_kameradaten (objektiv);
CREATE INDEX kameradaten_bewertung ON foto_kameradaten (bewertung);
CREATE INDEX kameradaten_version   ON foto_kameradaten (version);
