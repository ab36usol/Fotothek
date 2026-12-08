#!/usr/bin/env node
// Datenschutz-Prüfung der Fotothek.
// Stellt sicher, dass das Programm keine Netzwerkverbindungen aufbauen kann:
//   A) keine Netzwerk-Bibliotheken im Rust-Abhängigkeitsbaum (Windows-Programm)
//   B) kein Netzwerk-Code im Rust-Quelltext
//   C) strikte Content-Security-Policy, kein Updater
//   D) nur erlaubte Tauri-Berechtigungen
//   E) keine Netzwerk-/Analyse-Pakete im Frontend
//   F) keine externen Adressen und keine Netzwerk-Aufrufe im Frontend-Quelltext
//   G) keine externen Adressen in der fertig gebauten Oberfläche (dist/), falls vorhanden
//   H) Installationsprogramm: ohne Adminrechte, kein Download, Prüfung läuft beim Bauen mit
//   I) Android: keine Internet-Erlaubnis in der fertigen App, keine weiteren Netzwerk-Bibliotheken
// Aufruf: npm run pruefen:datenschutz      (Ergebnis 0 = alles in Ordnung)

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, extname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const WURZEL = join(dirname(fileURLToPath(import.meta.url)), "..");
const TAURI = join(WURZEL, "src-tauri");
const ZIEL = "x86_64-pc-windows-msvc";

let fehlerAnzahl = 0;
const zeile = (s = "") => process.stdout.write(s + "\n");

function pruefung(titel, fn) {
  const probleme = [];
  const hinweise = [];
  try {
    fn(probleme, hinweise);
  } catch (e) {
    probleme.push(`Prüfung konnte nicht ausgeführt werden: ${e.message}`);
  }
  if (probleme.length === 0) {
    zeile(`  ✔ ${titel}`);
  } else {
    fehlerAnzahl += probleme.length;
    zeile(`  ✘ ${titel}`);
    for (const p of probleme) zeile(`      - ${p}`);
  }
  for (const h of hinweise) zeile(`      (Hinweis: ${h})`);
}

function dateien(ordner, endungen) {
  const out = [];
  if (!existsSync(ordner)) return out;
  for (const name of readdirSync(ordner)) {
    const p = join(ordner, name);
    const s = statSync(p);
    if (s.isDirectory()) out.push(...dateien(p, endungen));
    else if (endungen.includes(extname(name).toLowerCase())) out.push(p);
  }
  return out;
}

const rel = (p) => relative(WURZEL, p).replaceAll("\\", "/");

function cargoBefehl() {
  const kandidaten = ["cargo", join(homedir(), ".cargo", "bin", process.platform === "win32" ? "cargo.exe" : "cargo")];
  for (const k of kandidaten) {
    try {
      execFileSync(k, ["--version"], { stdio: "ignore" });
      return k;
    } catch {}
  }
  throw new Error("cargo (Rust) wurde nicht gefunden");
}

// ---------------------------------------------------------------------------

const VERBOTENE_CRATES = [
  /^reqwest/, /^ureq$/, /^hyper/, /^isahc$/, /^curl(-sys)?$/, /^surf$/, /^attohttpc$/, /^minreq$/, /^ehttp$/,
  /^h2$/, /^h3/, /^quinn/, /^(async-|tokio-)?tungstenite$/, /^websocket/, /^native-tls$/, /^openssl(-sys)?$/,
  /^(tokio-)?rustls/, /^webpki/, /^sentry/, /^opentelemetry/, /^posthog/, /^tauri-plugin-(http|updater|upload|websocket|localhost|deep-link)$/,
];

const ERLAUBTE_BERECHTIGUNGEN = new Set([
  "core:event:allow-listen",
  "core:event:allow-unlisten",
  "core:window:allow-set-fullscreen", // Vollbild in der Großansicht
  "dialog:allow-open",
  "dialog:allow-save", // „Speichern unter“ für die Angaben-Datei (Etappe Ü) – nur ein Fenster von Windows, kein Netzwerk
]);

const VERBOTENE_NPM = [
  /^axios$/, /^node-fetch$/, /^got$/, /^ky$/, /^superagent$/, /^request$/, /^cross-fetch$/, /^isomorphic-fetch$/,
  /^socket\.io/, /^@tauri-apps\/plugin-(http|updater|upload|websocket|deep-link)$/, /^@sentry\//, /^posthog/,
  /^mixpanel/, /^@vercel\/analytics/, /^firebase/, /^@google-analytics/, /^react-ga/, /^plausible/,
];

// Harmlose Adressen, die nur als Text vorkommen, nie als Verbindungsziel:
//  - www.w3.org: XML/SVG-Namensräume
//  - *.localhost: lokale Tauri-Protokolle (ipc, foto) innerhalb des Programms
const ERLAUBTE_ADRESSEN = [/^https?:\/\/www\.w3\.org\//, /^https?:\/\/[a-z0-9-]+\.localhost(\/|$)/, /^ipc:\/\/localhost/];
// In fertig gebauten Bibliotheken: Links in Fehlermeldungstexten (werden nie aufgerufen)
//  - svelte.dev/e/…: Fehlermeldungen von Svelte
//  - Kartenbibliothek MapLibre: Lizenz-Kommentar, Texte in Fehlermeldungen, Ziel des MapLibre-Logos/-Hinweises
//    (beide sind in der Fotothek abgeschaltet) und eine Platzhalter-Adresse zum Prüfen von Links („.invalid“ gibt es nie)
const ERLAUBTE_ADRESSEN_DIST = [
  ...ERLAUBTE_ADRESSEN,
  /^https:\/\/svelte\.dev\/e\//,
  /^https:\/\/github\.com\/maplibre\/maplibre-gl-js\/blob\/v[\d.]+\/LICENSE\.txt$/,
  /^https:\/\/github\.com\/mapbox\/mapbox-gl-js\/issues\/2907$/,
  /^https:\/\/wiki\.openstreetmap\.org\/wiki\/This_map_requires_WebGL$/,
  /^https:\/\/maplibre\.org\/$/,
  /^https:\/\/maplibre\.invalid\/$/,
];

const ADRESSE = /\b(?:https?|wss?|ftp):\/\/[^\s"'`)<>\\]+/gi;

function externeAdressen(text, erlaubt) {
  const treffer = text.match(ADRESSE) ?? [];
  return [...new Set(treffer.filter((a) => !erlaubt.some((r) => r.test(a))))];
}

// ---------------------------------------------------------------------------

zeile("");
zeile("Datenschutz-Prüfung der Fotothek");
zeile("================================");

pruefung(`A) Keine Netzwerk-Bibliotheken im Windows-Programm (Rust, Ziel ${ZIEL})`, (probleme, hinweise) => {
  const cargo = cargoBefehl();
  const ausgabe = execFileSync(
    cargo,
    ["tree", "--manifest-path", join(TAURI, "Cargo.toml"), "--target", ZIEL, "-e", "normal,build", "--prefix", "none", "--format", "{p}"],
    { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], maxBuffer: 64 * 1024 * 1024 },
  );
  const crates = new Set(ausgabe.split(/\r?\n/).map((z) => z.trim().split(" ")[0]).filter(Boolean));
  for (const c of crates) {
    if (VERBOTENE_CRATES.some((r) => r.test(c))) probleme.push(`Netzwerk-Bibliothek gefunden: ${c}`);
  }
  hinweise.push(`${crates.size} Bibliotheken geprüft`);
  // Zur Information: Bibliotheken, die nur auf anderen Plattformen gebraucht würden
  const lock = readFileSync(join(TAURI, "Cargo.lock"), "utf8");
  const nurAnderswo = [...lock.matchAll(/^name = "([^"]+)"/gm)]
    .map((m) => m[1])
    .filter((n) => VERBOTENE_CRATES.some((r) => r.test(n)) && !crates.has(n));
  if (nurAnderswo.length) {
    hinweise.push(`nur für Android/iOS/Linux in Cargo.lock, nicht im Windows-Programm: ${[...new Set(nurAnderswo)].join(", ")}`);
  }
});

pruefung("B) Kein Netzwerk-Code im Rust-Quelltext", (probleme) => {
  for (const d of dateien(join(TAURI, "src"), [".rs"])) {
    const text = readFileSync(d, "utf8");
    const zeilen = text.split(/\r?\n/);
    zeilen.forEach((z, i) => {
      if (/^\s*\/\//.test(z)) return; // Kommentare
      if (/\bstd::net\b|\bTcpStream\b|\bTcpListener\b|\bUdpSocket\b|\breqwest\b|\bureq\b/.test(z)) {
        probleme.push(`${rel(d)}:${i + 1}: ${z.trim()}`);
      }
      for (const a of externeAdressen(z, ERLAUBTE_ADRESSEN)) probleme.push(`${rel(d)}:${i + 1}: externe Adresse ${a}`);
    });
  }
});

pruefung("C) Strikte Content-Security-Policy, kein Updater", (probleme) => {
  const conf = JSON.parse(readFileSync(join(TAURI, "tauri.conf.json"), "utf8"));
  const sec = conf.app?.security ?? {};
  const pruefeCsp = (name, csp, erlaubteLokal) => {
    if (!csp || typeof csp !== "object") {
      probleme.push(`${name} fehlt oder ist kein Objekt`);
      return;
    }
    if (!csp["default-src"]) probleme.push(`${name}: default-src fehlt`);
    if (!csp["connect-src"]) probleme.push(`${name}: connect-src fehlt`);
    for (const [richtlinie, wert] of Object.entries(csp)) {
      for (const teil of String(wert).split(/\s+/).filter(Boolean)) {
        if (teil === "*" || /^(https?|wss?):$/.test(teil)) probleme.push(`${name} ${richtlinie}: zu offen („${teil}“)`);
        if (/^(https?|wss?):\/\//.test(teil) && !erlaubteLokal.some((r) => r.test(teil))) {
          probleme.push(`${name} ${richtlinie}: externe Quelle ${teil}`);
        }
      }
    }
  };
  pruefeCsp("csp", sec.csp, [/^http:\/\/(foto|ipc)\.localhost$/]);
  pruefeCsp("devCsp", sec.devCsp, [/^http:\/\/(foto|ipc)\.localhost$/, /^wss?:\/\/127\.0\.0\.1:1420$/, /^http:\/\/127\.0\.0\.1:1420$/]);
  const devUrl = conf.build?.devUrl ?? "";
  if (devUrl && !/^http:\/\/(127\.0\.0\.1|localhost):\d+\/?$/.test(devUrl)) probleme.push(`devUrl ist nicht lokal: ${devUrl}`);
  if (conf.plugins && Object.keys(conf.plugins).some((p) => /updater|http/i.test(p))) probleme.push("Updater/HTTP-Plugin konfiguriert");
  if (conf.bundle?.createUpdaterArtifacts) probleme.push("bundle.createUpdaterArtifacts ist eingeschaltet");
  const wv = conf.bundle?.windows?.webviewInstallMode?.type;
  if (wv && /download|embedBootstrapper/i.test(wv)) probleme.push(`Installationsprogramm würde WebView2 aus dem Internet laden (${wv})`);
});

pruefung("D) Nur erlaubte Tauri-Berechtigungen", (probleme) => {
  for (const d of dateien(join(TAURI, "capabilities"), [".json"])) {
    const cap = JSON.parse(readFileSync(d, "utf8"));
    if (cap.remote) probleme.push(`${rel(d)}: „remote“ erlaubt fremden Seiten Zugriff`);
    for (const p of cap.permissions ?? []) {
      const id = typeof p === "string" ? p : p.identifier;
      if (!ERLAUBTE_BERECHTIGUNGEN.has(id)) probleme.push(`${rel(d)}: nicht freigegebene Berechtigung „${id}“`);
    }
  }
});

pruefung("E) Keine Netzwerk- oder Analyse-Pakete im Frontend", (probleme) => {
  const pkg = JSON.parse(readFileSync(join(WURZEL, "package.json"), "utf8"));
  const alle = { ...pkg.dependencies, ...pkg.devDependencies };
  for (const name of Object.keys(alle)) {
    if (VERBOTENE_NPM.some((r) => r.test(name))) probleme.push(`verbotenes Paket: ${name}`);
  }
  const lockPfad = join(WURZEL, "package-lock.json");
  if (existsSync(lockPfad)) {
    const lock = JSON.parse(readFileSync(lockPfad, "utf8"));
    for (const pfad of Object.keys(lock.packages ?? {})) {
      const name = pfad.replace(/^.*node_modules\//, "");
      if (/^@tauri-apps\/plugin-(http|updater|upload|websocket)$/.test(name)) probleme.push(`verbotenes Paket im Lockfile: ${name}`);
    }
  }
});

pruefung("F) Keine externen Adressen oder Netzwerk-Aufrufe im Frontend-Quelltext", (probleme) => {
  const liste = [
    ...dateien(join(WURZEL, "src"), [".ts", ".js", ".svelte", ".css", ".html", ".json", ".svg"]),
    ...dateien(join(WURZEL, "public"), [".ts", ".js", ".css", ".html", ".json", ".svg", ".webmanifest"]),
    join(WURZEL, "index.html"),
  ].filter(existsSync);
  for (const d of liste) {
    const zeilen = readFileSync(d, "utf8").split(/\r?\n/);
    zeilen.forEach((z, i) => {
      for (const a of externeAdressen(z, ERLAUBTE_ADRESSEN)) probleme.push(`${rel(d)}:${i + 1}: externe Adresse ${a}`);
      if (/(?:src|href)\s*=\s*["']\/\/|url\(\s*["']?\/\/|@import\s+["']?\/\//.test(z)) {
        probleme.push(`${rel(d)}:${i + 1}: Adresse ohne Protokoll (//…)`);
      }
      if (/\bfetch\s*\(|\bXMLHttpRequest\b|\bnew\s+WebSocket\b|\bEventSource\b|\bsendBeacon\b|\bRTCPeerConnection\b|\bimportScripts\b/.test(z)) {
        probleme.push(`${rel(d)}:${i + 1}: Netzwerk-Aufruf: ${z.trim()}`);
      }
    });
  }
});

pruefung("G) Keine externen Adressen in der fertig gebauten Oberfläche (dist/)", (probleme, hinweise) => {
  const dist = join(WURZEL, "dist");
  if (!existsSync(dist)) {
    hinweise.push("dist/ noch nicht gebaut – übersprungen (wird beim Bauen des Installationsprogramms geprüft)");
    return;
  }
  for (const d of dateien(dist, [".js", ".css", ".html", ".svg", ".json"])) {
    for (const a of externeAdressen(readFileSync(d, "utf8"), ERLAUBTE_ADRESSEN_DIST)) {
      probleme.push(`${rel(d)}: externe Adresse ${a}`);
    }
  }
  const schriften = dateien(dist, [".woff2", ".woff", ".ttf"]);
  if (schriften.length === 0) probleme.push("keine lokal mitgelieferte Schrift in dist/ gefunden");
  else hinweise.push(`${schriften.length} Schriftdateien lokal mitgeliefert`);
});

pruefung("H) Installationsprogramm: ohne Adminrechte, lädt nichts herunter, Prüfung beim Bauen", (probleme) => {
  const conf = JSON.parse(readFileSync(join(TAURI, "tauri.conf.json"), "utf8"));
  const nsis = conf.bundle?.windows?.nsis ?? {};
  if (nsis.installMode !== "currentUser") probleme.push(`installMode ist nicht currentUser (${nsis.installMode})`);
  if (!/pruefen:datenschutz/.test(conf.build?.beforeBuildCommand ?? "")) {
    probleme.push("beforeBuildCommand führt die Datenschutz-Prüfung nicht aus");
  }
  // Eigene Installer-Dateien dürfen keine Download-Erweiterungen oder Adressen enthalten
  for (const d of dateien(join(TAURI, "windows"), [".nsh", ".nsi"])) {
    const text = readFileSync(d, "utf8");
    if (/\b(inetc|nsisdl)\b/i.test(text)) probleme.push(`${rel(d)}: Download-Erweiterung`);
    for (const a of externeAdressen(text, [])) probleme.push(`${rel(d)}: externe Adresse ${a}`);
  }
});

// Android: Tauri bringt dort `reqwest`/`hyper` mit, benutzt sie aber nur in der Entwickler-Version
// (`#[cfg(all(dev, mobile))]` in tauri/src/protocol/tauri.rs: Oberfläche vom Entwicklungs-Server auf dem PC laden).
// Die eigentliche Sicherung ist die fehlende Internet-Erlaubnis: ohne sie lässt Android keine Verbindung zu.
const ANDROID_ZIEL = "aarch64-linux-android";
const ANDROID_NUR_ENTWICKLUNG = new Set(["reqwest", "hyper", "hyper-util"]);
const ANDROID = join(TAURI, "gen", "android", "app");

pruefung("I) Android: keine Internet-Erlaubnis in der fertigen App, Fotos nur lesen, keine weiteren Netzwerk-Bibliotheken", (probleme, hinweise) => {
  if (!existsSync(ANDROID)) {
    hinweise.push("kein Android-Projekt (src-tauri/gen/android) – übersprungen");
    return;
  }
  const internet = /android\.permission\.(INTERNET|ACCESS_LOCAL_NETWORK|ACCESS_NETWORK_STATE|ACCESS_WIFI_STATE|CHANGE_NETWORK_STATE)\b/;
  // Handy-Fotos werden nur an Ort und Stelle gelesen – nie verändert oder gelöscht (Entscheidung des Nutzers, 7.12.2026)
  const schreiben = /android\.permission\.(WRITE_EXTERNAL_STORAGE|MANAGE_EXTERNAL_STORAGE|MANAGE_MEDIA|MANAGE_DOCUMENTS)\b/;
  // Eigene Manifeste: nur die Entwickler-Version (src/debug) darf INTERNET haben
  for (const d of dateien(join(ANDROID, "src"), [".xml"]).filter((d) => d.endsWith("AndroidManifest.xml"))) {
    const nurEntwicklung = rel(d).includes("/src/debug/");
    const text = readFileSync(d, "utf8").replace(/<!--[\s\S]*?-->/g, "");
    if (!nurEntwicklung && internet.test(text)) probleme.push(`${rel(d)}: Netzwerk-Erlaubnis`);
    if (schreiben.test(text)) probleme.push(`${rel(d)}: Erlaubnis, Dateien auf dem Handy zu verändern`);
    if (!nurEntwicklung && /usesCleartextTraffic\s*=\s*"true"/.test(text)) probleme.push(`${rel(d)}: unverschlüsselter Verkehr erlaubt`);
  }
  const haupt = readFileSync(join(ANDROID, "src", "main", "AndroidManifest.xml"), "utf8");
  if (!/android\.webkit\.WebView\.EnableSafeBrowsing"\s+android:value="false"/.test(haupt)) {
    probleme.push("AndroidManifest.xml: Safe Browsing der WebView ist nicht ausgeschaltet");
  }
  if (!/android\.webkit\.WebView\.MetricsOptOut"\s+android:value="true"/.test(haupt)) {
    probleme.push("AndroidManifest.xml: Nutzungsstatistik der WebView ist nicht ausgeschaltet");
  }
  // Keine Cloud: sonst sichert Android die App-Daten automatisch bei Google
  const ohneCloud = /<application\b[^>]*android:allowBackup="false"/;
  if (!ohneCloud.test(haupt)) probleme.push("AndroidManifest.xml: automatische Sicherung in die Cloud ist nicht ausgeschaltet (allowBackup)");
  const gradle = readFileSync(join(ANDROID, "build.gradle.kts"), "utf8");
  if (!/defaultConfig\s*\{[^}]*manifestPlaceholders\["usesCleartextTraffic"\]\s*=\s*"false"/.test(gradle)) {
    probleme.push("build.gradle.kts: usesCleartextTraffic ist für die fertige App nicht ausgeschaltet");
  }
  // Fertig zusammengesetztes Manifest der fertigen App (mit allen Bibliotheken), falls schon gebaut
  const gebaut = dateien(join(ANDROID, "build", "intermediates"), [".xml"]).filter(
    (d) => d.endsWith("AndroidManifest.xml") && /release/i.test(rel(d)) && /merged_manifest/.test(rel(d)),
  );
  for (const d of gebaut) {
    const text = readFileSync(d, "utf8");
    if (internet.test(text)) probleme.push(`${rel(d)}: Netzwerk-Erlaubnis in der fertigen App`);
    if (schreiben.test(text)) probleme.push(`${rel(d)}: Erlaubnis, Dateien auf dem Handy zu verändern`);
    if (!ohneCloud.test(text)) probleme.push(`${rel(d)}: automatische Sicherung in die Cloud in der fertigen App nicht ausgeschaltet`);
  }
  if (gebaut.length === 0) {
    // Auf GitHub (--android-manifest-pflicht) muss das Manifest der fertigen App geprüft werden
    if (process.argv.includes("--android-manifest-pflicht")) probleme.push("Manifest der fertigen Android-App fehlt – nicht geprüft");
    else hinweise.push("fertige Android-App noch nicht gebaut – zusammengesetztes Manifest nicht geprüft");
  } else hinweise.push(`Manifest der fertigen App geprüft (${gebaut.length})`);
  // Rust-Abhängigkeiten fürs Handy
  const cargo = cargoBefehl();
  const ausgabe = execFileSync(
    cargo,
    ["tree", "--manifest-path", join(TAURI, "Cargo.toml"), "--target", ANDROID_ZIEL, "-e", "normal,build", "--prefix", "none", "--format", "{p}"],
    { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], maxBuffer: 64 * 1024 * 1024 },
  );
  const crates = new Set(ausgabe.split(/\r?\n/).map((z) => z.trim().split(" ")[0]).filter(Boolean));
  const nurEntwicklung = [];
  for (const c of crates) {
    if (!VERBOTENE_CRATES.some((r) => r.test(c))) continue;
    if (ANDROID_NUR_ENTWICKLUNG.has(c)) nurEntwicklung.push(c);
    else probleme.push(`Netzwerk-Bibliothek im Android-Programm: ${c}`);
  }
  hinweise.push(`${crates.size} Bibliotheken fürs Handy geprüft`);
  if (nurEntwicklung.length) hinweise.push(`von Tauri nur für die Entwickler-Version: ${nurEntwicklung.sort().join(", ")}`);
});

zeile("");
if (fehlerAnzahl === 0) {
  zeile("Ergebnis: Alles in Ordnung. Die Fotothek kann keine Verbindung ins Internet aufbauen.");
  process.exit(0);
} else {
  zeile(`Ergebnis: ${fehlerAnzahl} Problem(e) gefunden. Bitte beheben, bevor das Programm weitergegeben wird.`);
  process.exit(1);
}
