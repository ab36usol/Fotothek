# Datenschutz in der Fotothek

## Kurz gesagt

- **Die Fotothek verbindet sich nie mit dem Internet.** Sie sendet nichts, sie lädt nichts herunter, sie sucht nicht nach Updates.
- **Ihre Fotos bleiben auf Ihrem Computer.** Niemand außer Ihnen sieht sie – auch nicht die Hersteller der Fotothek.
- **Keine Werbung, keine Statistiken, keine Konten, keine Cloud.**
- **Ihre Originale werden nie verändert, verschoben oder gelöscht.**
- Das gilt genauso für die **Handy-App**: Sie hat nicht einmal die Erlaubnis, ins Internet zu gehen (siehe [Auf dem Handy](#auf-dem-handy-android)).

---

## Was die Fotothek auf Ihrem Computer speichert

| Was | Wo | Wozu |
|---|---|---|
| Ihre Fotos, Alben, Schlagwörter, Herzen | im Ordner **Bilder\Fotothek** (oder dem Ort, den Sie in den Einstellungen gewählt haben) | das ist Ihre Fotothek |
| Kleine Vorschaubilder | im selben Ordner, Unterordner „vorschau“ | damit die Übersicht schnell erscheint; können jederzeit neu erzeugt werden |
| Wo Ihre Fotothek liegt | `%APPDATA%\de.fotothek.app\einstellungen.json` | damit die Fotothek ihren Ordner wiederfindet |
| Schriftgröße, Farben, „Begrüßung gesehen“ | `%LOCALAPPDATA%\de.fotothek.app\EBWebView` | Ihre Einstellungen für die Anzeige |
| Protokoll | `%LOCALAPPDATA%\de.fotothek.app\logs\protokoll.txt` | technische Notizen für den Fall, dass etwas nicht klappt (z. B. „Foto konnte nicht gelesen werden“); höchstens 2 MB, ältere Einträge werden ersetzt |
| Das Programm selbst | `%LOCALAPPDATA%\Fotothek\` | |

Das Protokoll verlässt Ihren Computer nie. Es wird nirgendwohin geschickt – auch nicht bei einem Absturz.

**Tipp:** Sie können `%APPDATA%` oder `%LOCALAPPDATA%` oben in die Adresszeile des Windows-Explorers eingeben, um diese Ordner zu öffnen.

## Was beim Hinzufügen von Fotos passiert

- Die Fotothek liest Ihre Fotos und legt sie in ihren eigenen Ordner.
  - **Liegt das Foto auf derselben Festplatte**, legt sie nur eine Verknüpfung an. Das Foto braucht dann keinen doppelten Platz.
  - **Liegt es auf einem USB-Stick oder einer anderen Festplatte**, macht sie eine Kopie.
- Das Original bleibt immer genau so, wie es war.
- Aus den Fotos werden Aufnahmedatum und Kameradaten gelesen (zum Beispiel Kamera, Brennweite und, falls gespeichert, der Aufnahmeort). Diese Angaben bleiben in Ihrer Fotothek. Es wird **keine Online-Karte** geladen und kein Ort im Internet nachgeschlagen.

## Was beim Entfernen passiert

- **Aus einem Album entfernen** löscht nie ein Foto.
- **In den Papierkorb legen** blendet ein Foto nur aus. Sie können es jederzeit zurückholen.
- **Papierkorb leeren** entfernt das Foto aus der Fotothek. Ihr Original (z. B. im Bilder-Ordner oder auf dem USB-Stick) bleibt erhalten.

## Beim Entfernen der Fotothek (Deinstallieren)

Ihre Fotos und Ihr Fotothek-Ordner bleiben **immer** erhalten. Das Deinstallationsprogramm fragt, ob auch die Einstellungen gelöscht werden sollen. Wenn Sie zustimmen, werden nur die beiden Ordner `de.fotothek.app` gelöscht (siehe Tabelle oben). Ihre Fotos werden dabei nicht angetastet.

---

## Angaben an ein anderes Gerät weitergeben

Mit **Einstellungen → Mit anderem Gerät abgleichen** entsteht eine kleine Datei (Endung `.fotothek`). Sie enthält Ihre Alben (Namen und welche Fotos darin sind), Herzen, Schlagwörter, Beschreibungen, von Hand geänderte Daten und Orte sowie Bearbeitungen. **Die Fotos selbst sind nicht darin**, auch keine Ordnernamen Ihres Computers; jedes Foto wird nur an seinem „Fingerabdruck“ erkannt. Fotos im Papierkorb werden nicht mitgegeben.

Die Datei geht nur dorthin, wo Sie sie hinlegen (USB-Stick, Kabel, Download-Ordner des Handys). Behandeln Sie sie wie ein privates Fotoalbum: Wer sie hat, sieht zwar keine Fotos, aber zum Beispiel Ihre Albennamen und Beschreibungen.

---

## Auf dem Handy (Android)

Die Handy-App ist dieselbe Fotothek mit denselben Regeln. Zusätzlich gilt:

- **Keine Internet-Erlaubnis.** Android fragt jede App, was sie darf. Die Fotothek bittet nur darum, **Fotos und Videos zu lesen** und den **Aufnahmeort** in Fotos zu sehen. Die Erlaubnis für das Internet fehlt ganz – Android selbst verhindert also jede Verbindung. Sie können das nachsehen: lange auf das Fotothek-Symbol tippen → **App-Info** → **Berechtigungen**.
- **Nur lesen.** Die App liest Ihre Fotos dort, wo sie liegen (Kamera, WhatsApp …). Sie kopiert, verschiebt, verändert oder löscht sie nie. „Papierkorb leeren“ blendet ein Foto in der Fotothek nur dauerhaft aus; in der Galerie des Handys bleibt es.
- **Was sie speichert:** Alben, Herzen, Schlagwörter, Vorschaubilder und Detailkarten im eigenen App-Ordner des Handys (`Android/data/de.fotothek.app`). Andere Apps haben darauf keinen Zugriff.
- **Keine Sicherung in die Cloud.** Viele Apps lässt Android ihre Daten automatisch bei Google sichern. Das ist für die Fotothek ausgeschaltet.
- **Beim Deinstallieren** fragt Android, ob die App-Daten behalten werden sollen. Verneinen Sie, sind Alben, Herzen und Schlagwörter weg – Ihre Fotos bleiben in jedem Fall. Sicherer ist, die Angaben vorher weiterzugeben (siehe oben).
- **Anzeige:** Die App benutzt die Anzeige von Android („Android System WebView“). Die Fotothek schaltet dort die Online-Prüfung von Internetseiten (Safe Browsing) und das Senden von Nutzungsstatistiken ab. Was Android und Google sonst über das Handy erfassen, richtet sich nach Ihren Handy-Einstellungen; darauf hat die Fotothek keinen Einfluss.
- **Teilen und Drucken** übergeben ein Foto an die App bzw. den Drucker, den Sie auswählen. Erst diese App kann es weiterschicken.

---

## Wie wir sicherstellen, dass nichts ins Internet geht

Bevor ein Installationsprogramm gebaut wird, prüft ein Prüfprogramm automatisch, dass:

- im Programm keine Bausteine für Internetverbindungen enthalten sind (keine „Browser-Funktionen“, keine Update-Funktion, keine Absturzberichte),
- die Anzeige der Fotothek nur Dinge vom eigenen Computer laden darf (eine strenge Sperrliste verbietet alle Adressen im Internet),
- alle Schriften und Symbole im Programm mitgeliefert werden (nichts wird nachgeladen),
- das Installationsprogramm ohne Administratorrechte auskommt und nichts herunterlädt,
- die Handy-App keine Internet-Erlaubnis bekommt (geprüft an der fertig gebauten App).

Ist auch nur einer dieser Punkte nicht erfüllt, wird kein Installationsprogramm gebaut.

---

## Selbst nachprüfen

### Ohne Einstellungen zu ändern: der Ressourcenmonitor

1. Öffnen Sie die Fotothek und schauen Sie sich ein paar Fotos an.
2. Drücken Sie die **Windows-Taste**, tippen Sie **Ressourcenmonitor** und drücken Sie **Enter**.
3. Klicken Sie oben auf den Reiter **Netzwerk**.
4. Im Bereich **Prozesse mit Netzwerkaktivität** taucht **fotothek.exe** nicht auf.

### Sicher ist sicher: der Fotothek das Internet ganz verbieten

Mit einer Regel in der Windows-Firewall können Sie der Fotothek jeden Zugang zum Internet sperren. Die Fotothek funktioniert danach genauso wie vorher, denn sie braucht das Internet nicht. Dafür brauchen Sie Administratorrechte.

1. Drücken Sie die **Windows-Taste**, tippen Sie **Windows Defender Firewall mit erweiterter Sicherheit** und drücken Sie **Enter**. Bestätigen Sie die Rückfrage mit **Ja**.
2. Klicken Sie links auf **Ausgehende Regeln**.
3. Klicken Sie rechts auf **Neue Regel …**.
4. Wählen Sie **Programm** und klicken Sie auf **Weiter**.
5. Wählen Sie **Dieser Programmpfad:** und klicken Sie auf **Durchsuchen …**.
6. Tippen Sie unten bei **Dateiname** genau das ein und klicken Sie auf **Öffnen**:
   `%LOCALAPPDATA%\Fotothek\fotothek.exe`
7. Klicken Sie auf **Weiter**.
8. Wählen Sie **Verbindung blockieren** und klicken Sie auf **Weiter**.
9. Lassen Sie alle drei Häkchen (**Domäne**, **Privat**, **Öffentlich**) gesetzt und klicken Sie auf **Weiter**.
10. Geben Sie als Namen **Fotothek – kein Internet** ein und klicken Sie auf **Fertig stellen**.

Die Regel steht jetzt in der Liste der ausgehenden Regeln (mit einem roten Verbotszeichen). Um sie wieder zu entfernen: Regel anklicken und rechts auf **Löschen** klicken.

**Für Geübte:** Die gleiche Regel mit einem einzigen Befehl. Öffnen Sie dazu PowerShell **als Administrator**, und zwar mit demselben Windows-Benutzer, mit dem die Fotothek installiert wurde:

```powershell
New-NetFirewallRule -DisplayName "Fotothek – kein Internet" -Direction Outbound -Action Block -Program "$env:LOCALAPPDATA\Fotothek\fotothek.exe"
```

### Eine ehrliche Anmerkung zur Anzeige

Die Fotothek zeigt ihre Fenster mit **Microsoft Edge WebView2** an. Das ist ein Bestandteil von Windows, den viele Programme gemeinsam benutzen. Er läuft als eigenes Programm (`msedgewebview2.exe`) und wird deshalb von der Firewall-Regel oben nicht erfasst.

Die Fotothek verbietet dieser Anzeige ausdrücklich, irgendetwas aus dem Internet zu laden oder dorthin zu senden (siehe „Sperrliste“ oben). Was Windows selbst über diesen Bestandteil an Microsoft meldet (z. B. Updates), richtet sich nach Ihren allgemeinen Windows-Einstellungen unter **Einstellungen → Datenschutz**. Darauf hat die Fotothek keinen Einfluss.

---

## Für Entwickler

- Prüfprogramm: `npm run pruefen:datenschutz` (Quelle: `scripts/datenschutz-pruefung.mjs`). Es prüft:
  - A: Netzwerk-Bibliotheken im Rust-Abhängigkeitsbaum für Windows
  - B: Netzwerk-Code im Rust-Quelltext
  - C: Content-Security-Policy und Updater
  - D: Tauri-Berechtigungen
  - E: Frontend-Pakete
  - F: externe Adressen im Frontend-Quelltext
  - G: externe Adressen in `dist/`
  - H: Installer-Einstellungen
  - I: Handy-App – Erlaubnisse in den Manifesten und im fertig zusammengesetzten Manifest (kein `INTERNET`, keine Schreib-Erlaubnis), Safe Browsing und WebView-Statistik aus, `allowBackup="false"` (keine Sicherung bei Google), Netzwerk-Bibliotheken für `aarch64-linux-android`. Mit `--android-manifest-pflicht` (so auf GitHub) ist das fertige Manifest Pflicht.
- Die Prüfung läuft beim Bauen des Installationsprogramms automatisch mit (`beforeBuildCommand`). Ist sie nicht grün, bricht der Bau ab.
- Content-Security-Policy: `src-tauri/tauri.conf.json`. Erlaubt sind nur die eigene Oberfläche, das interne Bildprotokoll `foto:` und die interne Programmschnittstelle `ipc:`.
- Die **Entwickler-Fassung** der Handy-App (`--debug`) darf ins Netz, damit `tauri dev` die Oberfläche vom Entwickler-Rechner laden kann. Diese Erlaubnis steht nur in `src/debug/AndroidManifest.xml` und landet nie in der fertigen App.
- Einmalig beim ersten Bauen lädt das Tauri-Werkzeug auf dem **Entwickler-Rechner** das Paketprogramm NSIS herunter. Das betrifft nur den Bau, nicht das fertige Programm.
