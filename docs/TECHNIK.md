# Fotothek – Technik im Detail

Dieses Dokument ist für Entwicklerinnen und Entwickler. Die einfache Übersicht steht in der [README](../README.md), die Bedienung in der [ANLEITUNG](../ANLEITUNG.md).

## Inhalt

- [Architektur](#architektur)
- [Wie die Fotothek speichert](#wie-die-fotothek-speichert)
- [Abläufe im Detail](#abläufe-im-detail)
- [Handy-App (Android)](#handy-app-android)
- [Datenschutz technisch abgesichert](#datenschutz-technisch-abgesichert)
- [Tests](#tests)
- [Selbst bauen](#selbst-bauen)
- [Projektaufbau](#projektaufbau)
- [Datenquellen und Bausteine](#datenquellen-und-bausteine)

---

## Architektur

Fotothek ist eine [Tauri 2](https://tauri.app)-Anwendung. Die Programmlogik ist in **Rust** geschrieben, die Oberfläche in **Svelte 5 + TypeScript**. Angezeigt wird sie von WebView2, das in Windows bereits enthalten ist. Derselbe Kern und dieselbe Oberfläche laufen auch als **Handy-App für Android** (System-WebView); die Unterschiede stehen unter [Handy-App (Android)](#handy-app-android).

```mermaid
flowchart LR
    subgraph Oberfläche["Oberfläche (Svelte 5 + TypeScript, WebView2)"]
        direction TB
        K["Komponenten<br/>FotoRaster, Grossansicht, Diashow,<br/>Karte (MapLibre), Bearbeiten, Dialoge …"]
        Z["zustand.svelte.ts<br/>zentraler Zustand (Runes)"]
        A["api.ts<br/>typisierte Befehle & Ereignisse"]
        T["texte.ts<br/>alle Texte"]
        K --> Z --> A
        K --> T
    end

    subgraph Kern["Kern (Rust)"]
        direction TB
        L["lib.rs<br/>rund 80 Befehle, Zustand, Sperre,<br/>Protokoll foto://"]
        H["hinzufuegen.rs · ordner.rs<br/>speicherkarte.rs"]
        B["bibliothek.rs<br/>alben · schlagwoerter · suche<br/>papierkorb · kalender · reisen"]
        V["vorschau.rs<br/>Hintergrund-Dienst (rayon)"]
        M["bildinfo.rs · metadaten.rs<br/>heif.rs · wic.rs · video.rs"]
        O["orte.rs<br/>GPS → Ort, Region, Land"]
        S["sicherung.rs · umzug.rs<br/>weitergeben.rs · speicher.rs"]
        L --> H & B & S
        B --> O
        H --> M
        H --> B
        V --> M
    end

    A -- "invoke (IPC)" --> L
    L -. "Ereignisse: Fortschritt" .-> A
    K -- "&lt;img src='foto://…'&gt;" --> P["Protokoll foto://<br/>v- Vorschau · o- großes Bild<br/>f- Video · k- Kartenkacheln"]
    P --> B

    B --> DB[("fotothek.db<br/>SQLite, WAL")]
    H --> FS[["library/JJJJ/MM/<br/>&lt;sha256&gt;.jpg"]]
    V --> VS[["vorschau/"]]
```

### Kern (Rust, `src-tauri/src/`)

| Modul | Aufgabe |
|---|---|
| `lib.rs` | Einstieg: rund 80 Tauri-Befehle, Programmzustand, gemeinsame Sperre, eigenes Protokoll `foto://`, Speicherort-Einstellung |
| `bibliothek.rs` | Die Bibliothek: Ordnerstruktur, Datenbankzugriffe, Abfragen für Raster und Großansicht |
| `db/` | Öffnen der SQLite-Datenbank (WAL, Fremdschlüssel) und **Migrationen** (`PRAGMA user_version`, SQL-Dateien in `db/migrationen/`, nur anhängen) |
| `hinzufuegen.rs`, `ordner.rs` | Dateien einsammeln, Format erkennen, SHA-256, Verknüpfen oder Kopieren, absturzsicher ablegen, eintragen; Ordner → Album-Baum |
| `speicherkarte.rs` | Laufwerke mit `DCIM` erkennen (beim Start und beim Einstecken), nur lesen |
| `bildinfo.rs` | Format am Inhalt erkennen (nicht an der Endung), Maße, Ausrichtung, Aufnahmedatum |
| `metadaten.rs` | Alle Kameradaten aus EXIF und XMP, deutsche Feldnamen und Werte |
| `heif.rs`, `wic.rs` | iPhone-Fotos (HEIC): Aufbau der Datei lesen, Entschlüsseln über Windows Imaging Component |
| `video.rs` | MOV/MP4: Eckdaten selbst aus den Atomen lesen (Länge, Datum, Ort, Gerät, Drehung), Standbild über Media Foundation, Ort beim Weitergeben entfernen |
| `vorschau.rs` | Hintergrund-Dienst für Vorschaubilder und große Bilder; ein gemeinsames, absturzsicheres JPEG-Speichern |
| `bearbeitung.rs` | Bearbeiten ohne Originalverlust: Drehen, Gerade richten, Zuschneiden, Farbmatrix (gleich in `src/lib/bearbeitung.ts`) |
| `alben.rs`, `schlagwoerter.rs`, `suche.rs`, `sortierung.rs` | Alben und Unteralben, Schlagwort-Baum, Suchfeld, Filter, Sortierungen |
| `kalender.rs`, `erinnerungen.rs`, `reisen.rs` | Fotos je Tag, „Heute vor X Jahren“, Jahresrückblick, Reisen erkennen |
| `orte.rs`, `von_hand.rs` | Ort aus GPS ohne Internet (mitgeliefertes Verzeichnis mit rund 160.000 Orten); Datum und Ort von Hand |
| `kartenpakete.rs` | Detailkarten: PMTiles-Dateien direkt lesen (Kopf, Verzeichnisse, Kacheln) |
| `papierkorb.rs` | In den Papierkorb, zurückholen, leeren |
| `uebertragen.rs` | Angaben (Alben, Herzen, Schlagwörter, Beschreibung, Datum/Ort von Hand, Bearbeitung) als `.fotothek`-Datei weitergeben und zusammenführen |
| `an_ort.rs` | Handy: Fotos „an Ort und Stelle“ – gewählte Ordner abgleichen, nur lesen; Ordner-Alben, die mitwachsen |
| `handy.rs`, `handy_bilder.rs`, `app_symbol.rs` | Handy: Brücke zu den Kotlin-Teilen (Erlaubnis, Ordner, Teilen, Drucken, Dateiauswahl, Vollbild, HEIC/Video-Standbild über Android, App-Symbol) |
| `sicherung.rs`, `umzug.rs`, `weitergeben.rs` | Sicherung auf externe Laufwerke, Umzug der Bibliothek, Kopien zum Weitergeben |
| `speicher.rs` | Speicherplatz-Übersicht: Dateien zählen, Verknüpfungen erkennen, Datenbank je Bereich (`dbstat`), freier Platz |
| `fehler.rs` | Ein Fehlertyp für alles. An die Oberfläche geht nur eine **Kennung** (z. B. `platte_voll`), die dort in einen freundlichen Text übersetzt wird |
| `protokoll.rs` | Lokales Protokoll (höchstens 2 MB), verlässt nie den Computer |

### Oberfläche (Svelte 5, `src/`)

- **[`zustand.svelte.ts`](../src/lib/zustand.svelte.ts)** hält den gesamten Zustand mit Svelte-5-Runes: aktuelle Ansicht, Auswahl, Dialoge, Meldungen mit „Rückgängig“.
- **[`api.ts`](../src/lib/api.ts)** ist die einzige Stelle, die mit Rust spricht: typisierte Wrapper um `invoke` und Ereignisse.
- **[`FotoRaster.svelte`](../src/components/FotoRaster.svelte)** ist virtualisiert: Es werden nur die sichtbaren Zeilen gezeichnet. Gemessen: 20.000 Fotos in 85 s hinzugefügt, Raster ruckelfrei.
- **Ziehen** von Fotos und Alben läuft über Zeiger-Ereignisse statt HTML-Drag-&-Drop. So funktioniert es mit Maus und Finger gleich, und das Fenster nimmt weiter Dateien vom Computer an.
- **Bilder kommen nie über Dateipfade** in die Oberfläche, sondern über das eigene Protokoll `foto://` (`v-<id>` Vorschau, `o-<id>` großes Bild, `f-<id>` Video mit HTTP-Range, `k/<paket>/<z>/<x>/<y>` Kartenkacheln). Die Oberfläche kennt keine Pfade und kann keine beliebigen Dateien lesen.
- **Großansicht und Diashow** zeichnen das Foto direkt in Zielgröße, auf ganze Bildschirmpunkte gerundet ([`bildlage.ts`](../src/lib/bildlage.ts)). Ein per CSS gestrecktes Bild zeigte in WebView2 feine Querstreifen zwischen den Zeichenkacheln.
- **Karte:** [`Karte.svelte`](../src/components/Karte.svelte) zeigt mit MapLibre GL JS eine Übersichtskarte aus mitgelieferten GeoJSON-Dateien (`public/karte/`). Die Beschriftung nutzt die mitgelieferte Schrift (MapLibre `font-faces`, kein Glyphen-Server). Die Bündel rechnet [`kartengruppen.ts`](../src/lib/kartengruppen.ts): Zoomstufe → Ebene (Land/Region/Ort/einzeln), danach werden Bündel, die näher als 76 px liegen, über ein Raster zusammengefasst. Die Bündel sind echte Knöpfe (Tab, Enter).
- **Detailkarten** sind PMTiles-Dateien (Version 3, Protomaps-Schema) im Ordner `<Bibliothek>\Fotothek Karten\`. Ab Zoom 7 zeichnet die Karte ihre Ebenen über die Übersichtskarte. Erzeugt werden sie am Entwicklungsrechner mit `scripts/kartenpaket.mjs` – nur dieses Werkzeug lädt etwas herunter. Siehe [KARTENPAKETE.md](KARTENPAKETE.md).
- **Gemeinsame Bausteine:** `Knopf` (immer Symbol und Text), `Wahlen` (große Auswahlknöpfe), `Balken` (Fortschritt), `Kuchen` (Ring-Diagramm mit Liste), `BaumWahl` (Schlagwörter und Alben als Baum).

### Berechtigungen

Die Oberfläche darf nur das Nötigste ([capabilities/standard.json](../src-tauri/capabilities/standard.json)): Ereignisse empfangen, die Dateiauswahl und „Speichern unter“ öffnen. Alles andere geht über die eigenen, eng gefassten Befehle des Kerns.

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
├── vorschau\
│   └── 3f\3f9a…c21e.jpg            ← Vorschaubilder, jederzeit neu erzeugbar
└── Fotothek Karten\                ← optionale Detailkarten (.pmtiles)
```

- **Ablage nach Aufnahmedatum** (aus EXIF, sonst Änderungsdatum der Datei). Der Dateiname ist die SHA-256-Prüfsumme des Inhalts. Dadurch sind **Duplikate ausgeschlossen**: Dasselbe Foto unter anderem Namen wird erkannt und nicht erneut gespeichert.
- **Verknüpfen statt Kopieren:** Liegt das Original auf derselben Festplatte, legt die Fotothek nur einen *Hardlink* an. Das Foto braucht dann keinen zusätzlichen Platz, und auch das Löschen des Originals schadet der Fotothek nicht. Auf anderen Laufwerken (USB-Stick, Speicherkarte) entsteht eine echte, nachgeprüfte Kopie.
  *Bekannter, bewusst akzeptierter Nachteil:* Bearbeitet ein anderes Programm das Original direkt, ändert sich das Foto in der Fotothek mit.
- **Alben, Schlagwörter, Favoriten sind nur Verweise** in der Datenbank. Ein Foto kann in beliebig vielen Alben sein; aus einem Album entfernen löscht nie ein Foto.
- **Papierkorb = Vermerk** (`im_papierkorb_seit`), kein Verschieben. Erst „Papierkorb leeren“ entfernt den Eintrag der Bibliothek. Bei einer Verknüpfung bleibt das Original erhalten.
- **Bearbeiten ohne Originalverlust:** Gespeichert werden nur die Einstellungen (`foto_bearbeitung`). Vorschau und großes Bild werden daraus berechnet.
- Die Bibliothek ist **in sich vollständig**: Ordner kopieren genügt, um sie mitzunehmen. Programmeinstellungen (Speicherort) liegen getrennt unter `%APPDATA%\de.fotothek.app`.

### Datenbank

SQLite über `rusqlite` (mit eingebauter SQLite, Feature `bundled`), WAL-Modus, `foreign_keys = ON`, Transaktionen bei jedem Schreiben. Das Schema entsteht ausschließlich durch Migrationen. Bestehende werden nie geändert, neue nur angehängt:

| Migration | Inhalt |
|---|---|
| `0001_start` | Fotos, Alben, Album-Fotos (mit Position), Schlagwörter, Einstellungen |
| `0002_kameradaten` | Alle Kameradaten je Foto (EXIF, GPS, XMP) samt Lese-Version zum späteren Nachlesen |
| `0003_alben` | Album-Löschen nur vorgemerkt (für „Rückgängig“) |
| `0004_album_sortierung` | Sortierung pro Album (die eigene Reihenfolge bleibt immer erhalten) |
| `0005_unteralben` | Unteralben (`eltern_id`), beliebig tief |
| `0006_schlagwoerter` | Automatische Schlagwörter aus XMP, abgewählte kommen nicht wieder |
| `0007_schlagwort_baum` | Ober- und Unter-Schlagwörter (`eltern_id`) |
| `0008_orte` | Ort je Foto (Ort, Region, Land; jederzeit neu berechenbar) |
| `0009_von_hand` | Datum und Ort von Hand, ursprüngliches Datum wiederherstellbar |
| `0010_bearbeitung` | Bearbeitungen ohne Originalverlust |
| `0011_beschreibung_winkel` | Eigene Beschreibung je Foto, „Gerade richten“ |
| `0012_videos` | Länge von Videos (`fotos.dauer_ms`) |

Öffnet ein älteres Programm eine Bibliothek mit neuerer Version, lehnt es freundlich ab, statt etwas kaputt zu machen.

---

## Abläufe im Detail

### Fotos hinzufügen

```mermaid
flowchart TD
    A["Dateien / Ordner / Hineinziehen / Speicherkarte"] --> B["Einsammeln<br/>(rekursiv, Bibliothek selbst ausgenommen)"]
    B --> C{"Format am Inhalt<br/>erkannt?"}
    C -- nein --> X1["„nicht unterstützt“"]
    C -- ja --> D["SHA-256 berechnen"]
    D --> E{"schon in der<br/>Fotothek?"}
    E -- ja --> X2["„war schon vorhanden“<br/>(holt es ggf. aus dem Papierkorb)"]
    E -- nein --> F["Datum, Ausrichtung, Maße,<br/>Kameradaten, Ort lesen"]
    F --> G{"gleiche<br/>Festplatte?"}
    G -- ja --> H1["Hardlink in library/.unfertig/"]
    G -- nein --> H2["Kopie in library/.unfertig/<br/>+ fsync + erneut prüfen"]
    H1 & H2 --> I["atomar umbenennen nach<br/>library/JJJJ/MM/&lt;sha256&gt;.&lt;endung&gt;"]
    I --> J["Datenbank-Eintrag<br/>in einer Transaktion"]
    J --> K["Vorschau-Dienst wecken"]
```

Bricht der Vorgang irgendwo ab, bleibt höchstens eine unfertige Datei in `.unfertig` (wird beim Start gelöscht) oder eine fertige Datei ohne Eintrag (wird beim nächsten Hinzufügen desselben Fotos wiederverwendet). Temporäre Dateien werden nie überschrieben, sondern immer mit `create_new` neu angelegt. Sie könnten sonst eine Verknüpfung zu einem Original sein.

### Vorschaubilder

Ein eigener Hintergrund-Dienst schläft, bis er geweckt wird. Dann erzeugt er fehlende Vorschaubilder paketweise parallel (`rayon`, ein Kern bleibt für die Oberfläche frei). JPEGs werden schon beim Dekodieren verkleinert (DCT-Skalierung). EXIF-Ausrichtung wird angewendet, Transparenz auf Weiß gelegt. Die Oberfläche zeigt „Fotos werden vorbereitet … 120 von 800“.

### iPhone-Fotos und Videos

- **HEIC:** `heif.rs` liest den Aufbau der Datei (Größe, Drehung). Entschlüsselt wird über Windows (WIC) mit den Store-Erweiterungen „HEIF-Bilderweiterungen“ und „HEVC-Videoerweiterungen“, ohne zusätzliche Bibliothek.
- **Videos:** `video.rs` liest die Eckdaten selbst aus den QuickTime/MP4-Atomen (`mvhd`, `tkhd`, `meta`/`keys`/`ilst`, `udta`). Das Standbild kommt über Media Foundation. Vorher wird geprüft, ob die Bildspur vollständig ist, denn bei unvollständigen Dateien stürzt Media Foundation ab. Abgespielt wird über `foto://f-<id>` mit HTTP-Range in 4-MiB-Stücken, damit Spulen funktioniert.

### Sicherung

- Ziel ist `<Laufwerk>\Fotothek-Sicherung\` mit **demselben Aufbau wie eine Bibliothek**. Die Sicherung lässt sich also direkt in der Fotothek öffnen.
- Kopiert werden nur neue oder geänderte Fotos. Jede Kopie wird nach dem Schreiben erneut gelesen und mit ihrer SHA-256 verglichen; beschädigte Kopien werden erneuert.
- Die Datenbank wird per `VACUUM INTO` als konsistenter Schnappschuss geschrieben und **erst ganz am Ende** eingesetzt. Bricht die Sicherung ab (Stick gezogen, Platte voll), bleibt die vorige Sicherung brauchbar.

### Speicherort ändern (Umzug)

Ordner wählen → **leer**: Umzug dorthin · **nicht leer**: Unterordner `Fotothek` · **enthält schon eine Fotothek oder Sicherung**: diese öffnen. Beim Umzug gelten dieselben Regeln wie beim Hinzufügen (Verknüpfung oder geprüfte Kopie). Der alte Ordner bleibt unverändert; schlägt etwas fehl, wird der neue Ordner wieder aufgeräumt.

### Angaben zwischen Geräten übertragen

`uebertragen.rs` schreibt eine `.fotothek`-Datei (JSON mit Formatversion): je Foto der SHA-256 und seine Angaben, dazu Alben (Weg aus Namen, eigene Reihenfolge, Titelbild als SHA-256) und den Schlagwort-Baum. Keine Pfade, keine Fotos, nichts aus dem Papierkorb.

Beim Übernehmen werden Fotos am SHA-256 erkannt. Zusammengeführt wird, nie blind überschrieben: Alben mit gleichem Namen am gleichen Platz werden zusammengelegt, Herzen und Schlagwörter addiert. Bei Beschreibung, Datum/Ort von Hand und Bearbeitung gewinnt die jüngere Änderung (`beschreibung_am`, `datum_am` seit Migration 14, `gesetzt_am`, `geaendert_am`). Die Vorschau führt dieselbe Zusammenführung in einer Transaktion aus und rollt sie zurück – sie zeigt also genau, was passieren würde. Für „Rückgängig“ merkt sich der Kern den Stand vorher. Zweimal dieselbe Datei ändert beim zweiten Mal nichts.

### Gemeinsame Sperre

Hinzufügen, Sicherung, Umzug und Papierkorb-Leeren laufen nie gleichzeitig. Ein gemeinsamer Mutex im Kern stellt das sicher; die Oberfläche sperrt die passenden Knöpfe und zeigt, was gerade läuft.

---

## Handy-App (Android)

Die Handy-App ist dieselbe Tauri-Anwendung (Zweig `android`, Projekt in `src-tauri/gen/android/`). Unterschiede zum PC:

- **Fotos an Ort und Stelle:** Die Fotothek kopiert auf dem Handy nichts. Sie liest die gewählten Ordner (Kamera, WhatsApp …) und trägt die Fotos mit absolutem Pfad ein (`fundstellen`, Migration 13). Die Dateien werden nie verändert, verschoben oder gelöscht; „Papierkorb leeren“ blendet sie nur dauerhaft aus (`ausgeblendet`). Die Bibliothek (Datenbank, Vorschaubilder, Detailkarten) liegt im App-Ordner `Android/data/de.fotothek.app/files/Pictures/Fotothek`.
- **Kotlin-Teile** (`gen/android/app/src/main/java/de/fotothek/app/`): `FotosPlugin.kt` (Erlaubnis, Ordner über MediaStore, Teilen über FileProvider, Drucken über den Druckdienst, Dateiauswahl und „Speichern unter“, Vollbild), `BilderPlugin.kt` (HEIC über BitmapFactory, Video-Standbild über MediaMetadataRetriever), `SymbolPlugin.kt` (App-Symbol über `activity-alias`).
- **Oberfläche:** dieselben Svelte-Komponenten; `zustand.handy` schaltet auf Gesten (Wischen, zwei Finger, Doppeltippen) und knopfarme Ansichten um.
- **Erlaubnisse:** nur Fotos/Videos lesen und Aufnahmeort (`ACCESS_MEDIA_LOCATION`). Keine Internet-Erlaubnis in der fertigen App; WebView mit ausgeschaltetem Safe Browsing und ohne Nutzungsstatistik; `allowBackup="false"` (keine automatische Sicherung bei Google), `hasFragileUserData` (Android bietet beim Deinstallieren an, die Daten zu behalten). Die Entwickler-Fassung darf für `tauri dev` ins Netz – geprüft wird deshalb das Manifest der fertigen App (Prüfung I).
- **Unterschrift:** eigener Schlüssel, der nie im Git liegt (`%USERPROFILE%\.fotothek-schluessel\`, siehe `app/build.gradle.kts`). Er unterschreibt fertige und Entwickler-Fassung, damit sich beide gegenseitig ersetzen können. Fehlt er (z. B. auf GitHub), wird mit dem üblichen Entwickler-Schlüssel gebaut.

---

## Datenschutz technisch abgesichert

Ein Prüfskript ([scripts/datenschutz-pruefung.mjs](../scripts/datenschutz-pruefung.mjs), `npm run pruefen:datenschutz`) läuft vor jedem Commit und **automatisch bei jedem Bau des Installationsprogramms** (`beforeBuildCommand`). Ist es nicht grün, wird nichts gebaut.

| Prüfung | Was geprüft wird |
|---|---|
| **A** | `cargo tree` für Windows: keine Netzwerk-Crates (`reqwest`, `ureq`, `hyper`-Client, `curl`, `sentry` …) |
| **B** | Rust-Quelltext: kein Netzwerk-Code (`TcpStream`, `UdpSocket` …) |
| **C** | Content-Security-Policy streng (nur `'self'`, `foto:`, `ipc:`), kein Updater |
| **D** | Tauri-Berechtigungen: nur die vier nötigen |
| **E** | npm-Pakete: keine Netzwerk- oder Analyse-Bibliotheken |
| **F** | Frontend-Quelltext: keine externen Adressen |
| **G** | Fertig gebaute Oberfläche (`dist/`): keine externen Adressen |
| **H** | Installationsprogramm: ohne Adminrechte, keine Download-Erweiterungen, Prüfung im Bau verankert |
| **I** | Handy-App: keine Netzwerk- oder Schreib-Erlaubnis in den Manifesten und im fertig zusammengesetzten Manifest, Safe Browsing und WebView-Statistik aus, keine Cloud-Sicherung (`allowBackup`), keine weiteren Netzwerk-Crates für `aarch64-linux-android` |

[DATENSCHUTZ.md](../DATENSCHUTZ.md) beschreibt Schritt für Schritt, wie man der Fotothek per Windows-Firewall jeden Netzwerkzugang sperrt. Sie funktioniert danach unverändert.

---

## Tests

**188 automatische Tests** (`cd src-tauri && cargo test`). Die Testbilder und -videos (JPG mit und ohne EXIF, PNG, WebP, GIF, MOV, absichtlich kaputte Dateien, winzige Kartenpakete) werden in den Tests selbst erzeugt. Es liegen keine Fremdfotos im Repository.

| Testdatei | Schwerpunkt |
|---|---|
| `hinzufuegen.rs` | Ablagepfad, Duplikate, Original bleibt unverändert, falsche Dateiendungen, Verknüpfung vs. Kopie, Absturz-Simulation |
| `kameradaten.rs` | EXIF, GPS, XMP, deutsche Feldnamen, Histogramm |
| `vorschau.rs` | Verkleinern, EXIF-Ausrichtung, alle Formate, kaputte Bilder ohne Absturz, Hintergrund-Dienst |
| `videos.rs` | Erkennen, Ablage, Datum/Ort/Länge, Duplikate, Live-Foto-Filme werden ausgelassen |
| `alben.rs`, `ordner.rs` | Alben, Unteralben, Reihenfolge, Titelbild, Ordner als Alben |
| `suche.rs`, `schlagwort_baum.rs` | Suchfeld, Filter mit/ohne Schlagwörter und Alben, Sortierungen, Ober-/Unter-Schlagwörter |
| `kalender.rs`, `erinnerungen.rs`, `reisen.rs` | Fotos je Tag, „Heute vor X Jahren“, Jahresrückblick, Reisen erkennen |
| `orte.rs`, `von_hand.rs` | Ort aus Koordinaten, Neuberechnung, Datum und Ort von Hand mit „Rückgängig“ |
| `bearbeitung.rs`, `weitergeben.rs` | Bearbeiten ohne Originalverlust, Kopien verkleinert, Ort nur auf Wunsch |
| `papierkorb.rs` | Papierkorb, Zurückholen, Leeren lässt Originale stehen |
| `sicherung.rs`, `umzug.rs` | Vollständig und wieder öffenbar, nur Neues, beschädigte Kopie wird erneuert; Umzug mit Verknüpfung und Kopie |
| `kartenpakete.rs` | PMTiles lesen (selbst gebaute Mini-Dateien) |
| `speicher.rs` | Summen stimmen, Jahre und Herkunft, geteilter Platz, Datenbank-Bereiche |
| `an_ort.rs` | Handy: Fotos an Ort und Stelle, Wiederfinden nach Umbenennen, Ausblenden, Ordner-Alben wachsen mit |
| `uebertragen.rs` | Angaben PC → Handy mit Unteralben, Reihenfolge, Schlagwort-Baum; Konflikte (jüngere gewinnt); doppeltes Einlesen; Rückgängig; kaputte, fremde und neuere Dateien |

Dazu kommen `npm run check` (Svelte- und TypeScript-Prüfung), `cargo clippy` und die Datenschutz-Prüfung. Die Prüfungen laufen lokal vor jedem Commit und auf GitHub nach jedem Push ([.github/workflows/pruefung.yml](../.github/workflows/pruefung.yml), Windows-Rechner; die Handy-App auf einem Linux-Rechner):

```mermaid
flowchart LR
    P["Push / Pull-Anfrage"] --> A["svelte-check"] --> B["Oberfläche bauen"] --> C["Datenschutz-Prüfung"] --> D["cargo clippy<br/>-D warnings"] --> E["cargo test"]
    E -->|"nicht bei Pull-Anfragen"| F["Installationsprogramm bauen<br/>(zum Herunterladen angehängt)"]
    P --> G["Linux: cargo clippy fürs Handy"] --> H["Handy-App bauen"] --> I["Manifest der fertigen App<br/>+ Datenschutz-Prüfung"]
```

Die Zeitzone des Prüfrechners wird auf Deutschland gestellt, weil Kalender und „Heute vor X Jahren“ mit Kalendertagen rechnen.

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

**Handy-App (Android):** zusätzlich JDK 17, Android-SDK mit NDK, Rust-Ziel `aarch64-linux-android`; Umgebungsvariablen `JAVA_HOME`, `ANDROID_HOME`, `NDK_HOME`.

```powershell
npx tauri android build --target aarch64 --apk           # fertige App (mit eigenem Schlüssel unterschrieben)
# → src-tauri\gen\android\app\build\outputs\apk\universal\release\app-universal-release.apk
npx tauri android build --debug --target aarch64 --apk   # Entwickler-Fassung (WebView-Entwicklerwerkzeuge an)
adb install -r <apk>                                      # aufs angeschlossene Handy
```

Das Installationsprogramm (NSIS) installiert **ohne Administratorrechte** nach `%LOCALAPPDATA%\Fotothek`, legt Startmenü-Eintrag und Desktop-Verknüpfung an und spricht verständliches Deutsch ([German.nsh](../src-tauri/windows/German.nsh)). Die Deinstallation lässt den Fotos-Ordner immer unangetastet.

---

## Projektaufbau

```
├── src/                        Oberfläche (Svelte 5 + TypeScript)
│   ├── App.svelte              Rahmen: Seitenleiste, Kopf, Ansichten, Tastatur
│   ├── components/             FotoRaster, Grossansicht, Diashow, Karte, Kalender, Dialoge …
│   └── lib/                    zustand, api, texte, aussehen, bearbeitung, bildlage, kartengruppen …
├── src-tauri/                  Kern (Rust)
│   ├── src/                    Module (siehe Architektur)
│   │   └── db/migrationen/     SQL-Migrationen 0001 … 0014
│   ├── daten/orte.tsv          Ortsverzeichnis (GeoNames, deutsche Namen)
│   ├── tests/                  Integrationstests
│   ├── examples/               Erzeuger für Beispiel- und Testbibliotheken
│   ├── capabilities/           Tauri-Berechtigungen
│   ├── gen/android/            Handy-App: Gradle-Projekt, Manifest, Kotlin-Teile, Symbole
│   ├── windows/German.nsh      Texte des Installationsprogramms
│   └── tauri.conf.json         Fenster, CSP, Installationsprogramm
├── public/karte/               Übersichtskarte (Natural Earth, GeoJSON)
├── scripts/                    datenschutz-pruefung, orte-vorbereiten, karte-vorbereiten, kartenpaket
├── docs/                       Technik, Kartenpakete, Bildschirmfotos
├── ANLEITUNG.md                Bedienungsanleitung für Nutzer
├── DATENSCHUTZ.md              Datenschutz-Erklärung
├── PLAN.md                     Entwicklung in Etappen
└── CLAUDE.md                   Verbindliche Projektregeln (auch für die KI)
```

Der Code ist durchgehend deutsch benannt (`fotos_hinzufuegen`, `Bibliothek`, `Papierkorb`) – passend zur deutschsprachigen Oberfläche und Zielgruppe.

---

## Datenquellen und Bausteine

**Bausteine:** Tauri 2 · Svelte 5 · TypeScript · Vite · MapLibre GL JS · rusqlite (SQLite) · image · jpeg-decoder · kamadak-exif · sha2 · rayon · walkdir · chrono · windows-rs (WIC, Media Foundation) · libc (Android) · Lucide-Symbole · Schrift Atkinson Hyperlegible (SIL Open Font License)

- **Karte:** [Natural Earth](https://www.naturalearthdata.com/) (gemeinfrei) – Länder, Regionen, Küsten, Seen, Flüsse, große Straßen; aufbereitet mit `scripts/karte-vorbereiten.mjs`. Dargestellt mit [MapLibre GL JS](https://maplibre.org/) (BSD-Lizenz).
- **Detailkarten (optional, nicht im Programm):** Kartendaten © [OpenStreetMap](https://www.openstreetmap.org/copyright)-Mitwirkende, Lizenz [ODbL](https://opendatacommons.org/licenses/odbl/); Vektorkacheln aus der [Protomaps](https://protomaps.com/)-Basiskarte, ausgeschnitten mit `scripts/kartenpaket.mjs`.
- **Ortsnamen:** [GeoNames](https://www.geonames.org/), Lizenz [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) – aufbereitet mit `scripts/orte-vorbereiten.mjs` (Orte ab ca. 1.000 Einwohnern, deutsche Namen).
