// Erzeugt das mitgelieferte Ortsverzeichnis `src-tauri/daten/orte.tsv` aus GeoNames-Rohdaten.
// Nur für Entwickler, einmalig (oder für neuere Daten). Das fertige Programm lädt NIE etwas herunter.
//
// Rohdaten (Lizenz: CC BY 4.0, Quelle: GeoNames, geonames.org) – von Hand herunterladen und entpacken nach rohdaten/geonames/:
//   cities1000.txt, admin1CodesASCII.txt, countryInfo.txt, alternateNamesV2.txt
//   (Ausnahme Datenschutz-Prüfung: nur Kommentar) https://download.geonames.org/export/dump/
//
// Aufruf: node scripts/orte-vorbereiten.mjs [rohdaten/geonames]
//
// Ausgabe (Tabulator-getrennt, eine Zeile je Eintrag):
//   L  <Land-Kürzel>  <deutscher Name>
//   R  <Land>.<Region>  <deutscher Name>
//   O  <geonameid>  <Name>  <Breite>  <Länge>  <Land>  <Region>  <Einwohner>

import { createReadStream, readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createInterface } from "node:readline";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const WURZEL = join(dirname(fileURLToPath(import.meta.url)), "..");
const ROH = process.argv[2] ?? join(WURZEL, "rohdaten", "geonames");
const ZIEL = join(WURZEL, "src-tauri", "daten", "orte.tsv");

/** Ortsteile, verlassene, zerstörte und historische Orte weglassen */
const OHNE = new Set(["PPLX", "PPLH", "PPLQ", "PPLW", "PPLCH"]);

const zeilen = (datei) =>
  readFileSync(join(ROH, datei), "utf8")
    .split("\n")
    .filter((z) => z && !z.startsWith("#"))
    .map((z) => z.replace(/\r$/, "").split("\t"));

// Länder: Kürzel → { name, id }
const laender = new Map();
for (const f of zeilen("countryInfo.txt")) laender.set(f[0], { name: f[4], id: f[16] });

// Regionen: „IT.16“ → { name, id }
const regionen = new Map();
for (const f of zeilen("admin1CodesASCII.txt")) regionen.set(f[0], { name: f[1], id: f[3] });

// Orte
const orte = [];
for (const f of zeilen("cities1000.txt")) {
  if (OHNE.has(f[7])) continue;
  // Fehlerhafte Einträge (z. B. „Redford DUPLICATE OF <Adresse>“) weglassen
  if (/:\/\/|www\.|DUPLICATE/i.test(f[1])) continue;
  orte.push({ id: f[0], name: f[1], breite: Number(f[4]), laenge: Number(f[5]), land: f[8], region: f[10], einwohner: Number(f[14]) || 0 });
}

// Deutsche Namen aus alternateNamesV2 (nur für die gebrauchten Nummern)
const gebraucht = new Map(); // geonameid → "land" | "sonst"
for (const l of laender.values()) gebraucht.set(l.id, "land");
for (const r of regionen.values()) gebraucht.set(r.id, "sonst");
for (const o of orte) gebraucht.set(o.id, "sonst");

const deutsch = new Map(); // geonameid → { name, punkte }
const leser = createInterface({ input: createReadStream(join(ROH, "alternateNamesV2.txt"), "utf8"), crlfDelay: Infinity });
for await (const z of leser) {
  const f = z.split("\t");
  if (f[2] !== "de") continue;
  const art = gebraucht.get(f[1]);
  if (!art) continue;
  if (f[6] === "1" || f[7] === "1") continue; // umgangssprachlich oder historisch
  if (f[8] || f[9]) continue; // nur zeitweise gültig
  const punkte = (f[4] === "1" ? 4 : 0) + (f[5] === "1" ? (art === "land" ? 2 : -1) : 0);
  const bisher = deutsch.get(f[1]);
  if (!bisher || punkte > bisher.punkte) deutsch.set(f[1], { name: f[3], punkte });
}
const de = (id, sonst) => {
  const n = deutsch.get(id)?.name;
  return n && !/:\/\/|www\./i.test(n) ? n : sonst;
};

const raus = [];
const sauber = (s) => s.replace(/[\t\r\n]/g, " ").trim();
for (const [k, l] of [...laender].sort()) raus.push(`L\t${k}\t${sauber(de(l.id, l.name))}`);
// „Gespanschaft Split-Dalmatien“ → „Split-Dalmatien“ (kürzer, passt auf die Karte)
const VORSILBE = /^(Gespanschaft|Woiwodschaft|Kanton|Region|Bezirk|Provinz|Departement|Département|Verwaltungsbezirk|Oblast) (?=\S)/;
const kurz = (name) => name.replace(VORSILBE, "");
for (const [k, r] of [...regionen].sort()) raus.push(`R\t${k}\t${sauber(kurz(de(r.id, r.name)))}`);
for (const o of orte) {
  raus.push(
    `O\t${o.id}\t${sauber(de(o.id, o.name))}\t${o.breite.toFixed(4)}\t${o.laenge.toFixed(4)}\t${o.land}\t${o.region}\t${o.einwohner}`,
  );
}
mkdirSync(dirname(ZIEL), { recursive: true });
writeFileSync(ZIEL, raus.join("\n") + "\n", "utf8");
console.log(`${laender.size} Länder, ${regionen.size} Regionen, ${orte.length} Orte → ${ZIEL}`);
