// Erzeugt ein Kartenpaket (Detailkarte für eine Gegend) für die Fotothek.
// Nur für Entwickler. Dieses Werkzeug lädt die Gegend EINMALIG aus der Protomaps-Weltkarte (OpenStreetMap-Daten,
// Lizenz ODbL, © OpenStreetMap-Mitwirkende). Die Fotothek selbst lädt nie etwas herunter.
//
// Quelle: eine aktuelle Weltkarte im PMTiles-Format, Liste der Stände unter
//   (Ausnahme Datenschutz-Prüfung: nur Kommentar) https://build.protomaps.com/  →  z. B. …/20261206.pmtiles
// Grenzen der Gegenden: Natural Earth (rohdaten/naturalearth/, siehe scripts/karte-vorbereiten.mjs).
//
// Aufruf:
//   node scripts/kartenpaket.mjs <Gegend> --quelle <Adresse der .pmtiles> --ziel <Ordner> [--maxzoom 14]
//   node scripts/kartenpaket.mjs --pruefen <paket.pmtiles> --quelle <Adresse>   (Stichprobe gegen die Quelle)
// Gegenden: Deutschland, Süddeutschland (Bayern + Baden-Württemberg), Bayern, Österreich, Kroatien, Norditalien, Toskana
//
// --quelle darf auch eine Datei auf dem PC sein, z. B. ein vorhandenes größeres Kartenpaket: Dann wird die Gegend daraus
// ausgeschnitten, ganz ohne Internet (Stand und Quelle werden aus dem Paket übernommen). Beispiel Handy-Karte:
//   node scripts/kartenpaket.mjs Süddeutschland --quelle "<Ordner>/Deutschland.pmtiles" --ziel <Ordner>
//
// Paket = PMTiles v3 mit Vektorkacheln; Häuser und Geschäfte („buildings“, „pois“) weggelassen; in den Metadaten unter
// „fotothek“: Art, Version, Name, Gebiet (Umriss), Stand, Stufe.
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, readSync, renameSync, rmSync, writeSync } from "node:fs";
import { gunzipSync, gzipSync, constants as zc } from "node:zlib";
import { createHash } from "node:crypto";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const WURZEL = join(dirname(fileURLToPath(import.meta.url)), "..");
const NE = join(WURZEL, "rohdaten", "naturalearth");
const WEGLASSEN = new Set(["buildings", "pois"]);
const MIN_ZOOM = 5;
const RESERVIERT = 16384; // Kopf + Wurzelverzeichnis (PMTiles: muss in die ersten 16 KiB passen)

// ---------- Aufruf ----------
const args = process.argv.slice(2);
const opt = (n, s) => {
  const i = args.indexOf(n);
  return i >= 0 ? args[i + 1] : s;
};
const QUELLE = opt("--quelle");
if (!QUELLE) fehler("Bitte --quelle <Adresse der Protomaps-Karte> angeben.");
function fehler(t) {
  console.error(t);
  process.exit(1);
}

// ---------- Lesen (Quelle über HTTP-Bereiche, Paket aus Datei) ----------
let geladen = 0;
async function httpBereich(off, len) {
  for (let versuch = 0; ; versuch++) {
    try {
      const r = await fetch(QUELLE, { headers: { Range: `bytes=${off}-${off + len - 1}` } });
      if (r.status !== 206) throw new Error("Antwort " + r.status);
      const b = Buffer.from(await r.arrayBuffer());
      if (b.length !== len) throw new Error("unvollständig");
      geladen += b.length;
      return b;
    } catch (e) {
      if (versuch >= 6) throw e;
      await new Promise((ok) => setTimeout(ok, 2000 * (versuch + 1)));
    }
  }
}
/** Lesen aus der Quelle: Datei auf dem PC (ohne Internet) oder Adresse */
const QUELLE_DATEI = existsSync(QUELLE);
let quellDatei;
function quellLeser() {
  if (!QUELLE_DATEI) return httpBereich;
  quellDatei ??= openSync(QUELLE, "r");
  const lesen = dateiBereich(quellDatei);
  return async (off, len) => {
    const b = await lesen(off, len);
    geladen += b.length;
    return b;
  };
}
function dateiBereich(fd) {
  return async (off, len) => {
    const b = Buffer.alloc(len);
    readSync(fd, b, 0, len, off);
    return b;
  };
}

function varintLeser(buf) {
  let p = 0;
  return {
    v() {
      let x = 0, f = 1, b;
      do {
        b = buf[p++];
        x += (b & 0x7f) * f;
        f *= 128;
      } while (b & 0x80);
      return x;
    },
  };
}
const entpacken = (b, art) => (art === 2 ? gunzipSync(b) : b);

async function oeffnen(lesen) {
  const k = await lesen(0, 127);
  if (k.toString("latin1", 0, 7) !== "PMTiles" || k[7] !== 3) throw new Error("kein PMTiles v3");
  const u = (o) => Number(k.readBigUInt64LE(o));
  const h = {
    rootOff: u(8), rootLen: u(16), metaOff: u(24), metaLen: u(32), leafOff: u(40), leafLen: u(48),
    dataOff: u(56), dataLen: u(64), intern: k[97], kachel: k[98], art: k[99], minZoom: k[100], maxZoom: k[101],
  };
  const verzeichnis = (buf) => {
    const r = varintLeser(entpacken(buf, h.intern));
    const n = r.v();
    const e = Array.from({ length: n }, () => ({ id: 0, lauf: 0, len: 0, off: 0 }));
    let id = 0;
    for (const x of e) x.id = id += r.v();
    for (const x of e) x.lauf = r.v();
    for (const x of e) x.len = r.v();
    e.forEach((x, i) => {
      const o = r.v();
      x.off = o === 0 && i > 0 ? e[i - 1].off + e[i - 1].len : o - 1;
    });
    return e;
  };
  const wurzel = verzeichnis(await lesen(h.rootOff, h.rootLen));
  const blaetter = new Map();
  const blatt = async (off, len) => {
    const k2 = `${off}:${len}`;
    if (!blaetter.has(k2)) blaetter.set(k2, verzeichnis(await lesen(h.leafOff + off, len)));
    return blaetter.get(k2);
  };
  /** sortierte Kachelnummern → gefundene Kacheln {id, off, len} (off relativ zum Datenbereich) */
  async function suchen(ids, eintraege = wurzel, aus = []) {
    let j = 0;
    for (let i = 0; i < eintraege.length && j < ids.length; i++) {
      const e = eintraege[i];
      const bis = i + 1 < eintraege.length ? eintraege[i + 1].id : Infinity;
      while (j < ids.length && ids[j] < e.id) j++;
      const start = j;
      while (j < ids.length && ids[j] < bis) j++;
      if (start === j) continue;
      if (e.lauf === 0) await suchen(ids.slice(start, j), await blatt(e.off, e.len), aus);
      else for (let q = start; q < j; q++) if (ids[q] < e.id + e.lauf) aus.push({ id: ids[q], off: e.off, len: e.len });
    }
    return aus;
  }
  const metadaten = async () => JSON.parse(entpacken(await lesen(h.metaOff, h.metaLen), h.intern).toString("utf8"));
  const kachel = async (t) => entpacken(await lesen(h.dataOff + t.off, t.len), h.kachel);
  return { h, suchen, metadaten, kachel, lesen };
}

// ---------- Kachelnummern ----------
function kachelId(z, x, y) {
  let acc = 0;
  for (let i = 0; i < z; i++) acc += 4 ** i;
  const n = 2 ** z;
  let d = 0;
  for (let s = n / 2; s >= 1; s /= 2) {
    const rx = (x & s) > 0 ? 1 : 0;
    const ry = (y & s) > 0 ? 1 : 0;
    d += s * s * ((3 * rx) ^ ry);
    if (ry === 0) {
      if (rx === 1) {
        x = n - 1 - x;
        y = n - 1 - y;
      }
      [x, y] = [y, x];
    }
  }
  return acc + d;
}

// ---------- Gegenden ----------
const NORDITALIEN = ["Valle d'Aosta", "Piemonte", "Lombardia", "Trentino-Alto Adige", "Liguria", "Emilia-Romagna", "Veneto", "Friuli-Venezia Giulia"];
function gegend(name) {
  const geo = (d) => JSON.parse(readFileSync(join(NE, d), "utf8")).features;
  const land = (a3) => geo("ne_10m_admin_0_countries.geojson").filter((f) => f.properties.ADM0_A3 === a3);
  const prov = () => geo("ne_10m_admin_1_states_provinces.geojson");
  const f = {
    Deutschland: () => land("DEU"),
    "Österreich": () => land("AUT"),
    Kroatien: () => land("HRV"),
    Bayern: () => prov().filter((p) => p.properties.iso_3166_2 === "DE-BY"),
    "Süddeutschland": () => prov().filter((p) => ["DE-BY", "DE-BW"].includes(p.properties.iso_3166_2)),
    Norditalien: () => prov().filter((p) => p.properties.adm0_a3 === "ITA" && NORDITALIEN.includes(p.properties.region)),
    Toskana: () => prov().filter((p) => p.properties.adm0_a3 === "ITA" && p.properties.region === "Toscana"),
  }[name];
  if (!f) fehler(`Unbekannte Gegend „${name}“. Möglich: Deutschland, Süddeutschland, Bayern, Österreich, Kroatien, Norditalien, Toskana`);
  return f();
}
const ringe = (f) => (f.geometry.type === "Polygon" ? f.geometry.coordinates : f.geometry.coordinates.flat());
const breiteZuY = (b, n) => ((1 - Math.log(Math.tan(Math.PI / 4 + (b * Math.PI) / 360)) / Math.PI) / 2) * n;
const yZuBreite = (y, n) => (Math.atan(Math.sinh(Math.PI * (1 - (2 * y) / n))) * 180) / Math.PI;

function grenzen(features) {
  let lMin = 180, lMax = -180, bMin = 90, bMax = -90;
  for (const f of features)
    for (const r of ringe(f))
      for (const [l, b] of r) {
        lMin = Math.min(lMin, l); lMax = Math.max(lMax, l); bMin = Math.min(bMin, b); bMax = Math.max(bMax, b);
      }
  return { lMin, lMax, bMin, bMax };
}

/** Kacheln einer Zoomstufe, die die Gegend berühren (Abtastung oben/Mitte/unten jeder Zeile, plus Nachbarn ±1 in x) */
function kacheln(features, z) {
  const n = 2 ** z;
  const g = grenzen(features);
  const y0 = Math.floor(breiteZuY(g.bMax, n));
  const y1 = Math.floor(breiteZuY(g.bMin, n));
  const ids = [];
  for (let y = y0; y <= y1; y++) {
    const xs = new Set();
    for (const t of [0.02, 0.5, 0.98]) {
      const b = yZuBreite(y + t, n);
      for (const f of features) {
        const s = [];
        for (const r of ringe(f))
          for (let i = 0, k = r.length - 1; i < r.length; k = i++) {
            const [l1, b1] = r[i], [l2, b2] = r[k];
            if (b1 > b !== b2 > b) s.push(l1 + ((b - b1) * (l2 - l1)) / (b2 - b1));
          }
        s.sort((a, c) => a - c);
        for (let i = 0; i + 1 < s.length; i += 2) {
          const xa = Math.floor(((s[i] + 180) / 360) * n);
          const xb = Math.floor(((s[i + 1] + 180) / 360) * n);
          for (let x = xa; x <= xb; x++) xs.add(x);
        }
      }
    }
    for (const x of xs) ids.push(kachelId(z, x, y));
  }
  return ids;
}

/** Umriss fürs Paket: Koordinaten auf 3 Stellen, aufeinanderfolgende Doppelte weg */
function umriss(features) {
  const polys = [];
  for (const f of features) {
    const ps = f.geometry.type === "Polygon" ? [f.geometry.coordinates] : f.geometry.coordinates;
    for (const p of ps) {
      const neu = p.map((r) => {
        const aus = [];
        for (const [l, b] of r) {
          const q = [Math.round(l * 1000) / 1000, Math.round(b * 1000) / 1000];
          const v = aus[aus.length - 1];
          if (!v || v[0] !== q[0] || v[1] !== q[1]) aus.push(q);
        }
        return aus;
      });
      if (neu[0].length >= 4) polys.push(neu);
    }
  }
  return { type: "MultiPolygon", coordinates: polys };
}

// ---------- Kachel bearbeiten: Ebenen weglassen ----------
function ebenenFiltern(buf) {
  const teile = [];
  let p = 0;
  const v = () => {
    let x = 0, f = 1, b;
    do {
      b = buf[p++];
      x += (b & 0x7f) * f;
      f *= 128;
    } while (b & 0x80);
    return x;
  };
  while (p < buf.length) {
    const start = p;
    const tag = v();
    if ((tag & 7) !== 2) throw new Error("unerwarteter Inhalt in einer Kachel");
    const len = v();
    const inhalt = p;
    p += len;
    if (tag >> 3 === 3 && WEGLASSEN.has(ebenenName(buf, inhalt, p))) continue;
    teile.push(buf.subarray(start, p));
  }
  return Buffer.concat(teile);
}
function ebenenName(buf, von, bis) {
  let q = von;
  const w = () => {
    let x = 0, f = 1, b;
    do {
      b = buf[q++];
      x += (b & 0x7f) * f;
      f *= 128;
    } while (b & 0x80);
    return x;
  };
  while (q < bis) {
    const t = w();
    const art = t & 7;
    if (art === 2) {
      const l = w();
      if (t >> 3 === 1) return buf.toString("utf8", q, q + l);
      q += l;
    } else if (art === 0) w();
    else if (art === 5) q += 4;
    else if (art === 1) q += 8;
    else break;
  }
  return "";
}
const packen = (b) => gzipSync(b, { level: 9 });

// ---------- Verzeichnis schreiben ----------
function varints(zahlen) {
  const aus = [];
  for (let x of zahlen) {
    while (x >= 128) {
      aus.push((x % 128) | 128);
      x = Math.floor(x / 128);
    }
    aus.push(x);
  }
  return Buffer.from(aus);
}
function verzeichnisBytes(e) {
  const z = [e.length];
  let letzte = 0;
  for (const x of e) {
    z.push(x.id - letzte);
    letzte = x.id;
  }
  for (const x of e) z.push(x.lauf);
  for (const x of e) z.push(x.len);
  e.forEach((x, i) => z.push(i > 0 && x.off === e[i - 1].off + e[i - 1].len ? 0 : x.off + 1));
  return packen(varints(z));
}
function verzeichnisse(eintraege) {
  const ganz = verzeichnisBytes(eintraege);
  if (ganz.length <= RESERVIERT - 127) return { wurzel: ganz, blaetter: Buffer.alloc(0) };
  for (let groesse = 4096; ; groesse *= 2) {
    const blaetter = [];
    const wurzel = [];
    let off = 0;
    for (let i = 0; i < eintraege.length; i += groesse) {
      const b = verzeichnisBytes(eintraege.slice(i, i + groesse));
      wurzel.push({ id: eintraege[i].id, lauf: 0, len: b.length, off });
      blaetter.push(b);
      off += b.length;
    }
    const w = verzeichnisBytes(wurzel);
    if (w.length <= RESERVIERT - 127) return { wurzel: w, blaetter: Buffer.concat(blaetter) };
  }
}

// ---------- Prüfen ----------
if (args.includes("--pruefen")) {
  const datei = opt("--pruefen");
  const fd = openSync(datei, "r");
  const paket = await oeffnen(dateiBereich(fd));
  const quelle = await oeffnen(quellLeser());
  const meta = await paket.metadaten();
  console.log("Paket:", meta.fotothek?.name, "| Stand", meta.fotothek?.stand, "| Zoom", paket.h.minZoom, "–", paket.h.maxZoom);
  const ids = [];
  const features = gegend(meta.fotothek.name);
  for (let z = paket.h.minZoom; z <= paket.h.maxZoom; z++) for (const id of kacheln(features, z)) ids.push(id);
  ids.sort((a, b) => a - b);
  const alle = await paket.suchen(ids);
  if (alle.length !== ids.length) fehler(`Es fehlen Kacheln: ${ids.length - alle.length}`);
  const probe = [...alle].sort(() => Math.random() - 0.5).slice(0, 150).sort((a, b) => a.id - b.id);
  const ausQuelle = await quelle.suchen(probe.map((t) => t.id));
  let gleich = 0;
  for (let i = 0; i < probe.length; i++) {
    const a = await paket.kachel(probe[i]);
    const b = ebenenFiltern(await quelle.kachel(ausQuelle[i]));
    if (Buffer.compare(a, b) === 0) gleich++;
    else console.log("Abweichung bei Kachel", probe[i].id);
  }
  console.log(`Alle ${ids.length} Kacheln vorhanden; Stichprobe ${gleich} von ${probe.length} gleich der Quelle (ohne Häuser/Geschäfte).`);
  closeSync(fd);
  process.exit(gleich === probe.length ? 0 : 1);
}

// ---------- Erzeugen ----------
const NAME = args.find((a, i) => !a.startsWith("--") && (i === 0 || !args[i - 1].startsWith("--")));
if (!NAME) fehler("Bitte eine Gegend angeben, z. B. Deutschland");
const ZIEL = opt("--ziel");
if (!ZIEL) fehler("Bitte --ziel <Ordner> angeben.");
const MAX_ZOOM = Number(opt("--maxzoom", "14"));

const features = gegend(NAME);
const quelle = await oeffnen(quellLeser());
if (quelle.h.art !== 1) fehler("Die Quelle enthält keine Vektorkacheln.");
const qMeta = await quelle.metadaten();
console.log(`Quelle: ${QUELLE_DATEI ? `Datei (${qMeta.fotothek?.name ?? "?"}), ` : ""}Protomaps ${qMeta.version ?? "?"}, Zoom ${quelle.h.minZoom}–${quelle.h.maxZoom}`);

// 1. Welche Kacheln?
const ids = [];
for (let z = MIN_ZOOM; z <= Math.min(MAX_ZOOM, quelle.h.maxZoom); z++) for (const id of kacheln(features, z)) ids.push(id);
ids.sort((a, b) => a - b);
const gefunden = await quelle.suchen(ids);
if (gefunden.length < ids.length) console.log(`Hinweis: ${ids.length - gefunden.length} Kacheln gibt es in der Quelle nicht (Rand der Quelle).`);
console.log(`${NAME}: ${gefunden.length} Kacheln (Zoom ${MIN_ZOOM}–${MAX_ZOOM}), Verzeichnis geladen (${(geladen / 1e6).toFixed(1)} MB)`);

// 2. Inhalte in Reihenfolge der Quelle laden (zusammenhängende Bereiche in einem Rutsch)
const inhalte = [...new Map(gefunden.map((t) => [t.off, t])).values()].sort((a, b) => a.off - b.off);
const gruppen = [];
for (const t of inhalte) {
  const g = gruppen[gruppen.length - 1];
  if (g && t.off - g.ende < 65536 && t.off + t.len - g.start < 16e6) {
    g.teile.push(t);
    g.ende = Math.max(g.ende, t.off + t.len);
  } else gruppen.push({ start: t.off, ende: t.off + t.len, teile: [t] });
}
const gesamt = gruppen.reduce((s, g) => s + g.ende - g.start, 0);
console.log(`${inhalte.length} verschiedene Kacheln, ${(gesamt / 1e9).toFixed(2)} GB zu laden in ${gruppen.length} Teilen`);

mkdirSync(ZIEL, { recursive: true });
const datei = join(ZIEL, `${NAME}.pmtiles`);
const teil = datei + ".teil";
if (existsSync(teil)) rmSync(teil);
const fd = openSync(teil, "wx");
writeSync(fd, Buffer.alloc(RESERVIERT), 0, RESERVIERT, 0);

let pos = RESERVIERT; // Schreibstelle (absolut)
const nachQuelle = new Map(); // Quell-Versatz → {off,len} im Paket (relativ zum Datenbereich)
const nachInhalt = new Map(); // Prüfsumme → {off,len}
let fertig = 0;
let ladeIndex = 0;
const unterwegs = new Map();
const PARALLEL = 6;
const lesen = quellLeser();
const laden = (i) => lesen(quelle.h.dataOff + gruppen[i].start, gruppen[i].ende - gruppen[i].start);
const zeit0 = Date.now();
for (let i = 0; i < gruppen.length; i++) {
  while (ladeIndex < gruppen.length && ladeIndex < i + PARALLEL) {
    unterwegs.set(ladeIndex, laden(ladeIndex));
    ladeIndex++;
  }
  const buf = await unterwegs.get(i);
  unterwegs.delete(i);
  const g = gruppen[i];
  for (const t of g.teile) {
    const roh = entpacken(buf.subarray(t.off - g.start, t.off - g.start + t.len), quelle.h.kachel);
    const neu = packen(ebenenFiltern(roh));
    const summe = createHash("sha256").update(neu).digest("hex");
    let ziel = nachInhalt.get(summe);
    if (!ziel) {
      ziel = { off: pos - RESERVIERT, len: neu.length };
      writeSync(fd, neu, 0, neu.length, pos);
      pos += neu.length;
      nachInhalt.set(summe, ziel);
    }
    nachQuelle.set(t.off, ziel);
  }
  fertig += g.ende - g.start;
  if (i % 50 === 0 || i === gruppen.length - 1) {
    const s = (Date.now() - zeit0) / 1000;
    process.stdout.write(
      `\r${((fertig / gesamt) * 100).toFixed(1)} % geladen, Paket bisher ${((pos - RESERVIERT) / 1e6).toFixed(0)} MB, ${(fertig / 1e6 / s).toFixed(1)} MB/s   `,
    );
  }
}
console.log();
const datenLen = pos - RESERVIERT;

// 3. Verzeichnis (Kachelnummer → Inhalt), gleiche aufeinanderfolgende Kacheln zusammenfassen
const eintraege = [];
for (const t of gefunden) {
  const z = nachQuelle.get(t.off);
  const v = eintraege[eintraege.length - 1];
  if (v && v.off === z.off && v.len === z.len && v.id + v.lauf === t.id) v.lauf++;
  else eintraege.push({ id: t.id, lauf: 1, off: z.off, len: z.len });
}
// „Geordnet“: neue Inhalte kommen in Reihenfolge der Kachelnummern lückenlos hintereinander
// (Doppelte verweisen zurück, das ist erlaubt)
let geordnet = true;
{
  const gesehen = new Set();
  let naechste = 0;
  for (const e of eintraege) {
    if (gesehen.has(e.off)) continue;
    if (e.off !== naechste) geordnet = false;
    gesehen.add(e.off);
    naechste = e.off + e.len;
  }
}
const { wurzel, blaetter } = verzeichnisse(eintraege);

// 4. Metadaten
const g = grenzen(features);
const stand =
  qMeta.fotothek?.stand ?? ((QUELLE.match(/(\d{4})(\d{2})(\d{2})\.pmtiles/) ?? []).slice(1).join("-") || new Date().toISOString().slice(0, 10));
const meta = {
  name: `Fotothek-Karte ${NAME}`,
  type: "baselayer",
  format: "pbf",
  attribution: "© OpenStreetMap-Mitwirkende",
  description: `Detailkarte ${NAME} für die Fotothek (ohne Häuser und Geschäfte)`,
  version: qMeta.version,
  "planetiler:osm:osmosisreplicationtime": qMeta["planetiler:osm:osmosisreplicationtime"],
  vector_layers: (qMeta.vector_layers ?? []).filter((l) => !WEGLASSEN.has(l.id)),
  fotothek: {
    art: "kartenpaket",
    version: 1,
    name: NAME,
    stufe: "genau",
    stand,
    quelle: qMeta.fotothek?.quelle ?? `Protomaps Basemap ${qMeta.version ?? ""}`.trim(),
    lizenz: "Kartendaten © OpenStreetMap-Mitwirkende, Lizenz ODbL",
    grenzen: [g.lMin, g.bMin, g.lMax, g.bMax],
    gebiet: umriss(features),
  },
};
const metaBytes = packen(Buffer.from(JSON.stringify(meta), "utf8"));

// 5. Hinten anhängen: Metadaten, Blätter; vorne: Kopf + Wurzel
const metaOff = pos;
writeSync(fd, metaBytes, 0, metaBytes.length, pos);
pos += metaBytes.length;
const blattOff = pos;
if (blaetter.length) writeSync(fd, blaetter, 0, blaetter.length, pos);
pos += blaetter.length;

const k = Buffer.alloc(127);
k.write("PMTiles", 0, "latin1");
k[7] = 3;
const u64 = (o, v) => k.writeBigUInt64LE(BigInt(v), o);
u64(8, 127);
u64(16, wurzel.length);
u64(24, metaOff);
u64(32, metaBytes.length);
u64(40, blattOff);
u64(48, blaetter.length);
u64(56, RESERVIERT);
u64(64, datenLen);
u64(72, gefunden.length);
u64(80, eintraege.length);
u64(88, nachInhalt.size);
k[96] = geordnet ? 1 : 0;
k[97] = 2; // Verzeichnisse gzip
k[98] = 2; // Kacheln gzip
k[99] = 1; // Vektorkacheln
k[100] = MIN_ZOOM;
k[101] = MAX_ZOOM;
const e7 = (o, v) => k.writeInt32LE(Math.round(v * 1e7), o);
e7(102, g.lMin);
e7(106, g.bMin);
e7(110, g.lMax);
e7(114, g.bMax);
k[118] = Math.min(MAX_ZOOM, 7);
e7(119, (g.lMin + g.lMax) / 2);
e7(123, (g.bMin + g.bMax) / 2);
writeSync(fd, k, 0, 127, 0);
writeSync(fd, wurzel, 0, wurzel.length, 127);
closeSync(fd);
if (existsSync(datei)) rmSync(datei);
renameSync(teil, datei);
console.log(
  `Fertig: ${datei}\n  ${(pos / 1e6).toFixed(0)} MB, ${gefunden.length} Kacheln, ${nachInhalt.size} verschiedene, geladen ${(geladen / 1e9).toFixed(2)} GB, ${((Date.now() - zeit0) / 60000).toFixed(1)} min`,
);
