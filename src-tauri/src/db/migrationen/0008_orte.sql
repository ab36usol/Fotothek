-- Version 8: Ort je Foto (aus den GPS-Koordinaten, ohne Internet bestimmt).
-- Nur Kürzel – die Namen kommen aus dem mitgelieferten Ortsverzeichnis. Jederzeit neu berechenbar.

CREATE TABLE foto_orte (
    foto_id  INTEGER PRIMARY KEY REFERENCES fotos (id) ON DELETE CASCADE,
    stand    INTEGER NOT NULL,   -- Stand der Zuordnung (bei Verbesserungen wird neu berechnet)
    breite   REAL NOT NULL,      -- Koordinaten, aus denen bestimmt wurde
    laenge   REAL NOT NULL,
    ort      INTEGER,            -- Nummer im Ortsverzeichnis (GeoNames), NULL = kein Ort in der Nähe
    region   TEXT,               -- z. B. „IT.16“ (Toskana)
    land     TEXT                -- z. B. „IT“
);

CREATE INDEX foto_orte_ort    ON foto_orte (ort);
CREATE INDEX foto_orte_region ON foto_orte (region);
CREATE INDEX foto_orte_land   ON foto_orte (land);
