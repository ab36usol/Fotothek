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

  fehler: {
    allgemein:
      "Das hat leider nicht geklappt. Bitte versuchen Sie es noch einmal. Wenn es wieder nicht klappt, starten Sie die Fotothek neu.",
    startFehler:
      "Die Fotothek konnte nicht richtig starten. Bitte schließen Sie das Programm und öffnen Sie es noch einmal.",
  },
} as const;
