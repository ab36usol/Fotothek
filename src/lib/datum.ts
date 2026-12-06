// Datumsanzeige auf Deutsch. Zeiten kommen als "JJJJ-MM-TTTHH:MM:SS" (Ortszeit) vom Programmkern.

export const MONATE = [
  "Januar", "Februar", "März", "April", "Mai", "Juni",
  "Juli", "August", "September", "Oktober", "November", "Dezember",
];

const WOCHENTAGE = ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"];

export interface Teile {
  jahr: number;
  monat: number; // 1–12
  tag: number;
  stunde: number;
  minute: number;
}

export function zerlegen(zeit: string): Teile {
  return {
    jahr: Number(zeit.slice(0, 4)),
    monat: Number(zeit.slice(5, 7)),
    tag: Number(zeit.slice(8, 10)),
    stunde: Number(zeit.slice(11, 13)) || 0,
    minute: Number(zeit.slice(14, 16)) || 0,
  };
}

function wochentag(t: Teile): string {
  return WOCHENTAGE[new Date(t.jahr, t.monat - 1, t.tag).getDay()];
}

/** „November 2026“ */
export function monatsTitel(t: Teile): string {
  return `${MONATE[t.monat - 1]} ${t.jahr}`;
}

/** „Dienstag, 3. November“ */
export function tagesTitel(t: Teile): string {
  return `${wochentag(t)}, ${t.tag}. ${MONATE[t.monat - 1]}`;
}

/** „3. November 2026“ */
export function datumKurz(zeit: string): string {
  const t = zerlegen(zeit);
  return `${t.tag}. ${MONATE[t.monat - 1]} ${t.jahr}`;
}

/** „3. November 2026, 14:05 Uhr“ */
export function datumMittel(zeit: string): string {
  const t = zerlegen(zeit);
  const hm = `${String(t.stunde).padStart(2, "0")}:${String(t.minute).padStart(2, "0")}`;
  return `${t.tag}. ${MONATE[t.monat - 1]} ${t.jahr}, ${hm} Uhr`;
}

/** „Dienstag, 3. November 2026 um 14:05 Uhr“ */
/** „Samstag, 6. Juli 2024“ (ohne Uhrzeit) */
export function tagLang(zeit: string): string {
  const t = zerlegen(zeit);
  return `${wochentag(t)}, ${t.tag}. ${MONATE[t.monat - 1]} ${t.jahr}`;
}

export function datumLang(zeit: string): string {
  const t = zerlegen(zeit);
  const hm = `${String(t.stunde).padStart(2, "0")}:${String(t.minute).padStart(2, "0")}`;
  return `${wochentag(t)}, ${t.tag}. ${MONATE[t.monat - 1]} ${t.jahr} um ${hm} Uhr`;
}

/** Länge eines Videos: „0:07“, „12:30“, „1:02:03“ (Millisekunden oder Sekunden mit `sekunden`) */
export function dauerText(wert: number, sekunden = false): string {
  const s = Math.max(0, Math.round(sekunden ? wert : wert / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${r}` : `${m}:${r}`;
}
