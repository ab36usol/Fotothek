<script lang="ts">
  // Histogramm als SVG: Rot, Grün, Blau übereinander, Helligkeit als graue Fläche.
  import type { Histogramm } from "../lib/api";
  import { T } from "../lib/texte";

  let { daten }: { daten: Histogramm } = $props();

  const B = 256;
  const H = 100;

  // Höchster Wert ohne die äußersten Stufen (reines Schwarz/Weiß würde sonst alles flach drücken)
  const hoechster = $derived(
    Math.max(1, ...[daten.r, daten.g, daten.b, daten.l].flatMap((k) => k.slice(1, 255))),
  );

  function flaeche(werte: number[]): string {
    const punkte = werte.map((v, i) => `${i},${(H - Math.min(H, (v / hoechster) * H)).toFixed(1)}`);
    return `0,${H} ${punkte.join(" ")} ${B - 1},${H}`;
  }
</script>

<figure class="histogramm">
  <svg viewBox="0 0 {B} {H}" preserveAspectRatio="none" role="img" aria-label={T.details.histogrammBeschriftung}>
    <polygon points={flaeche(daten.l)} class="l" />
    <polygon points={flaeche(daten.r)} class="r" />
    <polygon points={flaeche(daten.g)} class="g" />
    <polygon points={flaeche(daten.b)} class="b" />
  </svg>
  <figcaption>{T.details.histogrammBeschriftung}</figcaption>
</figure>

<style>
  .histogramm {
    margin: 0;
  }
  svg {
    display: block;
    width: 100%;
    height: 120px;
    background: #0b0b0b;
    border: 1px solid #444;
    border-radius: 6px;
  }
  polygon {
    mix-blend-mode: screen;
    stroke: none;
  }
  .l {
    fill: rgba(200, 200, 200, 0.45);
  }
  .r {
    fill: rgba(255, 60, 60, 0.55);
  }
  .g {
    fill: rgba(60, 220, 60, 0.55);
  }
  .b {
    fill: rgba(70, 120, 255, 0.6);
  }
  figcaption {
    margin-top: 4px;
    font-size: var(--schrift-klein);
    color: #c9ced6;
  }
</style>
