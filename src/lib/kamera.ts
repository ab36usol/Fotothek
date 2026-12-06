// Kameradaten verständlich auf Deutsch darstellen.
import type { Feld, Kameradaten } from "./api";
import { datumKurz, datumLang } from "./datum";
import { T } from "./texte";

const zahl = (v: number, stellen = 1) =>
  v.toLocaleString("de-DE", { maximumFractionDigits: stellen, minimumFractionDigits: 0 });

/** „Canon EOS R6“ – Hersteller nicht doppelt nennen. */
export function kameraName(k: Kameradaten): string | null {
  const h = k.hersteller?.trim();
  const m = k.modell?.trim();
  if (!m) return h || null;
  if (!h) return m;
  const erstesWort = h.split(/\s+/)[0].toLowerCase();
  return m.toLowerCase().startsWith(erstesWort) ? m : `${h} ${m}`;
}

export function blende(f: number): string {
  return `f/${zahl(f)}`;
}

export function belichtungszeit(s: number): string {
  if (s >= 1) return `${zahl(s)} s`;
  const kehrwert = 1 / s;
  const gerundet = Math.round(kehrwert);
  // 1/250, 1/3 … – bei krummen Werten (z. B. 0,4 s) als Dezimalzahl
  if (Math.abs(kehrwert - gerundet) / kehrwert < 0.05) return `1/${gerundet} s`;
  return `${zahl(s, 2)} s`;
}

export function iso(v: number): string {
  return `ISO ${v.toLocaleString("de-DE")}`;
}

export function brennweite(k: Kameradaten): string | null {
  if (k.brennweite == null) return k.brennweite_kb != null ? `${k.brennweite_kb} mm (KB)` : null;
  const mm = `${zahl(k.brennweite)} mm`;
  if (k.brennweite_kb != null && Math.abs(k.brennweite_kb - k.brennweite) >= 1) {
    return `${mm} (${T.kamera.kleinbild} ${k.brennweite_kb} mm)`;
  }
  return mm;
}

/** −1/3 EV, +2/3 EV, ±0 EV, −1 1/3 EV */
export function korrektur(ev: number): string {
  if (Math.abs(ev) < 0.01) return "±0 EV";
  const zeichen = ev < 0 ? "−" : "+";
  const drittel = Math.round(Math.abs(ev) * 3);
  if (Math.abs(Math.abs(ev) * 3 - drittel) < 0.05) {
    const ganz = Math.floor(drittel / 3);
    const rest = drittel % 3;
    const teile = [ganz > 0 ? String(ganz) : "", rest > 0 ? `${rest}/3` : ""].filter(Boolean);
    return `${zeichen}${teile.join(" ")} EV`;
  }
  return `${zeichen}${zahl(Math.abs(ev), 2)} EV`;
}

export function blitz(v: number): string {
  return v & 1 ? T.kamera.blitzAn : T.kamera.blitzAus;
}

export function programm(v: number): string | null {
  return T.kamera.programme[v] ?? null;
}

export function messmethode(v: number): string | null {
  return T.kamera.messmethoden[v] ?? null;
}

export function weissabgleich(v: number): string | null {
  return v === 0 ? T.kamera.automatisch : v === 1 ? T.kamera.manuell : null;
}

export function farbraum(v: number): string | null {
  return v === 1 ? "sRGB" : v === 65535 ? T.kamera.farbraumAnderer : null;
}

export function ort(k: Kameradaten): string | null {
  if (k.gps_breite == null || k.gps_laenge == null) return null;
  const h = k.gps_hoehe != null ? ` · ${Math.round(k.gps_hoehe).toLocaleString("de-DE")} m ${T.kamera.hoehe}` : "";
  return `${koordinaten(k.gps_breite, k.gps_laenge)}${h}`;
}

/** „43,84570° N, 10,50680° O“ */
export function koordinaten(breite: number, laenge: number): string {
  const b = `${zahl(Math.abs(breite), 5)}° ${breite >= 0 ? "N" : "S"}`;
  const l = `${zahl(Math.abs(laenge), 5)}° ${laenge >= 0 ? "O" : "W"}`;
  return `${b}, ${l}`;
}

/** „Lucca, Toskana, Italien“ (doppelte Namen wie „Berlin, Berlin“ nur einmal) */
export function ortName(o: { ort: string | null; region: string | null; land: string | null }): string | null {
  const teile: string[] = [];
  for (const t of [o.ort, o.region, o.land]) if (t && !teile.includes(t)) teile.push(t);
  return teile.length ? teile.join(", ") : null;
}

export function dateigroesse(bytes: number): string {
  if (bytes < 1024 * 1024) return `${zahl(bytes / 1024, 0)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${zahl(bytes / (1024 * 1024), 1)} MB`;
  return `${zahl(bytes / (1024 * 1024 * 1024), 1)} GB`;
}

export function pixel(b: number, h: number): string {
  const mp = (b * h) / 1_000_000;
  return `${b.toLocaleString("de-DE")} × ${h.toLocaleString("de-DE")} (${zahl(mp, 1)} ${T.kamera.megapixel})`;
}

export function sterne(n: number): string {
  if (n < 0) return T.kamera.abgelehnt;
  return "★".repeat(Math.min(5, n)) + "☆".repeat(Math.max(0, 5 - n));
}

/** Wert eines Felds der Experten-Ansicht möglichst verständlich auf Deutsch. */
export function feldWert(f: Feld): string {
  const tabelle = T.feldwerte[f.name];
  if (tabelle && f.roh != null && tabelle[f.roh]) return tabelle[f.roh];
  if (f.name === "Flash" && f.roh != null) return blitz(f.roh);
  if (f.name === "ExposureBiasValue" && f.zahl != null) return korrektur(f.zahl);
  if (f.name === "ExposureTime" && f.zahl != null && f.zahl > 0) return belichtungszeit(f.zahl);
  if ((f.name === "FNumber" || f.name === "ApertureValue" || f.name === "MaxApertureValue") && f.zahl != null) {
    // ApertureValue/MaxApertureValue sind APEX-Werte → in f-Zahl umrechnen
    return blende(f.name === "FNumber" ? f.zahl : Math.pow(2, f.zahl / 2));
  }
  if ((f.name === "GPSLatitudeRef" || f.name === "GPSLongitudeRef") && T.richtungen[f.wert.trim()]) {
    return T.richtungen[f.wert.trim()];
  }
  if (f.name === "GPSAltitude" && f.zahl != null) return `${Math.round(f.zahl).toLocaleString("de-DE")} m`;
  // „47 deg 27 min 36.5 sec N“ → „47° 27′ 36,5″ N“
  const gps = /^(\d+) deg (\d+) min ([\d.]+) sec ?([NSEW])?$/.exec(f.wert.trim());
  if (gps) {
    const r = gps[4] ? ` ${T.richtungKurz[gps[4]]}` : "";
    return `${gps[1]}° ${gps[2]}′ ${zahl(Number(gps[3]), 2)}″${r}`;
  }
  // Kamera-Datum „2026:11:30 07:45:10“ (oder mit Bindestrichen), auch ohne Uhrzeit
  const d = /^(\d{4})[:-](\d{2})[:-](\d{2})(?: (\d{2}:\d{2}(?::\d{2})?))?$/.exec(f.wert.trim());
  if (d) {
    const iso = `${d[1]}-${d[2]}-${d[3]}`;
    return d[4] ? datumLang(`${iso}T${d[4]}`) : datumKurz(iso);
  }
  if (f.zahl != null && /^-?\d+\.\d{4,}/.test(f.wert)) {
    return f.wert.replace(/^-?\d+\.\d+/, zahl(f.zahl, 2));
  }
  return f.wert;
}

/** Kurzzeile für die Großansicht: „Canon EOS R6 · RF24-105mm · f/4 · 1/250 s · ISO 400 · 50 mm“ */
export function kurzzeile(k: Kameradaten | null): string {
  if (!k) return "";
  return [
    kameraName(k),
    k.objektiv,
    k.blende != null ? blende(k.blende) : null,
    k.belichtungszeit != null ? belichtungszeit(k.belichtungszeit) : null,
    k.iso != null ? iso(k.iso) : null,
    k.brennweite != null ? `${zahl(k.brennweite)} mm` : null,
  ]
    .filter(Boolean)
    .join("  ·  ");
}
