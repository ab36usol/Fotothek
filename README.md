# Fotothek

[![Prüfung](https://github.com/ab36usol/Fotothek/actions/workflows/pruefung.yml/badge.svg)](https://github.com/ab36usol/Fotothek/actions/workflows/pruefung.yml)

**Fotos einfach in Alben verwalten – ein Programm für Windows und Android-Handys, für Menschen mit wenig Computererfahrung, komplett ohne Internet.**

![Übersicht „Alle Fotos“](docs/bilder/01-uebersicht.png)

## Kurz gesagt

- **Für wen?** Für Menschen, die sich mit Computern wenig auskennen, zum Beispiel ältere Familienmitglieder. Es soll sich so einfach anfühlen wie die Galerie auf dem Handy. Zugleich bekommt jemand, der viel fotografiert, alle Kameradaten, eine Karte und Bearbeitung.
- **Was ist besonders?**
  - Große Schrift, jeder Knopf mit Symbol *und* Text, alles auf Deutsch.
  - Die Fotothek baut **nie** eine Verbindung ins Internet auf. Das prüft ein eigenes Skript bei jedem Bau.
  - Originale werden nie verändert, und kein Absturz kann Fotos zerstören.
  - Dieselbe Fotothek gibt es als **Handy-App für Android**. Alben und Herzen lassen sich vom PC aufs Handy übertragen (und zurück).
- **Womit gebaut?** Tauri 2 (Rust) und Svelte 5 (TypeScript), SQLite.
  - Rund 13.200 Zeilen Rust, 19.300 Zeilen Svelte/TypeScript und 700 Zeilen Kotlin (Handy).
  - 188 automatische Tests.
- **Wie entstanden?** Konzept, Anforderungen und Entscheidungen stammen von mir. Den Code habe ich mit **Claude Code** als KI-Werkzeug umgesetzt – siehe [Entstehung und Arbeitsweise mit KI](#entstehung-und-arbeitsweise-mit-ki).

> **In English:** Fotothek is a photo manager for Windows and Android, made for people with little computer experience. It is German-only, fully offline (enforced by an automated check; the Android app has no internet permission), and never modifies original files. Albums and favourites can be transferred between PC and phone as a file. Built with Tauri 2 (Rust), Svelte 5 and SQLite, with 188 automated tests. I designed it and developed it with the AI coding tool Claude Code; the section on AI below explains how I worked and where the AI got things wrong.

**Weitere Dokumente:**
- [ANLEITUNG.md](ANLEITUNG.md) – bebilderte Bedienungsanleitung
- [DATENSCHUTZ.md](DATENSCHUTZ.md) – Datenschutz
- [docs/TECHNIK.md](docs/TECHNIK.md) – Technik im Detail für Entwickler

---

## Inhalt

- [Was die Fotothek kann](#was-die-fotothek-kann)
- [Bilder](#bilder)
- [So funktioniert es – einfach erklärt](#so-funktioniert-es--einfach-erklärt)
- [Entstehung und Arbeitsweise mit KI](#entstehung-und-arbeitsweise-mit-ki)
- [Selbst ausprobieren](#selbst-ausprobieren)
- [Stand und Grenzen](#stand-und-grenzen)

---

## Was die Fotothek kann

| | |
|---|---|
| **Fotos hinzufügen** | Per Knopf, als ganzen Ordner (auf Wunsch gleich als Album) oder einfach ins Fenster ziehen. Speicherkarten werden beim Einstecken erkannt. Doppelte Fotos werden am Inhalt erkannt: „3 Fotos waren schon vorhanden.“ |
| **Ansehen** | Raster nach Monat und Tag, flüssig auch bei 20.000 Fotos. Großansicht mit Zoom, Kalender, Diashow mit eigener Musik, „Heute vor X Jahren“. |
| **Ordnen** | Alben und Unteralben, Herzen (Favoriten), Schlagwörter in Ebenen („Tiere“ → „Hund“). Ein Foto kann in vielen Alben sein und wird trotzdem nur einmal gespeichert. |
| **Finden** | Ein Suchfeld versteht „Juli 2024“, „Toskana“, Albennamen, Schlagwörter und Kameras. Dazu Filter und Sortierungen. |
| **Karte** | Weltkarte im Programm, ohne Internet. Fotos erscheinen als Bündel nach Land, Region und Ort. Reisen werden erkannt und als Album vorgeschlagen. Optionale Detailkarten mit jeder Straße kommen als Datei dazu. |
| **Kameradaten** | Alle EXIF-, GPS- und XMP-Angaben mit deutschen Namen, Histogramm. Datum und Ort lassen sich von Hand korrigieren. |
| **Bearbeiten** | Drehen, Gerade richten, Zuschneiden, Licht und Farbe. Das Original bleibt immer erhalten. |
| **iPhone und Videos** | HEIC-Fotos sowie MOV/MP4-Videos mit Datum, Ort und Länge. Abspielen in der Großansicht. |
| **Weitergeben** | Kopien für E-Mail (klein, mittel, voll; den Ort nur auf Wunsch). Drucken mit 1, 2, 4 oder 12 Fotos je Seite. |
| **Sicher aufbewahren** | Papierkorb mit „Rückgängig“, Sicherung auf USB-Stick mit einem Klick, Umzug an einen anderen Ort, Übersicht über den Speicherplatz. |
| **Auf dem Handy** | Android-App mit derselben Oberfläche, bedient mit Gesten (Wischen, zwei Finger, Doppeltippen). Sie zeigt die Fotos dort, wo sie liegen (Kamera, WhatsApp …), ohne sie zu kopieren oder zu verändern. Ganze Ordner werden auf Wunsch zu Alben, die mitwachsen. |
| **PC und Handy abgleichen** | Alben, Herzen, Schlagwörter, Beschreibungen und Bearbeitungen als kleine Datei weitergeben und auf dem anderen Gerät übernehmen – ohne Internet. Nichts wird überschrieben, alles wird zusammengeführt, und es gibt „Rückgängig“. |
| **Bedienung** | Maus, Tastatur und Touch. Schrift normal/groß/sehr groß, hell/dunkel. Jede wichtige Aktion in höchstens zwei Klicks. |

---

## Bilder

Alle Bilder zeigen den aktuellen Stand mit einer selbst erzeugten Beispiel-Bibliothek aus gemalten Szenen (keine echten Fotos).

**Ansehen**

| | |
|---|---|
| ![Begrüßung beim ersten Start](docs/bilder/02-begruessung.png) <br> **Begrüßung** beim ersten Start: die drei Wege, Fotos hinzuzufügen | ![Album mit Unteralben](docs/bilder/04-album.png) <br> **Album** mit Unteralben |
| ![Großansicht mit Details](docs/bilder/05-grossansicht.png) <br> **Großansicht** mit Beschreibung, Ort und Kameradaten | ![Kalender, Monat Juli](docs/bilder/11-kalender.png) <br> **Kalender**: jeder Tag mit seinen Fotos |

**Karte und Reisen**

| | |
|---|---|
| ![Karte mit Fotos nach Ländern](docs/bilder/12-karte.png) <br> **Karte** ohne Internet: Fotos gebündelt nach Land, Region und Ort | ![Detailkarte mit Straßen](docs/bilder/13-karte-detail.png) <br> **Detailkarte** mit jeder Straße (als Datei dazugeholt) |
| ![Reisevorschlag in den Alben](docs/bilder/15-reisevorschlag.png) <br> **Reisen erkannt**: Vorschlag, daraus ein Album zu machen | ![Reiseweg einer Reise](docs/bilder/14-reiseweg.png) <br> **Reiseweg** eines Albums auf der Karte |

**Ordnen und Finden**

| | |
|---|---|
| ![Schlagwörter für ein Foto](docs/bilder/06-schlagwoerter.png) <br> **Schlagwörter** vergeben, mit Vorschlägen | ![Schlagwörter als Baum](docs/bilder/16-schlagwortbaum.png) <br> **Schlagwörter in Ebenen** („Natur“ → „Meer“) |
| ![Suche nach Toskana](docs/bilder/07-suche.png) <br> **Suche** nach Orten, Alben, Schlagwörtern, Monaten | ![Filter](docs/bilder/17-filter.png) <br> **Filter**: mit oder ohne bestimmte Schlagwörter und Alben |

**Bearbeiten und Weitergeben**

| | |
|---|---|
| ![Bearbeiten](docs/bilder/18-bearbeiten.png) <br> **Bearbeiten**: Licht, Farbe, Zuschneiden – das Original bleibt | ![Mehrere Fotos ausgewählt](docs/bilder/19-auswahl.png) <br> **Auswahl**: alle Aktionen als große Knöpfe mit Text |
| ![Weitergeben](docs/bilder/20-weitergeben.png) <br> **Weitergeben**: Kopien in passender Größe, Ort nur auf Wunsch | ![Drucken](docs/bilder/21-drucken.png) <br> **Drucken** mit 1, 2, 4 oder 12 Fotos je Seite |

**Sicher aufbewahren und Einstellungen**

| | |
|---|---|
| ![Speicherplatz](docs/bilder/22-speicherplatz.png) <br> **Speicherplatz**: wofür wie viel Platz gebraucht wird | ![Sicherung und Detailkarten](docs/bilder/10-sicherung.png) <br> **Sicherung** mit einem Klick, Detailkarten verwalten |
| ![Einstellungen](docs/bilder/09-einstellungen.png) <br> **Einstellungen**: Schriftgröße, hell oder dunkel | ![Dunkle Darstellung](docs/bilder/23-dunkel.png) <br> **Dunkle Darstellung** |

---

## So funktioniert es – einfach erklärt

### Das Prinzip

Die Fotothek **übernimmt** Fotos in einen eigenen Ordner, die *Bibliothek*. Alben, Schlagwörter und Herzen sind nur Notizen in einer kleinen Datenbank. Die Fotos selbst werden dafür nicht angefasst.

```mermaid
flowchart LR
    Q["📁 Ihre Fotos<br/>Ordner, Handy, Speicherkarte"] -->|"übernehmen<br/>(Original bleibt, wie es ist)"| F["Fotothek"]
    F --> L["🗂️ Bibliothek<br/>Fotos nach Jahr und Monat"]
    F --> D["📒 Fotothek-Daten<br/>Alben, Schlagwörter, Herzen,<br/>Kameradaten, Orte"]
    F -. "keine Verbindung" .- I["🚫 Internet"]
```

### Zwei Teile: Oberfläche und Kern

Das Programm besteht aus zwei Teilen, die sich Nachrichten schicken:

```mermaid
flowchart LR
    subgraph O["Oberfläche – was man sieht"]
        O1["Svelte 5 + TypeScript<br/>angezeigt von WebView2 (in Windows enthalten)"]
    end
    subgraph K["Kern – was im Hintergrund passiert"]
        K1["Rust<br/>Dateien, Datenbank, Bilder,<br/>Videos, Karte, Sicherung"]
    end
    O1 -->|"Befehl: „Füge diese Fotos hinzu“"| K1
    K1 -->|"Fortschritt: „120 von 800“"| O1
    K1 -->|"Bilder über eigenes Protokoll foto://"| O1
```

- Die **Oberfläche** kennt keine Dateipfade. Bilder bekommt sie nur über das eigene Protokoll `foto://` vom Kern. So kann sie keine beliebigen Dateien lesen.
- Der **Kern** erledigt alles Schwere: Prüfsummen, Vorschaubilder im Hintergrund, Kameradaten, Orte aus GPS-Daten (mit einem mitgelieferten Ortsverzeichnis), Videos über Windows Media Foundation.

### Doppelte Fotos erkennen

Für jedes Foto wird eine **Prüfsumme** (SHA-256) aus seinem Inhalt berechnet – eine Art Fingerabdruck. Sie ist auch der Dateiname in der Bibliothek. Kommt dasselbe Foto unter einem anderen Namen noch einmal, ist der Fingerabdruck gleich, und die Fotothek meldet nur: „1 Foto war schon vorhanden.“

### Verknüpfung statt Kopie

Liegt ein Foto auf derselben Festplatte wie die Bibliothek, wird es nicht kopiert. Stattdessen bekommt dieselbe Datei einen **zweiten Namen** (Hardlink). Das kostet keinen zusätzlichen Platz.

```mermaid
flowchart LR
    A["D:\Urlaub\IMG_0042.jpg<br/>(Ihr Original)"] --> X[("Die Fotodaten<br/>liegen nur einmal<br/>auf der Festplatte")]
    B["Fotothek\library\2024\07\3f9a….jpg<br/>(Name in der Bibliothek)"] --> X
```

Löscht man das Original, bleibt das Foto in der Fotothek erhalten, denn der zweite Name zeigt weiter auf die Fotodaten. Auf einem USB-Stick oder einer Speicherkarte geht das nicht; dort wird eine echte, nachgeprüfte Kopie angelegt.

### Absturzsicher speichern

Fällt mitten beim Speichern der Strom aus, darf nichts kaputtgehen. Deshalb läuft jedes Speichern in vier Schritten:

```mermaid
flowchart LR
    S1["1. Neue Zwischendatei<br/>anlegen (nie eine<br/>vorhandene überschreiben)"] --> S2["2. Hineinschreiben<br/>und nachprüfen"]
    S2 --> S3["3. In einem Schritt<br/>umbenennen"]
    S3 --> S4["4. Eintrag in der<br/>Datenbank (Transaktion)"]
```

Bricht etwas ab, bleibt höchstens eine halbfertige Zwischendatei übrig. Sie wird beim nächsten Start aufgeräumt.

### Offline – nicht nur versprochen, sondern geprüft

Ein Prüfskript läuft vor jedem Commit und bei jedem Bau des Installationsprogramms. Findet es etwas, wird nicht gebaut.

```mermaid
flowchart LR
    P["npm run pruefen:datenschutz"] --> A1["Rust-Bibliotheken:<br/>kein HTTP-Client"]
    P --> A2["Rust-Code:<br/>kein Netzwerk-Code"]
    P --> A3["Oberfläche:<br/>keine Internet-Adressen,<br/>strenge CSP"]
    P --> A4["Berechtigungen:<br/>nur die vier nötigen"]
    A1 & A2 & A3 & A4 --> OK{"alles grün?"}
    OK -- ja --> B["Installationsprogramm<br/>wird gebaut"]
    OK -- nein --> N["Abbruch"]
```

Schriften, Symbole und die Weltkarte sind im Programm enthalten. Nur ein separates Werkzeug für Entwickler lädt Kartendaten herunter, um daraus Detailkarten als Dateien zu erzeugen – die Fotothek selbst nie.

Mehr Technik (Architektur, Datenbank-Migrationen, Abläufe, Tests): **[docs/TECHNIK.md](docs/TECHNIK.md)**

---

## Entstehung und Arbeitsweise mit KI

Die Fotothek ist mit Unterstützung von KI entstanden. Ich habe sie konzipiert und alle grundlegenden Entscheidungen getroffen. Dazu gehören:
- die Zielgruppe und dass alles offline bleibt,
- Verknüpfung statt Kopie,
- Detailkarten als Dateien statt Download,
- bewusst **keine** Gesichtserkennung und kein automatisches Löschen.

Die KI hat den Code nach meinen Vorgaben geschrieben.

### Werkzeuge

Entwickelt habe ich mit **Claude Code** und dem Modell **Claude Opus 5.5**. Die Entwicklung lief vom 3. bis 8. Dezember 2026 in rund 100 Commits (davon rund 35 für die Handy-App).

### Arbeitsweise

- **Feste Regeln für die KI:** In [CLAUDE.md](CLAUDE.md) stehen verbindliche Regeln: Zielgruppe, Datenschutz, Speicherprinzip, Technik. Die KI muss sie in jeder Sitzung befolgen. Meine Entscheidungen sind dort mit Datum festgehalten.
- **In Etappen:** [PLAN.md](PLAN.md) teilt die Arbeit in Etappen. Nach jeder Etappe habe ich das Programm ausprobiert und Rückmeldung gegeben, bevor es weiterging.
- **Erst Plan, dann Code:** Bei größeren Funktionen (Kalender, Weltkarte, Detailkarten) habe ich mir zuerst einen Umsetzungsplan zeigen lassen, ihn angepasst und erst dann bauen lassen.
- **Klare Aufträge, bewusst gewählter Spielraum:** Manche Aufgaben habe ich eng vorgegeben, etwa die Sortierung mit Erhalt der eigenen Reihenfolge. Bei anderen hatte die KI mehr Freiheit für eigene Vorschläge.

### Wie die Ergebnisse geprüft wurden

- **Selbst ausprobiert:** Ich habe jede Etappe in der Entwicklerversion mit meiner eigenen Fotosammlung getestet und Fehler gemeldet. Die Handy-App lief dabei auf meinem Pixel 8a.
- **Automatische Tests:**
  - 188 Tests im Rust-Kern, mit selbst erzeugten Testbildern und -videos.
  - Typprüfung der Oberfläche (`svelte-check`) und `cargo clippy` ohne Warnungen.
  - Die Datenschutz-Prüfung.
  - Alles läuft lokal vor jedem Commit und noch einmal auf GitHub nach jedem Push (siehe unten).
- **Prüfung auf GitHub nach jedem Push** ([pruefung.yml](.github/workflows/pruefung.yml)): Auf einem frischen Windows-Rechner bei GitHub laufen nacheinander:
  1. Typprüfung und Bau der Oberfläche,
  2. die Datenschutz-Prüfung,
  3. Clippy (Warnungen gelten als Fehler),
  4. alle Tests,
  5. zum Schluss der Bau des Installationsprogramms, das dort zum Herunterladen bereitliegt.

  Für die Handy-App läuft parallel auf einem Linux-Rechner: Clippy fürs Handy, Bau der App und die Datenschutz-Prüfung des fertigen App-Manifests (keine Internet-Erlaubnis).

  Schlägt ein Schritt fehl, wird das Abzeichen oben rot.
- **Bildschirm-Prüfung:** Neue Ansichten hat die KI mit Testdaten in einem unsichtbaren Browser geöffnet, Bildschirmfotos gemacht und diese begutachtet. So sind einige Darstellungsfehler aufgefallen, bevor ich sie gesehen habe.
- **Aufräumen vor der Veröffentlichung:** Vor dem Hochladen wurde der Code gezielt nach Doppelungen durchsucht und vereinfacht (siehe unten).

### Wo die KI danebenlag

**Grafik:** Die meisten Fehler betrafen die Darstellung.

- **Schwarze Querstreifen im Foto.** Beim Vergrößern in der Großansicht erschienen bei manchen Zoomstufen haarfeine schwarze waagerechte Striche. Ich habe sie entdeckt, nicht die KI. Die Ursache: Der Browser zeichnet große Bilder in Kacheln. Wird das fertige Bild per CSS gestreckt, liegen die Kacheln nicht mehr genau aneinander, und der schwarze Hintergrund scheint durch. Die Lösung war, das Foto direkt in Zielgröße zu zeichnen, auf ganze Bildpunkte gerundet.
  **Der erste Fix war unvollständig:** Die Diashow zeigte die Streifen später noch. Erst dann wurde dieselbe Berechnung für beide Ansichten gemeinsam gebaut ([bildlage.ts](src/lib/bildlage.ts)).

  ![Schwarze Querstreifen: vorher gestreckt mit Lücken, nachher in Zielgröße](docs/bilder/ki-streifen.svg)

- **Kartenbündel am falschen Ort.** Die Bündel saßen zuerst an falschen Stellen, zum Beispiel „Venetien“ über Kroatien. Das fiel bei der eigenen Bildschirm-Prüfung der KI auf.
- **Abgeschnittene Elemente.**
  - Beim Springen an den Anfang war die Monatsüberschrift abgeschnitten.
  - Der Fokusrahmen eines Eingabefelds wurde seitlich abgeschnitten.
  - Kleine Fotos füllten die Großansicht nicht aus.
- **Abgeschnittenes Datum auf dem Handy.** In der Leiste über dem Vollbild war das Datum zuerst abgeschnitten („12:10 U…“). Jetzt bricht es bei Bedarf in eine zweite Zeile um.
- **Verzerrte Video-Vorschau.** Das Standbild eines iPhone-Videos war zuerst zerhackt. Windows änderte nach dem ersten Bild noch die Bildgröße, und die Zeilenlänge wurde zu früh abgefragt.

**Technik:** Hier gab es weniger Probleme. Sie ließen sich gezielt beheben.

- **Absturz bei unvollständigen Videos:** Windows Media Foundation stürzte bei unvollständigen Videodateien ab. Jetzt wird die Datei vorher geprüft.
- **Doppelter Code:** Beim Aufräumen fanden sich mehrere Stellen, die die KI kopiert statt wiederverwendet hatte. Eine davon war ernst: Das Speichern von Bildern stand dreimal im Code, und eine Kopie verstieß gegen die eigene Sicherheitsregel (Zwischendateien nie überschreiben). Jetzt gibt es dafür nur noch eine Funktion.
- **Falsche Zeitform:** Nach dem Übernehmen von Angaben hieß es noch „wird ergänzt“ statt „wurde ergänzt“. Kleinigkeit, aber für die Zielgruppe verwirrend.
- **Werkzeugfehler:** Beim automatischen Ändern von Dateien gingen einige Male Sonderzeichen (Backslashes, Tabulatoren) kaputt. Das fiel bei Typprüfung, Tests oder beim Durchsehen auf und wurde korrigiert.

---

## Selbst ausprobieren

**Voraussetzungen:** Windows 10/11, [Node.js](https://nodejs.org) (LTS), [Rust](https://rustup.rs) (stable, MSVC).

```powershell
npm install
cd src-tauri; cargo run --example beispielbibliothek -- C:\Temp\Beispiel; cd ..   # Beispiel-Fotos erzeugen
$env:FOTOTHEK_BIBLIOTHEK = "C:\Temp\Beispiel"; npm run tauri dev                  # mit dieser Bibliothek starten
```

Tests: `cd src-tauri; cargo test` · Installationsprogramm: `npm run tauri build` (ohne Adminrechte installierbar) · Handy-App: `npx tauri android build --target aarch64 --apk` (braucht JDK 17 und das Android-SDK mit NDK). Mehr in [docs/TECHNIK.md](docs/TECHNIK.md#selbst-bauen).

---

## Stand und Grenzen

**Fertig:** alle Etappen aus [PLAN.md](PLAN.md), von den Grundfunktionen bis zu Karte, Videos und Speicherplatz, dazu die Handy-App und der Abgleich zwischen PC und Handy.

**Ehrliche Grenzen:**
- Am PC nur für Windows 10/11. HEIC-Fotos und HEVC-Videos brauchen die kostenlosen Erweiterungen aus dem Microsoft Store.
- Die Handy-App gibt es nur für Android (ab Version 7) und nicht im Play Store. Man installiert sie als Datei und muss dafür „Unbekannte Apps zulassen“. Getestet ist sie bisher nur auf einem Pixel 8a.
- Beim Deinstallieren der Handy-App löscht Android ihre Alben und Herzen mit, wenn man „App-Daten behalten“ nicht anhakt (die Fotos selbst bleiben). Vorher am besten die Angaben weitergeben.
- Getestet auf wenigen Rechnern; das Abspielen aller Videoformate in WebView2 ist noch nicht überall erprobt.
- Das Installationsprogramm ist nicht digital signiert. Windows SmartScreen warnt deshalb beim ersten Start.
- Der Code ist durchgehend deutsch benannt (`fotos_hinzufuegen`, `Papierkorb`), passend zur Oberfläche und Zielgruppe.

**Vielleicht später:** ähnliche Fotos finden.

---

## Lizenz

Der Code der Fotothek steht unter der **[MIT-Lizenz](LICENSE)**: Jeder darf ihn nutzen, ändern und weitergeben, auch kommerziell, solange der Lizenzhinweis erhalten bleibt. Es gibt keine Gewährleistung.

Mitgelieferte Bausteine und Daten behalten ihre eigenen Lizenzen. Alle sind mit einer offenen Weitergabe vereinbar:
- Bibliotheken: überwiegend MIT, Apache-2.0, BSD und ISC; einige Rust-Bibliotheken aus Tauri stehen unter MPL-2.0 und sind unverändert.
- Schrift Atkinson Hyperlegible: SIL Open Font License.
- Weltkarte: Natural Earth, gemeinfrei.
- Ortsnamen: GeoNames, CC BY 4.0, Namensnennung.
- Optionale Detailkarten: © OpenStreetMap-Mitwirkende, ODbL.

**Datenquellen:** Weltkarte [Natural Earth](https://www.naturalearthdata.com/) (gemeinfrei), Ortsnamen [GeoNames](https://www.geonames.org/) (CC BY 4.0), optionale Detailkarten © [OpenStreetMap](https://www.openstreetmap.org/copyright)-Mitwirkende (ODbL). Einzelheiten in [docs/TECHNIK.md](docs/TECHNIK.md#datenquellen-und-bausteine).
