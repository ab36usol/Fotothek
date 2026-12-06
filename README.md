# Fotothek

**Fotos einfach in Alben verwalten – für Windows, komplett ohne Internet.**

Fotothek ist ein Fotoverwaltungsprogramm für Windows 10/11, gebaut für Menschen mit wenig Computererfahrung: große Schrift, Knöpfe mit Symbol *und* Text, keine versteckten Menüs, alles auf Deutsch. Gleichzeitig bewahrt es sorgfältig die Daten: Originale werden nie verändert, nichts verlässt den Computer, jeder Schritt ist absturzsicher.

![Übersicht „Alle Fotos“](docs/bilder/01-uebersicht.png)

> **Für Nutzerinnen und Nutzer:** Die bebilderte Bedienungsanleitung steht in [ANLEITUNG.md](ANLEITUNG.md), alles zum Datenschutz in [DATENSCHUTZ.md](DATENSCHUTZ.md).
> Diese Seite erklärt Funktionen und Technik für Interessierte und Entwickler.

---

## Inhalt

- [Funktionen](#funktionen)
- [Bilder](#bilder)
- [Grundsätze](#grundsätze)
- [Architektur](#architektur)
- [Wie die Fotothek speichert](#wie-die-fotothek-speichert)
- [Abläufe im Detail](#abläufe-im-detail)
- [Datenschutz technisch abgesichert](#datenschutz-technisch-abgesichert)
- [Tests](#tests)
- [Selbst bauen](#selbst-bauen)
- [Projektaufbau](#projektaufbau)
- [Stand und Ausblick](#stand-und-ausblick)

---

## Funktionen

| Bereich | Was die Fotothek kann |
|---|---|
| **Hinzufügen** | Fotos per Knopf, ganzer Ordner per Knopf oder einfach ins Fenster ziehen. Ordner werden auf Wunsch gleich zu Alben – Unterordner zu Unteralben. Doppelte Fotos werden am Inhalt erkannt: „3 Fotos waren schon vorhanden.“ Speicherkarten und Kamera-Sticks (Ordner `DCIM`) werden beim Einstecken erkannt – „Fotos übernehmen“ mit einem Klick, auf der Karte wird nur gelesen. |
| **Weitergeben und Drucken** | Kopien in einen neuen Ordner („Fotos zum Weitergeben JJJJ-MM-TT“): mit Bearbeitung, klein/mittel/volle Größe, als JPEG nur mit Aufnahmedatum – den Ort nur auf Wunsch. Drucken über das Windows-Druckfenster: 1, 2 oder 4 Fotos je Seite oder Übersicht mit 12, wahlweise mit Datum und Beschreibung. |
| **Übersicht** | Alle Fotos als Raster, nach Monat und Tag gruppiert, flüssig auch bei 20.000+ Fotos. Ein Klick auf ein Datum wählt den ganzen Tag oder Monat aus. Vorschaubilder entstehen im Hintergrund mit sichtbarem Fortschritt. |
| **Kalender** | Jahre mit ihren Monaten, ein Kalenderblatt je Monat (Tage mit Bild und Anzahl) und die Fotos eines Tages – blättern per Knopf, Tastatur oder Wischen, leere Monate werden übersprungen. |
| **Bearbeiten** | Drehen, Gerade richten (±10°, ohne leere Ecken), Zuschneiden (frei, wie das Foto, Quadrat, 4:3, 3:2, 16:9), Helligkeit, Kontrast, Farbstärke, Wärme, „Automatisch verbessern“ – ohne Originalverlust: nur Angaben in `foto_bearbeitung`; Vorschaubild und großes Bild (`<sha>-b<schlüssel>.jpg` im Vorschau-Ordner) werden daraus berechnet. Die Vorschau beim Bearbeiten nutzt dieselbe Farbmatrix (SVG `feColorMatrix`) wie der Rust-Kern. „Original wiederherstellen“ jederzeit, „Rückgängig“ direkt nach dem Speichern. |
| **Diashow** | Aus jeder Fotoansicht, aus der Auswahl oder „ab hier“ in der Großansicht: Vollbild, Überblenden, Tempo 3–20 s, zufällige Reihenfolge, Datum, Ort und Beschreibung eingeblendet, Tasten und Wischen, Bildschirm bleibt an. Musik: ein eigenes Lied vom Computer (MP3, M4A, WAV, OGG, FLAC) läuft in Schleife – die Datei bleibt, wo sie ist, und wird über das Protokoll `foto` (`m-<nr>`) gelesen. |
| **Erinnerungen** | „Heute vor X Jahren“ oben in „Alle Fotos“ (je Jahr Bilder, Tag öffnen, Diashow, für heute ausblenden). Jahresrückblick je Jahr im Kalender: Diashow aus allen Herz-Fotos und je Tag einem Foto. Freundliche Sicherungs-Erinnerung (nie gesichert oder länger als 90 Tage her). |
| **Beschreibung** | Eigener Text zu jedem Foto in den Details, in Großansicht und Diashow sichtbar und in der Suche gefunden; mit „Rückgängig“. |
| **Datum und Ort von Hand** | Falsches Datum ändern (ein Foto oder eine Auswahl, Uhrzeit wahlweise), ursprüngliches Datum jederzeit wiederherstellbar. Ort festlegen ohne Internet: Ortssuche im mitgelieferten Verzeichnis (nahe und große Orte zuerst, „Neustadt, Bayern“), Orte anderer Fotos vom selben Tag, „Ort merken“/„Ort einfügen“, oder Karte mit fester Nadel verschieben. Ort von Hand gilt vor dem GPS der Kamera. Alles mit „Rückgängig“; die Fotodatei bleibt unverändert (nur Datenbank: `fotos.zeit_vorher`, `foto_ort_von_hand`). |
| **Karte** | Weltkarte ohne Internet (im Programm enthalten): Fotos mit Ortsangabe als Bündel mit Vorschaubild und Anzahl – weit weg je Land, näher je Region, dann je Ort, ganz nah einzeln; zu dicht liegende Bündel werden eins. Vorschaukärtchen beim Darüberfahren, Klick zeigt die Fotos mit Weg „Italien › Toskana › Lucca“. Aufklappbare Ortsliste daneben. Der Ort steht auch in der Großansicht („Lucca, Toskana, Italien“) und ist durchsuchbar. Optional **Detailkarten** (OpenStreetMap) für einzelne Gegenden: jede Straße mit Namen, Ortsteile, Wald, Wasser, Bahn – als Datei hinzufügen, nie aus dem Internet. |
| **Großansicht** | Blättern mit Pfeiltasten oder Wischen, Vollbild, Kurzzeile mit Kamera, Objektiv, Blende, Zeit, ISO, Brennweite. Auf Wunsch alle Kameradaten (EXIF, GPS, XMP) mit deutschen Feldnamen und ein Histogramm. |
| **Alben** | Beliebig viele Alben und Unteralben (beliebig tief), Titelbild, eigene Reihenfolge per Ziehen (Maus und Finger) oder Knöpfen, Sortieren nach Datum, Kamera, Brennweite u. v. m. Ein Foto kann in beliebig vielen Alben sein – es wird nie doppelt gespeichert. Reisen werden erkannt (Tage mehr als 50 km von zu Hause, Name aus Ort/Region/Land und Monat) und als Album vorgeschlagen – nie automatisch angelegt. Reiseweg einer Reise, eines Albums oder eines Tages als Linie auf der Karte. |
| **Herzen & Schlagwörter** | Favoriten mit einem Klick, Schlagwörter mit Vorschlägen beim Tippen, auch für viele Fotos gleichzeitig. Schlagwörter lassen sich in Ebenen ordnen („Tiere“ → „Hund“, „Katze“) – aufklappbar und durchsuchbar. Stichwörter aus Lightroom & Co. (XMP) werden automatisch übernommen. |
| **Suchen & Filtern** | Ein Suchfeld versteht Monate und Jahre („Juli 2024“), Orte, Regionen und Länder („Toskana“), Albennamen, Schlagwörter (auch über Ober-Schlagwörter), Kamera, Objektiv und Dateinamen. Filter nach Schlagwörtern mit/ohne (mehrere, „mindestens eines“ oder „alle“), Alben ausblenden, Sternen, Kamera, Objektiv und Brennweitenbereich (Kleinbild-Äquivalent). |
| **Papierkorb** | Entfernen immer mit verständlicher Rückfrage, „Rückgängig“ für einige Sekunden und Papierkorb. Endgültig gelöscht wird nur über „Papierkorb leeren“. |
| **Sicherung** | Ein Klick sichert die ganze Fotothek auf eine externe Festplatte oder einen USB-Stick – beim nächsten Mal nur das Neue. Die Sicherung ist selbst eine vollständige Fotothek und kann direkt geöffnet werden. |
| **Speicherort** | Die Fotothek lässt sich sicher an einen anderen Ort umziehen; der alte Ordner bleibt unangetastet. |
| **Speicherplatz** | Übersicht: Gesamtgröße, freier Platz auf der Festplatte, mit den Originalen geteilter Platz (Verknüpfungen). Ring-Diagramme „Wofür“ (Fotos, Videos, Papierkorb, Vorschaubilder, Detailkarten, Fotothek-Daten) und „Fotos nach Ordnern“ (nach Jahr oder Herkunftsordner). Balken für die Fotothek-Daten je Bereich (SQLite `dbstat`). |
| **Aussehen** | Schriftgröße normal / groß / sehr groß, hell / dunkel / wie Windows, hoher Kontrast (WCAG AA). Begrüßung beim ersten Start in drei Schritten. |
| **Bedienung** | Maus, Tastatur (Pfeile, Enter, Entf, Esc, Tab mit sichtbarem Fokus, Kurztasten) und Touch (Wischen, Trefferflächen ≥ 44 px). Jede wichtige Aktion in höchstens zwei Klicks. |
| **Formate** | JPG, PNG, WebP, GIF und HEIC (iPhone, entschlüsselt über die Windows-Erweiterungen „HEIF-Bilderweiterungen“ und „HEVC-Videoerweiterungen“). Die Ausrichtung wird bei Anzeige und Vorschau beachtet. |
| **Videos** | MOV (iPhone) und MP4: Datum, Ort, Gerät, Länge und Drehung werden aus der Datei gelesen, das Vorschaubild entschlüsselt Windows (Media Foundation). Abspielen in der großen Ansicht mit großen Knöpfen und Spulen; „Mit Windows abspielen“, falls nötig. Kurze Live-Foto-Filme werden ausgelassen. |

---

## Bilder

| | |
|---|---|
| ![Begrüßung beim ersten Start](docs/bilder/02-begruessung.png) <br> **Begrüßung** beim ersten Start | ![Ordner hinzufügen: gleich als Album](docs/bilder/03-ordner.png) <br> **Ordner hinzufügen** – auf Wunsch gleich als Album mit Unteralben |
| ![Album mit Unteralben](docs/bilder/04-album.png) <br> **Album** mit Unteralben als Kacheln | ![Großansicht mit Kameradaten](docs/bilder/05-grossansicht.png) <br> **Großansicht** mit Kameradaten, Alben und Schlagwörtern |
| ![Schlagwörter vergeben](docs/bilder/06-schlagwoerter.png) <br> **Schlagwörter** mit Vorschlägen | ![Suche](docs/bilder/07-suche.png) <br> **Suche** findet Alben, Schlagwörter und Fotos |
| ![Einstellungen](docs/bilder/09-einstellungen.png) <br> **Einstellungen**: Schrift, Farben, Speicherort | ![Sicherung](docs/bilder/10-sicherung.png) <br> **Sicherung** auf eine externe Festplatte |

*Alle Bilder zeigen eine mitgelieferte Beispiel-Bibliothek mit gemalten Szenen (siehe [Selbst bauen](#selbst-bauen)).*

---

## Grundsätze

Diese Regeln gelten für jede Zeile Code (ausführlich in [CLAUDE.md](CLAUDE.md)):

1. **Offline, ohne Ausnahme.** Keine Netzwerkverbindung, keine Telemetrie, keine Absturzberichte, kein Auto-Update, keine Online-Schriften oder CDNs. Schrift (Atkinson Hyperlegible) und Symbole (Lucide, als SVG) werden mitgeliefert. Das wird bei jedem Bau automatisch geprüft.
2. **Originale sind heilig.** Die Fotothek übernimmt Fotos, verschiebt, verändert oder löscht aber nie ein Original.
3. **Nichts geht verloren.** Jeder Schreibvorgang ist so gebaut, dass ein Absturz oder Stromausfall im ungünstigsten Moment höchstens eine unfertige Datei hinterlässt, die beim nächsten Start aufgeräumt wird.
4. **Einfach für Menschen.** Keine Fachbegriffe in der Oberfläche („Hash“, „Datenbank“, „EXIF“ kommen dort nie vor). Fehlermeldungen sind freundlich und schlagen etwas vor; technische Details landen nur im lokalen Protokoll. Alle Texte liegen zentral in [src/lib/texte.ts](src/lib/texte.ts).

---

## Architektur

Fotothek ist eine [Tauri 2](https://tauri.app)-Anwendung: Die Programmlogik ist in **Rust** geschrieben, die Oberfläche in **Svelte 5 + TypeScript** und wird von der in Windows eingebauten WebView2 angezeigt. Das Installationsprogramm ist rund 3,5 MB groß; Karte und Ortsverzeichnis kommen mit geschätzt 9 MB hinzu.

```mermaid
flowchart LR
    subgraph Oberfläche["Oberfläche (Svelte 5 + TypeScript, WebView2)"]
        direction TB
        K["Komponenten<br/>FotoRaster, Grossansicht,<br/>Karte (MapLibre), Dialoge …"]
        Z["zustand.svelte.ts<br/>zentraler Zustand (Runes)"]
        A["api.ts<br/>typisierte Befehle & Ereignisse"]
        T["texte.ts<br/>alle Texte"]
        K --> Z --> A
        K --> T
    end

    subgraph Kern["Kern (Rust)"]
        direction TB
        L["lib.rs<br/>Befehle, Zustand, Sperre"]
        H["hinzufuegen.rs"]
        B["bibliothek.rs<br/>alben · schlagwoerter · suche<br/>papierkorb · sortierung"]
        V["vorschau.rs<br/>Hintergrund-Dienst (rayon)"]
        S["sicherung.rs · umzug.rs"]
        M["bildinfo.rs · metadaten.rs<br/>Format, EXIF, XMP"]
        O["orte.rs<br/>GPS → Ort, Region, Land<br/>(Ortsverzeichnis im Programm)"]
        L --> H & B & S
        B --> O
        H --> M
        H --> B
        V --> B
    end

    A -- "invoke (IPC)" --> L
    L -. "Ereignisse: Fortschritt" .-> A
    K -- "&lt;img src='foto://…'&gt;" --> P["Protokoll foto://<br/>v-&lt;id&gt; Vorschau · o-&lt;id&gt; Original"]
    P --> B

    B --> DB[("fotothek.db<br/>SQLite, WAL")]
    H --> FS[["library/JJJJ/MM/<br/>&lt;sha256&gt;.jpg"]]
    V --> VS[["vorschau/"]]
```

### Kern (Rust, `src-tauri/src/`)

| Modul | Aufgabe |
|---|---|
| `lib.rs` | Einstieg: rund 45 Tauri-Befehle, Programmzustand, gemeinsame Sperre, eigenes Bildprotokoll `foto://`, Speicherort-Einstellung |
| `bibliothek.rs` | Die Bibliothek: Ordnerstruktur, Datenbankzugriffe, Abfragen für Raster und Großansicht |
| `db/` | Öffnen der SQLite-Datenbank (WAL, Fremdschlüssel) und **Migrationen** (`PRAGMA user_version`, SQL-Dateien in `db/migrationen/`, nur anhängen) |
| `hinzufuegen.rs` | Dateien einsammeln, Format erkennen, SHA-256, Verknüpfen oder Kopieren, absturzsicher ablegen, eintragen |
| `bildinfo.rs` | Format am Inhalt erkennen (nicht an der Endung), Maße, Ausrichtung, Aufnahmedatum |
| `metadaten.rs` | Alle Kameradaten aus EXIF und XMP, deutsche Feldnamen und Werte |
| `vorschau.rs` | Hintergrund-Dienst für Vorschaubilder und Histogramm |
| `alben.rs`, `ordner.rs` | Alben und Unteralben, Ordner → Album-Baum |
| `schlagwoerter.rs`, `suche.rs`, `sortierung.rs` | Schlagwörter, Suchfeld, Filter und Sortierungen |
| `kalender.rs` | Fotos je Aufnahmetag mit Titelbild (Grundlage der Kalenderansicht) |
| `orte.rs` | Ort aus den GPS-Koordinaten bestimmen – ohne Internet, mit mitgeliefertem Ortsverzeichnis (`daten/orte.tsv`, rund 160.000 Orte mit deutschen Namen): nächster Ort, große Städte „ziehen“ ihre Vororte an; Land und Region kommen vom Ort |
| `papierkorb.rs` | In den Papierkorb, zurückholen, leeren |
| `speicher.rs` | Speicherplatz-Übersicht: Dateien der Bibliothek zählen, Verknüpfungen erkennen, Datenbank je Bereich (`dbstat`), freier Platz |
| `sicherung.rs`, `umzug.rs` | Sicherung auf externe Laufwerke, Umzug der Bibliothek |
| `fehler.rs` | Ein Fehlertyp für alles; an die Oberfläche geht nur eine **Kennung** (z. B. `platte_voll`), die dort in einen freundlichen Text übersetzt wird |
| `protokoll.rs` | Lokales Protokoll (höchstens 2 MB), verlässt nie den Computer |

### Oberfläche (Svelte 5, `src/`)

- **[`zustand.svelte.ts`](src/lib/zustand.svelte.ts)** hält den gesamten Zustand (aktuelle Ansicht, Auswahl, Dialoge, Meldungen mit „Rückgängig“) mit Svelte-5-Runes. Komponenten lesen daraus und rufen dessen Methoden auf.
- **[`api.ts`](src/lib/api.ts)** ist die einzige Stelle, die mit Rust spricht: typisierte Wrapper um `invoke` und Ereignisse (Fortschritt beim Hinzufügen, Vorschaubilder, Sicherung, Umzug).
- **[`FotoRaster.svelte`](src/components/FotoRaster.svelte)** ist virtualisiert: Es werden nur die sichtbaren Zeilen gezeichnet. Dadurch bleibt das Raster mit 20.000+ Fotos flüssig (gemessen: 20.000 Fotos in 85 s hinzugefügt, Raster ruckelfrei).
- Ziehen von Fotos und Alben läuft über Zeiger-Ereignisse statt HTML-Drag-&-Drop, damit es mit Maus und Finger gleich funktioniert und das Fenster weiter Dateien vom Computer annehmen kann.
- **Karte:** [`Karte.svelte`](src/components/Karte.svelte) zeigt mit MapLibre GL JS eine Übersichtskarte aus mitgelieferten GeoJSON-Dateien (`public/karte/`), Stil und Farben in [`kartenstil.ts`](src/lib/kartenstil.ts), Beschriftung in der mitgelieferten Schrift (MapLibre `font-faces`, kein Glyphen-Server). Die Bündel rechnet [`kartengruppen.ts`](src/lib/kartengruppen.ts): Zoomstufe → Ebene (Land/Region/Ort/einzeln), danach werden Bündel, die auf dem Bildschirm näher als 76 px liegen, über ein Raster zusammengefasst. Die Bündel sind echte Knöpfe (Tab, Enter). Die Kartenbibliothek wird erst beim Öffnen der Karte geladen; beim Wechsel zu den Fotos eines Ortes bleibt die Karte unsichtbar erhalten.
- **Detailkarten:** Kartenpakete sind PMTiles-Dateien (Version 3, Vektorkacheln im Protomaps-Schema, ohne Häuser und Geschäfte) im Ordner `<Bibliothek>\Fotothek Karten\`. [`kartenpakete.rs`](src-tauri/src/kartenpakete.rs) liest Kopf, Verzeichnisse und Kacheln direkt aus der Datei (ohne zusätzliche Bibliothek) und liefert sie über das Protokoll `foto` (`k/<paket>/<z>/<x>/<y>`) an MapLibre. Ab Zoom 7 zeichnet die Karte die Detailebenen über die Übersichtskarte; in den Gebieten der Pakete ersetzen deren Ortsnamen die der Übersicht (Filter `within`). Hinzufügen übernimmt die Datei wie ein Foto (gleiche Festplatte: Verknüpfung, sonst geprüfte Kopie, erst `.neu`-Datei, dann umbenennen); Entfernen legt sie in den Unterordner `Entfernt` (zurückholen oder endgültig löschen). Erzeugt werden Pakete am Entwicklungsrechner mit `scripts/kartenpaket.mjs` – nur dieses Werkzeug lädt etwas herunter. Erzeugen, Prüfen und Anbieten als GitHub-Release: [docs/KARTENPAKETE.md](docs/KARTENPAKETE.md).
- **Bilder kommen nie über Dateipfade** in die Oberfläche, sondern über das eigene Protokoll `foto://v-<id>` (Vorschau) bzw. `foto://o-<id>` (Original). Die Oberfläche kennt keine Pfade und kann keine beliebigen Dateien lesen.

### Berechtigungen

Die Oberfläche darf nur das Nötigste ([capabilities/standard.json](src-tauri/capabilities/standard.json)): Ereignisse empfangen, die Windows-Dateiauswahl öffnen und Vollbild schalten. Alles andere geht über die eigenen, eng gefassten Befehle des Kerns.

---

## Wie die Fotothek speichert

```
Bilder\Fotothek\                    ← Bibliothek (Ort in den Einstellungen änderbar)
├── fotothek.db                     ← Alben, Schlagwörter, Herzen, Kameradaten (SQLite)
├── library\
│   ├── 2024\
│   │   └── 07\
│   │       └── 3f9a…c21e.jpg       ← Dateiname = SHA-256 des Inhalts
│   └── .unfertig\                  ← Zwischenablage beim Hinzufügen, wird beim Start geleert
└── vorschau\
    └── 3f\3f9a…c21e.jpg            ← Vorschaubilder, jederzeit neu erzeugbar
```

- **Ablage nach Aufnahmedatum** (aus EXIF, sonst Änderungsdatum der Datei), Dateiname ist die SHA-256-Prüfsumme des Inhalts. Dadurch sind **Duplikate ausgeschlossen**: Dasselbe Foto unter anderem Namen wird erkannt und nicht erneut gespeichert.
- **Verknüpfen statt Kopieren:** Liegt das Original auf derselben Festplatte, legt die Fotothek nur einen *Hardlink* an – das Foto braucht keinen zusätzlichen Platz, und auch das Löschen des Originals schadet der Fotothek nicht. Auf anderen Laufwerken (USB-Stick, Speicherkarte) wird eine echte, nachgeprüfte Kopie angelegt.
  *Bekannter, bewusst akzeptierter Nachteil:* Bearbeitet ein anderes Programm das Original direkt, ändert sich das Foto in der Fotothek mit.
- **Alben, Schlagwörter, Favoriten sind nur Verweise** in der Datenbank. Ein Foto kann in beliebig vielen Alben sein; aus einem Album entfernen löscht nie ein Foto.
- **Papierkorb = Vermerk** (`im_papierkorb_seit`), kein Verschieben. Erst „Papierkorb leeren“ entfernt den Eintrag der Bibliothek – bei einer Verknüpfung bleibt das Original erhalten.
- Die Bibliothek ist **in sich vollständig**: Ordner kopieren genügt, um sie mitzunehmen. Programmeinstellungen (Speicherort) liegen getrennt unter `%APPDATA%\de.fotothek.app`.

### Datenbank

SQLite über `rusqlite` (mit eingebauter SQLite, Feature `bundled`), WAL-Modus, `foreign_keys = ON`, Transaktionen bei jedem Schreiben. Das Schema entsteht ausschließlich durch Migrationen:

| Migration | Inhalt |
|---|---|
| `0001_start` | Fotos, Alben, Album-Fotos (mit Position), Schlagwörter, Einstellungen |
| `0002_kameradaten` | Alle Kameradaten je Foto (EXIF, GPS, XMP) samt Lese-Version zum späteren Nachlesen |
| `0003_alben` | Album-Löschen nur vorgemerkt (für „Rückgängig“) |
| `0004_album_sortierung` | Sortierung pro Album (die eigene Reihenfolge bleibt immer erhalten) |
| `0005_unteralben` | Unteralben (`eltern_id`), beliebig tief |
| `0006_schlagwoerter` | Automatische Schlagwörter aus XMP, abgewählte kommen nicht wieder |
| `0007_schlagwort_baum` | Ober- und Unter-Schlagwörter (`eltern_id`), selbst angelegte bleiben auch ohne Fotos |
| `0008_orte` | Ort je Foto (Ort, Region, Land als Kürzel; jederzeit neu berechenbar) |

Öffnet ein älteres Programm eine Bibliothek mit neuerer Version, lehnt es freundlich ab, statt etwas kaputt zu machen.

---

## Abläufe im Detail

### Fotos hinzufügen

```mermaid
flowchart TD
    A["Dateien / Ordner / Hineinziehen"] --> B["Einsammeln<br/>(rekursiv, Bibliothek selbst ausgenommen)"]
    B --> C{"Format am Inhalt<br/>erkannt?"}
    C -- nein --> X1["„nicht unterstützt“"]
    C -- ja --> D["SHA-256 berechnen"]
    D --> E{"schon in der<br/>Fotothek?"}
    E -- ja --> X2["„war schon vorhanden“<br/>(holt es ggf. aus dem Papierkorb)"]
    E -- nein --> F["Datum, Ausrichtung, Maße,<br/>Kameradaten lesen"]
    F --> G{"gleiche<br/>Festplatte?"}
    G -- ja --> H1["Hardlink in library/.unfertig/"]
    G -- nein --> H2["Kopie in library/.unfertig/<br/>+ fsync + erneut prüfen"]
    H1 & H2 --> I["atomar umbenennen nach<br/>library/JJJJ/MM/&lt;sha256&gt;.&lt;endung&gt;"]
    I --> J["Datenbank-Eintrag<br/>in einer Transaktion"]
    J --> K["Vorschau-Dienst wecken"]
```

Bricht der Vorgang irgendwo ab, bleibt höchstens eine unfertige Datei in `.unfertig` (wird beim Start gelöscht) oder eine fertige Datei ohne Eintrag (wird beim nächsten Hinzufügen desselben Fotos wiederverwendet). Temporäre Dateien werden nie überschrieben, sondern vorher gelöscht und mit `create_new` neu angelegt – sie könnten sonst eine Verknüpfung zu einem Original sein.

### Vorschaubilder

Ein eigener Hintergrund-Dienst schläft, bis er geweckt wird, und erzeugt dann fehlende Vorschaubilder paketweise parallel (`rayon`, ein Kern bleibt für die Oberfläche frei). JPEGs werden schon beim Dekodieren verkleinert (DCT-Skalierung), was die Erzeugung deutlich beschleunigt. EXIF-Ausrichtung wird angewendet, Transparenz auf Weiß gelegt. Die Oberfläche zeigt „Fotos werden vorbereitet … 120 von 800“.

### Sicherung

- Ziel ist `<Laufwerk>\Fotothek-Sicherung\` mit **demselben Aufbau wie eine Bibliothek** – die Sicherung lässt sich also direkt in der Fotothek öffnen.
- Es werden nur neue oder geänderte Fotos kopiert; jede Kopie wird nach dem Schreiben erneut gelesen und mit ihrer SHA-256 verglichen, beschädigte Kopien werden erneuert.
- Die Datenbank wird per `VACUUM INTO` als konsistenter Schnappschuss geschrieben und **erst ganz am Ende** eingesetzt. Bricht die Sicherung ab (Stick gezogen, Platte voll), bleibt die vorige Sicherung brauchbar.
- In der Sicherung wird nie etwas gelöscht. Eine `LIESMICH.txt` erklärt das Zurückholen.

### Speicherort ändern (Umzug)

Ordner wählen → **leer**: Umzug dorthin · **nicht leer**: Unterordner `Fotothek` · **enthält schon eine Fotothek oder Sicherung**: diese öffnen. Beim Umzug gelten dieselben Regeln wie beim Hinzufügen (Verknüpfung oder geprüfte Kopie); Vorschaubilder kommen mit. Danach startet das Programm neu. Der alte Ordner bleibt unverändert; schlägt etwas fehl, wird der neue Ordner wieder aufgeräumt.

### Gemeinsame Sperre

Hinzufügen, Sicherung, Umzug und Papierkorb-Leeren laufen nie gleichzeitig. Ein gemeinsamer Mutex im Kern stellt das sicher; die Oberfläche sperrt die entsprechenden Knöpfe und zeigt, was gerade läuft.

---

## Datenschutz technisch abgesichert

Ein Prüfskript ([scripts/datenschutz-pruefung.mjs](scripts/datenschutz-pruefung.mjs), `npm run pruefen:datenschutz`) läuft vor jedem Commit und **automatisch bei jedem Bau des Installationsprogramms** (`beforeBuildCommand`). Ist es nicht grün, wird nichts gebaut.

| Prüfung | Was geprüft wird |
|---|---|
| **A** | `cargo tree` für Windows: keine Netzwerk-Crates (`reqwest`, `ureq`, `hyper`-Client, `curl`, `sentry` …) |
| **B** | Rust-Quelltext: kein Netzwerk-Code (`TcpStream`, `UdpSocket` …) |
| **C** | Content-Security-Policy streng (nur `'self'`, `foto:`, `ipc:`), kein Updater. Die Karte lädt ihre Daten und ihren Hintergrund-Arbeiter nur von `'self'` (im Programm enthalten) |
| **D** | Tauri-Berechtigungen: nur die vier nötigen |
| **E** | npm-Pakete: keine Netzwerk- oder Analyse-Bibliotheken |
| **F** | Frontend-Quelltext: keine externen Adressen |
| **G** | Fertig gebaute Oberfläche (`dist/`): keine externen Adressen |
| **H** | Installationsprogramm: ohne Adminrechte, keine Download-Erweiterungen, Prüfung im Bau verankert |

Zur Kontrolle durch Nutzer beschreibt [DATENSCHUTZ.md](DATENSCHUTZ.md) Schritt für Schritt, wie man der Fotothek per Windows-Firewall jeden Netzwerkzugang sperrt – sie funktioniert danach unverändert.

---

## Tests

Die Kernlogik ist mit **über 100 automatischen Tests** abgedeckt (`cd src-tauri && cargo test`). Die Testbilder (JPG mit und ohne EXIF, PNG, WebP, GIF, absichtlich kaputte Dateien) werden in den Tests selbst erzeugt – es liegen keine Fremdfotos im Repository.

| Testdatei | Schwerpunkt |
|---|---|
| `hinzufuegen.rs` | Ablagepfad, Duplikate, Original bleibt unverändert, falsche Dateiendungen, Verknüpfung vs. Kopie, Absturz-Simulation |
| `kameradaten.rs` | EXIF, GPS, XMP, deutsche Feldnamen |
| `vorschau.rs` | Verkleinern, EXIF-Ausrichtung, alle Formate, kaputte Bilder ohne Absturz, Hintergrund-Dienst |
| `alben.rs`, `ordner.rs` | Alben, Unteralben, Reihenfolge, Ordner als Alben |
| `suche.rs` | Suchfeld, Filter, Sortierungen |
| `kalender.rs` | Fotos je Tag, Titelbild (Herz-Foto bevorzugt), Papierkorb zählt nicht, Fotos eines Tages |
| `schlagwort_baum.rs` | Ober-/Unter-Schlagwörter, Löschen mit „Rückgängig“, Filter mit/ohne Schlagwörter und Alben |
| `speicher.rs` | Summen stimmen, Jahre und Herkunft, geteilter Platz, Datenbank-Bereiche |
| `papierkorb.rs` | Papierkorb, Zurückholen, Leeren lässt Originale stehen |
| `sicherung.rs` | Vollständig und wieder öffenbar, nur Neues, beschädigte Kopie wird erneuert |
| `umzug.rs` | Umzug mit Verknüpfung und Kopie, Zielprüfung, Sicherung öffnen |

Dazu kommen `npm run check` (Svelte- und TypeScript-Prüfung) und die Datenschutz-Prüfung.

---

## Selbst bauen

**Voraussetzungen:** Windows 10/11, [Node.js](https://nodejs.org) (LTS), [Rust](https://rustup.rs) (stable, MSVC), Microsoft C++ Build Tools. WebView2 ist in Windows 10/11 bereits enthalten.

```powershell
npm install

# Entwicklerversion starten
npm run tauri dev

# … mit einer Test-Bibliothek statt der echten Fotos
$env:FOTOTHEK_BIBLIOTHEK = "C:\Temp\Testfotothek"; npm run tauri dev

# Tests, Prüfungen
cd src-tauri; cargo test; cd ..
npm run check
npm run pruefen:datenschutz

# Installationsprogramm bauen (führt die Datenschutz-Prüfung mit aus)
npm run tauri build
# → src-tauri\target\release\bundle\nsis\Fotothek_<version>_x64-setup.exe
```

Beispiel- und Testdaten (werden alle per Programm erzeugt):

```powershell
cd src-tauri
cargo run --example beispielbibliothek -- C:\Temp\Beispiel   # 45 gemalte Fotos mit Alben, Herzen, Schlagwörtern
cargo run --example demofotos -- C:\Temp\Demo                # 3 Fotos mit vollen Kameradaten (EXIF, GPS, XMP)
cargo run --example testbibliothek -- C:\Temp\Viele 20000    # Lasttest mit 20.000 Fotos
```

Das Installationsprogramm (NSIS) installiert **ohne Administratorrechte** nach `%LOCALAPPDATA%\Fotothek`, legt Startmenü-Eintrag und Desktop-Verknüpfung an und spricht verständliches Deutsch ([German.nsh](src-tauri/windows/German.nsh)). Die Deinstallation lässt den Fotos-Ordner immer unangetastet.

---

## Projektaufbau

```
├── src/                        Oberfläche (Svelte 5 + TypeScript)
│   ├── App.svelte              Rahmen: Seitenleiste, Kopf, Ansichten, Tastatur
│   ├── components/             FotoRaster, Grossansicht, Alben, Dialoge, Einstellungen …
│   └── lib/                    zustand, api, texte, aussehen, datum, kamera
├── src-tauri/                  Kern (Rust)
│   ├── src/                    Module (siehe Architektur)
│   │   └── db/migrationen/     SQL-Migrationen 0001 … 0008
│   ├── daten/orte.tsv          Ortsverzeichnis (GeoNames, deutsche Namen)
│   ├── tests/                  Integrationstests
│   ├── examples/               Erzeuger für Beispiel- und Testbibliotheken
│   ├── capabilities/           Tauri-Berechtigungen
│   ├── windows/German.nsh      Texte des Installationsprogramms
│   └── tauri.conf.json         Fenster, CSP, Installationsprogramm
├── public/karte/               Übersichtskarte (Natural Earth, GeoJSON)
├── scripts/                    datenschutz-pruefung, orte-vorbereiten, karte-vorbereiten, kartenpaket
├── docs/bilder/                Bildschirmfotos
├── ANLEITUNG.md                Bedienungsanleitung für Nutzer
├── DATENSCHUTZ.md              Datenschutz-Erklärung
├── PLAN.md                     Entwicklung in Etappen
└── CLAUDE.md                   Verbindliche Projektregeln
```

Der Code ist durchgehend deutsch benannt (`fotos_hinzufuegen`, `Bibliothek`, `Papierkorb`) – passend zur deutschsprachigen Oberfläche und Zielgruppe.

---

## Stand und Ausblick

**Version 0.1.0** – alle fünf Etappen aus [PLAN.md](PLAN.md) sind fertig: Grundgerüst und Hinzufügen, Kameradaten, Alben, Schlagwörter/Favoriten/Suche, Papierkorb/Einstellungen/Sicherung/Begrüßung, Installationsprogramm und Dokumentation.

Noch offen:
- Das Installationsprogramm ist nicht digital signiert; Windows SmartScreen warnt deshalb beim ersten Start („Weitere Informationen → Trotzdem ausführen“, siehe Anleitung).

Vorbereitet, aber noch nicht gebaut: „Heute vor X Jahren“, ähnliche Fotos finden.

### Verwendete Bausteine

Tauri 2 · Svelte 5 · TypeScript · Vite · MapLibre GL JS · rusqlite (SQLite) · image · jpeg-decoder · kamadak-exif · sha2 · rayon · walkdir · chrono · Lucide-Symbole · Schrift Atkinson Hyperlegible (SIL Open Font License)

### Datenquellen

- **Karte:** [Natural Earth](https://www.naturalearthdata.com/) (gemeinfrei) – Länder, Regionen, Küsten, Seen, Flüsse, große Straßen; aufbereitet mit `scripts/karte-vorbereiten.mjs` nach `public/karte/`. Dargestellt mit [MapLibre GL JS](https://maplibre.org/) (BSD-Lizenz), Beschriftung in der mitgelieferten Schrift. Keine Online-Karten, keine Kacheln aus dem Internet.
- **Detailkarten (optional, nicht im Programm):** Kartendaten © [OpenStreetMap](https://www.openstreetmap.org/copyright)-Mitwirkende, Lizenz [ODbL](https://opendatacommons.org/licenses/odbl/); Vektorkacheln aus der [Protomaps](https://protomaps.com/)-Basiskarte, für einzelne Gegenden ausgeschnitten mit `scripts/kartenpaket.mjs`. Die Fotothek zeigt den Hinweis „© OpenStreetMap-Mitwirkende“, sobald Detailkarten vorhanden sind.
- **Ortsnamen:** [GeoNames](https://www.geonames.org/), Lizenz [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) – aufbereitet mit `scripts/orte-vorbereiten.mjs` (Orte ab ca. 1.000 Einwohnern, deutsche Namen). Wird mit dem Programm ausgeliefert; die Fotothek lädt nichts nach.
