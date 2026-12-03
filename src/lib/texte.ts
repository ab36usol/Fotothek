// Alle sichtbaren Texte der Oberfläche an einem Ort.
// Regeln: Deutsch, einfache Worte, keine Fachbegriffe, freundlich.

export function mehrzahl(anzahl: number, einzahl: string, mehrzahlWort: string): string {
  return `${anzahl.toLocaleString("de-DE")} ${anzahl === 1 ? einzahl : mehrzahlWort}`;
}

export const T = {
  programmName: "Fotothek",

  navigation: {
    alleFotos: "Alle Fotos",
  },

  knoepfe: {
    fotosHinzufuegen: "Fotos hinzufügen",
    ordnerHinzufuegen: "Ordner hinzufügen",
    schliessen: "Schließen",
    vorheriges: "Vorheriges",
    naechstes: "Nächstes",
    vollbild: "Vollbild",
    vollbildBeenden: "Vollbild beenden",
    details: "Details",
    detailsSchliessen: "Details ausblenden",
    alleKameradaten: "Alle Kameradaten anzeigen",
    wenigerKameradaten: "Weniger anzeigen",
    ok: "OK",
  },

  dialog: {
    fotosWaehlen: "Fotos auswählen",
    ordnerWaehlen: "Ordner mit Fotos auswählen",
    bilderFilter: "Fotos",
  },

  leer: {
    titel: "Willkommen in Ihrer Fotothek",
    text: "Hier ist noch nichts. Fügen Sie Ihre ersten Fotos hinzu – zum Beispiel von einem USB-Stick oder aus Ihrem Bilder-Ordner.",
    ziehenHinweis: "Sie können Fotos auch einfach mit der Maus in dieses Fenster ziehen.",
  },

  ablegen: {
    titel: "Hier loslassen",
    text: "Die Fotos werden in Ihre Fotothek kopiert. Die Originale bleiben, wo sie sind.",
  },

  fortschritt: {
    suchen: "Fotos werden gesucht …",
    hinzufuegen: (erledigt: number, gesamt: number) =>
      `Fotos werden hinzugefügt … ${erledigt.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
    vorbereiten: (erledigt: number, gesamt: number) =>
      `Fotos werden vorbereitet … ${erledigt.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
  },

  ergebnis: {
    hinzugefuegt: (n: number) =>
      n === 1 ? "1 Foto wurde hinzugefügt." : `${n.toLocaleString("de-DE")} Fotos wurden hinzugefügt.`,
    schonVorhanden: (n: number) =>
      n === 1 ? "1 Foto war schon vorhanden." : `${n.toLocaleString("de-DE")} Fotos waren schon vorhanden.`,
    beschaedigt: (n: number) =>
      n === 1
        ? "1 Bild konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt."
        : `${n.toLocaleString("de-DE")} Bilder konnten nicht geöffnet werden. Vielleicht sind die Dateien beschädigt.`,
    nichtUnterstuetzt: (n: number) =>
      n === 1
        ? "1 Datei ist kein Foto, das die Fotothek schon öffnen kann (zum Beispiel Fotos vom iPhone). Sie wurde übersprungen."
        : `${n.toLocaleString("de-DE")} Dateien sind keine Fotos, die die Fotothek schon öffnen kann (zum Beispiel Fotos vom iPhone). Sie wurden übersprungen.`,
    nichtLesbar: (n: number) =>
      n === 1
        ? "1 Datei konnte nicht gelesen werden. Ist der USB-Stick oder die Festplatte noch angeschlossen?"
        : `${n.toLocaleString("de-DE")} Dateien konnten nicht gelesen werden. Ist der USB-Stick oder die Festplatte noch angeschlossen?`,
    keineGefunden: "Hier wurden keine Fotos gefunden.",
    nichtGenugPlatz:
      "Auf der Festplatte ist nicht mehr genug Platz. Bitte löschen Sie andere Dateien oder wählen Sie in den Einstellungen einen anderen Speicherort.",
  },

  raster: {
    fotoBeschriftung: (datum: string) => `Foto vom ${datum}`,
    wirdVorbereitet: "Wird vorbereitet",
    kaputt: "Dieses Bild kann nicht angezeigt werden",
  },

  grossansicht: {
    aufgenommen: "Aufgenommen",
    datumAusDatei: "Datum der Datei (kein Aufnahmedatum gespeichert)",
    alben: "Alben",
    schlagwoerter: "Schlagwörter",
    keineAlben: "In keinem Album",
    keineSchlagwoerter: "Keine",
    nichtAnzeigbar: "Dieses Bild konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt.",
    vollbildHinweis: "Blättern mit den Pfeiltasten · Esc beendet das Vollbild",
    position: (nr: number, gesamt: number) =>
      `Foto ${nr.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
  },

  details: {
    titel: "Details zum Foto",
    abschnitte: {
      aufnahme: "Aufnahme",
      kamera: "Kamera",
      objektiv: "Objektiv",
      belichtung: "Belichtung",
      histogramm: "Helligkeitsverteilung (Histogramm)",
      bewertung: "Bewertung und Beschreibung",
      urheber: "Urheber",
      ort: "Aufnahmeort",
      datei: "Datei",
      alle: "Alle Kameradaten",
    },
    zeilen: {
      datum: "Datum",
      zeitzone: "Zeitzone",
      modell: "Modell",
      seriennummer: "Seriennummer",
      hersteller: "Hersteller",
      blende: "Blende",
      zeit: "Belichtungszeit",
      iso: "Empfindlichkeit",
      brennweite: "Brennweite",
      korrektur: "Belichtungskorrektur",
      programm: "Programm",
      messung: "Belichtungsmessung",
      blitz: "Blitz",
      weissabgleich: "Weißabgleich",
      farbraum: "Farbraum",
      sterne: "Sterne",
      farbmarkierung: "Farbmarkierung",
      titel: "Titel",
      beschreibung: "Beschreibung",
      stichwoerter: "Stichwörter",
      fotograf: "Fotograf",
      copyright: "Urheberrecht",
      software: "Bearbeitet mit",
      koordinaten: "Koordinaten",
      name: "Ursprünglicher Name",
      format: "Format",
      groesse: "Größe",
      pixel: "Bildgröße",
      geaendert: "Datei geändert",
      hinzugefuegt: "Hinzugefügt",
    },
    keineKameradaten: "Zu diesem Foto wurden keine Kameradaten gespeichert (zum Beispiel bei Bildschirmfotos oder Bildern aus dem Internet).",
    histogrammBeschriftung: "Histogramm: links dunkel, rechts hell",
    histogrammLaedt: "Wird berechnet …",
    gruppen: { bild: "Bild", aufnahme: "Aufnahme", ort: "Ort", sonstiges: "Sonstiges" } as Record<string, string>,
  },

  kamera: {
    kleinbild: "KB",
    blitzAn: "ausgelöst",
    blitzAus: "nicht ausgelöst",
    automatisch: "automatisch",
    manuell: "manuell",
    farbraumAnderer: "nicht sRGB (z. B. Adobe RGB)",
    hoehe: "über dem Meer",
    megapixel: "Megapixel",
    abgelehnt: "abgelehnt",
    programme: {
      1: "Manuell (M)",
      2: "Programmautomatik (P)",
      3: "Zeitautomatik (A/Av)",
      4: "Blendenautomatik (S/Tv)",
      5: "Kreativprogramm",
      6: "Actionprogramm",
      7: "Porträt",
      8: "Landschaft",
    } as Record<number, string>,
    messmethoden: {
      1: "Integral",
      2: "Mittenbetont",
      3: "Spot",
      4: "Mehrfach-Spot",
      5: "Mehrfeld (Matrix)",
      6: "Selektiv",
    } as Record<number, string>,
  },

  /** Deutsche Bedeutung von Aufzählungswerten in den Kameradaten (Experten-Ansicht). */
  feldwerte: {
    Orientation: {
      1: "normal", 2: "gespiegelt", 3: "um 180° gedreht", 4: "auf dem Kopf gespiegelt",
      5: "gespiegelt und um 90° gedreht", 6: "um 90° im Uhrzeigersinn gedreht",
      7: "gespiegelt und um 90° gedreht", 8: "um 90° gegen den Uhrzeigersinn gedreht",
    },
    ResolutionUnit: { 1: "ohne Einheit", 2: "Zoll", 3: "Zentimeter" },
    FocalPlaneResolutionUnit: { 1: "ohne Einheit", 2: "Zoll", 3: "Zentimeter", 4: "Millimeter", 5: "Mikrometer" },
    YCbCrPositioning: { 1: "zentriert", 2: "gemeinsam" },
    ExposureProgram: {
      0: "nicht angegeben", 1: "Manuell (M)", 2: "Programmautomatik (P)", 3: "Zeitautomatik (A/Av)",
      4: "Blendenautomatik (S/Tv)", 5: "Kreativprogramm", 6: "Actionprogramm", 7: "Porträt", 8: "Landschaft",
    },
    MeteringMode: {
      0: "unbekannt", 1: "Integral", 2: "Mittenbetont", 3: "Spot", 4: "Mehrfach-Spot", 5: "Mehrfeld (Matrix)",
      6: "Selektiv", 255: "andere",
    },
    LightSource: {
      0: "unbekannt", 1: "Tageslicht", 2: "Leuchtstofflampe", 3: "Glühlampe", 4: "Blitz", 9: "schönes Wetter",
      10: "bewölkt", 11: "Schatten", 17: "Normlicht A", 18: "Normlicht B", 19: "Normlicht C", 20: "D55",
      21: "D65", 22: "D75", 23: "D50", 24: "Studio-Kunstlicht", 255: "andere",
    },
    WhiteBalance: { 0: "automatisch", 1: "manuell" },
    ExposureMode: { 0: "automatisch", 1: "manuell", 2: "Belichtungsreihe" },
    SceneCaptureType: { 0: "Standard", 1: "Landschaft", 2: "Porträt", 3: "Nachtaufnahme" },
    ColorSpace: { 1: "sRGB", 65535: "nicht sRGB (z. B. Adobe RGB)" },
    SensingMethod: {
      1: "nicht angegeben", 2: "Ein-Chip-Farbsensor", 3: "Zwei-Chip-Farbsensor", 4: "Drei-Chip-Farbsensor",
      5: "Farbsequenz-Sensor", 7: "Trilinearer Sensor", 8: "Farbsequenz-Zeilensensor",
    },
    CustomRendered: { 0: "normal", 1: "besonders bearbeitet" },
    GainControl: { 0: "keine", 1: "leicht erhöht", 2: "stark erhöht", 3: "leicht verringert", 4: "stark verringert" },
    Contrast: { 0: "normal", 1: "weich", 2: "hart" },
    Saturation: { 0: "normal", 1: "gering", 2: "hoch" },
    Sharpness: { 0: "normal", 1: "weich", 2: "hart" },
    SubjectDistanceRange: { 0: "unbekannt", 1: "Makro", 2: "nah", 3: "fern" },
    SensitivityType: {
      0: "unbekannt", 1: "Standard-Ausgabeempfindlichkeit", 2: "empfohlener Belichtungsindex",
      3: "ISO-Empfindlichkeit",
    },
    CompositeImage: { 0: "unbekannt", 1: "kein zusammengesetztes Bild", 2: "zusammengesetztes Bild", 3: "beim Aufnehmen zusammengesetzt" },
    GPSAltitudeRef: { 0: "über dem Meer", 1: "unter dem Meer" },
  } as Record<string, Record<number, string>>,

  /** Himmelsrichtungen in GPS-Angaben (Kamera schreibt N/S/E/W) */
  richtungen: { N: "Nord", S: "Süd", E: "Ost", W: "West" } as Record<string, string>,
  richtungKurz: { N: "N", S: "S", E: "O", W: "W" } as Record<string, string>,

  /** Deutsche Namen für Kameradaten-Felder (Experten-Ansicht). Unbekannte Felder behalten ihren Originalnamen. */
  feldnamen: {
    Make: "Kamerahersteller",
    Model: "Kameramodell",
    Orientation: "Ausrichtung",
    XResolution: "Auflösung horizontal",
    YResolution: "Auflösung vertikal",
    ResolutionUnit: "Auflösungseinheit",
    Software: "Software",
    DateTime: "Datum (geändert)",
    Artist: "Fotograf",
    Copyright: "Urheberrecht",
    ImageDescription: "Bildbeschreibung",
    YCbCrPositioning: "YCbCr-Position",
    ExposureTime: "Belichtungszeit",
    FNumber: "Blende",
    ExposureProgram: "Belichtungsprogramm",
    PhotographicSensitivity: "ISO-Empfindlichkeit",
    SensitivityType: "Art der Empfindlichkeit",
    RecommendedExposureIndex: "Empfohlener Belichtungsindex",
    ExifVersion: "Version der Kameradaten",
    DateTimeOriginal: "Aufnahmezeitpunkt",
    DateTimeDigitized: "Digitalisiert",
    OffsetTime: "Zeitzone (geändert)",
    OffsetTimeOriginal: "Zeitzone (Aufnahme)",
    OffsetTimeDigitized: "Zeitzone (digitalisiert)",
    ComponentsConfiguration: "Farbkomponenten",
    ShutterSpeedValue: "Verschlusszeit (APEX)",
    ApertureValue: "Blende (APEX)",
    BrightnessValue: "Helligkeit (APEX)",
    ExposureBiasValue: "Belichtungskorrektur",
    MaxApertureValue: "Größte Blende",
    SubjectDistance: "Motiventfernung",
    MeteringMode: "Belichtungsmessung",
    LightSource: "Lichtquelle",
    Flash: "Blitz",
    FocalLength: "Brennweite",
    SubjectArea: "Motivbereich",
    UserComment: "Kommentar",
    SubSecTime: "Sekundenbruchteil",
    SubSecTimeOriginal: "Sekundenbruchteil (Aufnahme)",
    SubSecTimeDigitized: "Sekundenbruchteil (digitalisiert)",
    FlashpixVersion: "Flashpix-Version",
    ColorSpace: "Farbraum",
    PixelXDimension: "Bildbreite",
    PixelYDimension: "Bildhöhe",
    FocalPlaneXResolution: "Sensorauflösung horizontal",
    FocalPlaneYResolution: "Sensorauflösung vertikal",
    FocalPlaneResolutionUnit: "Einheit Sensorauflösung",
    SensingMethod: "Sensortyp",
    FileSource: "Bildquelle",
    SceneType: "Szenentyp",
    CustomRendered: "Bildverarbeitung",
    ExposureMode: "Belichtungsmodus",
    WhiteBalance: "Weißabgleich",
    DigitalZoomRatio: "Digitalzoom",
    FocalLengthIn35mmFilm: "Brennweite (Kleinbild)",
    SceneCaptureType: "Aufnahmeart",
    GainControl: "Verstärkung",
    Contrast: "Kontrast",
    Saturation: "Sättigung",
    Sharpness: "Schärfe",
    SubjectDistanceRange: "Entfernungsbereich",
    CameraOwnerName: "Besitzer der Kamera",
    BodySerialNumber: "Seriennummer Kamera",
    LensSpecification: "Objektivdaten",
    LensMake: "Objektivhersteller",
    LensModel: "Objektiv",
    LensSerialNumber: "Seriennummer Objektiv",
    CompositeImage: "Zusammengesetztes Bild",
    Gamma: "Gamma",
    GPSVersionID: "GPS-Version",
    GPSLatitudeRef: "Breite (Richtung)",
    GPSLatitude: "Breite",
    GPSLongitudeRef: "Länge (Richtung)",
    GPSLongitude: "Länge",
    GPSAltitudeRef: "Höhe (Bezug)",
    GPSAltitude: "Höhe",
    GPSTimeStamp: "GPS-Uhrzeit",
    GPSDateStamp: "GPS-Datum",
    GPSSatellites: "Satelliten",
    GPSStatus: "GPS-Status",
    GPSMeasureMode: "GPS-Messart",
    GPSDOP: "GPS-Genauigkeit",
    GPSSpeedRef: "Geschwindigkeit (Einheit)",
    GPSSpeed: "Geschwindigkeit",
    GPSImgDirectionRef: "Blickrichtung (Bezug)",
    GPSImgDirection: "Blickrichtung",
    GPSMapDatum: "Kartenbezug",
    GPSProcessingMethod: "GPS-Verfahren",
    GPSHPositioningError: "GPS-Fehler",
    InteroperabilityIndex: "Kompatibilität",
    InteroperabilityVersion: "Kompatibilitätsversion",
  } as Record<string, string>,

  fehler: {
    allgemein:
      "Das hat leider nicht geklappt. Bitte versuchen Sie es noch einmal. Wenn es wieder nicht klappt, starten Sie die Fotothek neu.",
    startFehler:
      "Die Fotothek konnte nicht richtig starten. Bitte schließen Sie das Programm und öffnen Sie es noch einmal.",
  },
} as const;
