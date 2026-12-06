// Aussehen der Übersichtskarte (MapLibre-Stil). Alle Daten liegen im Programm (public/karte/),
// die Schrift ist die mitgelieferte Atkinson Hyperlegible – es wird nichts aus dem Internet geladen.
import type { StyleSpecification, ExpressionSpecification } from "maplibre-gl";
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

export function kartenstil(dunkel: boolean): StyleSpecification {
  const f = dunkel ? DUNKEL : HELL;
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
        filter: ["<=", ["get", "k"], ["step", ["zoom"], 1, 5, 2, 6, 3, 7, 4, 8, 5, 9, 6]],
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
