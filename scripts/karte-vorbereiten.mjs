// Erzeugt die mitgelieferte Übersichtskarte `public/karte/*.json` (GeoJSON, verkleinert).
// Nur für Entwickler, einmalig. Das fertige Programm lädt NIE etwas herunter.
//
// Rohdaten (gemeinfrei, Quelle: Natural Earth, naturalearthdata.com) als GeoJSON nach rohdaten/naturalearth/:
//   ne_10m_land, ne_10m_lakes, ne_10m_rivers_lake_centerlines, ne_10m_admin_0_boundary_lines_land,
//   ne_10m_admin_0_countries, ne_10m_admin_1_states_provinces_lines, ne_10m_roads
//   (Ausnahme Datenschutz-Prüfung: nur Kommentar) https://github.com/nvkelso/natural-earth-vector/tree/master/geojson
// Ortsnamen, Länder- und Regionsnamen kommen aus src-tauri/daten/orte.tsv (siehe orte-vorbereiten.mjs).
//
// Aufruf: node scripts/karte-vorbereiten.mjs [rohdaten/naturalearth]

import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const WURZEL = join(dirname(fileURLToPath(import.meta.url)), "..");
const ROH = process.argv[2] ?? join(WURZEL, "rohdaten", "naturalearth");
const ZIEL = join(WURZEL, "public", "karte");
mkdirSync(ZIEL, { recursive: true });

/** Koordinaten auf 3 Nachkommastellen (~100 m) – genauer sind die Kartendaten ohnehin nicht */
const r3 = (x) => Math.round(x * 1000) / 1000;

function linie(punkte) {
  const aus = [];
  for (const [x, y] of punkte) {
    const p = [r3(x), r3(y)];
    const v = aus[aus.length - 1];
    if (!v || v[0] !== p[0] || v[1] !== p[1]) aus.push(p);
  }
  return aus;
}

function geometrie(g) {
  switch (g.type) {
    case "LineString":
      return { type: g.type, coordinates: linie(g.coordinates) };
    case "MultiLineString":
    case "Polygon":
      return { type: g.type, coordinates: g.coordinates.map(linie).filter((l) => l.length > 1) };
    case "MultiPolygon":
      return { type: g.type, coordinates: g.coordinates.map((p) => p.map(linie).filter((l) => l.length > 3)) };
    default:
      return g;
  }
}

const lesen = (name) => JSON.parse(readFileSync(join(ROH, `${name}.geojson`), "utf8")).features;

function schreiben(name, features) {
  const text = JSON.stringify({ type: "FeatureCollection", features });
  writeFileSync(join(ZIEL, `${name}.json`), text, "utf8");
  console.log(`${name}.json: ${features.length} Teile, ${(text.length / 1e6).toFixed(1)} MB`);
}

/** Flächen/Linien übernehmen; `eig` liefert die neuen Eigenschaften oder null (= weglassen) */
function uebernehmen(quelle, ziel, eig = () => ({})) {
  const aus = [];
  for (const f of lesen(quelle)) {
    const p = eig(f.properties);
    if (p === null || !f.geometry) continue;
    aus.push({ type: "Feature", properties: p, geometry: geometrie(f.geometry) });
  }
  schreiben(ziel, aus);
}

const punkt = (x, y, properties) => ({ type: "Feature", properties, geometry: { type: "Point", coordinates: [r3(x), r3(y)] } });

// ---- Ortsverzeichnis (deutsche Namen) ----
const laenderNamen = new Map();
const regionenNamen = new Map();
const orte = [];
for (const z of readFileSync(join(WURZEL, "src-tauri", "daten", "orte.tsv"), "utf8").split("\n")) {
  const f = z.split("\t");
  if (f[0] === "L") laenderNamen.set(f[1], f[2]);
  else if (f[0] === "R") regionenNamen.set(f[1], f[2]);
  else if (f[0] === "O") orte.push({ name: f[2], b: Number(f[3]), l: Number(f[4]), land: f[5], region: f[6], ew: Number(f[7]) });
}

// ---- Flächen und Linien ----
uebernehmen("ne_10m_land", "land");
uebernehmen("ne_10m_lakes", "seen", (p) => ({ z: p.min_zoom ?? 0 }));
uebernehmen("ne_10m_rivers_lake_centerlines", "fluesse", (p) => (p.featurecla === "Lake Centerline" ? null : { z: p.min_zoom ?? 0 }));
uebernehmen("ne_10m_admin_0_boundary_lines_land", "grenzen");
uebernehmen("ne_10m_admin_1_states_provinces_lines", "regionsgrenzen", (p) => ({ z: p.MIN_ZOOM ?? 0 }));
const STRASSEN = new Set(["Major Highway", "Secondary Highway", "Beltway", "Bypass"]);
uebernehmen("ne_10m_roads", "strassen", (p) =>
  STRASSEN.has(p.type) && p.scalerank <= 8 ? { z: p.min_zoom ?? 0, h: p.type === "Major Highway" || p.expressway === 1 ? 1 : 0 } : null,
);

// ---- Beschriftungen ----
// Länder: Lage und Zoomstufen aus Natural Earth, Name deutsch aus dem Ortsverzeichnis
const laender = [];
for (const f of lesen("ne_10m_admin_0_countries")) {
  const p = f.properties;
  const kuerzel = p.ISO_A2_EH !== "-99" ? p.ISO_A2_EH : p.ISO_A2;
  const name = laenderNamen.get(kuerzel) ?? p.NAME_DE ?? p.NAME;
  // Kleine Länder und Gebiete (Monaco, Vatikanstadt, Gibraltar …) erst beim Heranzoomen beschriften
  const rang = p.LABELRANK ?? 5;
  const z = Math.max(1, Math.floor(p.MIN_LABEL ?? 2) - 1, rang >= 6 ? 7.5 : rang >= 5 ? 5 : 0);
  laender.push(punkt(p.LABEL_X, p.LABEL_Y, { n: name, z, r: rang }));
}
schreiben("laender", laender);

// Seen mit deutschem Namen (Bodensee, Gardasee …): Beschriftung am Mittelpunkt des größten Rings
const seen = [];
for (const f of lesen("ne_10m_lakes")) {
  const p = f.properties;
  const name = p.name_de || p.name;
  if (!name || !f.geometry) continue;
  const ringe = f.geometry.type === "Polygon" ? [f.geometry.coordinates[0]] : f.geometry.coordinates.map((x) => x[0]);
  const ring = ringe.sort((a, b) => b.length - a.length)[0];
  const x = ring.reduce((s, q) => s + q[0], 0) / ring.length;
  const y = ring.reduce((s, q) => s + q[1], 0) / ring.length;
  seen.push(punkt(x, y, { n: name, z: Math.max(4, Math.floor(p.min_label ?? 6)) }));
}
schreiben("seenamen", seen);

// Regionen: Schwerpunkt der Orte (nach Einwohnern gewichtet) – passt genau zur Einteilung der Fotos
const regionen = new Map();
for (const o of orte) {
  if (!o.region || o.region === "00") continue;
  const k = `${o.land}.${o.region}`;
  const g = Math.max(o.ew, 1000);
  const r = regionen.get(k) ?? { x: 0, y: 0, g: 0, ew: 0 };
  r.x += o.l * g;
  r.y += o.b * g;
  r.g += g;
  r.ew += o.ew;
  regionen.set(k, r);
}
const regionPunkte = [];
for (const [k, r] of regionen) {
  const name = regionenNamen.get(k);
  if (!name) continue;
  regionPunkte.push(punkt(r.x / r.g, r.y / r.g, { n: name, e: r.ew }));
}
schreiben("regionen", regionPunkte);

// Städte und Orte: je größer, desto früher sichtbar. In den Lieblingsländern auch kleine Orte.
const NAH = new Set(["DE", "AT", "CH", "IT", "HR", "SI", "FR", "NL", "BE", "LU", "DK", "CZ", "PL", "ES", "PT", "GR"]);
const ortPunkte = [];
for (const o of orte) {
  if (o.ew < (NAH.has(o.land) ? 3000 : 20000)) continue;
  const k = o.ew >= 1_000_000 ? 1 : o.ew >= 300_000 ? 2 : o.ew >= 100_000 ? 3 : o.ew >= 30_000 ? 4 : o.ew >= 10_000 ? 5 : 6;
  ortPunkte.push(punkt(o.l, o.b, { n: o.name, k, e: o.ew }));
}
schreiben("orte", ortPunkte);
