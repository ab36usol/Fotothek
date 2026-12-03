-- Version 1: Grundschema der Fotothek.
-- WICHTIG: Diese Datei nach einer Veröffentlichung nie mehr ändern. Änderungen nur als neue Datei 0002_….sql.

CREATE TABLE fotos (
    id                 INTEGER PRIMARY KEY,
    sha256             TEXT    NOT NULL UNIQUE,      -- Inhalts-Fingerabdruck (Duplikaterkennung)
    datei              TEXT    NOT NULL,             -- relativ zum Bibliotheksordner, z. B. library/2024/07/<sha>.jpg
    endung             TEXT    NOT NULL,             -- jpg | png | webp | gif
    groesse            INTEGER NOT NULL,             -- Bytes
    breite             INTEGER NOT NULL,             -- wie angezeigt (Ausrichtung berücksichtigt)
    hoehe              INTEGER NOT NULL,
    ausrichtung        INTEGER NOT NULL DEFAULT 1,   -- EXIF-Orientation 1–8
    aufnahme_zeit      TEXT    NOT NULL,             -- Ortszeit 'JJJJ-MM-TTTHH:MM:SS'
    zeit_aus_aufnahme  INTEGER NOT NULL,             -- 1 = aus Kameradaten, 0 = Änderungsdatum der Datei
    original_name      TEXT    NOT NULL,
    original_pfad      TEXT    NOT NULL,
    hinzugefuegt_am    TEXT    NOT NULL,
    favorit            INTEGER NOT NULL DEFAULT 0,
    im_papierkorb_seit TEXT,                         -- NULL = nicht im Papierkorb
    vorschau           INTEGER NOT NULL DEFAULT 0    -- 0 = offen, 1 = fertig, 2 = nicht möglich
);

CREATE INDEX fotos_nach_zeit      ON fotos (aufnahme_zeit DESC, id DESC);
CREATE INDEX fotos_vorschau_offen ON fotos (aufnahme_zeit DESC) WHERE vorschau = 0;
CREATE INDEX fotos_favoriten      ON fotos (favorit) WHERE favorit = 1;
CREATE INDEX fotos_papierkorb     ON fotos (im_papierkorb_seit) WHERE im_papierkorb_seit IS NOT NULL;

CREATE TABLE alben (
    id           INTEGER PRIMARY KEY,
    name         TEXT    NOT NULL,
    titelfoto_id INTEGER REFERENCES fotos (id) ON DELETE SET NULL,
    erstellt_am  TEXT    NOT NULL,
    sortierung   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE album_fotos (
    album_id        INTEGER NOT NULL REFERENCES alben (id) ON DELETE CASCADE,
    foto_id         INTEGER NOT NULL REFERENCES fotos (id) ON DELETE CASCADE,
    position        INTEGER NOT NULL,
    hinzugefuegt_am TEXT    NOT NULL,
    PRIMARY KEY (album_id, foto_id)
);
CREATE INDEX album_fotos_nach_foto ON album_fotos (foto_id);

CREATE TABLE schlagwoerter (
    id   INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE
);

CREATE TABLE foto_schlagwoerter (
    foto_id       INTEGER NOT NULL REFERENCES fotos (id) ON DELETE CASCADE,
    schlagwort_id INTEGER NOT NULL REFERENCES schlagwoerter (id) ON DELETE CASCADE,
    PRIMARY KEY (foto_id, schlagwort_id)
);
CREATE INDEX foto_schlagwoerter_nach_wort ON foto_schlagwoerter (schlagwort_id);

CREATE TABLE einstellungen (
    schluessel TEXT PRIMARY KEY,
    wert       TEXT NOT NULL
);
