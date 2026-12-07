// Wo und wie groß ein Foto gezeichnet wird (Großansicht, Diashow).
//
// Warum nicht einfach `object-fit: contain` oder `transform: scale()`? WebView2/Chromium zeichnet große Bilder
// intern in Kacheln. Wird das fertige Bild dann auf eine „krumme“ Größe gestreckt, liegen die Kacheln nicht mehr
// genau aneinander, und durch haarfeine Lücken scheint der schwarze Hintergrund als waagerechte Streifen.
// Deshalb bekommt das Bild selbst die Zielgröße, auf ganze Bildschirmpunkte gerundet.

export interface Lage {
  w: number;
  h: number;
  x: number;
  y: number;
}

/** Faktor, mit dem ein Foto (nw × nh) ganz in die Fläche (bw × bh) passt; `rand` = Platz links und rechts zusammen */
export function einpassen(nw: number, nh: number, bw: number, bh: number, rand = 0): number | null {
  if (!nw || !nh || !bw || !bh) return null;
  return Math.min(Math.max(bw - rand, 1) / nw, bh / nh);
}

/** Foto der Größe w × h mittig in die Fläche legen (plus Verschiebung), auf ganze Bildschirmpunkte gerundet */
export function auslegen(w: number, h: number, bw: number, bh: number, vx = 0, vy = 0, dpr = window.devicePixelRatio || 1): Lage {
  const r = (v: number) => Math.round(v * dpr) / dpr;
  const gw = r(w);
  const gh = r(h);
  return { w: gw, h: gh, x: r((bw - gw) / 2 + vx), y: r((bh - gh) / 2 + vy) };
}
