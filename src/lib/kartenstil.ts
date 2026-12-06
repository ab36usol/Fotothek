// Aussehen der Übersichtskarte (MapLibre-Stil). Alle Daten liegen im Programm (public/karte/),
// die Schrift ist die mitgelieferte Atkinson Hyperlegible – es wird nichts aus dem Internet geladen.
// Detailkarten (Kartenpakete, OpenStreetMap) kommen über das eigene Protokoll „foto“ aus Dateien der Bibliothek.
import type { StyleSpecification, ExpressionSpecification, LayerSpecification } from "maplibre-gl";
import { kachelAdresse, type KartenPaket } from "./api";
import schriftNormal from "@fontsource/atkinson-hyperlegible/files/atkinson-hyperlegible-latin-400-normal.woff2?url";
import schriftNormalExt from "@fontsource/atkinson-hyperlegible/files/atkinson-hyperlegible-latin-ext-400-normal.woff2?url";
import schriftFett from "@fontsource/atkinson-hyperlegible/files/atkinson-hyperlegible-latin-700-normal.woff2?url";
import schriftFettExt from "@fontsource/atkinson-hyperlegible/files/atkinson-hyperlegible-latin-ext-700-normal.woff2?url";

const LATEIN = ["U+0000-00FF", "U+0131", "U+0152-0153", "U+02BB-02BC", "U+02C6", "U+02DA", "U+02DC", "U+2000-206F", "U+20AC", "U+2122"];
const LATEIN_EXT = ["U+0100-02BA", "U+02BD-02C5", "U+02C7-02CC", "U+02CE-02D7", "U+02DD-02FF", "U+1E00-1E9F", "U+1EF2-1EFF", "U+2C60-2C7F", "U+A720-A7FF"];

const NORMAL = "Atkinson Normal";
const FETT = "Atkinson Fett";

interface Farben {
  wasser: string;
  land: string;
  fluss: string;
  grenze: string;
  region: string;
  strasse: string;
  autobahn: string;
  text: string;
  textLeise: string;
  wasserText: string;
  halo: string;
  // Detailkarten
  wald: string;
  gruen: string;
  acker: string;
  siedlung: string;
  gewerbe: string;
  fels: string;
  strasseKlein: string;
  strasseRand: string;
  weg: string;
  bahn: string;
}

const HELL: Farben = {
  wasser: "#b4d2ea",
  land: "#f4f1ea",
  fluss: "#9cc2e2",
  grenze: "#7c818a",
  region: "#b4aea4",
  strasse: "#e6c99a",
  autobahn: "#dca865",
  text: "#1c2430",
  textLeise: "#4a5260",
  wasserText: "#2f5f8a",
  halo: "#ffffff",
  wald: "#cfe2bf",
  gruen: "#dcebcc",
  acker: "#f1eee2",
  siedlung: "#ebe5da",
  gewerbe: "#e6dfe6",
  fels: "#e8e2d4",
  strasseKlein: "#ffffff",
  strasseRand: "#cfc6b6",
  weg: "#a3947c",
  bahn: "#8e929a",
};

const DUNKEL: Farben = {
  wasser: "#1a2836",
  land: "#2a2d31",
  fluss: "#2c4a66",
  grenze: "#9aa1ab",
  region: "#555b63",
  strasse: "#5c5040",
  autobahn: "#806446",
  text: "#eef1f5",
  textLeise: "#c3cad3",
  wasserText: "#9cc2e2",
  halo: "#121417",
  wald: "#2c3a2b",
  gruen: "#2f3a2e",
  acker: "#2d2f31",
  siedlung: "#33353a",
  gewerbe: "#37343c",
  fels: "#35332f",
  strasseKlein: "#4b5058",
  strasseRand: "#1b1d21",
  weg: "#7d7566",
  bahn: "#80868f",
};

/** Ist die Oberfläche gerade dunkel? (an der Hintergrundfarbe erkannt) */
export function dunkelAktiv(): boolean {
  const hg = getComputedStyle(document.documentElement).getPropertyValue("--hg").trim();
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hg);
  if (!m) return false;
  const [r, g, b] = [m[1], m[2], m[3]].map((x) => parseInt(x, 16));
  return 0.299 * r + 0.587 * g + 0.114 * b < 128;
}

/** Element sichtbar ab Zoomstufe `z` (Eigenschaft der Daten) */
const abZoom = (versatz = 0): ExpressionSpecification => ["<=", ["get", "z"], ["+", ["zoom"], versatz]];

/** Ab dieser Zoomstufe zeigen Detailkarten ihre Flächen und Straßen */
const DETAIL_AB = 7;
/** Ab hier ersetzen die Ortsnamen der Detailkarten die der Übersichtskarte */
const DETAIL_ORTE_AB = 8;

const NAME: ExpressionSpecification = ["coalesce", ["get", "name:de"], ["get", "name"]];
const breite = (stufen: [number, number][]): ExpressionSpecification =>
  ["interpolate", ["exponential", 1.6], ["zoom"], ...stufen.flat()] as ExpressionSpecification;
const art = (...arten: string[]): ExpressionSpecification => ["in", ["get", "kind"], ["literal", arten]];

/** Straßenklassen: Art, ab Zoom, Breiten (Zoom → Pixel), Farbe */
function strassenKlassen(f: Farben) {
  return [
    { art: ["other"], ab: 14, b: breite([[14, 1.2], [17, 5]]), farbe: f.strasseKlein, rand: true },
    { art: ["minor_road"], ab: 12, b: breite([[12, 0.6], [14, 2.6], [17, 9]]), farbe: f.strasseKlein, rand: true },
    { art: ["medium_road"], ab: 10, b: breite([[10, 0.8], [14, 3.6], [17, 11]]), farbe: f.strasseKlein, rand: true },
    { art: ["major_road"], ab: DETAIL_AB, b: breite([[7, 0.6], [10, 1.6], [14, 5], [17, 13]]), farbe: f.strasse, rand: true },
    { art: ["highway"], ab: DETAIL_AB, b: breite([[7, 1], [10, 2.4], [14, 7], [17, 16]]), farbe: f.autobahn, rand: true },
  ];
}

/** Flächen, Linien und Namen der Detailkarten (je Ebene alle Pakete, damit Straßen über allen Flächen liegen) */
function detailEbenen(pakete: KartenPaket[], f: Farben) {
  const unten: LayerSpecification[] = [];
  const oben: LayerSpecification[] = [];
  const quelle = (p: KartenPaket) => `detail-${p.nr}`;
  const jePaket = (ziel: LayerSpecification[], bauen: (q: string, id: string) => LayerSpecification) => {
    for (const p of pakete) ziel.push(bauen(quelle(p), `${quelle(p)}`));
  };
  const einblenden: ExpressionSpecification = ["interpolate", ["linear"], ["zoom"], DETAIL_AB, 0, DETAIL_AB + 0.8, 1];
  const flaeche: ExpressionSpecification = ["==", ["geometry-type"], "Polygon"];
  const linie: ExpressionSpecification = ["==", ["geometry-type"], "LineString"];

  jePaket(unten, (q, id) => ({
    id: `${id}-erde`, type: "fill", source: q, "source-layer": "earth", minzoom: DETAIL_AB, filter: flaeche,
    paint: { "fill-color": f.land, "fill-opacity": einblenden },
  }));
  jePaket(unten, (q, id) => ({
    id: `${id}-nutzung`, type: "fill", source: q, "source-layer": "landuse", minzoom: DETAIL_AB,
    filter: ["all", flaeche, art("forest", "wood", "scrub", "park", "grass", "grassland", "meadow", "garden", "pitch", "playground", "golf_course", "recreation_ground", "village_green", "cemetery", "nature_reserve", "farmland", "farmyard", "orchard", "vineyard", "allotments", "residential", "industrial", "commercial", "retail", "railway", "military", "bare_rock", "beach", "sand", "scree", "glacier")],
    paint: {
      "fill-color": [
        "match", ["get", "kind"],
        ["forest", "wood"], f.wald,
        ["farmland", "farmyard", "orchard", "vineyard", "allotments"], f.acker,
        ["residential"], f.siedlung,
        ["industrial", "commercial", "retail", "railway", "military"], f.gewerbe,
        ["bare_rock", "beach", "sand", "scree", "glacier"], f.fels,
        f.gruen,
      ],
      "fill-opacity": einblenden,
    },
  }));
  jePaket(unten, (q, id) => ({
    id: `${id}-wasser`, type: "fill", source: q, "source-layer": "water", minzoom: DETAIL_AB, filter: flaeche,
    paint: { "fill-color": f.wasser, "fill-opacity": einblenden },
  }));
  jePaket(unten, (q, id) => ({
    id: `${id}-fluesse`, type: "line", source: q, "source-layer": "water", minzoom: DETAIL_AB,
    filter: ["all", linie, art("river", "canal", "stream", "ditch", "drain")],
    layout: { "line-cap": "round", "line-join": "round" },
    paint: {
      "line-color": f.fluss,
      // Flüsse und Kanäle breiter als Bäche (je Zoomstufe eine Auswahl – MapLibre erlaubt nur eine Zoom-Kurve)
      "line-width": [
        "interpolate", ["exponential", 1.6], ["zoom"],
        7, ["match", ["get", "kind"], ["river", "canal"], 1, 0],
        12, ["match", ["get", "kind"], ["river", "canal"], 2.5, 0.8],
        17, ["match", ["get", "kind"], ["river", "canal"], 8, 3],
      ],
    },
  }));
  jePaket(unten, (q, id) => ({
    id: `${id}-regionsgrenzen`, type: "line", source: q, "source-layer": "boundaries", minzoom: DETAIL_AB, filter: art("region"),
    paint: { "line-color": f.region, "line-width": breite([[7, 1], [14, 2]]), "line-dasharray": [3, 2] },
  }));
  jePaket(unten, (q, id) => ({
    id: `${id}-grenzen`, type: "line", source: q, "source-layer": "boundaries", minzoom: DETAIL_AB, filter: art("country"),
    layout: { "line-join": "round" },
    paint: { "line-color": f.grenze, "line-width": breite([[7, 1.6], [14, 3]]) },
  }));
  // Straßen: erst alle Ränder, dann alle Füllungen (Kreuzungen sehen so sauber aus); Tunnel blass
  const klassen = strassenKlassen(f);
  const tunnel: ExpressionSpecification = ["case", ["boolean", ["get", "is_tunnel"], false], 0.45, 1];
  for (const k of klassen) {
    jePaket(unten, (q, id) => ({
      id: `${id}-rand-${k.art[0]}`, type: "line", source: q, "source-layer": "roads", minzoom: Math.max(k.ab, 11),
      filter: art(...k.art),
      layout: { "line-cap": "round", "line-join": "round" },
      paint: { "line-color": f.strasseRand, "line-gap-width": k.b, "line-width": breite([[11, 0.5], [14, 1], [17, 1.6]]), "line-opacity": tunnel },
    }));
  }
  jePaket(unten, (q, id) => ({
    id: `${id}-wege`, type: "line", source: q, "source-layer": "roads", minzoom: 13, filter: art("path"),
    paint: { "line-color": f.weg, "line-width": breite([[13, 0.6], [17, 2]]), "line-dasharray": [2, 1.5] },
  }));
  jePaket(unten, (q, id) => ({
    id: `${id}-bahn`, type: "line", source: q, "source-layer": "roads", minzoom: 9, filter: art("rail"),
    paint: { "line-color": f.bahn, "line-width": breite([[9, 0.6], [14, 1.6], [17, 3]]), "line-opacity": tunnel },
  }));
  for (const k of klassen) {
    jePaket(unten, (q, id) => ({
      id: `${id}-strasse-${k.art[0]}`, type: "line", source: q, "source-layer": "roads", minzoom: k.ab,
      filter: art(...k.art),
      layout: { "line-cap": "round", "line-join": "round" },
      paint: { "line-color": k.farbe, "line-width": k.b, "line-opacity": tunnel },
    }));
  }

  // Namen
  jePaket(oben, (q, id) => ({
    id: `${id}-flussnamen`, type: "symbol", source: q, "source-layer": "water", minzoom: 12,
    filter: ["all", linie, art("river", "canal")],
    layout: { "symbol-placement": "line", "text-field": NAME, "text-font": [NORMAL], "text-size": 14, "text-letter-spacing": 0.05 },
    paint: { "text-color": f.wasserText, "text-halo-color": f.halo, "text-halo-width": 1.4 },
  }));
  jePaket(oben, (q, id) => ({
    id: `${id}-strassennamen`, type: "symbol", source: q, "source-layer": "roads", minzoom: 13,
    filter: ["all", art("highway", "major_road", "medium_road", "minor_road", "other"), ["has", "name"]],
    layout: { "symbol-placement": "line", "text-field": NAME, "text-font": [NORMAL], "text-size": ["interpolate", ["linear"], ["zoom"], 13, 12, 17, 15], "symbol-spacing": 300 },
    paint: { "text-color": f.textLeise, "text-halo-color": f.halo, "text-halo-width": 1.6 },
  }));
  jePaket(oben, (q, id) => ({
    id: `${id}-orte`, type: "symbol", source: q, "source-layer": "places", minzoom: DETAIL_ORTE_AB,
    filter: ["all", art("locality", "neighbourhood", "macrohood"), ["<=", ["get", "min_zoom"], ["+", ["zoom"], 0.5]]],
    layout: {
      "text-field": NAME,
      "text-font": [NORMAL],
      "text-size": ["match", ["get", "kind"], "locality", ["interpolate", ["linear"], ["get", "population_rank"], 6, 13, 10, 15, 14, 18], 13],
      "text-max-width": 8,
      "text-padding": 4,
      "symbol-sort-key": ["-", 20, ["get", "population_rank"]],
    },
    paint: {
      "text-color": ["match", ["get", "kind"], "locality", f.text, f.textLeise],
      "text-halo-color": f.halo,
      "text-halo-width": 1.6,
    },
  }));
  return { unten, oben };
}

export function kartenstil(dunkel: boolean, pakete: KartenPaket[] = []): StyleSpecification {
  const f = dunkel ? DUNKEL : HELL;
  const detail = detailEbenen(pakete, f);
  // Gebiete mit Detailkarte: dort ab DETAIL_ORTE_AB die Ortsnamen der Übersichtskarte weglassen (sonst doppelt)
  const gebiet = { type: "MultiPolygon" as const, coordinates: pakete.flatMap((p) => p.gebiet.coordinates) };
  const ohneDetail: ExpressionSpecification[] = pakete.length
    ? [["any", ["<", ["zoom"], DETAIL_ORTE_AB], ["!", ["within", gebiet]]]]
    : [];
  const daten = (name: string) => new URL(`/karte/${name}.json`, location.href).href;
  const quelle = (name: string, maxzoom = 10) => ({ type: "geojson" as const, data: daten(name), maxzoom, tolerance: 0.5 });
  const voll = (pfad: string) => new URL(pfad, location.href).href;

  return {
    version: 8,
    "font-faces": {
      [NORMAL]: [
        { url: voll(schriftNormal), "unicode-range": LATEIN },
        { url: voll(schriftNormalExt), "unicode-range": LATEIN_EXT },
      ],
      [FETT]: [
        { url: voll(schriftFett), "unicode-range": LATEIN },
        { url: voll(schriftFettExt), "unicode-range": LATEIN_EXT },
      ],
    },
    sources: {
      land: quelle("land"),
      seen: quelle("seen"),
      fluesse: quelle("fluesse"),
      grenzen: quelle("grenzen"),
      regionsgrenzen: quelle("regionsgrenzen"),
      strassen: quelle("strassen"),
      laender: quelle("laender", 6),
      seenamen: quelle("seenamen", 8),
      regionen: quelle("regionen", 8),
      orte: quelle("orte", 9),
      ...Object.fromEntries(
        pakete.map((p) => [
          `detail-${p.nr}`,
          { type: "vector" as const, tiles: [kachelAdresse(p.nr)], minzoom: p.min_zoom, maxzoom: p.max_zoom, bounds: p.grenzen },
        ]),
      ),
    },
    layers: [
      { id: "wasser", type: "background", paint: { "background-color": f.wasser } },
      { id: "land", type: "fill", source: "land", paint: { "fill-color": f.land } },
      { id: "seen", type: "fill", source: "seen", filter: abZoom(1), paint: { "fill-color": f.wasser } },
      {
        id: "fluesse",
        type: "line",
        source: "fluesse",
        minzoom: 3,
        filter: abZoom(1),
        paint: { "line-color": f.fluss, "line-width": ["interpolate", ["linear"], ["zoom"], 3, 0.6, 8, 2] },
      },
      {
        id: "regionsgrenzen",
        type: "line",
        source: "regionsgrenzen",
        minzoom: 4,
        filter: abZoom(1),
        paint: { "line-color": f.region, "line-width": ["interpolate", ["linear"], ["zoom"], 4, 0.5, 9, 1.4], "line-dasharray": [3, 2] },
      },
      {
        id: "strassen",
        type: "line",
        source: "strassen",
        minzoom: 5,
        filter: abZoom(0),
        layout: { "line-cap": "round", "line-join": "round" },
        paint: {
          "line-color": ["case", ["==", ["get", "h"], 1], f.autobahn, f.strasse],
          "line-width": ["interpolate", ["linear"], ["zoom"], 5, 0.6, 10, ["case", ["==", ["get", "h"], 1], 3, 1.8]],
        },
      },
      {
        id: "grenzen",
        type: "line",
        source: "grenzen",
        layout: { "line-join": "round" },
        paint: { "line-color": f.grenze, "line-width": ["interpolate", ["linear"], ["zoom"], 1, 0.6, 6, 1.6, 10, 2.4] },
      },
      ...detail.unten,
      {
        id: "seenamen",
        type: "symbol",
        source: "seenamen",
        minzoom: 5,
        filter: abZoom(0),
        layout: { "text-field": ["get", "n"], "text-font": [NORMAL], "text-size": 14, "text-max-width": 8 },
        paint: { "text-color": f.wasserText, "text-halo-color": f.halo, "text-halo-width": 1.2 },
      },
      {
        id: "regionen",
        type: "symbol",
        source: "regionen",
        minzoom: 4.5,
        maxzoom: 8.5,
        layout: {
          "text-field": ["get", "n"],
          "text-font": [NORMAL],
          "text-size": ["interpolate", ["linear"], ["zoom"], 5, 13, 8, 16],
          "text-letter-spacing": 0.08,
          "text-max-width": 8,
          "symbol-sort-key": ["-", 0, ["get", "e"]],
          "text-padding": 6,
        },
        paint: { "text-color": f.textLeise, "text-halo-color": f.halo, "text-halo-width": 1.4 },
      },
      {
        id: "orte",
        type: "symbol",
        source: "orte",
        minzoom: 3,
        // Große Städte früh, kleine Orte erst beim Heranzoomen
        filter: ["all", ["<=", ["get", "k"], ["step", ["zoom"], 1, 5, 2, 6, 3, 7, 4, 8, 5, 9, 6]], ...ohneDetail],
        layout: {
          "text-field": ["get", "n"],
          "text-font": [NORMAL],
          "text-size": ["interpolate", ["linear"], ["get", "k"], 1, 17, 6, 14],
          "text-max-width": 8,
          "symbol-sort-key": ["-", 0, ["get", "e"]],
          "text-padding": 4,
        },
        paint: { "text-color": f.text, "text-halo-color": f.halo, "text-halo-width": 1.6 },
      },
      ...detail.oben,
      {
        id: "laender",
        type: "symbol",
        source: "laender",
        maxzoom: 7,
        filter: abZoom(0.5),
        layout: {
          "text-field": ["get", "n"],
          "text-font": [FETT],
          // Große Länder groß, kleine (Rang ab 5: Monaco, Vatikanstadt …) deutlich kleiner
          "text-size": ["interpolate", ["linear"], ["zoom"], 1, ["case", [">", ["get", "r"], 3], 12, 14], 5, ["case", [">=", ["get", "r"], 5], 14, 20]],
          "text-max-width": 7,
          "symbol-sort-key": ["get", "r"],
          "text-transform": "none",
        },
        paint: { "text-color": f.text, "text-halo-color": f.halo, "text-halo-width": 1.8 },
      },
    ],
  };
}
