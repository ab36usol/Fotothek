# Fotothek – Regeln für dieses Projekt

Fotothek ist ein Windows- und Android-Programm (Windows 10/11, Android ab 7), mit dem man Fotos in Alben verwaltet. Die Regeln gelten für beide; auf dem Handy wird gestenbasiert und knopfarm bedient.
Diese Regeln gelten in jeder Sitzung. Bei Konflikten haben sie Vorrang vor Bequemlichkeit.

## 1. Zielgruppe: Menschen mit wenig Computererfahrung
- Oberfläche komplett auf **Deutsch**, einfache Worte, keine Fachbegriffe. Nie sichtbar: „Hash“, „Datenbank“, „EXIF“, „Cache“, Fehlercodes, Dateipfade mit Hashes, englische Texte.
- Schrift mindestens **16 px**, große Schaltflächen immer mit **Symbol UND Text**, hoher Kontrast (WCAG AA mindestens).
- Keine versteckten Menüs, kein Rechtsklick nötig (Rechtsklick darf Zusatz sein). Jede wichtige Aktion in **höchstens 2 Klicks**.
- Fotos hinzufügen auf drei Wegen: Drag & Drop ins Fenster, Knopf „Fotos hinzufügen“, Knopf „Ordner hinzufügen“.
- Löschen/Entfernen: immer verständliche Rückfrage **und** „Rückgängig“-Hinweis (einige Sekunden) **und** Papierkorb.
- Fehlermeldungen freundlich, mit Handlungsvorschlag („Dieses Bild konnte nicht geöffnet werden. Vielleicht ist die Datei beschädigt.“). Technische Details nur ins lokale Protokoll, nie in die Oberfläche.
- Begrüßung beim ersten Start (2–3 Schritte).
- Bedienbar mit Maus, Tastatur (Pfeiltasten, Entf, Esc, Enter, Tab mit sichtbarem Fokus) und Touch (Wischen, große Trefferflächen ≥ 44 px).
- Alle Texte der Oberfläche liegen zentral in `src/lib/texte.ts` (nicht verstreut im Code).

## 2. Datenschutz & Offline (nicht verhandelbar)
- Das Programm baut **nie** eine Netzwerkverbindung auf. Keine Telemetrie, keine Absturzberichte, kein Auto-Update, keine Online-Schriften, keine CDNs, keine Online-Karten, keine Cloud.
- Alle Schriften, Icons, Bibliotheken werden lokal mitgeliefert (Icons als eingebettete SVGs).
- Strikte Content-Security-Policy in `tauri.conf.json`: nur `'self'`, `asset:`/`http://asset.localhost` und `ipc:`; kein `connect-src` nach außen.
- Rust: **kein HTTP-Client**. Verbotene Crates im Abhängigkeitsbaum: `reqwest`, `ureq`, `hyper` (Client), `isahc`, `curl`, `surf`, `attohttpc`, `tauri-plugin-http`, `tauri-plugin-updater`, `sentry*` u. ä.
- Frontend: keine externen URLs (`http://`, `https://`, `//cdn…`) im Quellcode außer in Kommentaren mit Ausnahme-Markierung.
- Das Prüfskript `scripts/datenschutz-pruefung.mjs` muss vor jedem Commit/Release grün sein (`npm run pruefen:datenschutz`). GitHub prüft nach jedem Push zusätzlich alles (`.github/workflows/pruefung.yml`: svelte-check, Bau, Datenschutz, `clippy -D warnings`, Tests, Installationsprogramm).
- Neue Abhängigkeiten nur, wenn nötig; vorher prüfen, dass sie nichts Netzwerkfähiges mitbringen.

## 3. Speicherprinzip
- Bibliotheksordner (Standard `%USERPROFILE%\Pictures\Fotothek`, in Einstellungen änderbar).
- Ablage: `<Bibliothek>\library\JJJJ\MM\<sha256>.<endung>` (Endung klein). Datum aus EXIF-Aufnahmedatum, sonst Änderungsdatum der Datei.
- Originale werden **übernommen**, niemals verschoben, verändert oder gelöscht:
  - **Gleiche Festplatte → Verknüpfung (Hardlink)** statt Kopie, kein doppelter Platz (Entscheidung des Nutzers, 3.12.2026).
  - Andere Festplatte/USB/Speicherkarte oder Verknüpfen nicht möglich → echte Kopie.
  - Bekannter, akzeptierter Nachteil: Bearbeitet ein anderes Programm das Original direkt, ändert sich das Foto in der Fotothek mit.
  - Folgen für später: Papierkorb leeren entfernt nur den Bibliotheks-Namen (Original bleibt). Bibliotheks-Umzug auf ein anderes Laufwerk und Sicherung erzeugen echte Kopien.
  - Sicherheitsregel: Temp-Dateien immer erst löschen und mit `create_new` anlegen – nie überschreiben (könnte eine Verknüpfung zum Original sein).
- Duplikate am Inhalt (SHA-256) erkennen, nicht erneut speichern; Nutzer sieht nur „3 Fotos waren schon vorhanden.“
- Alben, Schlagwörter, Favoriten = nur Verweise in SQLite (`<Bibliothek>\fotothek.db`). Ein Foto kann in beliebig vielen Alben sein.
- Endgültiges Löschen nur über: in den Papierkorb legen → Papierkorb leeren. Aus Album entfernen löscht nie ein Foto.
- Vorschaubilder im Cache-Ordner (`<Bibliothek>\vorschau\`), im Hintergrund erzeugt, mit sichtbarem Fortschritt („Fotos werden vorbereitet … 120 von 800“). Cache ist jederzeit neu erzeugbar.
- Formate: JPG, PNG, WebP, GIF, HEIC (iPhone; entschlüsselt über Windows/WIC mit den Store-Erweiterungen, kein libheif; Großansicht als umgewandeltes `<sha>-gross.jpg` im Vorschau-Ordner). Videos MOV/MP4 (`video.rs`: Eckdaten selbst gelesen, Standbild über Windows Media Foundation; Live-Foto-Filme werden ausgelassen; Länge in `fotos.dauer_ms`). EXIF-Ausrichtung wird bei Anzeige und Vorschau beachtet; Original bleibt unverändert.
- Kopieren crash-sicher: erst in temporäre Datei im Zielordner schreiben, prüfen, dann atomar umbenennen; danach DB-Eintrag in Transaktion. Beim Start verwaiste Temp-Dateien aufräumen.

## 4. Technik
- **Tauri 2** (Rust) + **Svelte 5** + **TypeScript** (Vite). SQLite über `rusqlite` mit Feature `bundled`. Bildverarbeitung in Rust (`image`, `kamadak-exif`).
- Keine Tauri-Plugins für Updater oder HTTP. Nur minimal nötige Berechtigungen in `src-tauri/capabilities/`.
- DB: WAL-Modus, `foreign_keys=ON`, Transaktionen beim Hinzufügen. **Migrationen von Anfang an** (`src-tauri/src/db/migrations/`, Version in `PRAGMA user_version`). Bestehende Migrationen nie ändern, nur neue anhängen.
- Installationsprogramm: NSIS-.exe, `installMode: currentUser` (ohne Adminrechte), Startmenü + Desktop-Verknüpfung; Deinstallation lässt den Fotos-Ordner unangetastet.
- Großes Raster virtualisiert (flüssig bei 20.000+ Fotos).
- Kernlogik (Hinzufügen, Duplikate, Alben, Papierkorb) hat automatische Tests mit selbst erzeugten Testbildern (`cargo test`).
- Für später vorbereitet, aber noch NICHT bauen: ähnliche Fotos.

## 5. Arbeitsweise
- Arbeit in Etappen laut `PLAN.md`. Nach jedem abgeschlossenen Schritt committen.
- Nach jeder Etappe anhalten, dem Nutzer in einfachen Worten erklären, wie man startet und was man ausprobieren soll, und auf Rückmeldung warten.
- Der Nutzer ist kein Profi: Erklärungen an ihn kurz, freundlich, ohne Fachjargon.

## Hinweise für die Entwicklung
- Test-Bibliothek statt echter Fotos (nur Entwicklerversion): `$env:FOTOTHEK_BIBLIOTHEK = "<ordner>"; npm run tauri dev`
- Viele Testfotos erzeugen: `cd src-tauri; cargo run --example testbibliothek -- <ordner> 20000`
- Drei Demo-Fotos mit vollen Kameradaten (EXIF, GPS, XMP): `cd src-tauri; cargo run --example demofotos -- <ordner>`
- Ansehnliche Beispiel-Bibliothek für Bildschirmfotos (45 gemalte Fotos, Alben, Herzen, Schlagwörter): `cd src-tauri; cargo run --example beispielbibliothek -- <ordner>`
- Achtung: Änderungen in `src-tauri/` lassen eine laufende `npm run tauri dev`-Sitzung neu bauen und neu starten.
- Netzwerk-Crates `reqwest`/`hyper` stehen in `Cargo.lock` nur wegen Tauri für Android/iOS – im Windows-Baum sind sie nicht enthalten (prüft das Skript).
- Rust liegt in `%USERPROFILE%\.cargo\bin` (in älteren Terminals ggf. noch nicht im PATH).
- Android (Plan Etappe A in `PLAN.md`, seit 8.12.2026 in `main`): Werkzeuge in `D:\Android` (`jdk-17`, `Sdk` mit NDK, `gradle`), Umgebungsvariablen `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`, `GRADLE_USER_HOME` (Benutzer). Handy: Pixel 8a (`aarch64-linux-android`). Handy-Fotos werden nur an Ort und Stelle gelesen – nie kopiert, verändert oder gelöscht (Entscheidung des Nutzers, 7.12.2026). Fertige App: `npx tauri android build --target aarch64 --apk`. Unterschrieben mit eigenem Schlüssel in `%USERPROFILE%\.fotothek-schluessel\` (oder Umgebungsvariable `FOTOTHEK_SCHLUESSEL` → `.properties`-Datei); er unterschreibt fertige und Entwickler-Fassung. **Schlüssel und Passwörter nie ins Git und nie in Chat/Commits** – geht er verloren, lassen sich keine Updates mehr installieren (nur Neuinstallation, die Alben gehen dabei verloren).
- App-Symbol „Sofortbild mit Herz“ (Wahl des Nutzers, 7.12.2026): Vorlage `src-tauri/icons/quelle.svg` → PC-Größen mit `npx tauri icon src-tauri/icons/quelle.svg` (danach `icons/ios`, `icon.icns` löschen und `gen/android/app/src/main/res/mipmap-anydpi-v26/` sowie `values/ic_launcher_background.xml` per git zurücksetzen – `tauri icon` überschreibt die Handy-Symbole). Auf dem Handy wählbar: Sofortbild oder Fotostapel (Vektoren in `res/drawable/`, Umschalten `SymbolPlugin.kt` + `app_symbol.rs`, Vorschau `AppSymbolBild.svelte`) – alle Fassungen gleich halten.
- PowerShell 5.1: Dateien nie mit `Get-Content`/`Set-Content` ohne `-Encoding` umschreiben (zerstört Umlaute). Besser die Edit-/Write-Werkzeuge nutzen.
- Karte: Kartendaten (`public/karte/`) und Ortsverzeichnis (`src-tauri/daten/orte.tsv`) sind erzeugt – neu erzeugen mit `node scripts/karte-vorbereiten.mjs` bzw. `node scripts/orte-vorbereiten.mjs` (Rohdaten von Hand nach `rohdaten/`, siehe Kopf der Skripte). Ändern sich die Zuordnungsregeln, `orte::STAND` erhöhen.
- Kartenpakete (Detailkarten, nicht im Git): `node scripts/kartenpaket.mjs Deutschland --quelle <Protomaps-.pmtiles-Adresse> --ziel <Ordner>`, prüfen mit `--pruefen <Paket> --quelle <dieselbe Adresse>`. Die Pakete des Nutzers liegen in `D:\Bilder\Fotothek\Fotothek Karten\`. Nur das Werkzeug lädt etwas herunter, nie die Fotothek. Anleitung, Prüfsummen und Release-Vorlage: `docs/KARTENPAKETE.md`.
- Bilder für die Oberfläche nur über das Protokoll `foto` (`v-<id>` Vorschau, `o-<id>` großes Bild – bearbeitet, falls bearbeitet –, `u-<id>` unbearbeitet fürs Bearbeiten), nie über Dateipfade. Nach dem Bearbeiten `bildGeaendert(id)` aufrufen (hängt `?s=…` an, die Antworten sind „immutable“).
- Bearbeiten ohne Originalverlust (`bearbeitung.rs`, `src/lib/bearbeitung.ts`): Farbmatrix in Rust und TypeScript immer gleich halten.
- Gemeinsame Bausteine nutzen statt Code zu kopieren: `Knopf`, `Wahlen` (große Auswahlknöpfe), `Balken` (Fortschritt), `Kuchen` (Ring-Diagramm), `src/lib/bildlage.ts` (Fotos in Zielgröße zeichnen – nie per CSS strecken, sonst Querstreifen), `vorschau::jpeg_speichern` (absturzsicheres JPEG-Speichern).
- Angaben zwischen Geräten (Etappe Ü, `uebertragen.rs`): `.fotothek`-Datei (JSON, `FORMAT`), Fotos am SHA-256 erkannt. Neue Angaben (z. B. neue Spalten) dort ergänzen; Format nur abwärtsverträglich erweitern (neue Felder mit `#[serde(default)]`), `FORMAT` nur bei Unverträglichem erhöhen. Neue Änderungs-Funktionen setzen den Zeitpunkt (`…_am`), damit „die jüngere Änderung gewinnt“.
- README ist die Übersicht für Besucher (einfach, ehrlich, mit Abschnitt zur Arbeit mit KI); Technik-Details stehen in `docs/TECHNIK.md`.

## Befehle
- Entwicklung starten: `npm run tauri dev`
- Tests: `cd src-tauri && cargo test`
- Datenschutz-Prüfung: `npm run pruefen:datenschutz`
- Installationsprogramm bauen: `npm run tauri build`
