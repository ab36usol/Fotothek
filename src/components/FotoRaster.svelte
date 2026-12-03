<script lang="ts">
  // Virtualisiertes Fotoraster: Es werden nur die sichtbaren Zeilen gezeichnet,
  // damit auch 20.000+ Fotos flüssig laufen. Gruppiert nach Monat und Tag, neueste oben.
  import Hourglass from "@lucide/svelte/icons/hourglass";
  import ImageOff from "@lucide/svelte/icons/image-off";
  import { vorschauAdresse, type FotoKurz } from "../lib/api";
  import { zerlegen, monatsTitel, tagesTitel, datumKurz } from "../lib/datum";
  import { T } from "../lib/texte";

  interface Props {
    fotos: FotoKurz[];
    fokus: number;
    onoeffnen: (index: number) => void;
    faktor?: number;
  }

  let { fotos, fokus = $bindable(0), onoeffnen, faktor = 1 }: Props = $props();

  type Zeile =
    | { art: "monat" | "tag"; text: string; y: number; h: number }
    | { art: "fotos"; start: number; ende: number; y: number; h: number };

  const RAND = 16;
  const ABSTAND = 6;
  const UEBERHANG = 600; // Pixel, die über/unter dem Sichtbereich vorbereitet werden

  let breite = $state(0);
  let hoehe = $state(0);
  let scrollY = $state(0);
  let scroller: HTMLDivElement | undefined = $state();
  let kaputt = $state(new Set<number>());

  const spalten = $derived(Math.max(2, Math.floor((breite - 2 * RAND + ABSTAND) / (168 * faktor + ABSTAND))));
  const kachel = $derived(Math.max(60, (breite - 2 * RAND - (spalten - 1) * ABSTAND) / spalten));

  const aufbau = $derived.by(() => {
    const zeilen: Zeile[] = [];
    const zeileVonFoto = new Int32Array(fotos.length);
    const hMonat = Math.round(76 * faktor);
    const hTag = Math.round(52 * faktor);
    const hFotos = kachel + ABSTAND;
    let y = 8;
    let i = 0;
    while (i < fotos.length) {
      const t = zerlegen(fotos[i].zeit);
      const monatsSchluessel = fotos[i].zeit.slice(0, 7);
      zeilen.push({ art: "monat", text: monatsTitel(t), y, h: hMonat });
      y += hMonat;
      while (i < fotos.length && fotos[i].zeit.slice(0, 7) === monatsSchluessel) {
        const tagesSchluessel = fotos[i].zeit.slice(0, 10);
        zeilen.push({ art: "tag", text: tagesTitel(zerlegen(fotos[i].zeit)), y, h: hTag });
        y += hTag;
        let j = i;
        while (j < fotos.length && fotos[j].zeit.slice(0, 10) === tagesSchluessel) j++;
        for (let s = i; s < j; s += spalten) {
          const e = Math.min(j, s + spalten);
          for (let k = s; k < e; k++) zeileVonFoto[k] = zeilen.length;
          zeilen.push({ art: "fotos", start: s, ende: e, y, h: hFotos });
          y += hFotos;
        }
        i = j;
      }
    }
    return { zeilen, zeileVonFoto, gesamtHoehe: y + 120 };
  });

  /** Erste Zeile, deren Unterkante unter `pos` liegt (binäre Suche). */
  function ersteZeileAb(pos: number): number {
    const z = aufbau.zeilen;
    let lo = 0;
    let hi = z.length - 1;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (z[mid].y + z[mid].h < pos) lo = mid + 1;
      else hi = mid;
    }
    return lo;
  }

  const sichtbar = $derived.by(() => {
    const z = aufbau.zeilen;
    if (z.length === 0) return [];
    const von = ersteZeileAb(scrollY - UEBERHANG);
    const bis = scrollY + hoehe + UEBERHANG;
    const out: Zeile[] = [];
    for (let i = von; i < z.length && z[i].y <= bis; i++) out.push(z[i]);
    return out;
  });

  function inSichtBringen(index: number) {
    if (!scroller || fotos.length === 0) return;
    const zi = aufbau.zeileVonFoto[index];
    const zeile = aufbau.zeilen[zi];
    if (!zeile) return;
    // Überschriften (Monat/Tag) direkt über der Zeile mit anzeigen
    let oben = zeile.y;
    for (let i = zi - 1; i >= 0 && aufbau.zeilen[i].art !== "fotos"; i--) oben = aufbau.zeilen[i].y;
    oben -= 8;
    if (oben < scroller.scrollTop) scroller.scrollTop = Math.max(0, oben);
    else if (zeile.y + zeile.h > scroller.scrollTop + hoehe) scroller.scrollTop = zeile.y + zeile.h - hoehe + 16;
  }

  // Wenn sich der Fokus von außen ändert (z. B. nach der Großansicht), sichtbar machen.
  $effect(() => {
    if (fokus >= 0 && fokus < fotos.length) inSichtBringen(fokus);
  });

  function fotoZeileNachbar(index: number, richtung: 1 | -1): number {
    const z = aufbau.zeilen;
    const zi = aufbau.zeileVonFoto[index];
    const aktuell = z[zi] as Extract<Zeile, { art: "fotos" }>;
    const spalte = index - aktuell.start;
    for (let i = zi + richtung; i >= 0 && i < z.length; i += richtung) {
      const r = z[i];
      if (r.art === "fotos") return Math.min(r.start + spalte, r.ende - 1);
    }
    return index;
  }

  function taste(e: KeyboardEvent) {
    if (fotos.length === 0) return;
    let neu = fokus;
    switch (e.key) {
      case "ArrowRight": neu = Math.min(fotos.length - 1, fokus + 1); break;
      case "ArrowLeft": neu = Math.max(0, fokus - 1); break;
      case "ArrowDown": neu = fotoZeileNachbar(fokus, 1); break;
      case "ArrowUp": neu = fotoZeileNachbar(fokus, -1); break;
      case "Home": neu = 0; break;
      case "End": neu = fotos.length - 1; break;
      case "PageDown":
      case "PageUp": {
        const schritte = Math.max(1, Math.floor(hoehe / (kachel + ABSTAND)) - 1);
        for (let s = 0; s < schritte; s++) neu = fotoZeileNachbar(neu, e.key === "PageDown" ? 1 : -1);
        break;
      }
      case "Enter":
      case " ":
        e.preventDefault();
        onoeffnen(fokus);
        return;
      default:
        return;
    }
    e.preventDefault();
    fokus = neu;
  }

  function bildFehler(id: number) {
    kaputt = new Set(kaputt).add(id);
  }
</script>

<div
  class="scroller"
  bind:this={scroller}
  bind:clientWidth={breite}
  bind:clientHeight={hoehe}
  onscroll={() => (scrollY = scroller!.scrollTop)}
  onkeydown={taste}
  tabindex="0"
  role="grid"
  aria-label={T.navigation.alleFotos}
>
  <div class="innen" style:height="{aufbau.gesamtHoehe}px">
    {#each sichtbar as z (z.y)}
      {#if z.art === "monat"}
        <h2 class="monat" style:transform="translateY({z.y}px)" style:height="{z.h}px">{z.text}</h2>
      {:else if z.art === "tag"}
        <h3 class="tag" style:transform="translateY({z.y}px)" style:height="{z.h}px">{z.text}</h3>
      {:else if z.art === "fotos"}
        <div class="reihe" role="row" style:transform="translateY({z.y}px)" style:gap="{ABSTAND}px">
          {#each fotos.slice(z.start, z.ende) as f, k (f.id)}
            {@const index = z.start + k}
            <button
              type="button"
              class="kachel"
              class:fokus={index === fokus}
              style:width="{kachel}px"
              style:height="{kachel}px"
              tabindex="-1"
              role="gridcell"
              aria-label={T.raster.fotoBeschriftung(datumKurz(f.zeit))}
              onclick={() => {
                fokus = index;
                onoeffnen(index);
              }}
            >
              {#if f.v === 1 && !kaputt.has(f.id)}
                <img src={vorschauAdresse(f.id)} alt="" decoding="async" onerror={() => bildFehler(f.id)} />
              {:else if f.v === 2 || kaputt.has(f.id)}
                <span class="platzhalter" title={T.raster.kaputt}><ImageOff size={36} aria-hidden={true} /></span>
              {:else}
                <span class="platzhalter warten" title={T.raster.wirdVorbereitet}><Hourglass size={28} aria-hidden={true} /></span>
              {/if}
            </button>
          {/each}
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .scroller {
    position: relative;
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
    outline: none;
    scrollbar-width: auto;
  }
  .scroller:focus-visible .kachel.fokus {
    outline: 5px solid var(--fokus);
    outline-offset: 2px;
    z-index: 1;
  }
  .innen {
    position: relative;
  }
  .monat,
  .tag,
  .reihe {
    position: absolute;
    top: 0;
    left: 16px;
    right: 16px;
    margin: 0;
  }
  .monat {
    display: flex;
    align-items: flex-end;
    padding-bottom: 6px;
    font-size: var(--schrift-titel);
    font-weight: 700;
  }
  .tag {
    display: flex;
    align-items: flex-end;
    padding-bottom: 8px;
    font-size: var(--schrift);
    font-weight: 700;
    color: var(--text-leise);
  }
  .reihe {
    display: flex;
  }
  .kachel {
    position: relative;
    padding: 0;
    border: none;
    border-radius: 6px;
    overflow: hidden;
    background: var(--platzhalter);
    cursor: pointer;
    flex: none;
    touch-action: manipulation;
  }
  .kachel img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .kachel:hover img {
    filter: brightness(0.9);
  }
  .platzhalter {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
    color: var(--text-leise);
  }
  .warten {
    opacity: 0.6;
  }
</style>
