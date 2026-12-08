# Fotothek – Plan in Etappen

Nach jeder Etappe: anhalten, Startanleitung + Ausprobier-Liste für den Nutzer, auf Rückmeldung warten.

## Etappe 1 – Grundgerüst, Hinzufügen, „Alle Fotos“, Großansicht  ✅ (3.12.2026)
Abweichungen vom ursprünglichen Plan:
- Nur eine Vorschaugröße (kürzere Seite 400 px); die Großansicht zeigt direkt das Original.
- Die Mehrfachauswahl („Auswählen“-Knopf) kommt mit Etappe 2, weil es erst dort Aktionen dafür gibt.
- Gemessen (Entwicklerversion): 20.000 Fotos in 85 s hinzugefügt, Raster flüssig.

1. Projektgerüst: Tauri 2 + Svelte 5 + TypeScript (Vite), strikte CSP, minimale Berechtigungen, lokale Schrift (Atkinson Hyperlegible, OFL) und SVG-Icons.
2. Datenschutz-Prüfskript (`npm run pruefen:datenschutz`): durchsucht `cargo tree` nach Netzwerk-Crates und das Frontend/`package-lock.json` nach externen URLs bzw. Netzwerk-Paketen. Läuft ab jetzt bei jeder Etappe mit.
3. Datenbank mit Migrationssystem (`user_version`), WAL. Schema v1:
   - `fotos` (id, sha256 UNIQUE, pfad_relativ, endung, groesse, breite, hoehe, ausrichtung, aufnahme_zeit, quelle_name, hinzugefuegt_am, favorit, im_papierkorb_seit)
   - `alben` (id, name, titelfoto_id, erstellt_am, sortierung)
   - `album_fotos` (album_id, foto_id, position) – Reihenfolge im Album
   - `schlagwoerter` (id, name UNIQUE COLLATE NOCASE), `foto_schlagwoerter`
   - `einstellungen` (schluessel, wert)
   - Spalten für später (Bearbeitungen, Ähnlichkeit) kommen per neuer Migration.
4. Hinzufügen (Dateien, Ordner rekursiv, Drag & Drop): SHA-256 → Duplikat? → EXIF-Datum/Ausrichtung lesen → Kopie in Temp-Datei → atomar umbenennen nach `library\JJJJ\MM\<sha256>.<endung>` → DB-Eintrag in Transaktion. Fortschritt + freundliche Zusammenfassung („42 Fotos hinzugefügt. 3 Fotos waren schon vorhanden.“). Aufräumen nach Absturz beim Start.
5. Vorschaubilder im Hintergrund (2 Größen: Raster ~ 320 px, Großansicht-Vorschau ~ 1600 px), EXIF-Ausrichtung angewendet, Fortschrittsanzeige.
6. „Alle Fotos“: virtualisiertes Raster, gruppiert nach Monat und Tag, neueste oben, Tastatur-Navigation, Mehrfachauswahl (Auswahl-Modus per Knopf, kein Strg nötig).
7. Großansicht: Pfeiltasten/Wischen, Esc, unten Datum (+ Platz für Alben/Schlagwörter).
8. Tests (`cargo test`): erzeugte Testbilder (JPG mit/ohne EXIF, PNG, WebP, GIF, kaputte Datei), Hinzufügen, Duplikate, Ablagepfad, Original unverändert, Absturz-Simulation.

## Etappe 1b – Kameradaten (Wunsch des Nutzers, Fotograf) ✅ (3.12.2026)
- Beim Hinzufügen möglichst alle Metadaten erfassen: EXIF (Kamera, Objektiv, Seriennummern, Blende, Zeit, ISO,
  Brennweite/KB, Belichtungskorrektur, Blitz, Programm, Messmethode, Weißabgleich, Farbraum, Software, Fotograf,
  Copyright, Beschreibung, GPS, Zeitzone) + XMP (Bewertung, Stichwörter, Titel, Beschreibung, Farbmarkierung).
- Zusätzlich alle lesbaren Felder als Liste (für die Experten-Ansicht) und das rohe XMP. Vollständige Quelle bleibt das
  Original in der Bibliothek → spätere Programmversionen können nachlesen (Spalte `version`).
- Migration 0002 (`foto_kameradaten`), Nachtragen für vorhandene Fotos im Hintergrund.
- Großansicht: Kurzzeile (Kamera · Objektiv · f/… · 1/… s · ISO · mm) + Knopf „Details“ (Taste I) mit allen Angaben
  und Histogramm (aus dem Vorschaubild berechnet).
- „Alle Kameradaten anzeigen“: Experten-Liste mit deutschen Feldnamen und -werten (Datum, GPS, Aufzählungen übersetzt).
- Demo-Fotos mit vollen Kameradaten: `cd src-tauri; cargo run --example demofotos -- <bibliotheksordner>`.

## Etappe 2 – Alben ✅ (3.12.2026)
- Album-Übersicht als große Kacheln mit Titelbild; anlegen, umbenennen, löschen (mit Rückfrage + Rückgängig; Fotos bleiben).
- Fotos per Mehrfachauswahl zu einem oder mehreren Alben hinzufügen (Dialog mit Häkchen + „Neues Album“).
- Aus Album entfernen (löscht nie), Reihenfolge per Drag & Drop (auch Touch) und alternativ Knöpfe „nach vorne/hinten“.
- Titelbild wählen. Tests für Album-Logik.
- Umsetzung: Migration 0003 (Album-Löschen nur vorgemerkt → „Rückgängig“; endgültig beim nächsten Start).
  Seitenleiste mit Album-Liste (1 Klick ins Album). Im Album: „Fotos hinzufügen“ wählt aus „Alle Fotos“ aus;
  Fotos, die man vom Computer ins offene Album zieht, landen auch im Album. Neue Fotos kommen nach Aufnahmezeit ans Ende.
  Auswahl: Klick, Umschalt+Klick (Bereich), Strg+A, Leertaste; Esc beendet. Sortieren: eigener Modus „Reihenfolge ändern“
  (Ziehen mit Maus/Finger, Knöpfe, Strg+Pfeil). Großansicht: „Zu Album hinzufügen“, im Album „Als Titelbild“,
  „Aus dem Album entfernen“ (auch Entf), Anzeige „In den Alben: …“.
- Nachtrag (Wunsch des Nutzers, 3.12.2026): Knopf „Sortieren“ im Album – Aufnahmedatum, Dateiname, Zeitpunkt des
  Hinzufügens, Sterne, Kamera, Objektiv, Brennweite, Blende, Belichtungszeit, ISO, jeweils auch umgekehrt.
  Gespeichert pro Album in der Datenbank (Migration 0004: `sortiert_nach`, `sortierung_umgekehrt`), nicht als JSON.
  Sortieren ist nur eine Ansicht: die eigene Reihenfolge (`album_fotos.position`) bleibt immer unverändert erhalten.
  „Reihenfolge ändern“ schaltet automatisch zurück auf die eigene Reihenfolge. Logik in `sortierung.rs` (für Etappe 3
  „Alle Fotos“ wiederverwendbar).
- Nachtrag (Wunsch des Nutzers, 3.12.2026): Unteralben (z. B. „Urlaub Italien“ → „Lucca“, „Genua“), beliebig tief.
  Migration 0005: `alben.eltern_id`, `alben.unteralben_zeigen`. Nur Verweise – kein Foto wird doppelt gespeichert.
  Im Album oben die Unteralben als Kacheln, darunter die eigenen Fotos; Häkchen „Auch die Fotos aus den Unteralben
  zeigen“ (pro Album gemerkt, jedes Foto nur einmal). Knöpfe „Neues Unteralbum“ und „Verschieben“ (auch nach ganz oben).
  Namen nur unter Geschwistern eindeutig. Löschen nimmt Unteralben mit (ein „Rückgängig“ holt alle zurück).
  Seitenleiste als Baum (klappt beim offenen Album auf), Übersicht zeigt nur die obersten Alben.
- Nachtrag (Wunsch des Nutzers, 3.12.2026): Alben mit der Maus verschieben – Kachel oder Seitenleisten-Eintrag auf ein
  anderes Album ziehen (wird Unteralbum), auf „Alben“ ziehen (nach ganz oben). Zeiger-Ereignisse statt HTML-Drag&Drop
  (das Fenster nimmt Dateien selbst an); Esc bricht ab; Verschieben hat „Rückgängig“. Mit dem Finger: Knopf „Verschieben“.
  Umschalt- oder Strg-Klick auf ein Foto startet direkt den Auswahlmodus.

## Etappe 3 – Schlagwörter, Favoriten, Suche ✅ (3.12.2026, wartet auf Rückmeldung)
Umsetzung:
- Migration 0006: `foto_schlagwoerter.automatisch`, `schlagwoerter_abgewaehlt` (entfernte automatische kommen nicht wieder).
  Schlagwörter groß/klein-unabhängig; Umbenennen auf einen vorhandenen Namen fasst beide zusammen; Schlagwörter ohne
  Fotos verschwinden. Entfernen/Löschen mit „Rückgängig“.
- Seitenleiste: Suchfeld (Strg+F), „Favoriten“, „Schlagwörter“ (Übersicht mit Anzahl, Klick zeigt die Fotos;
  dort Umbenennen/Löschen). Suche versteht Monat/Jahr, Albumnamen (auch übergeordnete), Schlagwörter, Kamera,
  Objektiv, Dateiname, Titel; zeigt passende Alben und Schlagwörter über den Fotos.
- Herz auf jeder Kachel (beim Darüberfahren, mit dem Finger immer), in der Großansicht (auch Taste H) und für die Auswahl.
- Fenster „Schlagwörter“ für ein Foto (Großansicht) oder eine Auswahl: vorhandene mit ✕, Eingabe mit Vorschlägen.
- „Sortieren“ und „Filtern“ (Sterne, Kamera, Objektiv, Brennweitenbereich nach Kleinbild) für Alle Fotos, Favoriten,
  Schlagwörter und Suche; aktive Filter als Chips unter dem Kopf. Sortierung wird gemerkt (Tabelle `einstellungen`),
  Gruppen nach Monat/Tag nur bei Sortierung nach Datum. Logik in `suche.rs`, Tests in `tests/suche.rs`.
- Nachtrag (Wunsch des Nutzers, 3.12.2026): Beim Hinzufügen ganzer Ordner (Knopf oder Hineinziehen, außerhalb eines
  Albums) fragt ein Fenster „Sollen die Fotos gleich in ein Album?“: neues Album (Name = Ordnername, änderbar;
  vorgewählt), vorhandenes Album oder ohne Album. Häkchen „Unterordner als Unteralben anlegen“ (vorgewählt).
  Gibt es das Album an dieser Stelle schon, kommen die Fotos dazu. Logik in `ordner.rs`, Tests in `tests/ordner.rs`.
Abweichung: Automatische Schlagwörter nur aus den Stichwörtern der Datei (XMP). Kamera und Objektiv werden nicht zu
Schlagwörtern, sondern sind über „Filtern“ und das Suchfeld erreichbar (sonst wäre die Schlagwort-Liste voller Technik).

- Schlagwörter frei vergeben mit Vorschlägen beim Tippen, an mehrere Fotos gleichzeitig; Filter nach Schlagwort.
- Herz-Knopf (Raster, Großansicht, Mehrfachauswahl) + Ansicht „Favoriten“.
- Ein Suchfeld: Albumname, Schlagwort, Monat/Jahr („Juli 2024“, „2024“, „Juli“). Großansicht zeigt Alben und Schlagwörter.
- Sortieren: Aufnahmedatum (neu/alt), zuletzt hinzugefügt, Kamera, Objektiv, Bewertung, Brennweite, ISO, Blende.
- Filtern nach Kamera, Objektiv, Bewertung (Sterne), Brennweitenbereich; Suchfeld versteht auch Kamera-/Objektivnamen.
- Automatische Schlagwörter: Kameramodell, Objektiv, XMP-Stichwörter (z. B. aus Lightroom) – als „automatisch“ markiert.

## Etappe 4 – Papierkorb, Einstellungen, Sicherung, Begrüßung ✅
- Papierkorb: in den Papierkorb legen (Rückfrage + „Rückgängig“ für einige Sekunden), Wiederherstellen, „Papierkorb leeren“ (deutliche Rückfrage, dann erst endgültig löschen). Tests.
- Einstellungen: Speicherort (mit sicherem Umzug der Bibliothek), Schriftgröße normal/groß/sehr groß, hell/dunkel.
- „Sicherung erstellen“: Ordner/externe Festplatte wählen, Bibliothek + Datenbank (konsistente Kopie über SQLite-Backup) kopieren, nur Neues/Geändertes, mit Fortschritt.
- Begrüßung beim ersten Start (3 Schritte).

Umsetzung (Notizen):
- Papierkorb = Vermerk `im_papierkorb_seit` (kein Verschieben). Wieder hinzugefügte Fotos kommen automatisch aus dem Papierkorb zurück. Leeren entfernt nur den Bibliotheks-Namen (bei Verknüpfung bleibt das Original), dann Vorschau und Eintrag.
- Aussehen (Schriftgröße, Farben, „Begrüßung gesehen“) liegt im Programm selbst (nicht in der Bibliothek), gilt also auch nach einem Speicherort-Wechsel.
- Sicherung: `<Ziel>\Fotothek-Sicherung\` hat denselben Aufbau wie eine Bibliothek (kann direkt geöffnet werden). Immer echte Kopien, jede nach dem Schreiben erneut geprüft; Datenbank per `VACUUM INTO`, erst am Ende eingesetzt (Abbruch → vorige Sicherung bleibt brauchbar). In der Sicherung wird nie gelöscht. Vorschaubilder werden nicht gesichert. LIESMICH.txt erklärt das Zurückholen.
- Speicherort ändern: Ordner wählen → leer: Umzug (gleiche Festplatte = Verknüpfung, sonst geprüfte Kopie; Vorschaubilder kommen mit) · nicht leer: Unterordner „Fotothek“ · enthält eine Fotothek/Sicherung: öffnen. Danach Neustart. Der alte Ordner bleibt unverändert. Fehlschlag → neuer Ordner wird wieder geleert.
- In der Entwicklerversion mit `FOTOTHEK_BIBLIOTHEK` ist der Speicherort fest (Knopf gesperrt, Hinweis sichtbar), damit nie die Einstellung der echten Fotothek verstellt wird.
- Sicherung, Umzug, Hinzufügen und Papierkorb-Leeren laufen nie gleichzeitig (gemeinsame Sperre).

## Etappe 5 – Installationsprogramm & Dokumente ✅
- NSIS-Installer (currentUser, Startmenü + Desktop, deutsch), Deinstallation lässt Fotos unberührt.
- Datenschutz-Prüfung als Abschluss-Check, DATENSCHUTZ.md (inkl. Firewall-Regel Schritt für Schritt).
- ANLEITUNG.md mit Bildschirmfotos für Endnutzer.

Umsetzung (Notizen):
- `npm run tauri build` → `src-tauri/target/release/bundle/nsis/Fotothek_<version>_x64-setup.exe` (ca. 3,5 MB). Installiert nach `%LOCALAPPDATA%\Fotothek`, Startmenü-Eintrag, Desktop-Verknüpfung (Häkchen am Ende, vorgewählt). WebView2 wird nicht mitgeliefert und nicht heruntergeladen (Windows 10/11 haben es über Windows Update).
- Eigene deutsche Installer-Texte in `src-tauri/windows/German.nsh` (ohne BOM – Tauri setzt selbst eine). Beim Entfernen wird überall klargestellt: Ihre Fotos bleiben erhalten. Die Deinstallation löscht nur Programm und – auf Wunsch – `%APPDATA%`/`%LOCALAPPDATA%\de.fotothek.app`.
- Datenschutz-Prüfung läuft beim Bauen mit (`beforeBuildCommand`); neue Prüfung H (Installer: currentUser, keine Download-Erweiterungen/Adressen, Prüfung im Build).
- Bildschirmfotos aus der Beispiel-Bibliothek (`cargo run --example beispielbibliothek`), helle Darstellung, ohne Ordnerpfade, in `docs/bilder/`.
- Offen/bewusst nicht gemacht: Code-Signatur (Windows zeigt beim ersten Start „Der Computer wurde durch Windows geschützt“ – in der Anleitung erklärt; ein Zertifikat kostet Geld).

## Nachtrag – Ober-/Unter-Schlagwörter und erweiterte Filter (Wunsch des Nutzers, 6.12.2026) ✅
- Schlagwörter in Ebenen wie Alben (z. B. „Tiere“ → „Hund“, „Katze“, „Vögel“), beliebig tief. Migration 0007:
  `schlagwoerter.eltern_id` (ON DELETE SET NULL), `schlagwoerter.angelegt` (selbst angelegte/einsortierte bleiben auch ohne Fotos).
- Namen bleiben im ganzen Programm eindeutig (Vorschläge beim Tippen zeigen den Platz: „Hund – in Tiere“).
- Ein Schlagwort steht immer auch für alles darunter: Ansicht „Tiere“, Filter und Suchfeld finden auch „Hund“.
- Übersicht „Schlagwörter“: aufklappbarer Baum, „Alle aufklappen“, Suchfeld (Treffer flach mit Weg „Tiere › Vögel ›“).
- Ansicht eines Schlagworts: Unter-Schlagwörter als Leiste oben; Knöpfe „Neues Unter-Schlagwort“, „Verschieben“ (Fenster mit
  Suchfeld, „Ganz oben“), „Umbenennen“, „Löschen“. „Zurück“ führt zum Ober-Schlagwort.
- Löschen: Unter-Schlagwörter rücken eine Ebene nach oben; „Rückgängig“ stellt Platz, Unter-Schlagwörter und Fotos wieder her.
  Zusammenführen per Umbenennen nimmt die Unter-Schlagwörter mit (ohne Kreise).
- Filter: Schlagwörter „Mit“/„Ohne“ (mehrere; bei mehreren „Mit“: mindestens eines oder alle), Alben „Ohne“ (samt Unteralben).
  Baum mit Suchfeld im Filterfenster (`BaumWahl.svelte`), Chips über den Fotos („Mit: Hund oder Katze“, „Ohne Album: Arbeit“).
- Tests: `tests/schlagwort_baum.rs` (8 Tests). Beispiel-Bibliothek enthält jetzt Natur/Menschen/Unterwegs mit Unter-Schlagwörtern.
- Idee für später: hierarchische Stichwörter aus Lightroom (`lr:hierarchicalSubject`, „Tiere|Hund“) automatisch als Baum übernehmen.

## Nachtrag – Datum anklicken wählt aus; Kalender (Wunsch des Nutzers, 6.12.2026) ✅
- „Alle Fotos“: Klick auf ein Tages- oder Monatsdatum wählt alle Fotos darunter aus (startet die Auswahl), erneuter Klick wählt ab.
- Kalender (Seitenleiste unter „Alle Fotos“), drei Stufen:
  1. Jahre (neuestes oben) mit 12 Monatskacheln (Bild, Anzahl; leere Monate blass, nicht klickbar)
  2. Monatsblatt Mo–So, Tage mit Titelbild und Anzahl; „‹ / ›“ springen zum vorigen/nächsten Monat mit Fotos (leere überspringen);
     Pfeiltasten, Enter, Bild↑/↓, Wischen; „heute“ markiert
  3. Tag: gewohntes Raster (Morgen → Abend), „‹ / ›“ zum vorigen/nächsten Tag mit Fotos
  Esc / Zurück-Knopf geht eine Stufe zurück, der zuletzt gewählte Monat/Tag bekommt wieder den Fokus.
- Umsetzung: `kalender.rs` (Fotos je Tag per Fensterfunktion, Titelbild = erstes Herz-Foto, sonst frühestes), `Abfrage.tag`,
  Jahre/Monate rechnet die Oberfläche (`zustand.kalenderMonate/-Jahre`), `Kalender.svelte`. Tests: `tests/kalender.rs`.
- Noch nicht: Filter im Kalender, „Heute vor X Jahren“.

## Nachtrag – Vergrößern in der Großansicht; Tageswechsel im Kalender (Wunsch des Nutzers, 6.12.2026) ✅
- Großansicht (auch Vollbild): Strg + Mausrad bzw. Touchpad-Zoom vergrößert an der Mausposition (bis 800 %), Doppelklick/
  Doppeltippen wechselt 250 % ↔ ganzes Foto, zwei Finger zoomen, Tasten + / − / 0. Vergrößert: Verschieben mit Maus/Finger
  oder Mausrad; Leiste „Kleiner · 250 % · Größer · Ganzes Foto“ (im Vollbild nur bei Bewegung sichtbar); Esc zeigt erst
  wieder das ganze Foto. Beim Blättern wird die Vergrößerung zurückgesetzt. Umsetzung: CSS-Transform (ohne will-change,
  damit das Original scharf bleibt), Rad-Ereignis nicht passiv.
- Kalender-Tag in der Großansicht: Am Ende/Anfang des Tages führen „Nächstes“/„Vorheriges“ (auch Pfeiltasten, Wischen)
  direkt zum ersten/letzten Foto des nächsten/vorigen Tages mit Fotos; die Knöpfe zeigen dann „Nächster Tag: …“; das neue
  Datum wird kurz eingeblendet (`zustand.kalenderTagInGrossansicht`).

## Nachtrag – Weltkarte mit Fotos (Wunsch des Nutzers, 6.12.2026) ✅
- K1 Orte erkennen: mitgeliefertes Ortsverzeichnis (`src-tauri/daten/orte.tsv`, GeoNames ab ~1.000 Einwohnern, deutsche
  Namen, Vorsilben wie „Gespanschaft“ gekürzt), Zuordnung „nächster Ort, große Städte ziehen Vororte an“, Land/Region vom
  Ort; Migration 0008 `foto_orte` (nur Kürzel, Stand-Nummer, neu berechenbar). Anzeige in Details und unterer Leiste der
  Großansicht, Suche nach Ort/Region/Land.
- K2 Übersichtskarte: Natural Earth (Land, Seen, Flüsse, Grenzen, Regionsgrenzen, große Straßen) als GeoJSON in
  `public/karte/`, MapLibre GL JS, Beschriftung in Atkinson Hyperlegible über `font-faces`, hell/dunkel. CSP: `connect-src`
  und `worker-src` nur `'self'`. Karte wird erst beim Öffnen geladen.
- K3 Bündel: Land (< Zoom 4,8) → Region (< 7,3) → Ort (< 11) → einzeln; Bündel näher als 76 px werden eins (Klick zoomt
  hinein). Vorschaukärtchen, Klick zeigt die Fotos (Ansicht „ort“ mit Weg, Abfrage `nur`), Esc/„Zur Karte“ zurück an
  dieselbe Stelle (Karte bleibt unsichtbar erhalten).
- K4 Ortsliste (aufklappbar, Name = hinfliegen, „Fotos“ = Fotos zeigen), Anleitung, README.
- Später möglich (vom Nutzer gewünscht): detailreiche Karten mit Straßen nur für ausgewählte Länder (Deutschland, evtl.
  Italien, Kroatien).

## Nachtrag – Detailkarten als Kartenpakete (Wunsch des Nutzers, 6.12.2026)
Entscheidung: **keine** zweite Programmversion mit Internet. Die Fotothek bleibt offline; genauere Karten kommen als
eigene Dateien („Kartenpakete“, PMTiles mit OpenStreetMap-Vektorkacheln, Stufe „Genau“ = bis Zoom 14, ohne Häuser und
Geschäfte), die man hinzufügt. Pakete liegen nicht im Git-Projekt, sondern werden getrennt angeboten (z. B. GitHub-Release).
Gewünschte Gegenden: **ganz Deutschland**, Österreich, Norditalien, Kroatien. Ablage der erzeugten Pakete beim Nutzer:
`D:\Bilder\Fotothek\Fotothek Karten\`.
- [x] D0 Weniger Platz beim Entwickeln (weniger Fehlersuch-Angaben im Bau).
- [x] D1 Werkzeug `scripts/kartenpaket.mjs` (nur Entwickler, holt einmalig die Gegend aus der Protomaps-Karte, lässt Häuser/
      Geschäfte weg, schneidet nach Landes-/Regionsgrenzen zu, schreibt Name, Gebiet, Stand, Lizenz ins Paket).
- [x] D2 Fotothek liest Pakete (Rust, ohne Netzwerk-Bibliothek), Kartenstil für Straßen/Namen/Wald/Wasser/Bahn hell+dunkel,
      keine doppelten Ortsnamen, Tests mit winzigem Testpaket.
- [x] D3 Einstellungen → Detailkarten: hinzufügen (Knopf, Drag & Drop), Liste, entfernen mit Rückfrage + Rückgängig;
      Sicherung lässt Pakete weg, Umzug nimmt sie mit; Anleitung/README.
- [x] D4 Pakete für den Nutzer erzeugen und prüfen; Beschreibung, wie man sie auf GitHub anbietet.

## Nachtrag – iPhone-Fotos und Videos (Wunsch des Nutzers, 6.12.2026)
Über die Bausteine von Windows (WIC/Media Foundation, Store-Erweiterungen „HEIF-Bilderweiterungen“ und
„HEVC-Videoerweiterungen“), ohne zusätzliche Bibliothek, ohne Netzwerk. Live-Foto-Kurzvideos vorerst weglassen.
Testdateien des Nutzers: `D:\Bilder\test_HEIC_datein` (Testvideos aus dem Internet: Unterordner `Testvideos-Internet`).
- [x] H1 iPhone-Fotos (HEIC): erkennen, Vorschau, Großansicht, Kameradaten/Ort, richtige Drehung, Tests.
- [x] H2 Videos aufnehmen (MOV, MP4): Datum, Ort, Gerät, Länge, Drehung, Vorschaubild über Media Foundation,
      Doppelte, Live-Foto-Filme werden ausgelassen und gemeldet; Migration 12; Tests.
- [x] H3 Videos ansehen: ▶ und Länge im Raster, Abspielen in der Großansicht (große Knöpfe, Schieber, Leertaste,
      Umschalt+Pfeil, Wischen), Stückweise-Laden zum Spulen, Hinweis + „Mit Windows abspielen“, Weitergeben
      (unverändert, Ort nur auf Wunsch), Standbild für Diashow/Drucken; Tests.
- [x] H4 Feinschliff: Anleitung, README, Hinweis bei fehlender HEVC-Erweiterung (Videos werden trotzdem übernommen,
      Vorschaubilder beim nächsten Start neu versucht), eigener Platzhalter für Videos ohne Vorschaubild.
- [ ] H5 (zuletzt) Mit einem eigenen normalen iPhone-Video des Nutzers testen (HEVC, kein Live-Foto) –
      sobald der Nutzer eines in `D:\Bilder\test_HEIC_datein` legt.

## Nachtrag – Datum und Ort von Hand (Wünsche des Nutzers, 6.12.2026)
- [x] W1 Datum von Hand ändern (ein Foto oder Auswahl; ursprüngliches Datum wiederherstellbar; Rückgängig; Migration 9).
- [x] W2 Ort von Hand: Ortssuche im mitgelieferten Verzeichnis, Orte vom selben Tag, Ort merken/einfügen, Karte mit Nadel; gilt vor GPS; Rückgängig.

## Nachtrag – Diashow und Bearbeiten (Wunsch des Nutzers, 6.12.2026)
- [x] E1 Diashow aus jeder Fotoansicht (Alle Fotos, Album, Schlagwort, Favoriten, Suche, Tag, Ort), aus der Auswahl und „ab hier“ in der Großansicht: Vollbild, Überblenden, Tempo, Zufall, Tasten und Wischen.
- [x] E2 Bearbeiten: Drehen und Zuschneiden ohne Originalverlust (nur Angaben in der Datenbank, Anzeige und Vorschau daraus berechnet), Original jederzeit wiederherstellbar.
- [x] E3 Helligkeit, Kontrast, Farbstärke und Wärme (ebenfalls ohne Originalverlust).

## Etappe F – Erinnern und Verschönern (Wunsch des Nutzers, 6.12.2026)
Nie wird etwas automatisch gelöscht; keine Gesichtserkennung, kein Aussortieren unscharfer oder ähnlicher Fotos.
- [x] F1 Beschreibung zu jedem Foto (Details, Großansicht, Diashow), durchsuchbar, mit Rückgängig (Migration 11).
- [x] F2 „Heute vor X Jahren“ oben in „Alle Fotos“: je Jahr Bilder, Klick zeigt den Tag, Diashow, „Heute ausblenden“.
- [x] F3 Jahresrückblick im Kalender: Diashow mit allen Herz-Fotos und je Tag einem Foto (höchstens 80).
- [x] F4 Sicherungs-Erinnerung beim Start (nie gesichert oder älter als 90 Tage, ab 20 Fotos, höchstens alle 14 Tage).
- [x] F5 Bearbeiten: „Automatisch verbessern“ (Helligkeit, Kontrast, Farbstärke aus der Helligkeitsverteilung) und „Gerade richten“ (±10°, ohne leere Ecken, Hilfslinien).
- [x] F6 Diashow mit Musik: eigenes Lied vom Computer (MP3, M4A, WAV …), läuft in Schleife, an/aus.

## Etappe G – Weitergeben und Unterwegs (Wunsch des Nutzers, 6.12.2026)
- [x] G1 Fotos weitergeben: Kopien in einen neuen Ordner (mit Bearbeitung, klein/mittel/volle Größe, Ort nur auf Wunsch, nur Datum als Kameradaten), „Ordner öffnen“.
- [x] G2 Drucken: 1, 2 oder 4 Fotos je Seite oder Übersicht (12), wahlweise mit Datum und Beschreibung, über das Drucken-Fenster von Windows.
- [x] G3 Reisen erkennen (Tage weit weg von zu Hause, Name aus Ort/Region/Land und Monat) und oben in „Alben“ vorschlagen: als Album anlegen, Reiseweg, nicht vorschlagen. Nichts wird von selbst angelegt.
- [x] G4 Reiseweg auf der Karte (aus einer Reise, einem Album oder einem Tag): Linie in zeitlicher Folge, Anfang und Ende.
- [x] G5 Speicherkarte erkennen (Laufwerk mit „DCIM“, beim Start und beim Einstecken) und „Fotos übernehmen“ anbieten; nur lesen.

## Nachtrag – Kartenhinweis und Speicherplatz (Wunsch des Nutzers, 6.12.2026) ✅
- [x] S1 Hinweis-Streifen auf der Karte standardmäßig aus, einschaltbar unter Einstellungen › Hinweise, mit
      „Ausblenden“ (×) direkt im Streifen.
- [x] S2 Seite „Speicherplatz“: Gesamtgröße, freier Platz auf der Festplatte (Warnung unter 10 %), geteilter Platz
      durch Verknüpfungen, Ring-Diagramm „Wofür“, Ring-Diagramm „Fotos nach Ordnern“ (Jahr/Herkunft, „Alle zeigen“),
      Balken für die Fotothek-Daten je Bereich; Tests.

## Nachtrag – Veröffentlichung auf GitHub (Wunsch des Nutzers, 7.12.2026) ✅
- [x] Code aufgeräumt: Doppelungen zusammengefasst (JPEG-Speichern, Baum-Suche, Fortschrittsbalken, Auswahlknöpfe), Clippy ohne Warnungen.
- [x] Schwarze Querstreifen auch in der Diashow behoben (gemeinsam mit der Großansicht in `bildlage.ts`).
- [x] README neu: einfache Erklärungen mit Grafiken, ehrlicher Abschnitt zur Arbeit mit KI (inkl. Fehlern der KI);
      Technik-Details nach `docs/TECHNIK.md`.
- [x] Prüfung auf GitHub nach jedem Push (`.github/workflows/pruefung.yml`, Windows): svelte-check, Bau,
      Datenschutz-Prüfung, Clippy ohne Warnungen, alle Tests; auf `main` Installationsprogramm als Download.

## Etappe A – Fotothek auch auf Android (Wunsch des Nutzers, 7.12.2026)
Gearbeitet wird auf dem Zweig `android`; `main` bleibt unberührt, bis der Nutzer zusammenführt.
Ziel: **ein Projekt für Windows und Android** – neue Funktionen nur einmal bauen.

**Regeln für diese Etappe**
- Alles Gemeinsame bleibt gemeinsam: Oberfläche (Svelte), Kernlogik, Datenbank und Migrationen, Tests.
- Was nur ein System betrifft, steht hinter `#[cfg(windows)]` bzw. `#[cfg(target_os = "android")]` und in eigenen
  Dateien (heute schon: `wic.rs`, `video.rs`, `speicher.rs`, `speicherkarte.rs`, `kartenpakete.rs`).
- Die Windows-Version muss auf dem Zweig jederzeit funktionieren: Tests, Clippy, Datenschutz-Prüfung grün.
- `main` regelmäßig in `android` hereinholen (`git merge main`), damit die Zweige nicht auseinanderlaufen.
- Datenschutz gilt unverändert: die Android-App darf nie ins Internet (siehe A2).
- Bedienung wie bisher: Symbol und Text, große Trefferflächen, keine versteckten Menüs, alles auf Deutsch.

- [x] **A0 Werkzeuge** ✅ (7.12.2026) – ohne Android Studio, nur was zum Bauen nötig ist, alles auf `D:\Android`
      (auf C: ist wenig Platz): Java 17 (`jdk-17`), Android-SDK (`Sdk`: Plattform 36, Build-Tools 36.1.0,
      NDK 30.0.16248370, platform-tools/adb), Gradle-Ablage (`gradle`). Benutzer-Umgebungsvariablen `JAVA_HOME`,
      `ANDROID_HOME`, `NDK_HOME`, `GRADLE_USER_HOME`, `Path` += platform-tools. Rust-Ziel `aarch64-linux-android`
      (Pixel 8a). Offen beim Nutzer: Entwickleroptionen und „USB-Debugging“ am Handy einschalten.
- [x] **A1 Gerüst – die Fotothek startet auf dem Handy** ✅ (7.12.2026): `crate-type` für Android, `mobile_entry_point`,
      `tauri android init` (`src-tauri/gen/android` im Git). Rust baut ohne Änderung an der Logik (alle Windows-Teile hatten
      schon Ersatz), Windows unverändert (169 Tests, Clippy grün). Läuft auf dem Pixel 8a (Android 16): Begrüßung,
      dunkle Darstellung nach Handy-Einstellung, Datenbank angelegt.
      Bibliothek liegt im App-Bereich `/storage/emulated/0/Android/data/de.fotothek.app/files/Pictures/Fotothek`
      (nicht in der Galerie sichtbar). **Achtung für A3/A8:** Android löscht diesen Bereich beim Deinstallieren –
      Alben, Herzen usw. müssen geschützt werden (Sicherung, „App-Daten behalten“ beim Deinstallieren anbieten).
      Beobachtet: Foto-Auswahl von Android liefert `content://`-Adressen → „nicht lesbar“ (wird in A3 gelöst).
- [ ] **A2 Datenschutz auf Android:** *(Prüfung I im Skript fertig; Internet-Erlaubnis nur in `src/debug`;
      `reqwest`/`hyper` nutzt Tauri nur in der Entwickler-Version; Safe Browsing und Nutzungsstatistik der WebView
      ausgeschaltet – offen: zusammengesetztes Manifest der fertigen App prüfen)*
      Die fertige App bekommt **keine Internet-Berechtigung** (in `AndroidManifest.xml` für den Release-Bau entfernen) –
      ohne sie lässt Android keine Verbindung zu. Nur beim Entwickeln (`tauri android dev`) braucht die App die
      Verbindung zum Entwicklungs-Server auf dem PC.
      Prüfskript erweitern: Release-Manifest ohne `INTERNET`; Abhängigkeitsbaum für Android prüfen
      (`cargo tree --target aarch64-linux-android`) und Netzwerk-Bausteine darin erklären oder ausschließen.
- [ ] **A3 Speicherort und Fotos holen** – *Entscheidung des Nutzers (7.12.2026): Handy-Fotos nur lesen.*
      Auf Android gibt es keine Verknüpfungen (Hardlinks) zu den Handy-Fotos. Deshalb:
      - Die Fotos bleiben, wo sie sind (Kamera-Ordner, WhatsApp …), und sind weiter in der normalen Galerie-App zu sehen.
        Die Fotothek liest sie nur und merkt sich Alben, Herzen, Schlagwörter, Beschreibung, Bearbeitung –
        **kein doppelter Platz**. Fast alle wichtigen Fotos sind schon auf dem Handy.
      - Die Fotothek verändert, verschiebt oder löscht nie ein Foto des Handys. „Papierkorb leeren“ entfernt nur aus der
        Fotothek, nie aus der Galerie.
      - Wird ein Foto in der Galerie gelöscht oder verschoben, erkennt die Fotothek das beim nächsten Durchsehen
        (am Inhalt, SHA-256): verschoben → wiedergefunden, gelöscht → freundlicher Hinweis, Alben-Einträge bleiben erhalten.
      - Lesen über die Foto-Berechtigung von Android (Fotos und Videos), Auswahl „welche Ordner“
        (z. B. nur Kamera); neue Handy-Fotos beim Start finden.
      - Doppelte-Erkennung (SHA-256) bleibt; Vorschaubilder und die Datenbank liegen im App-Speicher.
      - Tests für den neuen Weg (Fotos „an Ort und Stelle“ in der Datenbank, Wiederfinden, Fehlen).
      - Handy: Google Pixel 8a (64 Bit, aktuelles Android) – HEIC und Videos kann Android selbst öffnen.
      - [x] **A3a Kern** ✅ (7.12.2026): `an_ort.rs` – Fotos an Ort und Stelle (`fotos.datei` = absoluter Pfad),
            Abgleich der gewählten Ordner (`fundstellen`: nur Neues/Verändertes wird gelesen), verschoben → wiedergefunden,
            an gleicher Stelle verändert → aufgefrischt, gelöscht → bleibt mit Alben („fehlt“), Papierkorb leeren löscht nie
            die Datei und blendet aus (`ausgeblendet`), Umzug lässt solche Fotos, wo sie sind. Migration 13. 8 Tests.
      - [x] **A3b Android** ✅ (7.12.2026): `FotosPlugin.kt` + `handy.rs` – Erlaubnis nur zum Lesen (Fotos, Videos,
            Aufnahmeorte; Datenschutz-Prüfung verbietet Schreib-Erlaubnisse), Ordnerliste aus dem Foto-Verzeichnis
            von Android, „Kamera“ vorgewählt (Einstellung `handy_ordner`), Abgleich beim Start, beim Zurückkehren in
            die App und auf Knopfdruck, Fortschritt nur wenn wirklich gelesen wird; Androids Papierkorb (`.trashed-…`)
            zählt nicht. Einstellungen › „Fotos auf dem Handy“, Begrüßung Schritt 2 auf dem Handy, Fenster „Ordner wählen“.
            Auf dem Pixel 8a: 3.445 Fotos/Videos aus „Kamera“ in gut 3 Minuten (Entwickler-Version), nichts kopiert,
            keine Fehler; erneutes Durchsehen 2,8 s.
      - [x] **A3c** ✅ (mit A4a): „Fotos hinzufügen“/„Ordner hinzufügen“ führen auf dem Handy zur Freigabe bzw. Ordnerwahl.
- [x] **A4 Handy-Oberfläche** ✅ (gleiche Svelte-Dateien, Anpassung nach Bildschirmbreite):
      Leiste links wird auf schmalen Bildschirmen zur Leiste unten (Symbol und Text);
      Knopfreihen umbrechen statt in Menüs zu verschwinden;
      Zwei-Finger-Zoom und Wischen in Großansicht und Diashow;
      lange drücken zum Auswählen (nur Zusatz, der Knopf „Auswählen“ bleibt);
      Zurück-Taste von Android wie Esc;
      Ränder für Kamera-Aussparung und Bildschirmtastatur.
      Hoch- und Querformat, Handy und Tablet.
      - [x] **A4a Gerüst** ✅ (7.12.2026): unter 700 px Breite Leiste unten (Fotos, Alben, Kalender, Karte, Mehr);
            „Mehr“ zeigt die Leiste links (Suche, alle Bereiche, Alben) als ganze Seite. Knopfreihen oben in einer Zeile
            zum Wischen (statt vieler Zeilen über den Fotos). 3 Fotos nebeneinander, kleinere Monatsüberschriften.
            Lange drücken startet die Auswahl. Zurück-Taste wie Esc (`MainActivity.kt` → `window.fotothekZurueck`),
            erst am Ende in den Hintergrund. Ränder über `env(safe-area-inset-…)` (viewport-fit=cover),
            Bildschirmtastatur schiebt den Inhalt hoch. Großansicht, Diashow, Bearbeiten, Karte und Meldungen angepasst.
            „Fotos/Ordner hinzufügen“ führt auf dem Handy zur Ordnerwahl (A3c). Neuer Schalter Einstellungen › Hinweise ›
            „Bedienhinweise“ (Wunsch des Nutzers: auf seinem Handy aus).
      - [x] **A4b Übrige Seiten** ✅ (7.12.2026): Fenster halten Uhrzeit- und Gestenleiste frei und nutzen auf dem Handy
            die ganze Breite; Raster mit Mindestbreite (Wahlen, Alben, Filter …) laufen nicht mehr über den Rand.
            Handy-Wortwahl („Wie das Handy“, „auf dem Handy“ statt Festplatte/Computer in Speicherplatz, Karte, Lesefehlern).
            Speicherplatz zeigt die Handy-Fotos extra („bleiben, wo sie sind“) und gruppiert sie nach Jahr/Ordner; Ring-
            Legende schmal mit Anteil unter der Größe. Großansicht ohne Knöpfe Vorheriges/Nächstes (es wird gewischt –
            Wunsch des Nutzers). Bearbeiten: Erklärsatz nur mit Bedienhinweisen. Weitergeben/Drucken, Sicherung,
            Speicherort und Detailkarten auf dem Handy ausgeblendet bis A6. Querformat (niedrig ≤ 500 px): Leiste unten
            wie hochkant, Ränder für die Kamera-Aussparung seitlich.
- [x] **A5 iPhone-Fotos und Videos auf Android:** ✅
      Kleines eigenes Kotlin-Plugin `BilderPlugin.kt` + `handy_bilder.rs` (statt NDK: weniger Code, gleiche Wege
      wie Android selbst). HEIC über `BitmapFactory` (ab Android 9, davor „fehlt“ wie die Windows-Erweiterung),
      Video-Standbild über `MediaMetadataRetriever` (Android dreht schon – wird zurückgenommen, damit Vorschau und
      Großansicht wie unter Windows drehen). Pixel als Rohdaten über eine Datei im Cache der App (sofort gelöscht).
      `wic.rs`/`video.rs` binden es als `innen` ein – Aufrufer unverändert. Länge der Videos liest `video.rs`
      ohnehin selbst. Früher übergangene Handy-Dateien werden einmalig neu gelesen (`handy_leser`-Stand 2).
- [x] **Nachtrag Ordner-Alben wachsen mit** ✅ (Wunsch des Nutzers, 8.12.2026): Wird ein Handy-Ordner zum Album, merkt
      sich die Fotothek die Verbindung (`handy_ordner_alben`, mit Anlegezeit des Albums gegen wiederverwendete Nummern).
      Neue oder hierher verschobene Fotos kommen beim Durchsehen von selbst hinein (auch Unteralben); von Hand
      herausgenommene nicht zurück. Gewählte Ordner lassen sich in der Ordnerwahl nachträglich zum Album machen
      („Als Album“); dort steht dann „Album … – wächst mit“. Ordner abgewählt / Album endgültig gelöscht → Verbindung weg.
- [ ] **A6 Weitergeben, Drucken, Sicherung, Karten:**
      - ✅ Weitergeben über „Teilen“ von Android: Kopien wie am PC (Größe, Bearbeitung, Ort nur auf Wunsch) im
        Teilen-Ordner der App (Cache/teilen, beim nächsten Teilen geleert), FileProvider nur für diesen Ordner.
      - ✅ Drucken über den Druckdienst von Android (`FotosPlugin.drucken`, WebView-Druckadapter): dieselben Druckseiten
        wie am PC; die Antwort kommt erst, wenn Android fertig ist.
      - Sicherung auf dem Handy: *Entscheidung des Nutzers (8.12.2026): nur die Angaben, keine Fotos* – das ist die
        Datei aus Etappe Ü; wird dort gebaut (Speichern über „Speichern unter“ von Android, Zurückholen = Einlesen).
      - Speicherkarten-Erkennung und Bibliotheks-Umzug entfallen auf dem Handy.
      - ✅ Speicherplatz-Seite: freier Speicher des Handys (statvfs).
      - ✅ Detailkarten: „Karte hinzufügen“ öffnet die Dateiauswahl von Android; Android kopiert direkt als
        `.eingang-….neu` in den Kartenordner (Platz vorher geprüft, 500 MB Reserve), `eingang_uebernehmen` prüft und
        benennt um. Kleinere Regionspakete nur bei Bedarf (Deutschland ≈ 2,1 GB).
      - Auf dem Handy des Nutzers (8.12.2026): Süddeutschland (0,70 GB, mit dem Werkzeug ohne Internet aus der
        Deutschland-Karte ausgeschnitten), Norditalien, Österreich, Kroatien. Offen: „Karte hinzufügen“ über
        „Downloads“ selbst ausprobieren (Toskana liegt dort bereit).
- [x] **A7 Prüfung auf GitHub:** ✅ (8.12.2026, erster Lauf grün: Windows 3 + 9 min, Handy 10 min)
      Workflow auch für den Zweig `android`; zusätzlicher Job auf Linux (zählt nur einfach, nicht doppelt wie Windows):
      Rust-Ziele, NDK, Clippy für Android, APK bauen, Datenschutz-Prüfung des Manifests, APK zum Herunterladen.
      Umgesetzt: NDK aus dem GitHub-Abbild, Manifest der fertigen App über `:app:processUniversalReleaseMainManifest`
      (ohne ganze Release-App), Datenschutz-Prüfung mit `--android-manifest-pflicht`; Download „Fotothek-Handy-Probe“ ist
      mit dem Entwickler-Schlüssel von GitHub unterschrieben (nicht über die eigene Fassung installierbar – Schlüssel in A8).
- [x] **A8 Installieren und Dokumente** ✅:
      Signierte APK mit eigenem Schlüssel (sicher aufbewahren, nie ins Git); Installation per Datei
      („Unbekannte Apps zulassen“) – vorerst kein Play Store.
      README, ANLEITUNG (Handy-Abschnitt), TECHNIK, DATENSCHUTZ und CLAUDE.md
      („Windows- und Android-Programm“) ergänzen. Danach: Zusammenführen mit `main` – nur mit OK des Nutzers.
      *(Stand 8.12.2026: Schlüssel in `%USERPROFILE%\.fotothek-schluessel\`, unterschreibt fertige und
      Entwickler-Fassung; fertige App gebaut (keine Internet-Erlaubnis). Neu: `allowBackup="false"` (keine
      Sicherung bei Google, Prüfung I) und `hasFragileUserData` (Android bietet beim Deinstallieren an, die
      Daten zu behalten – noch nicht ausprobiert). Dokumente ergänzt. Handy auf die selbst unterschriebene
      fertige App umgestellt (neu installiert ohne alte Daten – Wunsch des Nutzers, er überträgt die Angaben vom PC);
      startet ohne Absturz, ohne Internet, ohne Cloud-Sicherung. Mit OK des Nutzers am 8.12.2026 mit `main` zusammengeführt.)*

- [x] **Nachtrag App-Symbol** ✅ (Wunsch des Nutzers, 7.12.2026): neues Symbol „Sofortbild mit Herz“ für PC und Handy
      (aus 6 Vorschlägen gewählt); auf dem Handy in den Einstellungen umschaltbar zwischen „Sofortbild“ und „Fotostapel“
      (activity-alias + `SymbolPlugin.kt`), auf dem Pixel 8a ausprobiert. Auf dem PC nur „Sofortbild“.

**Ehrlich vorab**
- PC und Handy sind zwei getrennte Fotosammlungen; ohne Internet gibt es keinen automatischen Abgleich.
  Austausch der Angaben (Alben, Herzen, Schlagwörter …) ohne Internet: siehe Etappe Ü.
- Größter Aufwand: A3 (Android erlaubt keinen freien Dateizugriff) und A4 (kleiner Bildschirm).

## Etappe Ü – Angaben zwischen Geräten übertragen (Wunsch des Nutzers, 7.12.2026)
Alben, Herzen, Schlagwörter usw. von einer Fotothek in eine andere bringen – **nur die Angaben, ohne Fotos**.
Gilt für PC und Handy in alle Richtungen (Handy → PC, PC → Handy, PC → PC, Handy → Handy). Nach A6 (braucht dessen
Ordnerwahl/„Teilen“ auf dem Handy); auf `android` bauen, damit beide Fassungen es gleich haben.

- [x] **Ü1 Angaben speichern („Angaben weitergeben“):** eine kleine Datei (z. B. `Fotothek-Angaben-2026-12-07.fotothek`,
      innen JSON, mit Formatversion) – keine Fotos, keine Dateipfade, keine Vorschaubilder. Je Foto der Fingerabdruck
      des Inhalts (SHA-256) plus: Herz, Schlagwörter (mit Ober-/Unter-Schlagwort), Alben (mit Unteralben und
      Reihenfolge), Beschreibung, Datum und Ort von Hand, Bearbeitung, jeweils mit Zeitpunkt der letzten Änderung.
      Am PC: Ordner/USB-Stick wählen; am Handy: Ordnerwahl von Android oder „Teilen“ (z. B. per Kabel auf den PC).
- [x] **Ü2 Angaben einlesen – zusammenführen, nie überschreiben:**
      - Fotos werden am Inhalt erkannt (gleicher Fingerabdruck), egal wo und unter welchem Namen sie liegen.
        Angaben zu Fotos, die es hier nicht gibt, werden übersprungen (verschickte, verkleinerte Kopien sind
        andere Fotos – ehrlich in der Meldung sagen).
      - Alben: gleicher Name → zusammenlegen (Fotos dazu), neue Alben anlegen; Unteralben ebenso.
      - Herzen und Schlagwörter: addieren – es geht nichts verloren, nichts wird entfernt.
      - Beschreibung, Datum/Ort von Hand, Bearbeitung: Steht hier nichts → übernehmen; beide verschieden →
        die jüngere Änderung gewinnt.
      - Papierkorb und Löschen werden **nicht** übertragen (ein Gerät kann beim anderen nie Fotos löschen);
        Fotos im Papierkorb bekommen keine Angaben dazu.
      - Alles in einer Transaktion; vorher kurze Rückfrage mit Vorschau („Für 1.230 Ihrer Fotos sind Angaben
        dabei: 3 neue Alben, 85 Herzen …“), danach freundliche Zusammenfassung; „Rückgängig“ für ein paar Sekunden
        (Stand vorher merken). Zweimal dieselbe Datei einlesen ändert nichts mehr.
- [x] **Ü3 Oberfläche und Tests:** in den Einstellungen ein Bereich „Mit anderem Gerät abgleichen“ mit zwei großen
      Knöpfen „Angaben weitergeben“ / „Angaben übernehmen“; Texte in `texte.ts`. Tests mit selbst erzeugten
      Testbildern: zwei Bibliotheken, gleiche Fotos an verschiedenen Orten, Konflikte, doppeltes Einlesen,
      kaputte/fremde Datei, Datei aus neuerer Fotothek-Version (freundlich ablehnen).

- **Stand 8.12.2026 ✅:** `uebertragen.rs` (Format 1, JSON), Migration 14 (`beschreibung_am`, `datum_am`), Vorschau = dieselbe
      Zusammenführung mit Rollback, „Rückgängig“ über den gemerkten Stand; PC: „Speichern unter“/Dateiauswahl von Windows,
      Handy: „Speichern unter“ und Dateiauswahl von Android (`FotosPlugin.kt`); 4 Tests. Die Angaben der PC-Fotothek des
      Nutzers (nur aus einer Kopie der Datenbank gelesen) sind auf seinem Handy übernommen: 5.725 von 9.244 Fotos dort
      vorhanden, 17 neue Alben, 4 ergänzt, 3 Herzen, Schlagwörter für 315 Fotos.

## Später (nur vorbereitet)
Ähnliche Fotos.
Vorbereitung: Formaterkennung als zentrale Liste, Bild-Dekodierung hinter einer Schnittstelle, Migrationssystem, Ansichten als austauschbare Seiten.
