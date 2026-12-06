// Fotos auf der Karte bündeln: weit weg nach Land, näher nach Region, dann nach Ort, ganz nah einzeln.
// Bündel, die auf dem Bildschirm zu dicht beieinander liegen, werden zusammengefasst.
import type { KartenDaten, KartenFoto } from "./api";
import { T } from "./texte";

export type Ebene = "land" | "region" | "ort" | "stelle";

/** Eine Stufe im Weg „Italien › Toskana › Lucca“ (auch Inhalt der Ansicht „Fotos an einem Ort“) */
export interface OrtStufe {
  ebene: Ebene;
  /** „L:IT“, „LX:HR“ (Land ohne genauere Angabe), „R:IT.16“, „O:3174530“ oder „S“ (bestimmte Fotos) */
  schluessel: string;
  name: string;
  /** Nur bei „S“: genau diese Fotos */
  ids?: number[];
}

/** Zoomstufe → Ebene der Bündel */
export function ebeneFuerZoom(zoom: number): Ebene {
  if (zoom < 4.8) return "land";
  if (zoom < 7.3) return "region";
  if (zoom < 11) return "ort";
  return "stelle";
}

/** Schlüssel eines Fotos auf einer Ebene (fehlt die genauere Angabe, zählt die gröbere) */
export function schluesselVon(f: KartenFoto, ebene: Ebene): string {
  if (ebene === "stelle") return `F:${f.id}`;
  if (ebene === "land" || !f.region) return f.land ? (ebene === "land" ? `L:${f.land}` : `LX:${f.land}`) : "L:?";
  if (ebene === "region" || f.ort === null) return `R:${f.region}`;
  return `O:${f.ort}`;
}

/** Gehört ein Foto zu einer Stufe? */
export function passt(f: KartenFoto, s: OrtStufe): boolean {
  const [art, wert] = [s.schluessel.slice(0, s.schluessel.indexOf(":")), s.schluessel.slice(s.schluessel.indexOf(":") + 1)];
  switch (art) {
    case "L":
      return wert === "?" ? f.land === null : f.land === wert;
    case "LX":
      return f.land === wert && !f.region;
    case "R":
      return f.region === wert;
    case "O":
      return f.ort === Number(wert);
    default:
      return s.ids?.includes(f.id) ?? false;
  }
}

/** Name zu einem Schlüssel */
export function nameVon(schluessel: string, d: KartenDaten): string {
  const i = schluessel.indexOf(":");
  const art = schluessel.slice(0, i);
  const wert = schluessel.slice(i + 1);
  if (art === "L") return wert === "?" ? T.karte.unterwegs : (d.laender[wert] ?? wert);
  if (art === "LX") return T.karte.unterwegsIn(d.laender[wert] ?? wert);
  if (art === "R") return d.regionen[wert] ?? wert;
  if (art === "O") return d.orte[wert]?.name ?? T.karte.unterwegs;
  return T.karte.unterwegs;
}

/** Weg vom Land bis zur Ebene, z. B. [Italien, Toskana, Lucca] */
export function wegVon(f: KartenFoto, bis: Ebene, d: KartenDaten): OrtStufe[] {
  const stufe = (ebene: Ebene, schluessel: string): OrtStufe => ({ ebene, schluessel, name: nameVon(schluessel, d) });
  const weg = [stufe("land", schluesselVon(f, "land"))];
  if (bis === "land") return weg;
  if (!f.region) {
    // Weit weg von jedem Ort, aber in einem Land (z. B. auf dem Meer vor Kroatien)
    if (f.land) weg.push(stufe("region", `LX:${f.land}`));
    return weg;
  }
  weg.push(stufe("region", `R:${f.region}`));
  if (bis === "region" || f.ort === null) return weg;
  weg.push(stufe("ort", `O:${f.ort}`));
  return weg;
}

/** Ein Bündel auf dem Bildschirm */
export interface Buendel {
  /** Schlüssel des größten enthaltenen Teils */
  schluessel: string;
  ebene: Ebene;
  name: string;
  /** Wie viele weitere Orte mit hineingefallen sind (0 = ein einziger) */
  weitere: number;
  fotos: KartenFoto[];
  /** Lage (Mittelpunkt der Fotos) */
  b: number;
  l: number;
  /** Titelbild: erstes Herz-Foto, sonst das neueste */
  titel: KartenFoto;
}

interface Teil {
  schluessel: string;
  fotos: KartenFoto[];
  b: number;
  l: number;
}

/** Fotos nach Ebene gruppieren (mit Mittelpunkt) */
export function teile(fotos: KartenFoto[], ebene: Ebene): Teil[] {
  const m = new Map<string, Teil>();
  for (const f of fotos) {
    const k = schluesselVon(f, ebene);
    let t = m.get(k);
    if (!t) m.set(k, (t = { schluessel: k, fotos: [], b: 0, l: 0 }));
    t.fotos.push(f);
    t.b += f.b;
    t.l += f.l;
  }
  for (const t of m.values()) {
    t.b /= t.fotos.length;
    t.l /= t.fotos.length;
  }
  return [...m.values()];
}

const titelVon = (fotos: KartenFoto[]) => fotos.find((f) => f.fav) ?? fotos[0];

/**
 * Teile, die auf dem Bildschirm näher als `abstand` Pixel beieinander liegen, zusammenfassen.
 * `bildschirm` rechnet Breite/Länge in Bildschirm-Pixel um (null = nicht sichtbar).
 */
export function buendeln(
  liste: Teil[],
  ebene: Ebene,
  d: KartenDaten,
  bildschirm: (l: number, b: number) => { x: number; y: number } | null,
  abstand: number,
): Buendel[] {
  // Große zuerst: sie bestimmen Lage und Namen
  const sortiert = [...liste].sort((a, b) => b.fotos.length - a.fotos.length);
  const gitter = new Map<string, { x: number; y: number; teile: Teil[] }[]>();
  const alle: { x: number; y: number; teile: Teil[] }[] = [];
  for (const t of sortiert) {
    const p = bildschirm(t.l, t.b);
    if (!p) continue;
    const gx = Math.floor(p.x / abstand);
    const gy = Math.floor(p.y / abstand);
    let ziel: { x: number; y: number; teile: Teil[] } | null = null;
    for (let dx = -1; dx <= 1 && !ziel; dx++) {
      for (let dy = -1; dy <= 1 && !ziel; dy++) {
        for (const kandidat of gitter.get(`${gx + dx},${gy + dy}`) ?? []) {
          if (Math.hypot(kandidat.x - p.x, kandidat.y - p.y) < abstand) {
            ziel = kandidat;
            break;
          }
        }
      }
    }
    if (ziel) ziel.teile.push(t);
    else {
      const neu = { x: p.x, y: p.y, teile: [t] };
      alle.push(neu);
      const k = `${gx},${gy}`;
      gitter.set(k, [...(gitter.get(k) ?? []), neu]);
    }
  }
  return alle.map((g) => {
    const haupt = g.teile[0];
    const fotos = g.teile.length === 1 ? haupt.fotos : g.teile.flatMap((t) => t.fotos);
    const n = fotos.length;
    // Lage: gewichteter Mittelpunkt aller enthaltenen Teile
    const b = g.teile.reduce((s, t) => s + t.b * t.fotos.length, 0) / n;
    const l = g.teile.reduce((s, t) => s + t.l * t.fotos.length, 0) / n;
    const geordnet = g.teile.length === 1 ? fotos : [...fotos].sort((x, y) => (x.zeit < y.zeit ? 1 : x.zeit > y.zeit ? -1 : 0));
    const ersteFoto = haupt.fotos[0];
    const name = ebene === "stelle" ? nameVon(schluesselVon(ersteFoto, "ort"), d) : nameVon(haupt.schluessel, d);
    return {
      schluessel: haupt.schluessel,
      ebene,
      name,
      weitere: ebene === "stelle" ? 0 : g.teile.length - 1,
      fotos: geordnet,
      b,
      l,
      titel: titelVon(geordnet),
    };
  });
}
