<script lang="ts" module>
  export interface Stueck {
    schluessel: string;
    name: string;
    bytes: number;
    /** Farbe: Nummer 1–6 der Reihenfolge, 0 = grau („Sonstige“) */
    farbe: number;
    /** Kleiner Zusatz unter dem Namen */
    info?: string;
    /** Wird als Hinweis beim Darüberfahren gezeigt (z. B. voller Ordnerpfad) */
    titel?: string;
  }
</script>

<script lang="ts">
  // Kuchendiagramm (Ring) mit Liste daneben: Farbe, Name, Größe, Anteil. Die Liste trägt alle Zahlen
  // (auch für Vorlesen und für sehr kleine Stücke, die im Ring kaum zu sehen sind).
  // Zeigt man auf ein Stück oder eine Zeile, werden beide hervorgehoben.
  import { dateigroesse } from "../lib/kamera";
  import { T } from "../lib/texte";

  interface Props {
    titel: string;
    stuecke: Stueck[];
    /** Text in der Mitte (meist die Summe) */
    mitte?: string;
  }

  let { titel, stuecke, mitte }: Props = $props();

  const R = 120;
  const INNEN = 74;
  const summe = $derived(stuecke.reduce((s, x) => s + x.bytes, 0));
  let aktiv = $state<string | null>(null);

  function prozent(b: number): string {
    if (summe <= 0) return "0";
    const p = (b / summe) * 100;
    if (p > 0 && p < 0.1) return "< 0,1";
    return p.toLocaleString("de-DE", { maximumFractionDigits: p < 10 ? 1 : 0 });
  }

  function punkt(winkel: number, r: number): [number, number] {
    const w = (winkel - 90) * (Math.PI / 180);
    return [R + r * Math.cos(w), R + r * Math.sin(w)];
  }

  /** Ringstück von `a` bis `b` Grad */
  function bogen(a: number, b: number): string {
    const gross = b - a > 180 ? 1 : 0;
    const [x1, y1] = punkt(a, R);
    const [x2, y2] = punkt(b, R);
    const [x3, y3] = punkt(b, INNEN);
    const [x4, y4] = punkt(a, INNEN);
    return `M${x1} ${y1} A${R} ${R} 0 ${gross} 1 ${x2} ${y2} L${x3} ${y3} A${INNEN} ${INNEN} 0 ${gross} 0 ${x4} ${y4} Z`;
  }

  const formen = $derived.by(() => {
    let start = 0;
    return stuecke
      .filter((s) => s.bytes > 0 && summe > 0)
      .map((s) => {
        const winkel = (s.bytes / summe) * 360;
        const f = { s, start, ende: start + winkel, ganz: winkel >= 359.99 };
        start += winkel;
        return f;
      });
  });

  const farbe = (n: number) => (n > 0 ? `var(--reihe-${n})` : "var(--reihe-rest)");
</script>

<div class="kuchen">
  <svg viewBox="0 0 {2 * R} {2 * R}" role="img" aria-label={T.speicher.kuchenBeschriftung(titel)}>
    {#if formen.length === 0}
      <circle cx={R} cy={R} r={(R + INNEN) / 2} fill="none" stroke="var(--hg-flaeche-stark)" stroke-width={R - INNEN} />
    {/if}
    {#each formen as f (f.s.schluessel)}
      {#if f.ganz}
        <circle
          cx={R}
          cy={R}
          r={(R + INNEN) / 2}
          fill="none"
          stroke={farbe(f.s.farbe)}
          stroke-width={R - INNEN}
          class:blass={aktiv !== null && aktiv !== f.s.schluessel}
          role="presentation"
          onpointerenter={() => (aktiv = f.s.schluessel)}
          onpointerleave={() => (aktiv = null)}
        >
          <title>{T.speicher.teilBeschriftung(f.s.name, dateigroesse(f.s.bytes), prozent(f.s.bytes))}</title>
        </circle>
      {:else}
        <path
          d={bogen(f.start, f.ende)}
          fill={farbe(f.s.farbe)}
          class:blass={aktiv !== null && aktiv !== f.s.schluessel}
          role="presentation"
          onpointerenter={() => (aktiv = f.s.schluessel)}
          onpointerleave={() => (aktiv = null)}
        >
          <title>{T.speicher.teilBeschriftung(f.s.name, dateigroesse(f.s.bytes), prozent(f.s.bytes))}</title>
        </path>
      {/if}
    {/each}
    {#if mitte}
      <text x={R} y={R} text-anchor="middle" dominant-baseline="central" class="mitte">{mitte}</text>
    {/if}
  </svg>

  <ul class="liste">
    {#each stuecke as s (s.schluessel)}
      <li
        class:hervor={aktiv === s.schluessel}
        class:blass={aktiv !== null && aktiv !== s.schluessel}
        title={s.titel}
        onpointerenter={() => (aktiv = s.schluessel)}
        onpointerleave={() => (aktiv = null)}
      >
        <span class="farbe" style:background={farbe(s.farbe)} aria-hidden="true"></span>
        <span class="name">
          {s.name}
          {#if s.info}<small>{s.info}</small>{/if}
        </span>
        <span class="zahl">{dateigroesse(s.bytes)}</span>
        <span class="zahl anteil">{T.speicher.anteil(prozent(s.bytes))}</span>
      </li>
    {/each}
  </ul>
</div>

<style>
  .kuchen {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 24px 40px;
  }
  svg {
    width: 240px;
    height: 240px;
    flex: none;
  }
  path,
  circle {
    /* Schmale Lücke in der Farbe des Hintergrunds zwischen den Stücken */
    stroke-linejoin: round;
    transition: opacity 0.15s;
  }
  path {
    stroke: var(--hg);
    stroke-width: 2px;
  }
  .blass {
    opacity: 0.3;
  }
  .mitte {
    fill: var(--text);
    font-size: 22px;
    font-weight: 700;
  }
  .liste {
    flex: 1 1 340px;
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  li {
    display: grid;
    grid-template-columns: 18px 1fr auto 5.5em;
    align-items: center;
    gap: 12px;
    padding: 8px 10px;
    border-radius: var(--rundung);
    transition: opacity 0.15s;
  }
  li.hervor {
    background: var(--hg-flaeche);
  }
  .farbe {
    width: 18px;
    height: 18px;
    border-radius: 4px;
  }
  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    display: block;
    color: var(--text-leise);
    font-size: 16px;
  }
  .zahl {
    text-align: right;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    font-weight: 700;
  }
  .anteil {
    font-weight: 400;
    color: var(--text-leise);
  }
  /* Schmaler Bildschirm: der Anteil steht unter der Größe, damit der Name Platz hat */
  @media (max-width: 700px) {
    .liste {
      flex-basis: 100%;
    }
    li {
      grid-template-columns: 18px 1fr auto;
      grid-template-rows: auto auto;
      column-gap: 12px;
      row-gap: 0;
    }
    .farbe {
      grid-row: 1 / 3;
    }
    .name {
      grid-row: 1 / 3;
    }
    .anteil {
      grid-column: 3;
      grid-row: 2;
    }
  }
</style>
