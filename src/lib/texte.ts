// Alle sichtbaren Texte der Oberfläche an einem Ort.
// Regeln: Deutsch, einfache Worte, keine Fachbegriffe, freundlich.

export function mehrzahl(anzahl: number, einzahl: string, mehrzahlWort: string): string {
  return `${anzahl.toLocaleString("de-DE")} ${anzahl === 1 ? einzahl : mehrzahlWort}`;
}

function fotoAnzahl(n: number): string {
  return n === 1 ? "1 Foto" : `${n.toLocaleString("de-DE")} Fotos`;
}

function unteralbenAnzahl(n: number): string {
  return n === 1 ? "1 Unteralbum" : `${n.toLocaleString("de-DE")} Unteralben`;
}

const MONATE = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/** 2129881205 → „2,1 GB“, 97000000 → „97 MB“ */
function groesseText(bytes: number): string {
  if (bytes >= 1e9) return `${(bytes / 1e9).toLocaleString("de-DE", { maximumFractionDigits: 1 })} GB`;
  return `${Math.max(1, Math.round(bytes / 1e6)).toLocaleString("de-DE")} MB`;
}

/** „2026-12-06“ → „Dezember 2026“ */
function standText(stand: string): string {
  const m = /^(\d{4})-(\d{2})/.exec(stand);
  return m ? `${MONATE[Number(m[2]) - 1] ?? ""} ${m[1]}`.trim() : stand;
}

export const T = {
  programmName: "Fotothek",

  navigation: {
    alleFotos: "Alle Fotos",
    alben: "Alben",
    bereiche: "Bereiche",
    albenListe: "Ihre Alben",
    favoriten: "Favoriten",
    schlagwoerter: "Schlagwörter",
    suchePlatzhalter: "Suchen …",
    sucheBeschriftung: "Fotos suchen – nach Album, Schlagwort, Monat, Jahr oder Kamera",
    sucheLeeren: "Suche leeren",
    papierkorb: "Papierkorb",
    einstellungen: "Einstellungen",
    speicherplatz: "Speicherplatz",
    kalender: "Kalender",
    karte: "Karte",
    // Handy: Leiste unten (kurze Namen) und „Mehr“ öffnet alle Bereiche samt Suche und Alben
    untenBeschriftung: "Hauptbereiche",
    fotosKurz: "Fotos",
    mehr: "Mehr",
    mehrTitel: "Alle Bereiche",
    sucheAendern: "Suche ändern",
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
    auswaehlen: "Auswählen",
    fertig: "Fertig",
    alleAuswaehlen: "Alle auswählen",
    auswahlAufheben: "Auswahl aufheben",
    zuAlbum: "Zu Album hinzufügen",
    neuesAlbum: "Neues Album",
    neuesUnteralbum: "Neues Unteralbum",
    verschieben: "Verschieben",
    umbenennen: "Umbenennen",
    albumLoeschen: "Album löschen",
    ausAlbumEntfernen: "Aus dem Album entfernen",
    alsTitelbild: "Als Titelbild",
    reihenfolge: "Reihenfolge ändern",
    sortieren: "Sortieren",
    nachVorne: "Nach vorne",
    nachHinten: "Nach hinten",
    alleAlben: "Alle Alben",
    abbrechen: "Abbrechen",
    hinzufuegen: "Hinzufügen",
    hinzufuegenAnzahl: (n: number) => (n > 0 ? `Hinzufügen (${n.toLocaleString("de-DE")})` : "Hinzufügen"),
    rueckgaengig: "Rückgängig",
    anlegen: "Anlegen",
    speichern: "Speichern",
    vomComputer: "Vom Computer hinzufügen",
    filtern: "Filtern",
    filterEntfernen: "Alle Filter entfernen",
    favoritAn: "Als Favorit",
    favoritAus: "Kein Favorit mehr",
    schlagwoerter: "Schlagwörter",
    alleSchlagwoerter: "Alle Schlagwörter",
    schlagwortLoeschen: "Schlagwort löschen",
    neuesSchlagwort: "Neues Schlagwort",
    neuesUnterSchlagwort: "Neues Unter-Schlagwort",
    alleAufklappen: "Alle aufklappen",
    alleZuklappen: "Alle zuklappen",
    /** Ein Eintrag in einer aufklappbaren Liste (Alben, Orte) */
    aufklappen: (name: string) => `„${name}“ aufklappen`,
    zuklappen: (name: string) => `„${name}“ zuklappen`,
    inPapierkorb: "In den Papierkorb",
    zurueckholen: "Zurückholen",
    alleZurueckholen: "Alle zurückholen",
    endgueltigLoeschen: "Endgültig löschen",
    papierkorbLeeren: "Papierkorb leeren",
  },

  dialog: {
    fotosWaehlen: "Fotos auswählen",
    ordnerWaehlen: "Ordner mit Fotos auswählen",
    bilderFilter: "Fotos und Videos",
  },

  leer: {
    titel: "Willkommen in Ihrer Fotothek",
    text: "Hier ist noch nichts. Fügen Sie Ihre ersten Fotos hinzu – zum Beispiel von einem USB-Stick oder aus Ihrem Bilder-Ordner.",
    ziehenHinweis: "Sie können Fotos auch einfach mit der Maus in dieses Fenster ziehen.",
    textHandy: "Hier ist noch nichts. Geben Sie die Fotos auf Ihrem Handy frei – sie bleiben, wo sie sind, und brauchen keinen zusätzlichen Platz.",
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
    sichernStart: "Sicherung wird vorbereitet …",
    sichern: (erledigt: number, gesamt: number) =>
      `Fotos werden gesichert … ${erledigt.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
    handySuchen: "Neue Fotos auf dem Handy werden gesucht …",
    handyLesen: (erledigt: number, gesamt: number) =>
      `Neue Fotos vom Handy werden gelesen … ${erledigt.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
  },

  /** Fotos auf dem Handy (nur Android): bleiben, wo sie sind, und werden nur gelesen */
  handy: {
    titel: "Fotos auf dem Handy",
    text: "Die Fotothek zeigt die Fotos aus den gewählten Ordnern. Die Fotos bleiben, wo sie sind, und sind weiter in der Galerie zu sehen. Die Fotothek verändert oder löscht dort nie etwas und braucht keinen zusätzlichen Platz.",
    keineErlaubnis: "Die Fotothek darf Ihre Fotos noch nicht sehen.",
    teilweise:
      "Sie haben nur einzelne Fotos freigegeben. Damit die Fotothek alle Fotos zeigen kann, tippen Sie auf „Alle Fotos freigeben“ und wählen dann „Vollen Zugriff erlauben“.",
    freigeben: "Fotos freigeben",
    allesFreigeben: "Alle Fotos freigeben",
    abgelehnt:
      "Das Handy fragt nicht noch einmal nach. Öffnen Sie die Handy-Einstellungen der Fotothek und wählen Sie dort unter „Berechtigungen“ › „Fotos und Videos“ den vollen Zugriff.",
    handyEinstellungen: "Handy-Einstellungen öffnen",
    gewaehlt: "Diese Ordner werden gezeigt:",
    keineOrdner: "Noch kein Ordner gewählt – die Fotothek zeigt keine Fotos vom Handy.",
    ordnerWaehlen: "Ordner wählen",
    jetztSehen: "Nach neuen Fotos sehen",
    dialogTitel: "Welche Ordner soll die Fotothek zeigen?",
    dialogText: "Tippen Sie die Ordner an, deren Fotos Sie sehen möchten. Die Fotos bleiben, wo sie sind.",
    ordnerLaden: "Ordner werden gesucht …",
    keineGefunden: "Auf dem Handy wurden keine Fotos gefunden.",
    anzahl: (n: number) => (n === 1 ? "1 Foto" : `${n.toLocaleString("de-DE")} Fotos`),
    uebernehmen: "Übernehmen",
    /** Ordner, dessen neue Fotos von selbst in ein Album kommen */
    alsAlbum: "Als Album",
    imAlbum: (name: string) => `Album „${name}“ – wächst mit`,
    alsAlbumTitel: (name: string) => `„${name}“ als Album`,
    alsAlbumText: "Neue Fotos aus diesem Ordner kommen dann von selbst in das Album.",
    einsortieren: "Einsortieren",
    neu: (n: number) => (n === 1 ? "1 neues Foto vom Handy." : `${n.toLocaleString("de-DE")} neue Fotos vom Handy.`),
    nichtsNeues: "Keine neuen Fotos auf dem Handy.",
    fehlen: (n: number) =>
      n === 1
        ? "1 Foto gibt es auf dem Handy nicht mehr. Es bleibt mit seinen Alben in der Fotothek."
        : `${n.toLocaleString("de-DE")} Fotos gibt es auf dem Handy nicht mehr. Sie bleiben mit ihren Alben in der Fotothek.`,
    nichtLesbar: (n: number) =>
      n === 1
        ? "1 Datei konnte nicht gelesen werden. Beim nächsten Mal versucht die Fotothek es noch einmal."
        : `${n.toLocaleString("de-DE")} Dateien konnten nicht gelesen werden. Beim nächsten Mal versucht die Fotothek es noch einmal.`,
    /** Bekannte Ordnernamen von Android auf Deutsch */
    ordnerNamen: {
      Camera: "Kamera",
      DCIM: "Kamera",
      Screenshots: "Bildschirmfotos",
      Download: "Downloads",
      Pictures: "Bilder",
      Movies: "Filme",
      Restored: "Wiederhergestellt",
      "WhatsApp Images": "WhatsApp-Bilder",
      "WhatsApp Video": "WhatsApp-Videos",
      "WhatsApp Animated Gifs": "WhatsApp-Animationen",
    } as Record<string, string>,
    // Begrüßung auf dem Handy (statt der Wege für den PC)
    begruessungTitel: "Ihre Fotos auf dem Handy",
    begruessungText:
      "Die Fotothek zeigt die Fotos, die schon auf Ihrem Handy sind – ohne sie zu kopieren. Sie bleiben auch in der Galerie. Dafür fragt das Handy gleich um Erlaubnis – bitte „Vollen Zugriff erlauben“ wählen.",
    begruessungFertig: "Freigegeben. Die Fotothek zeigt die Fotos aus „Kamera“. Weitere Ordner können Sie später unter „Einstellungen“ wählen.",
    begruessungOhne: "Ohne Erlaubnis bleibt die Fotothek leer. Sie können die Fotos auch später unter „Einstellungen“ freigeben.",
  },

  ergebnis: {
    hinzugefuegt: (n: number) =>
      n === 1 ? "1 Foto wurde hinzugefügt." : `${n.toLocaleString("de-DE")} Fotos wurden hinzugefügt.`,
    schonVorhanden: (n: number) =>
      n === 1 ? "1 Foto war schon vorhanden." : `${n.toLocaleString("de-DE")} Fotos waren schon vorhanden.`,
    beschaedigt: (n: number) =>
      n === 1
        ? "1 Foto oder Video konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt."
        : `${n.toLocaleString("de-DE")} Fotos oder Videos konnten nicht geöffnet werden. Vielleicht sind die Dateien beschädigt.`,
    nichtUnterstuetzt: (n: number) =>
      n === 1
        ? "1 Datei ist kein Foto oder Video, das die Fotothek öffnen kann. Sie wurde übersprungen."
        : `${n.toLocaleString("de-DE")} Dateien sind keine Fotos oder Videos, die die Fotothek öffnen kann. Sie wurden übersprungen.`,
    videoErweiterungFehlt: (n: number) =>
      (n === 1
        ? "1 Video vom iPhone wurde übernommen, aber Windows kann es noch nicht zeigen."
        : `${n.toLocaleString("de-DE")} Videos vom iPhone wurden übernommen, aber Windows kann sie noch nicht zeigen.`) +
      " Installieren Sie im Microsoft Store die kostenlosen „HEVC-Videoerweiterungen“ und starten Sie die Fotothek danach neu.",
    liveFotos: (n: number) =>
      n === 1
        ? "1 kurzer Film zu einem Live-Foto vom iPhone wurde ausgelassen. Das Foto selbst wird ganz normal übernommen."
        : `${n.toLocaleString("de-DE")} kurze Filme zu Live-Fotos vom iPhone wurden ausgelassen. Die Fotos selbst werden ganz normal übernommen.`,
    heicErweiterungFehlt: (n: number) =>
      (n === 1
        ? "1 Foto vom iPhone wurde übersprungen, weil Windows es noch nicht öffnen kann."
        : `${n.toLocaleString("de-DE")} Fotos vom iPhone wurden übersprungen, weil Windows sie noch nicht öffnen kann.`) +
      " Installieren Sie im Microsoft Store die kostenlosen „HEIF-Bilderweiterungen“ und die „HEVC-Videoerweiterungen“. Danach fügen Sie die Fotos einfach noch einmal hinzu.",
    nichtLesbar: (n: number) =>
      n === 1
        ? "1 Datei konnte nicht gelesen werden. Ist der USB-Stick oder die Festplatte noch angeschlossen?"
        : `${n.toLocaleString("de-DE")} Dateien konnten nicht gelesen werden. Ist der USB-Stick oder die Festplatte noch angeschlossen?`,
    keineGefunden: "Hier wurden keine Fotos gefunden.",
    nichtGenugPlatz:
      "Auf der Festplatte ist nicht mehr genug Platz. Bitte löschen Sie andere Dateien oder wählen Sie in den Einstellungen einen anderen Speicherort.",
  },

  auswahl: {
    titel: (n: number) =>
      n === 0 ? "Fotos auswählen" : n === 1 ? "1 Foto ausgewählt" : `${n.toLocaleString("de-DE")} Fotos ausgewählt`,
    hinweis:
      "Klicken Sie auf die Fotos, die Sie auswählen möchten. Ein zweiter Klick hebt die Auswahl wieder auf. Mit gedrückter Umschalttaste wählen Sie alle Fotos dazwischen mit aus.",
    fuerAlbum: (name: string) => `Fotos für „${name}“ auswählen`,
  },

  sortierung: {
    titel: "Wie sollen die Fotos sortiert werden?",
    text: "Ihre eigene Reihenfolge bleibt immer gespeichert – Sie können jederzeit zu ihr zurückkehren.",
    umgekehrt: "Umgekehrte Reihenfolge",
    schliessen: "Schließen",
    /** Untertitel im Album, z. B. „nach Aufnahmedatum (neueste zuerst)“ */
    untertitel: (name: string, richtung: string) => `sortiert nach ${name} (${richtung})`,
    eigeneWirdGezeigt: "Ihre eigene Reihenfolge wird jetzt angezeigt. Sie können sie hier verändern.",
    nurEigeneWirdGezeigt:
      "Jetzt sehen Sie nur die Fotos direkt in diesem Album, in Ihrer eigenen Reihenfolge. Die Reihenfolge der Unteralben ändern Sie in den Unteralben selbst.",
    arten: {
      eigene: { name: "Eigene Reihenfolge", normal: "von Hand angeordnet", umgekehrt: "" },
      datum: { name: "Aufnahmedatum", normal: "älteste zuerst", umgekehrt: "neueste zuerst" },
      name: { name: "Dateiname", normal: "A bis Z", umgekehrt: "Z bis A" },
      hinzugefuegt: { name: "Zeitpunkt des Hinzufügens", normal: "zuerst hinzugefügte zuerst", umgekehrt: "zuletzt hinzugefügte zuerst" },
      bewertung: { name: "Sterne", normal: "beste zuerst", umgekehrt: "schlechteste zuerst" },
      kamera: { name: "Kamera", normal: "A bis Z", umgekehrt: "Z bis A" },
      objektiv: { name: "Objektiv", normal: "A bis Z", umgekehrt: "Z bis A" },
      brennweite: { name: "Brennweite", normal: "Weitwinkel zuerst", umgekehrt: "Tele zuerst" },
      blende: { name: "Blende", normal: "offene Blende zuerst (f/1,4 vor f/8)", umgekehrt: "geschlossene Blende zuerst" },
      belichtungszeit: { name: "Belichtungszeit", normal: "kurze Zeiten zuerst", umgekehrt: "lange Zeiten zuerst" },
      iso: { name: "ISO", normal: "niedrige Werte zuerst", umgekehrt: "hohe Werte zuerst" },
    } as Record<string, { name: string; normal: string; umgekehrt: string }>,
    fehlendHinweis: "Fotos ohne diese Angabe stehen am Ende.",
    textAlle: "Gilt für „Alle Fotos“, die Favoriten, die Schlagwörter und die Suche.",
  },

  einstellungen: {
    schrift: "Schriftgröße",
    schriftText: "Wie groß sollen Schrift und Knöpfe sein?",
    schriftgroessen: { normal: "Normal", gross: "Groß", sehrgross: "Sehr groß" } as Record<string, string>,
    farben: "Farben",
    farbenText: "Hell oder dunkel?",
    themen: { system: "Wie Windows", hell: "Hell", dunkel: "Dunkel" } as Record<string, string>,
    themenInfo: {
      system: "folgt der Einstellung von Windows",
      hell: "dunkle Schrift auf hellem Grund",
      dunkel: "helle Schrift auf dunklem Grund",
    } as Record<string, string>,
    /** Auf dem Handy statt „Wie Windows“ */
    themaSystemHandy: "Wie das Handy",
    themaSystemHandyInfo: "folgt der Einstellung des Handys",
    speicherort: "Speicherort der Fotos",
    speicherortText: "Hier liegen Ihre Fotos und alles, was die Fotothek sich merkt:",
    appSymbol: "App-Symbol",
    appSymbolText: "Welches Bild soll die Fotothek auf Ihrem Startbildschirm haben?",
    appSymbole: { Sofortbild: "Sofortbild", Fotostapel: "Fotostapel" } as Record<string, string>,
    appSymbolInfo: { Sofortbild: "mit Sonnenuntergang und Herz", Fotostapel: "zwei Fotos mit Himmel und Wiese" } as Record<string, string>,
    appSymbolGewechselt:
      "Das App-Symbol wurde geändert. Falls die Fotothek auf dem Startbildschirm fehlt: in der App-Übersicht lange drücken und wieder hinziehen.",
    hinweise: "Hinweise",
    hinweiseInfo: "Ein Streifen oben kann erklären, wie man auswählt, sortiert oder durch den Kalender blättert. Wer die Fotothek kennt, kann ihn ausschalten – das gibt mehr Platz für die Fotos.",
    hinweiseBeschriftung: "Bedienhinweise",
    hinweiseAn: "Bedienhinweise zeigen",
    hinweiseAus: "Keine Bedienhinweise",
    kartenHinweis: "Bedienhinweis auf der Karte",
    kartenHinweisInfo: "Ein Streifen oben auf der Karte kann erklären, wie man sie verschiebt und vergrößert.",
    kartenHinweisAn: "Hinweis auf der Karte zeigen",
    kartenHinweisAus: "Keinen Hinweis zeigen",
    speicherplatzText: "Wie viel Platz Ihre Fotos auf der Festplatte brauchen, sehen Sie hier:",
    speicherplatzTextHandy: "Wie viel Platz die Fotothek auf dem Handy braucht, sehen Sie hier:",
    speicherplatzKnopf: "Speicherplatz ansehen",
    hilfe: "Hilfe",
    begruessungZeigen: "Begrüßung noch einmal zeigen",
    probe: "Aa",
  },

  detailkarten: {
    titel: "Detailkarten",
    text: "Mit einer Detailkarte zeigt die Karte in dieser Gegend jede Straße mit Namen, Ortsteile, Wälder und Seen. Detailkarten sind Dateien, die Sie hier hinzufügen – die Fotothek lädt nichts aus dem Internet.",
    keine: "Noch keine Detailkarte vorhanden. Ohne Detailkarte zeigt die Karte Länder, Regionen, Städte und große Straßen.",
    hinzufuegen: "Karte hinzufügen",
    waehlen: "Detailkarte auswählen",
    filter: "Detailkarten",
    entfernen: "Entfernen",
    entfernenName: (n: string) => `Detailkarte ${n} entfernen`,
    angaben: (bytes: number, stand: string) => `${groesseText(bytes)} · Stand ${standText(stand)}`,
    groesse: (bytes: number) => groesseText(bytes),
    laeuft: "Die Karte wird übernommen … Bei großen Karten dauert das einen Moment.",
    hinzugefuegt: (n: string[]) =>
      n.length === 1 ? `Die Detailkarte „${n[0]}“ ist jetzt da.` : `${n.length} Detailkarten sind jetzt da: ${n.join(", ")}.`,
    ersetzt: (n: string[]) =>
      n.length === 1 ? `Die Detailkarte „${n[0]}“ wurde durch die neuere ersetzt.` : `${n.length} Detailkarten wurden durch neuere ersetzt.`,
    schonDa: (n: string[]) =>
      n.length === 1 ? `Die Detailkarte „${n[0]}“ ist schon vorhanden.` : `${n.length} Detailkarten sind schon vorhanden.`,
    unpassend: (n: string[]) =>
      n.length === 1
        ? `„${n[0]}“ ist keine Karte für die Fotothek. Detailkarten für die Fotothek enden auf „.pmtiles“.`
        : `${n.length} Dateien sind keine Karten für die Fotothek.`,
    frage: (n: string) => `Detailkarte „${n}“ entfernen?`,
    frageText: "In dieser Gegend zeigt die Karte dann wieder nur die Übersicht. Die Karte kommt unter „Entfernte Karten“ – dort können Sie sie zurückholen.",
    entfernt: (n: string) => `Die Detailkarte „${n}“ wurde entfernt.`,
    zurueck: (n: string) => `Die Detailkarte „${n}“ ist wieder da.`,
    entfernteTitel: "Entfernte Karten",
    entfernteText: "Diese Karten werden nicht mehr angezeigt, belegen aber noch Platz auf der Festplatte.",
    /** Handy */
    textHandy:
      "Mit einer Detailkarte zeigt die Karte jede Straße mit Namen. Detailkarten sind große Dateien (Deutschland etwa 2 GB). Kopieren Sie die Datei zum Beispiel per Kabel vom PC in „Downloads“ und wählen Sie sie dann hier aus.",
    entfernteTextHandy: "Diese Karten werden nicht mehr angezeigt, belegen aber noch Platz auf dem Handy.",
    platzHandy: "Auf dem Handy ist nicht genug Platz für diese Karte. Löschen Sie Dinge, die Sie nicht mehr brauchen, oder wählen Sie eine kleinere Karte.",
    zurueckholen: "Zurückholen",
    zurueckholenName: (n: string) => `Detailkarte ${n} zurückholen`,
    loeschen: "Endgültig löschen",
    loeschenName: (n: string) => `Detailkarte ${n} endgültig löschen`,
    loeschenFrage: (n: string) => `Detailkarte „${n}“ endgültig löschen?`,
    loeschenText: "Das lässt sich nicht rückgängig machen. Wenn Sie die Karte später wieder möchten, brauchen Sie die Datei noch einmal.",
    geloescht: (n: string) => `Die Detailkarte „${n}“ wurde gelöscht.`,
    nameVorhanden: (n: string) => `Es gibt schon eine Detailkarte „${n}“. Entfernen Sie zuerst diese, dann können Sie die andere zurückholen.`,
  },

  speicherort: {
    erklaerung:
      "Sie können Ihre Fotos an einen anderen Ort bringen, zum Beispiel auf eine größere Festplatte. Hier öffnen Sie auch eine Sicherung, um Ihre Fotos zurückzuholen.",
    knopf: "Anderen Ort wählen",
    zielWaehlen: "Neuen Ort für Ihre Fotos wählen – oder eine Sicherung",
    vorgegeben: "Beim Ausprobieren in der Entwicklerversion ist der Speicherort fest vorgegeben und kann hier nicht geändert werden.",
    gleich: "Das ist schon der Speicherort Ihrer Fotos.",
    nichtLeer:
      "In diesem Ordner liegen schon andere Dateien. Bitte wählen Sie einen leeren Ordner – oder legen Sie im Auswahlfenster mit „Neuer Ordner“ einen an.",
    neuereVersion:
      "Diese Fotothek wurde mit einer neueren Version des Programms angelegt und kann hier nicht geöffnet werden.",
    umziehenTitel: "Fotos an den neuen Ort bringen?",
    umziehenText: "Alle Fotos, Alben und Schlagwörter kommen in diesen Ordner:",
    umziehenDauer: "Das kann bei vielen Fotos eine Weile dauern. Danach startet die Fotothek neu.",
    altBleibt: "Der bisherige Ordner bleibt zur Sicherheit unverändert erhalten.",
    umziehenKnopf: "Umziehen",
    oeffnenTitel: "Diese Fotothek öffnen?",
    oeffnenText: (n: number) =>
      n === 1
        ? "Hier liegt schon eine Fotothek (zum Beispiel eine Sicherung) mit 1 Foto:"
        : `Hier liegt schon eine Fotothek (zum Beispiel eine Sicherung) mit ${n.toLocaleString("de-DE")} Fotos:`,
    oeffnenHinweis:
      "Die Fotothek startet dafür neu und zeigt dann die Fotos von dort. Ihr bisheriger Ordner bleibt unverändert – Sie können jederzeit zurückwechseln.",
    oeffnenKnopf: "Öffnen",
    laeuftTitel: "Fotos werden umgezogen",
    vorbereiten: "Umzug wird vorbereitet …",
    laeuft: (erledigt: number, gesamt: number) =>
      `${erledigt.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")} Fotos`,
    nichtAusschalten: "Bitte warten Sie und schalten Sie den Computer nicht aus.",
    fertigTitel: "Fertig",
    fertigUmzug: "Ihre Fotos sind jetzt am neuen Ort.",
    fertigOeffnen: "Die Fotothek ist bereit.",
    fehlen: (n: number) =>
      n === 1
        ? "1 Foto konnte nicht mitgenommen werden, weil seine Datei fehlt oder beschädigt ist."
        : `${n.toLocaleString("de-DE")} Fotos konnten nicht mitgenommen werden, weil ihre Datei fehlt oder beschädigt ist.`,
    neuStartenText: "Damit es wirksam wird, startet die Fotothek jetzt neu.",
    neuStartenKnopf: "Jetzt neu starten",
    selbstNeuStarten: "Bitte schließen Sie die Fotothek und öffnen Sie sie wieder.",
  },

  sicherung: {
    titel: "Sicherung",
    text: "Legen Sie eine Kopie aller Fotos auf einer anderen Festplatte oder einem USB-Stick an. So sind Ihre Fotos sicher, auch wenn der Computer kaputtgeht. Beim nächsten Mal werden nur die neuen Fotos dazukopiert – das geht schnell.",
    knopf: "Sicherung erstellen",
    zielWaehlen: "Wohin soll die Sicherung? Zum Beispiel USB-Stick oder externe Festplatte",
    nochNie: "Es wurde noch keine Sicherung erstellt.",
    zuletzt: (wann: string) => `Letzte Sicherung: ${wann}`,
    ort: (ort: string) => `Gesichert nach: ${ort}`,
    wann: (zeit: string) => {
      const d = new Date(zeit);
      if (isNaN(d.getTime())) return zeit;
      const tag = d.toLocaleDateString("de-DE", { day: "numeric", month: "long", year: "numeric" });
      const uhr = d.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" });
      return `${tag} um ${uhr} Uhr`;
    },
    laeuftHinweis: "Bitte ziehen Sie den USB-Stick erst ab, wenn die Sicherung fertig ist.",
    bitteWarten: "Bitte warten Sie, bis die Sicherung fertig ist.",
    erstHinzufuegen: "Bitte warten Sie, bis die Fotos fertig hinzugefügt sind.",
    fertig: "Die Sicherung ist fertig.",
    neu: (n: number) =>
      n === 0
        ? "Alle Fotos waren schon gesichert."
        : n === 1
          ? "1 Foto wurde neu gesichert."
          : `${n.toLocaleString("de-DE")} Fotos wurden neu gesichert.`,
    fehlen: (n: number) =>
      n === 1
        ? "1 Foto konnte nicht gesichert werden, weil seine Datei fehlt oder beschädigt ist."
        : `${n.toLocaleString("de-DE")} Fotos konnten nicht gesichert werden, weil ihre Datei fehlt oder beschädigt ist.`,
    inBibliothek:
      "Die Sicherung kann nicht im Ordner der Fotothek selbst liegen. Bitte wählen Sie eine andere Festplatte oder einen USB-Stick.",
  },

  abgleich: {
    titel: "Mit anderem Gerät abgleichen",
    text: "Bringen Sie Alben, Herzen, Schlagwörter, Beschreibungen und Bearbeitungen in eine andere Fotothek – zum Beispiel vom Computer aufs Handy. Übertragen werden nur diese Angaben, keine Fotos. Sie gelten für Fotos, die auf beiden Geräten vorhanden sind.",
    textHandy:
      "Bringen Sie Alben, Herzen, Schlagwörter, Beschreibungen und Bearbeitungen in eine andere Fotothek – zum Beispiel vom Handy auf den Computer. Übertragen werden nur diese Angaben, keine Fotos. Die gespeicherte Datei ist zugleich eine Sicherung Ihrer Alben und Herzen.",
    weitergeben: "Angaben weitergeben",
    uebernehmen: "Angaben übernehmen",
    speichernTitel: "Wohin sollen die Angaben? Zum Beispiel auf einen USB-Stick",
    waehlenTitel: "Datei mit Angaben auswählen",
    filter: "Angaben der Fotothek",
    laeuft: "Bitte warten Sie einen Moment …",
    gespeichert: (fotos: number, alben: number) =>
      `Die Angaben sind gespeichert (${mehrzahl(fotos, "Foto", "Fotos")}, ${mehrzahl(alben, "Album", "Alben")}).`,
    gespeichertWeiter: "Öffnen Sie die Datei auf dem anderen Gerät mit „Angaben übernehmen“.",
    frageTitel: "Angaben übernehmen?",
    gefunden: (gefunden: number, gesamt: number) =>
      gefunden === gesamt
        ? `Die Datei enthält Angaben zu ${mehrzahl(gesamt, "Foto", "Fotos")} – alle sind hier vorhanden.`
        : `Die Datei enthält Angaben zu ${mehrzahl(gesamt, "Foto", "Fotos")}, davon ${gefunden.toLocaleString("de-DE")} hier vorhanden. Die übrigen gibt es hier nicht (verschickte, verkleinerte Kopien zählen als andere Fotos) – ihre Angaben werden übersprungen.`,
    dazu: "Dazu kommen:",
    frageHinweis: "Es wird nichts gelöscht und nichts entfernt. Sind Angaben verschieden, gilt die neuere.",
    ja: "Übernehmen",
    zeilen: (e: {
      alben_neu: number;
      alben_ergaenzt: number;
      album_fotos: number;
      herzen: number;
      schlagwoerter_neu: number;
      schlagwort_fotos: number;
      beschreibungen: number;
      daten: number;
      orte: number;
      bearbeitungen: number;
    }, fertig = false) => {
      const z: string[] = [];
      if (e.alben_neu) z.push(e.alben_neu === 1 ? "1 neues Album" : `${e.alben_neu.toLocaleString("de-DE")} neue Alben`);
      if (e.alben_ergaenzt)
        z.push(
          e.alben_ergaenzt === 1
            ? `1 vorhandenes Album ${fertig ? "wurde" : "wird"} ergänzt`
            : `${e.alben_ergaenzt.toLocaleString("de-DE")} vorhandene Alben ${fertig ? "wurden" : "werden"} ergänzt`,
        );
      if (e.album_fotos) z.push(`${mehrzahl(e.album_fotos, "Foto", "Fotos")} in Alben`);
      if (e.herzen) z.push(mehrzahl(e.herzen, "Herz", "Herzen"));
      if (e.schlagwort_fotos) z.push(`Schlagwörter für ${mehrzahl(e.schlagwort_fotos, "Foto", "Fotos")}`);
      if (e.schlagwoerter_neu) z.push(e.schlagwoerter_neu === 1 ? "1 neues Schlagwort" : `${e.schlagwoerter_neu.toLocaleString("de-DE")} neue Schlagwörter`);
      if (e.beschreibungen) z.push(mehrzahl(e.beschreibungen, "Beschreibung", "Beschreibungen"));
      if (e.daten) z.push(`Datum von Hand bei ${mehrzahl(e.daten, "Foto", "Fotos")}`);
      if (e.orte) z.push(`Ort von Hand bei ${mehrzahl(e.orte, "Foto", "Fotos")}`);
      if (e.bearbeitungen) z.push(e.bearbeitungen === 1 ? "1 bearbeitetes Foto" : `${e.bearbeitungen.toLocaleString("de-DE")} bearbeitete Fotos`);
      return z;
    },
    fertig: "Die Angaben wurden übernommen.",
    zurueck: "Die Angaben sind wieder wie vorher.",
    nichtsNeues: "Alle Angaben aus dieser Datei sind hier schon vorhanden.",
    keineFotos:
      "Keines der Fotos aus dieser Datei ist hier vorhanden. Die Angaben gelten nur für Fotos, die auf beiden Geräten liegen – fügen Sie die Fotos zuerst hinzu.",
    ungueltig:
      "Diese Datei enthält keine Angaben der Fotothek. Bitte wählen Sie eine Datei, die mit „Angaben weitergeben“ gespeichert wurde (Endung „.fotothek“).",
    neuer: "Diese Datei stammt aus einer neueren Fotothek. Bitte installieren Sie hier zuerst die neue Fotothek.",
    nichtGespeichert: "Die Angaben konnten nicht gespeichert werden. Vielleicht ist der USB-Stick voll oder schreibgeschützt – bitte wählen Sie einen anderen Ort.",
    nichtUebernommen: "Die Angaben konnten nicht übernommen werden. Es wurde nichts verändert. Bitte versuchen Sie es noch einmal.",
  },

  begruessung: {
    schritt: (nr: number, von: number) => `Schritt ${nr} von ${von}`,
    weiter: "Weiter",
    zurueck: "Zurück",
    los: "Los geht's",
    titel1: "Willkommen in Ihrer Fotothek",
    text1:
      "Hier sehen Sie alle Ihre Fotos auf einen Blick. Sie können sie in Alben ordnen, mit Schlagwörtern schnell wiederfinden und Lieblingsfotos mit einem Herz markieren.",
    titel2: "So kommen Ihre Fotos hinein",
    wege: [
      { titel: "Fotos hinzufügen", text: "einzelne Fotos auswählen" },
      { titel: "Ordner hinzufügen", text: "einen ganzen Ordner auf einmal, zum Beispiel vom USB-Stick" },
      { titel: "Hineinziehen", text: "Fotos oder Ordner mit der Maus in das Fenster ziehen" },
    ],
    text2: "Ihre Originale bleiben, wo sie sind, und werden nie verändert.",
    titel3: "Ihre Fotos bleiben bei Ihnen",
    text3:
      "Die Fotothek verbindet sich nie mit dem Internet. Niemand außer Ihnen sieht Ihre Fotos. Sie liegen in diesem Ordner:",
    text3handy: "Die Fotothek verbindet sich nie mit dem Internet. Niemand außer Ihnen sieht Ihre Fotos.",
    text3schrift: "Ist Ihnen die Schrift zu klein? Hier können Sie sie gleich größer stellen (auch später unter „Einstellungen“):",
  },

  papierkorb: {
    hinweis:
      "Fotos im Papierkorb sind überall ausgeblendet – auch in den Alben. Holen Sie sie zurück oder löschen Sie sie endgültig.",
    leerTitel: "Der Papierkorb ist leer",
    leerText: "Fotos, die Sie in den Papierkorb legen, landen hier. Sie können sie jederzeit zurückholen.",
    frage: (n: number) => (n === 1 ? "Foto in den Papierkorb legen?" : `${n.toLocaleString("de-DE")} Fotos in den Papierkorb legen?`),
    frageText: (n: number) =>
      n === 1
        ? "Das Foto verschwindet aus „Alle Fotos“ und aus allen Alben. Im Papierkorb können Sie es jederzeit zurückholen – dann ist es auch wieder in seinen Alben."
        : "Die Fotos verschwinden aus „Alle Fotos“ und aus allen Alben. Im Papierkorb können Sie sie jederzeit zurückholen – dann sind sie auch wieder in ihren Alben.",
    hineingelegt: (n: number) =>
      n === 1 ? "1 Foto liegt jetzt im Papierkorb." : `${n.toLocaleString("de-DE")} Fotos liegen jetzt im Papierkorb.`,
    zurueckgeholt: (n: number) => (n === 1 ? "1 Foto ist wieder da." : `${n.toLocaleString("de-DE")} Fotos sind wieder da.`),
    leerenFrage: "Papierkorb leeren?",
    loeschenFrage: (n: number) => (n === 1 ? "Dieses Foto endgültig löschen?" : `${n.toLocaleString("de-DE")} Fotos endgültig löschen?`),
    leerenText: (n: number) =>
      (n === 1 ? "1 Foto wird endgültig aus der Fotothek gelöscht. " : `${n.toLocaleString("de-DE")} Fotos werden endgültig aus der Fotothek gelöscht. `) +
      "Das kann man nicht rückgängig machen. Dateien an ihrem ursprünglichen Ort (zum Beispiel auf dem USB-Stick) werden nicht angetastet.",
    geloescht: (n: number) =>
      n === 1 ? "1 Foto wurde endgültig gelöscht." : `${n.toLocaleString("de-DE")} Fotos wurden endgültig gelöscht.`,
    fehlgeschlagen: (n: number) =>
      n === 1
        ? "1 Foto konnte gerade nicht gelöscht werden. Vielleicht ist es in einem anderen Programm geöffnet. Bitte versuchen Sie es später noch einmal."
        : `${n.toLocaleString("de-DE")} Fotos konnten gerade nicht gelöscht werden. Vielleicht sind sie in einem anderen Programm geöffnet. Bitte versuchen Sie es später noch einmal.`,
    ausPapierkorb: (n: number) =>
      n === 1 ? "1 Foto lag im Papierkorb und ist wieder da." : `${n.toLocaleString("de-DE")} Fotos lagen im Papierkorb und sind wieder da.`,
  },

  ordner: {
    titelEins: (name: string) => `Fotos aus „${name}“ hinzufügen`,
    titelMehrere: (n: number) => `Fotos aus ${n} Ordnern hinzufügen`,
    gefunden: (fotos: number, unterordner: number) =>
      (fotos === 1 ? "Hier ist 1 Foto" : `Hier sind ${fotos.toLocaleString("de-DE")} Fotos`) +
      (unterordner === 0 ? "." : unterordner === 1 ? " (auch in 1 Unterordner)." : ` (auch in ${unterordner.toLocaleString("de-DE")} Unterordnern).`),
    frage: "Sollen die Fotos gleich in ein Album?",
    neu: "Ja, in ein neues Album",
    neuMehrere: "Jeder Ordner wird ein eigenes Album mit dem Namen des Ordners.",
    nameBeschriftung: "Name des Albums",
    nameGibtEs: "Dieses Album gibt es schon. Die Fotos kommen dazu.",
    vorhanden: "Ja, in ein vorhandenes Album",
    vorhandenText: "Wählen Sie das Album:",
    keineAlben: "Sie haben noch keine Alben.",
    ohne: "Nein, nur hinzufügen",
    ohneText: "Die Fotos erscheinen unter „Alle Fotos“.",
    unteralben: "Unterordner als Unteralben anlegen",
    beispiele: (namen: string[]) => `zum Beispiel ${namen.map((n) => `„${n}“`).join(", ")}`,
    imAlbum: (name: string, mitUnter: boolean) =>
      mitUnter ? `Die Fotos sind jetzt im Album „${name}“ und seinen Unteralben.` : `Die Fotos sind jetzt im Album „${name}“.`,
    inAlben: "Jeder Ordner hat jetzt sein eigenes Album.",
    albumOeffnen: "Album öffnen",
  },

  favoriten: {
    leerTitel: "Noch keine Favoriten",
    leerText: "Klicken Sie bei einem Foto auf das Herz. Dann finden Sie es hier wieder.",
    /** Herz auf der Kachel und in der Großansicht */
    herzAn: "Favorit",
    herzAus: "Als Favorit markieren",
    gesetzt: (n: number) => (n === 1 ? "1 Foto ist jetzt ein Favorit." : `${n.toLocaleString("de-DE")} Fotos sind jetzt Favoriten.`),
    entfernt: (n: number) =>
      n === 1 ? "1 Foto ist kein Favorit mehr." : `${n.toLocaleString("de-DE")} Fotos sind keine Favoriten mehr.`,
    zurueck: "Die Favoriten sind wieder wie vorher.",
  },

  schlagwoerter: {
    leerTitel: "Noch keine Schlagwörter",
    leerText:
      "Mit Schlagwörtern finden Sie Fotos schnell wieder – zum Beispiel „Strand“, „Oma“ oder „Geburtstag“. Öffnen Sie ein Foto und klicken Sie unten auf „Schlagwörter“. Oder wählen Sie mehrere Fotos aus.",
    automatisch: "aus der Datei übernommen",
    dialogTitel: (n: number) => (n === 1 ? "Schlagwörter für dieses Foto" : `Schlagwörter für ${n.toLocaleString("de-DE")} Fotos`),
    vorhandenEins: "Dieses Foto hat die Schlagwörter:",
    vorhandenMehrere: "Diese Schlagwörter kommen bei den Fotos vor:",
    keine: "Noch keine.",
    beiAnzahl: (n: number, gesamt: number) => `bei ${n.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
    eingabeBeschriftung: "Schlagwort hinzufügen",
    eingabePlatzhalter: "zum Beispiel: Strand",
    vorschlaege: "Vorschläge – zum Übernehmen anklicken:",
    nameLeer: "Bitte geben Sie ein Schlagwort ein.",
    vergeben: (name: string, n: number) =>
      n === 1 ? `„${name}“ wurde bei 1 Foto ergänzt.` : `„${name}“ wurde bei ${n.toLocaleString("de-DE")} Fotos ergänzt.`,
    schonDa: (name: string) => `Die Fotos hatten „${name}“ schon.`,
    entfernt: (name: string, n: number) =>
      n === 1
        ? `„${name}“ wurde bei 1 Foto entfernt. Das Foto bleibt erhalten.`
        : `„${name}“ wurde bei ${n.toLocaleString("de-DE")} Fotos entfernt. Die Fotos bleiben erhalten.`,
    entfernenBeschriftung: (name: string) => `„${name}“ entfernen`,
    entferntKurz: (name: string) => `„${name}“ wurde entfernt.`,
    zurueckgeholt: "Die Schlagwörter sind wieder da.",
    loeschenFrage: (name: string) => `Schlagwort „${name}“ löschen?`,
    loeschenText: (n: number) =>
      n === 1
        ? "Das Schlagwort wird bei 1 Foto entfernt. Das Foto selbst bleibt erhalten."
        : `Das Schlagwort wird bei ${n.toLocaleString("de-DE")} Fotos entfernt. Die Fotos selbst bleiben erhalten.`,
    geloescht: (name: string) => `Das Schlagwort „${name}“ wurde gelöscht.`,
    umbenennenTitel: "Schlagwort umbenennen",
    nameBeschriftung: "Schlagwort",
    zusammengefuehrt: (name: string) => `Die Fotos haben jetzt alle das Schlagwort „${name}“.`,
    weg: "Dieses Schlagwort gibt es nicht mehr.",
    // Ober- und Unter-Schlagwörter
    neuTitel: "Neues Schlagwort",
    neuUnterTitel: (name: string) => `Neues Unter-Schlagwort in „${name}“`,
    neuPlatzhalter: "zum Beispiel: Tiere",
    neuUnterPlatzhalter: "zum Beispiel: Hund",
    nameVorhanden: (pfad: string) =>
      `Das Schlagwort „${pfad}“ gibt es schon. Jedes Schlagwort gibt es nur einmal – mit „Verschieben“ können Sie es an eine andere Stelle setzen.`,
    angelegt: (pfad: string) => `Das Schlagwort „${pfad}“ wurde angelegt.`,
    loeschenUnter: (namen: string[], eltern: string | null) =>
      `${namen.length === 1 ? `Das Unter-Schlagwort „${namen[0]}“ bleibt` : `Die Unter-Schlagwörter (${namen.join(", ")}) bleiben`} erhalten und ${
        namen.length === 1 ? "rückt" : "rücken"
      } ${eltern ? `unter „${eltern}“` : "nach ganz oben"}.`,
    suchBeschriftung: "Schlagwort suchen",
    suchPlatzhalter: "Schlagwort suchen …",
    keinTreffer: (text: string) => `Kein Schlagwort passt zu „${text}“.`,
    aufklappen: (name: string) => `Unter-Schlagwörter von „${name}“ zeigen`,
    zuklappen: (name: string) => `Unter-Schlagwörter von „${name}“ verbergen`,
    info: (gesamt: number, unter: number) => {
      const teile = [gesamt === 0 ? "Noch keine Fotos" : fotoAnzahl(gesamt)];
      if (unter > 0) teile.push(unter === 1 ? "1 Unter-Schlagwort" : `${unter.toLocaleString("de-DE")} Unter-Schlagwörter`);
      return teile.join(" · ");
    },
    unterSchlagwoerter: "Unter-Schlagwörter",
    inOben: (pfad: string) => `in ${pfad}`,
    mitUnteren: "mit allen Unter-Schlagwörtern",
    ansichtLeerTitel: "Noch keine Fotos mit diesem Schlagwort",
    ansichtLeerText:
      "Öffnen Sie ein Foto und klicken Sie unten auf „Schlagwörter“. Oder wählen Sie in „Alle Fotos“ mehrere Fotos aus und klicken Sie auf „Schlagwörter“.",
    verschiebenTitel: (name: string) => `„${name}“ verschieben`,
    verschiebenText: "Wählen Sie, wo das Schlagwort stehen soll. Seine Unter-Schlagwörter kommen mit. Die Fotos bleiben unverändert.",
    ganzOben: "Ganz oben",
    ganzObenText: "ohne Ober-Schlagwort",
    hierIstEs: "steht jetzt hier",
    verschoben: (name: string, ziel: string | null) => (ziel ? `„${name}“ steht jetzt unter „${ziel}“.` : `„${name}“ steht jetzt ganz oben.`),
    zurueckVerschoben: (name: string) => `„${name}“ steht wieder an der alten Stelle.`,
    zielUngueltig: "Ein Schlagwort kann nicht in sich selbst oder in eines seiner Unter-Schlagwörter verschoben werden.",
  },

  kalender: {
    titel: "Kalender",
    alleJahre: "Alle Jahre",
    fotos: (n: number) => fotoAnzahl(n),
    monatInfo: (fotos: number, tage: number) => `${fotoAnzahl(fotos)} an ${tage === 1 ? "1 Tag" : `${tage.toLocaleString("de-DE")} Tagen`}`,
    keineFotos: "keine Fotos",
    monatBeschriftung: (name: string, n: number) => (n > 0 ? `${name}: ${fotoAnzahl(n)}` : `${name}: keine Fotos`),
    tagBeschriftung: (datum: string, n: number) => `${datum}: ${fotoAnzahl(n)}`,
    wochentageKurz: ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"],
    wochentageLang: ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"],
    heute: "heute",
    leerTitel: "Der Kalender ist noch leer",
    leerText: "Sobald Sie Fotos hinzufügen, sehen Sie hier, an welchen Tagen sie aufgenommen wurden.",
    tagLeerTitel: "An diesem Tag gibt es keine Fotos",
    tagLeerText: "Vielleicht wurden sie gerade in den Papierkorb gelegt.",
    hinweisJahre: "Klicken Sie auf einen Monat, um ihn als Kalender zu sehen.",
    hinweisMonat: "Klicken Sie auf einen Tag mit Bild, um seine Fotos zu sehen. Mit den Knöpfen oben blättern Sie zu anderen Monaten.",
    monatsListe: (jahr: number) => `Monate im Jahr ${jahr}`,
  },

  karte: {
    titel: "Karte",
    beschriftung: "Weltkarte. Mit den Pfeiltasten verschieben, mit Plus und Minus vergrößern oder verkleinern.",
    steuerung: "Karte vergrößern oder verkleinern",
    groesser: "Größer",
    kleiner: "Kleiner",
    ganzeWelt: "Ganze Welt",
    laedt: "Die Karte wird vorbereitet …",
    quelle: "Kartendaten: Natural Earth · Ortsnamen: GeoNames",
    quelleDetail: "Kartendaten: Natural Earth, © OpenStreetMap-Mitwirkende · Ortsnamen: GeoNames",
    hinweis:
      "Klicken Sie auf ein Bündel, um seine Fotos zu sehen. Vergrößern: Mausrad, zwei Finger, Doppelklick oder die Knöpfe rechts. Verschieben: ziehen oder Pfeiltasten.",
    untertitel: (mitOrt: number, ohne: number) =>
      `${fotoAnzahl(mitOrt)} auf der Karte` + (ohne > 0 ? ` · ${fotoAnzahl(ohne)} ohne Ortsangabe` : ""),
    leerTitel: "Noch keine Fotos mit Ortsangabe",
    leerText:
      "Fotos vom Handy wissen meist, wo sie aufgenommen wurden. Solche Fotos erscheinen hier von selbst. Fotos ohne Ortsangabe werden auf der Karte weggelassen.",
    unterwegs: "Unterwegs",
    unterwegsIn: (land: string) => `Unterwegs in ${land}`,
    undWeitere: (name: string, n: number) => `${name} +${n}`,
    buendel: (name: string, n: number, weitere: number) =>
      `${weitere > 0 ? `${name} und ${weitere === 1 ? "1 weiterer Ort" : `${weitere} weitere Orte`}` : name}: ${fotoAnzahl(n)}`,
    stelle: "Fotos an dieser Stelle",
    ortsliste: "Ortsliste",
    ortslisteZeigen: "Ortsliste",
    ortslisteSchliessen: "Ortsliste schließen",
    hinfliegen: (name: string) => `Karte zu „${name}“ bewegen`,
    fotosVon: (name: string, n: number) => `${fotoAnzahl(n)} aus „${name}“ zeigen`,
    fotosKnopf: "Fotos",
    zurKarte: "Zur Karte",
    welt: "Weltkarte",
    wegBeschriftung: "Weg zu diesem Ort",
    ortLeerTitel: "Hier gibt es keine Fotos mehr",
    ortLeerText: "Vielleicht wurden sie gerade in den Papierkorb gelegt.",
    hinweisOrt: "Mit „Zur Karte“ oder der Esc-Taste kommen Sie zurück zur Karte – an dieselbe Stelle.",
    hinweisWeg: "Ausblenden",
    hinweisWiederAn: "Der Hinweis ist ausgeblendet. Unter „Einstellungen“ können Sie ihn wieder einschalten.",
    hinweisZuDenEinstellungen: "Zu den Einstellungen",
    fehlerTitel: "Die Karte kann hier nicht angezeigt werden",
    fehlerText: "Ihr Computer kann die Karte leider nicht zeichnen. Vielleicht hilft es, den Computer neu zu starten oder die Grafikkarte zu aktualisieren.",
    fehlerTextHandy: "Ihr Handy kann die Karte leider nicht zeichnen. Vielleicht hilft es, das Handy neu zu starten.",
  },

  suche: {
    titel: (text: string) => `Suche: „${text}“`,
    leerTitel: "Nichts gefunden",
    leerText:
      "Versuchen Sie es mit dem Namen eines Albums, einem Schlagwort, einem Monat wie „Juli 2024“, einem Jahr wie „2023“ oder dem Namen Ihrer Kamera.",
    alben: "Passende Alben",
    schlagwoerter: "Passende Schlagwörter",
  },

  filter: {
    titel: "Welche Fotos möchten Sie sehen?",
    text: "Die Auswahl gilt sofort. Die Zahlen zeigen, wie viele Ihrer Fotos dazu passen.",
    sterne: "Sterne",
    egal: "Egal",
    mindestens: (n: number) => (n === 1 ? "mindestens 1 Stern" : `mindestens ${n} Sterne`),
    kamera: "Kamera",
    alleKameras: "Alle Kameras",
    objektiv: "Objektiv",
    alleObjektive: "Alle Objektive",
    brennweite: "Brennweite",
    alleBrennweiten: "Alle Brennweiten",
    brennweiten: {
      weitwinkel: { name: "Weitwinkel", text: "unter 35 mm" },
      normal: { name: "Normal", text: "35 bis 70 mm" },
      tele: { name: "Tele", text: "über 70 bis 200 mm" },
      supertele: { name: "Supertele", text: "über 200 mm" },
    } as Record<string, { name: string; text: string }>,
    brennweiteHinweis: "Bei Handys zählt die Brennweite so, wie sie bei einer üblichen Kamera wäre.",
    keineKameradaten: "Zu Ihren Fotos sind keine Kameradaten gespeichert. Danach kann man hier nicht filtern.",
    fertig: "Fertig",
    laedt: "Wird geladen …",
    chipKamera: (name: string) => `Kamera: ${name}`,
    chipObjektiv: (name: string) => `Objektiv: ${name}`,
    chipBrennweite: (name: string) => `Brennweite: ${name}`,
    chipEntfernen: (text: string) => `Filter „${text}“ entfernen`,
    // Schlagwörter (mit/ohne) und Alben (ohne)
    schlagwoerter: "Schlagwörter",
    schlagwoerterText: "Klicken Sie bei einem Schlagwort auf „Mit“ oder „Ohne“. Ein Schlagwort gilt immer auch für alle Schlagwörter darunter.",
    mit: "Mit",
    ohne: "Ohne",
    mitBeschriftung: (name: string) => `Nur Fotos mit „${name}“ zeigen`,
    ohneBeschriftung: (name: string) => `Fotos mit „${name}“ ausblenden`,
    mehrere: "Wenn Sie mehrere Schlagwörter mit „Mit“ wählen, zeigen:",
    einesDavon: "Fotos mit mindestens einem davon",
    alleDavon: "Nur Fotos mit allen davon",
    alben: "Alben ausblenden",
    albenText: "Fotos aus diesen Alben (und ihren Unteralben) werden nicht gezeigt.",
    albumOhneBeschriftung: (name: string) => `Fotos aus „${name}“ ausblenden`,
    albumSuchen: "Album suchen …",
    albumSuchBeschriftung: "Album suchen",
    keinAlbum: (text: string) => `Kein Album passt zu „${text}“.`,
    gewaehlt: "Gewählt:",
    gewaehltEntfernen: (name: string) => `„${name}“ nicht mehr filtern`,
    chipMit: (namen: string[], alle: boolean) => `Mit: ${namen.join(alle ? " und " : " oder ")}`,
    chipOhne: (namen: string[]) => `Ohne: ${namen.join(", ")}`,
    chipAlbenOhne: (namen: string[]) => `Ohne Album: ${namen.join(", ")}`,
    leerTitel: "Keine Fotos passen dazu",
    leerText: "Entfernen Sie einen Filter, um wieder mehr Fotos zu sehen.",
    beschriftung: "Aktive Filter",
  },

  sortieren: {
    titel: "Reihenfolge ändern",
    hinweis:
      "Ziehen Sie ein Foto mit der Maus oder dem Finger an die gewünschte Stelle. Oder klicken Sie ein Foto an und benutzen Sie die Knöpfe „Nach vorne“ und „Nach hinten“.",
  },

  alben: {
    anzahl: (n: number) => (n === 0 ? "Noch leer" : fotoAnzahl(n)),
    leerTitel: "Noch keine Alben",
    leerText:
      "Mit Alben ordnen Sie Ihre Fotos – zum Beispiel „Urlaub 2024“ oder „Die Enkel“. Ein Foto kann in mehreren Alben sein, ohne doppelt Platz zu brauchen.",
    albumLeerTitel: "Dieses Album ist noch leer",
    albumLeerText:
      "Klicken Sie auf „Fotos hinzufügen“ und wählen Sie Fotos aus Ihrer Fotothek. Sie können Fotos auch vom Computer in dieses Fenster ziehen.",
    neuTitel: "Neues Album",
    umbenennenTitel: "Album umbenennen",
    nameBeschriftung: "Name des Albums",
    namePlatzhalter: "zum Beispiel: Urlaub 2024",
    nameLeer: "Bitte geben Sie einen Namen ein.",
    nameVorhanden: "Hier gibt es schon ein Album mit diesem Namen. Bitte wählen Sie einen anderen Namen.",
    loeschenFrage: (name: string) => `Album „${name}“ löschen?`,
    loeschenText: "Die Fotos bleiben in Ihrer Fotothek erhalten. Nur das Album verschwindet.",
    geloescht: (name: string) => `Das Album „${name}“ wurde gelöscht. Die Fotos sind weiter unter „Alle Fotos“.`,
    wiederhergestellt: (name: string) => `Das Album „${name}“ ist wieder da.`,
    entfernenFrage: (n: number, name: string) =>
      n === 1 ? `1 Foto aus dem Album „${name}“ entfernen?` : `${n.toLocaleString("de-DE")} Fotos aus dem Album „${name}“ entfernen?`,
    entfernenText: (n: number) =>
      n === 1
        ? "Das Foto wird nicht gelöscht. Es bleibt unter „Alle Fotos“ und in anderen Alben erhalten."
        : "Die Fotos werden nicht gelöscht. Sie bleiben unter „Alle Fotos“ und in anderen Alben erhalten.",
    entfernt: (n: number, name: string) =>
      n === 1
        ? `1 Foto wurde aus dem Album „${name}“ entfernt.`
        : `${n.toLocaleString("de-DE")} Fotos wurden aus dem Album „${name}“ entfernt.`,
    zurueckgeholt: "Die Fotos sind wieder im Album.",
    hinzugefuegt: (n: number, name: string) =>
      n === 1
        ? `1 Foto wurde zum Album „${name}“ hinzugefügt.`
        : `${n.toLocaleString("de-DE")} Fotos wurden zum Album „${name}“ hinzugefügt.`,
    hinzugefuegtMehrere: (fotos: number, alben: number) =>
      fotos === 1
        ? `1 Foto wurde zu ${alben} Alben hinzugefügt.`
        : `${fotos.toLocaleString("de-DE")} Fotos wurden zu ${alben} Alben hinzugefügt.`,
    schonDrin: (n: number) =>
      n === 1 ? "1 Foto war schon im Album." : `${n.toLocaleString("de-DE")} Fotos waren schon im Album.`,
    titelbildGesetzt: (name: string) => `Das Titelbild von „${name}“ wurde geändert.`,
    imAlbum: (name: string) => `Die Fotos sind jetzt im Album „${name}“.`,
    wahlTitel: "Zu welchem Album hinzufügen?",
    wahlText: (n: number) =>
      n === 1 ? "Wählen Sie ein oder mehrere Alben für 1 Foto." : `Wählen Sie ein oder mehrere Alben für ${n.toLocaleString("de-DE")} Fotos.`,
    keineAlben: "Sie haben noch keine Alben. Geben Sie unten einen Namen ein, um das erste anzulegen.",
    neuesAlbumBeschriftung: "Oder ein neues Album anlegen:",
    albumWeg: "Dieses Album gibt es nicht mehr.",
    ablegen: (name: string) => `Die Fotos kommen in Ihre Fotothek und in das Album „${name}“.`,
    titelbild: "Titelbild",

    // ---- Unteralben ----
    anzahlUnteralben: unteralbenAnzahl,
    /** Kachel: „77 Fotos · 2 Unteralben“ */
    kachelText: (fotos: number, unteralben: number) =>
      unteralben === 0
        ? fotos === 0
          ? "Noch leer"
          : fotoAnzahl(fotos)
        : `${fotos === 0 ? "Keine Fotos" : fotoAnzahl(fotos)} · ${unteralbenAnzahl(unteralben)}`,
    unteralbenTitel: "Unteralben",
    unteralbenZeigen: "Auch die Fotos aus den Unteralben zeigen",
    mitUnteralben: "mit Unteralben",
    neuUnterTitel: (name: string) => `Neues Unteralbum in „${name}“`,
    keineEigenenFotosTitel: "Hier liegen keine Fotos direkt",
    keineEigenenFotosText:
      "Die Fotos stecken in den Unteralben oben. Setzen Sie das Häkchen „Auch die Fotos aus den Unteralben zeigen“, um alle hier zu sehen.",
    loeschenFrageMitUnter: (name: string, n: number) =>
      n === 1 ? `Album „${name}“ und sein Unteralbum löschen?` : `Album „${name}“ und seine ${n} Unteralben löschen?`,
    loeschenTextMitUnter: "Die Fotos bleiben in Ihrer Fotothek erhalten. Nur die Alben verschwinden.",
    entfernenFrageMitUnter: (n: number, name: string) =>
      n === 1
        ? `1 Foto aus „${name}“ und seinen Unteralben entfernen?`
        : `${n.toLocaleString("de-DE")} Fotos aus „${name}“ und seinen Unteralben entfernen?`,
    verschiebenTitel: (name: string) => `Wohin soll „${name}“?`,
    verschiebenText: "Wählen Sie das Album, in das es kommen soll. Unteralben und Fotos wandern mit.",
    ganzOben: "Ganz oben",
    ganzObenText: "als eigenes Album, nicht in einem anderen",
    hierIstEs: "hier ist es jetzt",
    zurueckVerschoben: (name: string) => `„${name}“ ist wieder an seinem alten Platz.`,
    /** Beim Ziehen eines Albums neben der Maus */
    ziehenNach: (ziel: string) => `In „${ziel}“ legen`,
    ziehenNachOben: "Nach ganz oben legen",
    ziehenHinweis: "Auf ein anderes Album ziehen",
    ziehenGehtNicht: "Nicht in sich selbst",
    verschoben: (name: string, ziel: string | null) =>
      ziel === null ? `„${name}“ ist jetzt ein eigenes Album ganz oben.` : `„${name}“ ist jetzt in „${ziel}“.`,
    nameVorhandenZiel: (ziel: string | null) =>
      ziel === null
        ? "Ganz oben gibt es schon ein Album mit diesem Namen. Bitte benennen Sie eines der beiden vorher um."
        : `In „${ziel}“ gibt es schon ein Album mit diesem Namen. Bitte benennen Sie eines der beiden vorher um.`,
  },

  raster: {
    ausgewaehlt: "ausgewählt",
    fotoBeschriftung: (datum: string) => `Foto vom ${datum}`,
    videoBeschriftung: (datum: string, laenge: string) => `Video vom ${datum}, Länge ${laenge}`,
    wirdVorbereitet: "Wird vorbereitet",
    kaputt: "Dieses Bild kann nicht angezeigt werden",
    videoKaputt: "Für dieses Video gibt es kein Vorschaubild",
    tagAuswaehlen: (tag: string) => `Alle Fotos vom ${tag} auswählen`,
    tagAbwaehlen: (tag: string) => `Fotos vom ${tag} nicht mehr auswählen`,
    tagAuswaehlenKurz: "– alle Fotos dieses Tages auswählen",
    tagAbwaehlenKurz: "– Fotos dieses Tages nicht mehr auswählen",
    monatAuswaehlen: (monat: string) => `Alle Fotos aus ${monat} auswählen`,
    monatAbwaehlen: (monat: string) => `Fotos aus ${monat} nicht mehr auswählen`,
    monatAuswaehlenKurz: "– alle Fotos dieses Monats auswählen",
    monatAbwaehlenKurz: "– Fotos dieses Monats nicht mehr auswählen",
  },

  grossansicht: {
    aufgenommen: "Aufgenommen",
    datumAusDatei: "Datum der Datei (kein Aufnahmedatum gespeichert)",
    alben: "Alben",
    inAlben: "In den Alben:",
    schlagwoerter: "Schlagwörter",
    keineAlben: "In keinem Album",
    keineSchlagwoerter: "Keine",
    nichtAnzeigbar: "Dieses Bild konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt.",
    vollbildHinweis: "Blättern mit den Pfeiltasten · Strg + Mausrad vergrößert · Esc beendet das Vollbild",
    groesser: "Größer",
    kleiner: "Kleiner",
    ganzesFoto: "Ganzes Foto",
    vergroessern: "Vergrößern",
    zoomStufe: (prozent: number) => `${prozent.toLocaleString("de-DE")} %`,
    zoomBeschriftung: "Vergrößerung",
    zoomHinweis: "Strg + Mausrad oder Doppelklick vergrößert. Mit gedrückter Maus verschieben.",
    naechsterTag: (datum: string) => `Nächster Tag: ${datum}`,
    vorherigerTag: (datum: string) => `Voriger Tag: ${datum}`,
    position: (nr: number, gesamt: number) =>
      `Foto ${nr.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
  },

  bearbeiten: {
    knopf: "Bearbeiten",
    titel: "Foto bearbeiten",
    hinweis: "Das Original bleibt immer erhalten. Sie können jederzeit zum Original zurück.",
    speichern: "Speichern",
    speichertGerade: "Wird gespeichert …",
    original: "Original wiederherstellen",
    vergleichen: "Original ansehen",
    vergleichenAus: "Bearbeitung ansehen",
    drehen: "Drehen",
    links: "Nach links drehen",
    rechts: "Nach rechts drehen",
    zuschneiden: "Zuschneiden",
    zuschneidenAn: "Zuschneiden",
    zuschneidenFertig: "Zuschneiden fertig",
    zuschneidenHinweis: "Ziehen Sie an den Ecken oder verschieben Sie den Rahmen. Pfeiltasten bewegen ihn ebenfalls.",
    format: "Seitenverhältnis",
    formate: { frei: "Frei", original: "Wie das Foto", quadrat: "Quadrat", "4:3": "4 : 3", "3:2": "3 : 2", "16:9": "16 : 9" } as Record<string, string>,
    ganzesFoto: "Ganzes Foto",
    rahmen: "Ausschnitt verschieben",
    ecke: { lo: "Ecke oben links", ro: "Ecke oben rechts", lu: "Ecke unten links", ru: "Ecke unten rechts" } as Record<string, string>,
    lichtFarbe: "Licht und Farbe",
    helligkeit: "Helligkeit",
    kontrast: "Kontrast",
    farbe: "Farbstärke",
    waerme: "Wärme",
    wert: (v: number) => (v > 0 ? `+${v}` : `${v}`),
    reglerZurueck: "Licht und Farbe zurücksetzen",
    automatisch: "Automatisch verbessern",
    automatischLaeuft: "Wird verbessert …",
    automatischHinweis: "Stellt Helligkeit, Kontrast und Farbstärke passend ein. Danach können Sie mit den Reglern nachbessern.",
    schonGut: "Dieses Foto sieht schon gut aus – es wurde nichts verändert.",
    geradeRichten: "Gerade richten",
    geradeHinweis: "Schieben, bis der Horizont gerade ist. Die Linien helfen dabei.",
    grad: (v: number) => `${v > 0 ? "+" : ""}${v.toLocaleString("de-DE", { minimumFractionDigits: 1, maximumFractionDigits: 1 })}°`,
    verwerfenFrage: "Änderungen verwerfen?",
    verwerfenText: "Sie haben das Foto bearbeitet, aber noch nicht gespeichert. Wenn Sie jetzt schließen, gehen diese Änderungen verloren.",
    verwerfen: "Verwerfen",
    gespeichert: "Die Bearbeitung wurde gespeichert. Das Original bleibt erhalten.",
    originalWieder: "Das Foto ist wieder im Original.",
    bearbeitet: "bearbeitet",
    gifHinweis: "Bewegte Bilder (GIF) zeigen nach dem Bearbeiten nur noch das erste Bild. Mit „Original wiederherstellen“ bewegt es sich wieder.",
    ladeFehler: "Dieses Bild konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt.",
  },

  diashow: {
    titel: "Diashow",
    starten: "Diashow",
    abHier: "Diashow ab hier",
    zurueck: "Zurück",
    vor: "Weiter",
    pause: "Anhalten",
    weiter: "Fortsetzen",
    tempo: (s: number) => `Alle ${s} Sekunden`,
    tempoHinweis: "Klicken, um die Zeit je Foto zu ändern",
    zufallAn: "Zufällige Reihenfolge",
    zufallAus: "Der Reihe nach",
    beenden: "Diashow beenden",
    position: (nr: number, gesamt: number) => `${nr.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
    musikWaehlen: "Musik wählen",
    musikWaehlenHinweis: "Ein Lied von Ihrem Computer (MP3, M4A, WAV …) spielt während der Diashow",
    musikAn: "Musik an",
    musikAus: "Musik aus",
    musikWechseln: "Andere Musik",
    musikDateien: "Musik",
    musikFehler: "Diese Musik konnte nicht abgespielt werden. Vielleicht ist die Datei beschädigt oder in einem anderen Format.",
  },

  speicher: {
    berechnen: "Der Speicherplatz wird berechnet … Bei vielen Fotos dauert das einige Sekunden.",
    fehler: "Der Speicherplatz konnte nicht berechnet werden. Bitte versuchen Sie es noch einmal.",
    neuBerechnen: "Neu berechnen",
    belegt: "Ihre Fotothek belegt",
    belegtHandy: "Die Fotothek braucht auf dem Handy",
    inhalt: (fotos: number, videos: number) =>
      [fotos === 1 ? "1 Foto" : `${fotos.toLocaleString("de-DE")} Fotos`, videos > 0 ? (videos === 1 ? "1 Video" : `${videos.toLocaleString("de-DE")} Videos`) : null]
        .filter(Boolean)
        .join(" und "),
    geteilt: (groesse: string) =>
      `Davon teilen sich ${groesse} den Platz mit Ihren Original-Fotos (sie liegen auf derselben Festplatte). Dafür braucht die Fotothek keinen zusätzlichen Platz.`,
    handyFotos: (inhalt: string, groesse: string, einzeln: boolean) =>
      einzeln
        ? `Ihr ${inhalt} (${groesse}) bleibt, wo es ist. Dafür braucht die Fotothek keinen zusätzlichen Platz.`
        : `Ihre ${inhalt} (${groesse}) bleiben, wo sie sind. Dafür braucht die Fotothek keinen zusätzlichen Platz.`,
    laufwerk: (name: string) => `Festplatte ${name}`,
    frei: (frei: string, gesamt: string) => `Noch ${frei} von ${gesamt} frei`,
    knapp: "Der Platz auf dieser Festplatte wird knapp. Leeren Sie den Papierkorb oder wählen Sie in den Einstellungen einen anderen Speicherort.",
    laufwerkBeschriftung: (frei: string, gesamt: string) => `Belegter Platz auf der Festplatte: noch ${frei} von ${gesamt} frei`,
    /** Handy */
    laufwerkHandy: "Speicher des Handys",
    knappHandy: "Der Speicher des Handys wird knapp. Leeren Sie den Papierkorb oder löschen Sie Fotos und Apps, die Sie nicht mehr brauchen.",
    laufwerkBeschriftungHandy: (frei: string, gesamt: string) => `Belegter Speicher auf dem Handy: noch ${frei} von ${gesamt} frei`,
    wofuerTitel: "Wofür der Platz gebraucht wird",
    bereiche: {
      fotos: "Fotos",
      videos: "Videos",
      papierkorb: "Papierkorb",
      vorschau: "Vorschaubilder",
      karten: "Detailkarten",
      daten: "Fotothek-Daten",
      sonstiges: "Sonstiges",
    } as Record<string, string>,
    bereichInfo: {
      papierkorb: "Wird frei, wenn Sie den Papierkorb leeren.",
      vorschau: "Kleine Bilder für die Übersicht. Die Fotothek kann sie jederzeit neu erzeugen.",
      daten: "Alben, Schlagwörter, Herzen, Beschreibungen, Kameradaten – siehe unten.",
      karten: "Karten mit Straßen und Orten, die Sie hinzugefügt haben.",
      sonstiges: "Zum Beispiel halbfertige Kopien. Sie werden beim nächsten Start aufgeräumt.",
    } as Record<string, string>,
    zumPapierkorb: "Zum Papierkorb",
    ordnerTitel: "Fotos nach Ordnern",
    nachJahr: "Nach Jahr",
    nachHerkunft: "Nach Herkunft",
    nachJahrInfo: "So legt die Fotothek die Fotos ab: ein Ordner für jedes Jahr. Fotos im Papierkorb sind nicht mitgezählt.",
    nachHerkunftInfo: "Aus welchem Ordner die Fotos hinzugefügt wurden. Fotos im Papierkorb sind nicht mitgezählt.",
    nachJahrInfoHandy: "Ihre Fotos auf dem Handy, nach dem Jahr der Aufnahme. Fotos im Papierkorb sind nicht mitgezählt.",
    nachHerkunftInfoHandy: "In welchem Ordner auf dem Handy die Fotos liegen. Fotos im Papierkorb sind nicht mitgezählt.",
    ordnerWahl: "Fotos gruppieren",
    weitere: (n: number, jahre: boolean) => (jahre ? (n === 1 ? "1 weiteres Jahr" : `${n} weitere Jahre`) : n === 1 ? "1 weiterer Ordner" : `${n} weitere Ordner`),
    alleZeigen: (n: number) => `Alle ${n.toLocaleString("de-DE")} zeigen`,
    wenigerZeigen: "Weniger zeigen",
    anzahl: (n: number) => (n === 1 ? "1 Foto" : `${n.toLocaleString("de-DE")} Fotos`),
    keineFotos: "Noch keine Fotos in der Fotothek.",
    datenTitel: "Ihre Fotothek-Daten",
    datenInfo:
      "Alben, Schlagwörter, Herzen, Beschreibungen und Kameradaten speichert die Fotothek in einer eigenen Datei. Die Fotos selbst sind darin nicht enthalten. So viel Platz braucht jeder Teil:",
    datenTeile: {
      kameradaten: "Kameradaten (Kamera, Belichtung, Ort aus der Kamera …)",
      fotoliste: "Liste der Fotos (Datum, Herz, Beschreibung …)",
      alben: "Alben",
      schlagwoerter: "Schlagwörter",
      orte: "Ortsnamen zu den Fotos",
      von_hand: "Ort von Hand",
      bearbeitungen: "Bearbeitungen",
      einstellungen: "Einstellungen",
      frei: "Freier Platz in der Datei (wird wiederverwendet)",
      sonstiges: "Verwaltung und letzte Änderungen",
    } as Record<string, string>,
    anteil: (prozent: string) => `${prozent} %`,
    kuchenBeschriftung: (titel: string) => `Kuchendiagramm: ${titel}. Die Zahlen stehen in der Liste daneben.`,
    teilBeschriftung: (name: string, groesse: string, prozent: string) => `${name}: ${groesse} (${prozent} %)`,
  },

  video: {
    zeile: (laenge: string) => `Video, ${laenge} lang`,
    abspielen: "Abspielen",
    anhalten: "Anhalten",
    zurueck: "10 Sekunden zurück",
    vor: "10 Sekunden vor",
    zurueckKurz: "10 s zurück",
    vorKurz: "10 s vor",
    tonAus: "Ton aus",
    tonAn: "Ton an",
    stelle: "Stelle im Video",
    zeit: (jetzt: string, gesamt: string) => `${jetzt} von ${gesamt}`,
    nichtAbspielbar: "Dieses Video kann die Fotothek nicht abspielen.",
    erweiterungHinweis:
      "Bei Videos vom iPhone fehlt Windows vielleicht die kostenlose Erweiterung „HEVC-Videoerweiterungen“ aus dem Microsoft Store. Sie können das Video aber mit dem Abspielprogramm von Windows ansehen.",
    mitWindows: "Mit Windows abspielen",
    mitWindowsFehler: "Das Video konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt.",
  },

  weitergeben: {
    knopf: "Weitergeben",
    titel: (n: number) => (n === 1 ? "Foto weitergeben" : `${n.toLocaleString("de-DE")} Fotos weitergeben`),
    hinweis:
      "Die Fotothek legt Kopien in einen neuen Ordner – zum Beispiel zum Verschicken per E-Mail oder für einen USB-Stick. Ihre Bearbeitungen sind enthalten. Die Fotos in der Fotothek bleiben unverändert. Videos werden immer in voller Größe kopiert.",
    groesse: "Wie groß sollen die Kopien sein?",
    klein: "Klein",
    kleinHinweis: "Gut für E-Mail und Nachrichten",
    mittel: "Mittel",
    mittelHinweis: "Gut zum Ansehen am Bildschirm",
    voll: "Volle Größe",
    vollHinweis: "Beste Qualität, zum Beispiel zum Drucken",
    mitOrt: "Aufnahmeort mitgeben",
    ohneOrtHinweis: "Ohne Haken kann niemand sehen, wo die Fotos aufgenommen wurden.",
    mitOrtHinweis: "Wer die Fotos bekommt, kann sehen, wo sie aufgenommen wurden.",
    starten: "Ordner wählen und speichern",
    ordnerTitel: "Wohin sollen die Kopien?",
    laeuft: (fertig: number, gesamt: number) => `Fotos werden vorbereitet … ${fertig.toLocaleString("de-DE")} von ${gesamt.toLocaleString("de-DE")}`,
    fertig: (n: number, ordner: string) =>
      `Fertig! ${n === 1 ? "Das Foto liegt" : `${n.toLocaleString("de-DE")} Fotos liegen`} jetzt im Ordner „${ordner}“.`,
    fehlgeschlagen: (n: number) =>
      n === 1 ? "1 Foto konnte nicht kopiert werden. Vielleicht ist die Datei beschädigt." : `${n.toLocaleString("de-DE")} Fotos konnten nicht kopiert werden. Vielleicht sind die Dateien beschädigt.`,
    fertigHinweis: "Diese Kopien können Sie jetzt verschicken oder auf einen USB-Stick ziehen.",
    ordnerZeigen: "Ordner öffnen",
    /** Handy: über „Teilen“ von Android */
    knopfHandy: "Teilen",
    titelHandy: (n: number) => (n === 1 ? "Foto teilen" : `${n.toLocaleString("de-DE")} Fotos teilen`),
    hinweisHandy:
      "Danach wählen Sie, wohin – zum Beispiel WhatsApp oder E-Mail. Bearbeitungen sind dabei, die Fotos selbst bleiben unverändert.",
    startenHandy: "Teilen",
    teilenMit: "Teilen mit …",
  },

  reisen: {
    titel: "Vorschläge: Ihre Reisen",
    hinweis: "Die Fotothek hat Tage gefunden, an denen Sie weit weg von zu Hause fotografiert haben. Möchten Sie daraus ein Album machen?",
    alsAlbum: "Als Album anlegen",
    weg: "Reiseweg",
    ablehnen: "Nicht vorschlagen",
    abgelehnt: "Dieser Vorschlag wird nicht mehr gezeigt.",
    tageZeigen: (name: string) => `Fotos von „${name}“ ansehen`,
    alle: (n: number) => `Alle ${n.toLocaleString("de-DE")} Vorschläge zeigen`,
    weniger: "Weniger zeigen",
    albumTitel: "Neues Album für diese Reise",
    angelegt: (name: string, n: number) => `Das Album „${name}“ mit ${n === 1 ? "1 Foto" : `${n.toLocaleString("de-DE")} Fotos`} wurde angelegt.`,
    albumOeffnen: "Album öffnen",
    reisewegKnopf: "Reiseweg",
    reisewegHinweis: "Zeigt auf der Karte, in welcher Reihenfolge die Fotos aufgenommen wurden",
    keinWeg: "Für diese Fotos lässt sich kein Weg zeigen – es ist höchstens ein Aufnahmeort bekannt.",
    wegTitel: (name: string) => `Reiseweg: ${name}`,
    wegStationen: (n: number) => `${n.toLocaleString("de-DE")} Stationen`,
    anfang: "Anfang",
    ende: "Ende",
    wegAusblenden: "Weg ausblenden",
  },

  speicherkarte: {
    gefunden: (name: string | null, laufwerk: string, n: number) =>
      `${name ? `Speicherkarte „${name}“` : "Eine Speicherkarte"} (Laufwerk ${laufwerk}) wurde erkannt: ${n === 1 ? "1 Foto" : `${n.toLocaleString("de-DE")} Fotos`}. Fotos, die schon in der Fotothek sind, werden nicht doppelt gespeichert. Auf der Karte wird nichts verändert.`,
    uebernehmen: "Fotos übernehmen",
  },

  drucken: {
    knopf: "Drucken",
    /** Name des Druckauftrags (Handy: erscheint im Druckdienst von Android) */
    auftrag: "Fotos aus der Fotothek",
    titel: (n: number) => (n === 1 ? "Foto drucken" : `${n.toLocaleString("de-DE")} Fotos drucken`),
    anordnung: "Wie viele Fotos auf eine Seite?",
    eins: "1 Foto je Seite",
    einsHinweis: "So groß wie möglich",
    zwei: "2 Fotos je Seite",
    zweiHinweis: "Untereinander",
    vier: "4 Fotos je Seite",
    vierHinweis: "Zwei nebeneinander, zwei darunter",
    uebersicht: "Übersicht",
    uebersichtHinweis: "12 kleine Fotos je Seite",
    mitText: "Datum und Beschreibung darunter drucken",
    seiten: (n: number) => (n === 1 ? "Das ist 1 Seite." : `Das sind ${n.toLocaleString("de-DE")} Seiten.`),
    drucken: "Drucken",
    bereitet: "Seiten werden vorbereitet …",
  },

  beschreibung: {
    titel: "Beschreibung",
    /** Leer (Wunsch des Nutzers, 8.12.2026): ein Beispieltext sah aus wie eine echte Beschreibung */
    platzhalter: "",
    hinweis: "Ihre Beschreibung wird auch bei der Suche gefunden.",
    speichern: "Beschreibung speichern",
    verwerfen: "Verwerfen",
    gespeichert: "Die Beschreibung wurde gespeichert.",
    entfernt: "Die Beschreibung wurde entfernt.",
  },

  erinnerungen: {
    titel: "Heute vor … Jahren",
    vorJahren: (n: number) => (n === 1 ? "Heute vor 1 Jahr" : `Heute vor ${n} Jahren`),
    tagBeschriftung: (n: number, jahr: number, fotos: number) =>
      `${n === 1 ? "Vor 1 Jahr" : `Vor ${n} Jahren`} (${jahr}): ${fotoAnzahl(fotos)} – ansehen`,
    alleAnsehen: "Diashow",
    alleAnsehenHinweis: "Alle Fotos von diesem Tag als Diashow zeigen",
    ausblenden: "Heute ausblenden",
    mehr: (n: number) => `+${n.toLocaleString("de-DE")}`,
    jahresrueckblick: "Jahresrückblick",
    jahresrueckblickHinweis: (jahr: number) => `Die schönsten Fotos aus ${jahr} als Diashow: alle mit Herz und von jedem Tag eines`,
    rueckblickLeer: "In diesem Jahr gibt es keine Fotos.",
  },

  sicherungErinnerung: {
    nie: "Ihre Fotos wurden noch nie gesichert. Eine Sicherung auf einer USB-Festplatte schützt sie, falls der Computer kaputtgeht.",
    langeHer: (tage: number) => `Ihre letzte Sicherung ist ${tage.toLocaleString("de-DE")} Tage her. Sichern Sie Ihre Fotos am besten wieder einmal.`,
    jetzt: "Jetzt sichern",
  },

  vonHand: {
    // Datum
    datumAendern: "Datum ändern",
    datumTitel: (n: number) => (n === 1 ? "Datum des Fotos ändern" : `Datum von ${n.toLocaleString("de-DE")} Fotos ändern`),
    bisher: (t: string) => `Bisher: ${t}`,
    datumHinweis: (n: number) =>
      n === 1
        ? "Das Foto selbst bleibt unverändert. Die Fotothek merkt sich das neue Datum und sortiert das Foto danach ein."
        : "Die Fotos selbst bleiben unverändert. Die Fotothek merkt sich das neue Datum und sortiert die Fotos danach ein.",
    datumFeld: "Neues Datum",
    uhrzeitFeld: "Uhrzeit (wenn Sie sie wissen)",
    uhrzeitHinweisEins: "Ohne Uhrzeit bleibt die bisherige Uhrzeit.",
    uhrzeitHinweisMehrere: "Ohne Uhrzeit behält jedes Foto seine eigene Uhrzeit.",
    datumFehlt: "Bitte wählen Sie ein Datum.",
    datumUngueltig: "Dieses Datum gibt es nicht. Bitte prüfen Sie Tag, Monat und Jahr.",
    datumSpeichern: "Datum speichern",
    datumUrsprung: "Ursprüngliches Datum wiederherstellen",
    ursprung: "Ursprüngliches Datum",
    datumGeaendert: (n: number) =>
      n === 1 ? "Das Datum wurde geändert." : `Das Datum von ${n.toLocaleString("de-DE")} Fotos wurde geändert.`,
    datumZurueck: (n: number) =>
      n === 1 ? "Das ursprüngliche Datum ist wieder da." : `Bei ${n.toLocaleString("de-DE")} Fotos ist das ursprüngliche Datum wieder da.`,
    datumNieGeaendert: "Bei diesen Fotos wurde das Datum nie geändert.",
    vonHandGeaendert: "von Hand geändert",
    // Ort
    ortFestlegen: "Ort festlegen",
    ortAendern: "Ort ändern",
    ortTitel: (n: number) => (n === 1 ? "Ort des Fotos festlegen" : `Ort von ${n.toLocaleString("de-DE")} Fotos festlegen`),
    ortHinweis: "Suchen Sie einen Ort oder schieben Sie die Karte, bis die Nadel an der richtigen Stelle steht.",
    suchFeld: "Ort suchen",
    suchBeispiel: "zum Beispiel Lucca oder Neustadt, Bayern",
    suchen: "Suchen",
    nichtsGefunden: "Dazu wurde kein Ort gefunden. Versuchen Sie den Namen einer Stadt oder eines Dorfes.",
    vorschlaegeTag: "Orte von anderen Fotos am selben Tag:",
    fotosDort: (n: number) => (n === 1 ? "1 Foto" : `${n.toLocaleString("de-DE")} Fotos`),
    gemerkt: "Gemerkter Ort",
    nadelBei: (name: string | null) => (name ? `Die Nadel steht bei: ${name}` : "Die Nadel steht an keinem bekannten Ort."),
    nochNichtsGewaehlt: "Wählen Sie oben einen Ort oder schieben Sie die Karte an die richtige Stelle.",
    karteHinweis: "Karte verschieben: mit der Maus ziehen, mit dem Finger wischen oder mit den Pfeiltasten. Vergrößern: Mausrad, zwei Finger oder Tasten + und −.",
    keineKarte: "Die Karte kann auf diesem Computer nicht angezeigt werden. Sie können den Ort aber über die Suche festlegen.",
    keineKarteHandy: "Die Karte kann auf diesem Handy nicht angezeigt werden. Sie können den Ort aber über die Suche festlegen.",
    karteBeschriftung: "Karte zum Festlegen des Ortes. Die Nadel in der Mitte zeigt den Ort.",
    vergroessern: "Karte vergrößern",
    verkleinern: "Karte verkleinern",
    ortUebernehmen: "Diesen Ort übernehmen",
    ortGesetzt: (n: number, name: string | null) =>
      (n === 1 ? "Der Ort des Fotos wurde festgelegt" : `Der Ort von ${n.toLocaleString("de-DE")} Fotos wurde festgelegt`) +
      (name ? `: ${name}.` : "."),
    ortMerken: "Ort merken",
    ortGemerkt: (name: string) => `Der Ort „${name}“ ist gemerkt. Sie können ihn jetzt bei anderen Fotos einfügen.`,
    ortEinfuegen: (name: string) => `Ort einfügen: ${name}`,
    ortEntfernen: "Ort von Hand entfernen",
    ortEntfernenFrage: (n: number) => (n === 1 ? "Ort von Hand entfernen?" : `Ort von Hand bei ${n.toLocaleString("de-DE")} Fotos entfernen?`),
    ortEntfernenText:
      "Der von Ihnen festgelegte Ort wird entfernt. Hat die Kamera selbst einen Ort gespeichert, gilt wieder dieser. Das Foto selbst bleibt unverändert.",
    ortEntfernt: (n: number) =>
      n === 1 ? "Der Ort von Hand wurde entfernt." : `Der Ort von Hand wurde bei ${n.toLocaleString("de-DE")} Fotos entfernt.`,
    ortNieGesetzt: "Bei diesen Fotos wurde kein Ort von Hand festgelegt.",
    ortVonHand: "von Hand festgelegt",
    keinOrt: "Kein Ort bekannt",
    ohneNamen: "Ort ohne Namen",
    rueckgaengigGemacht: "Die Änderung wurde rückgängig gemacht.",
  },

  details: {
    titel: "Details zum Foto",
    bearbeitetJa: "Ja – das Original bleibt erhalten",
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
      ort: "Ort",
      koordinaten: "Koordinaten",
      herkunft: "Festgelegt",
      bearbeitet: "Bearbeitet",
      name: "Ursprünglicher Name",
      format: "Format",
      groesse: "Größe",
      pixel: "Bildgröße",
      laenge: "Länge",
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
    Videolaenge: "Länge des Videos",
    Videogroesse: "Bildgröße des Videos",
    Videodrehung: "Drehung beim Abspielen",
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
    platteVoll:
      "Auf dem gewählten Laufwerk ist nicht genug Platz. Bitte nehmen Sie eine größere Festplatte oder einen größeren USB-Stick.",
    nichtErreichbar: "Der gewählte Ort ist nicht erreichbar. Ist der USB-Stick oder die Festplatte richtig angesteckt?",
    keinZugriff: "In diesem Ordner darf die Fotothek nichts speichern. Bitte wählen Sie einen anderen Ort.",
  },
} as const;
