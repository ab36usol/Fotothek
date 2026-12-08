# Kartenpakete (Detailkarten) erzeugen und anbieten

Kartenpakete sind die Dateien für die **Detailkarten** der Fotothek. Mit ihnen zeigt die Karte in einer Gegend jede Straße mit Namen, dazu Ortsteile, Wald, Wasser und Bahnlinien. Häuser und Geschäfte sind nicht enthalten.

Die Fotothek selbst lädt **nie** etwas aus dem Internet. Die Pakete entstehen am Entwicklungsrechner mit einem kleinen Werkzeug. Danach werden sie weitergegeben, zum Beispiel als Download auf GitHub oder auf einem USB-Stick. In der Fotothek fügt man sie unter **Einstellungen → Detailkarten → Karte hinzufügen** hinzu.

## Vorhandene Pakete (Stand Dezember 2026)

Die Pakete liegen in `D:\Bilder\Fotothek\Fotothek Karten\`.

| Datei | Gegend | Größe | SHA-256-Prüfsumme |
|---|---|---|---|
| `Deutschland.pmtiles` | ganz Deutschland | 2,13 GB | `540f64826afcbda277068b2a9e778baab1e0aa1a67cbabdf4fae84a0f4515ddf` |
| `Österreich.pmtiles` | ganz Österreich | 494 MB | `42ab8ac678b4c8890112af95515f95c9531f6c703ea0fa11234df9a0849ebc7e` |
| `Norditalien.pmtiles` | Aostatal, Piemont, Ligurien, Lombardei, Trentino-Südtirol, Venetien, Friaul-Julisch Venetien, Emilia-Romagna | 603 MB | `68ea29b0872862f823d569319920b921f5c9d85d262e8e9e6fa5698d35d2666b` |
| `Toskana.pmtiles` | Toskana | 97 MB | `c0c52fc3fa83de313a6f162b2a337439f2af7a2cef4c2fc9f59cd65183cf4c3a` |
| `Kroatien.pmtiles` | ganz Kroatien | 194 MB | `65dc1a7fd126f9ef28ed7379bda29c729d60028334e78fb40ff516aac3f5e46d` |

Alle Pakete enthalten die Zoomstufen 5 bis 14. Die Fotothek vergrößert sie bis Zoomstufe 17, also bis auf Straßenebene.

## Ein Paket erzeugen

Dafür braucht man Node.js (wie für die Entwicklung) und die Grenzen der Gegenden aus Natural Earth im Ordner `rohdaten/naturalearth/` (siehe Kopf von `scripts/karte-vorbereiten.mjs`).

1. Eine aktuelle Quelle aussuchen. Unter `https://build.protomaps.com/` liegen tägliche Weltkarten im PMTiles-Format, zum Beispiel `…/20261206.pmtiles`. Ältere Tage werden dort nach einiger Zeit gelöscht. Deshalb immer einen aktuellen Tag nehmen.
2. Erzeugen:
   ```powershell
   node scripts/kartenpaket.mjs Deutschland --quelle https://build.protomaps.com/20261206.pmtiles --ziel "D:\Bilder\Fotothek\Fotothek Karten"
   ```
   Möglich sind `Deutschland`, `Süddeutschland` (Bayern und Baden-Württemberg), `Bayern`, `Österreich`, `Kroatien`, `Norditalien` und `Toskana`. Weitere Gegenden trägt man in `scripts/kartenpaket.mjs` bei `gegend()` ein, als Land oder als Regionen aus Natural Earth.

   **Kleinere Karte aus einer vorhandenen größeren, ohne Internet** (zum Beispiel fürs Handy): Als `--quelle` darf auch eine Kartendatei auf dem PC stehen. Dann schneidet das Werkzeug die Gegend daraus aus und übernimmt Stand und Quelle. Süddeutschland aus der Deutschland-Karte hat 0,70 GB und braucht etwa eine Minute:
   ```powershell
   node scripts/kartenpaket.mjs Süddeutschland --quelle "D:\Bilder\Fotothek\Fotothek Karten\Deutschland.pmtiles" --ziel "<Ordner>"
   ```
   Auch `--pruefen` geht mit einer Datei als Quelle.
   Das Werkzeug lädt nur die Kartenstücke der Gegend, bei Deutschland etwa 2,5 GB in rund 15 Minuten. Die fertige Datei entsteht erst ganz am Ende. Bis dahin heißt sie `….pmtiles.teil`.
3. Prüfen. Mit derselben Quelle vergleicht das Werkzeug alle Kartenstücke und eine Stichprobe mit dem Original:
   ```powershell
   node scripts/kartenpaket.mjs --pruefen "D:\Bilder\Fotothek\Fotothek Karten\Deutschland.pmtiles" --quelle https://build.protomaps.com/20261206.pmtiles
   ```
   Erwartet: „Alle … Kacheln vorhanden; Stichprobe 150 von 150 gleich der Quelle“.
4. Prüfsumme ausrechnen, für die Tabelle oben und die Download-Seite:
   ```powershell
   Get-FileHash "D:\Bilder\Fotothek\Fotothek Karten\Deutschland.pmtiles" -Algorithm SHA256
   ```

Ein neueres Paket derselben Gegend ersetzt in der Fotothek beim Hinzufügen automatisch das ältere.

## Auf GitHub zum Herunterladen anbieten

Die Pakete gehören **nicht** ins Git-Projekt, weil sie viel zu groß sind. Man bietet sie stattdessen als Dateien eines **Release** an. Dort darf jede Datei bis knapp 2 GB groß sein.

> **Deutschland ist knapp an dieser Grenze:** 2,13 GB sind 1,98 GiB, die Grenze liegt bei 2 GiB. Wird eine spätere Fassung zu groß, teilt man Deutschland in zwei Gegenden auf, zum Beispiel Nord und Süd.

So geht es auf der GitHub-Webseite des Projekts:

1. Rechts auf **Releases** klicken, dann auf **Draft a new release** („Neues Release entwerfen“).
2. Bei **Choose a tag** einen neuen Namen eintippen, zum Beispiel `karten-2026-12`, und **Create new tag** wählen.
3. Als **Titel** zum Beispiel „Detailkarten Dezember 2026“ eintragen.
4. In das große Textfeld die **Vorlage unten** kopieren.
5. Die `.pmtiles`-Dateien aus `D:\Bilder\Fotothek\Fotothek Karten\` in das Feld **Attach binaries** ziehen. Bei Deutschland dauert das Hochladen eine Weile, das Fenster muss so lange offen bleiben.
6. Den Haken **Set as a pre-release** setzen. So gilt dieses Release nicht als neue Programmversion.
7. **Publish release** klicken.

Wichtig:
- Damit Fremde ohne GitHub-Konto herunterladen können, muss das Projekt **öffentlich** sein. Bei einem privaten Projekt sehen die Downloads nur Sie selbst und eingeladene Personen.
- Die Kartendaten stehen unter der Lizenz **ODbL** von OpenStreetMap. Der Hinweis „© OpenStreetMap-Mitwirkende, Lizenz ODbL“ muss deshalb bei den Dateien stehen. In der Vorlage ist er schon drin.

### Vorlage für den Text des Release

```markdown
Detailkarten für die Fotothek – Stand Dezember 2026

Mit einer Detailkarte zeigt die Karte der Fotothek in dieser Gegend jede Straße mit Namen,
Ortsteile, Wälder, Seen und Bahnlinien. Laden Sie nur die Gegenden herunter, die Sie brauchen.

So fügen Sie eine Karte hinzu:
1. Datei herunterladen (Endung .pmtiles).
2. In der Fotothek: Einstellungen → Detailkarten → „Karte hinzufügen“ und die Datei auswählen –
   oder die Datei einfach ins Fenster der Fotothek ziehen.
Liegt die Datei auf derselben Festplatte wie Ihre Fotos, braucht sie keinen zusätzlichen Platz.
Danach können Sie die heruntergeladene Datei trotzdem behalten – sie wird nicht verändert.

| Datei | Größe | SHA-256 |
|---|---|---|
| Deutschland.pmtiles | 2,13 GB | 540f64826afcbda277068b2a9e778baab1e0aa1a67cbabdf4fae84a0f4515ddf |
| Österreich.pmtiles | 494 MB | 42ab8ac678b4c8890112af95515f95c9531f6c703ea0fa11234df9a0849ebc7e |
| Norditalien.pmtiles | 603 MB | 68ea29b0872862f823d569319920b921f5c9d85d262e8e9e6fa5698d35d2666b |
| Toskana.pmtiles | 97 MB | c0c52fc3fa83de313a6f162b2a337439f2af7a2cef4c2fc9f59cd65183cf4c3a |
| Kroatien.pmtiles | 194 MB | 65dc1a7fd126f9ef28ed7379bda29c729d60028334e78fb40ff516aac3f5e46d |

Norditalien = Aostatal, Piemont, Ligurien, Lombardei, Trentino-Südtirol, Venetien,
Friaul-Julisch Venetien und Emilia-Romagna.

Kartendaten © OpenStreetMap-Mitwirkende, Lizenz ODbL (https://www.openstreetmap.org/copyright).
Kartenstücke aus der Protomaps-Basiskarte, für die Fotothek zugeschnitten (ohne Häuser und Geschäfte).
```

## Neuer Stand

Etwa einmal im Jahr lohnt es sich, die Pakete neu zu erzeugen, weil sich Straßen ändern. Dafür wiederholt man die Schritte oben mit einer aktuellen Quelle, legt ein neues Release an (`karten-2027-12` …) und trägt die neuen Prüfsummen ein. Wer die neue Datei hinzufügt, bei dem ersetzt die Fotothek die alte Fassung automatisch.
