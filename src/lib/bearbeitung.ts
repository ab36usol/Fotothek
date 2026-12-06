// Bearbeiten ohne Originalverlust: Angaben und Farbmatrix.
// Die Farbmatrix muss genau `Bearbeitung::farbmatrix` in `src-tauri/src/bearbeitung.rs` entsprechen –
// so sieht man beim Bearbeiten (SVG-Filter) genau das, was später gespeichert wird.

export interface Bearbeitung {
  /** Drehen im Uhrzeigersinn: 0, 90, 180, 270 */
  drehung: number;
  /** Ausschnitt im gedrehten Foto als Anteile: links, oben, Breite, Höhe */
  ausschnitt: [number, number, number, number];
  helligkeit: number;
  kontrast: number;
  farbe: number;
  waerme: number;
  /** Gerade richten: kleine Drehung in Grad (−10 bis 10, im Uhrzeigersinn positiv) */
  winkel: number;
}

export const ORIGINAL: Bearbeitung = { drehung: 0, ausschnitt: [0, 0, 1, 1], helligkeit: 0, kontrast: 0, farbe: 0, waerme: 0, winkel: 0 };

export function kopie(b: Bearbeitung): Bearbeitung {
  return { ...b, ausschnitt: [...b.ausschnitt] as Bearbeitung["ausschnitt"] };
}

export function gleich(a: Bearbeitung, b: Bearbeitung): boolean {
  return (
    a.drehung === b.drehung &&
    a.ausschnitt.every((v, i) => Math.abs(v - b.ausschnitt[i]) < 1e-9) &&
    a.helligkeit === b.helligkeit &&
    a.kontrast === b.kontrast &&
    a.farbe === b.farbe &&
    a.waerme === b.waerme &&
    a.winkel === b.winkel
  );
}

/** Vergrößerung beim Geraderichten, damit keine leeren Ecken entstehen – wie `vergroesserung` im Programmkern */
export function vergroesserung(winkel: number, breite: number, hoehe: number): number {
  if (winkel === 0 || !breite || !hoehe) return 1;
  const t = (Math.abs(winkel) * Math.PI) / 180;
  const [c, s] = [Math.cos(t), Math.sin(t)];
  return Math.max(c + (s * hoehe) / breite, c + (s * breite) / hoehe);
}

type Matrix = number[][]; // 3 × 4

function mal(a: Matrix, b: Matrix): Matrix {
  return [0, 1, 2].map((i) =>
    [0, 1, 2, 3].map((j) => {
      let s = j === 3 ? a[i][3] : 0;
      for (let k = 0; k < 3; k++) s += a[i][k] * b[k][j];
      return s;
    }),
  );
}

function diagonal(r: number, g: number, b: number, v: number): Matrix {
  return [
    [r, 0, 0, v],
    [0, g, 0, v],
    [0, 0, b, v],
  ];
}

export function farbmatrix(b: Bearbeitung): Matrix {
  const s = 1 + b.farbe / 100;
  const [lr, lg, lb] = [0.2126, 0.7152, 0.0722];
  const farbe: Matrix = [
    [lr + (1 - lr) * s, lg - lg * s, lb - lb * s, 0],
    [lr - lr * s, lg + (1 - lg) * s, lb - lb * s, 0],
    [lr - lr * s, lg - lg * s, lb + (1 - lb) * s, 0],
  ];
  const k = Math.max(1 + b.kontrast / 100, 0.05);
  const kontrast = diagonal(k, k, k, 0.5 * (1 - k));
  const h = b.helligkeit / 100;
  const hell = h >= 0 ? diagonal(1 - 0.5 * h, 1 - 0.5 * h, 1 - 0.5 * h, 0.5 * h) : diagonal(1 + 0.6 * h, 1 + 0.6 * h, 1 + 0.6 * h, 0);
  const w = (b.waerme / 100) * 0.12;
  const waerme = diagonal(1 + w, 1, 1 - w, 0);
  return mal(waerme, mal(hell, mal(kontrast, farbe)));
}

/** Werte für SVG `feColorMatrix` (4 × 5, Werte 0–1) */
export function svgMatrix(b: Bearbeitung): string {
  const m = farbmatrix(b);
  return [...m.map((z) => [z[0], z[1], z[2], 0, z[3]]), [0, 0, 0, 1, 0]]
    .flat()
    .map((v) => v.toFixed(5))
    .join(" ");
}

/** Um 90° nach rechts drehen – der Ausschnitt dreht mit */
export function rechtsDrehen(b: Bearbeitung): Bearbeitung {
  const [x, y, w, h] = b.ausschnitt;
  return { ...b, drehung: (b.drehung + 90) % 360, ausschnitt: [1 - (y + h), x, h, w] };
}

/** Um 90° nach links drehen */
export function linksDrehen(b: Bearbeitung): Bearbeitung {
  const [x, y, w, h] = b.ausschnitt;
  return { ...b, drehung: (b.drehung + 270) % 360, ausschnitt: [y, 1 - (x + w), h, w] };
}
