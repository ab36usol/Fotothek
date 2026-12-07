<script lang="ts">
  // Virtualisiertes Fotoraster: Es werden nur die sichtbaren Zeilen gezeichnet,
  // damit auch 20.000+ Fotos flüssig laufen.
  // - gruppieren: nach Monat und Tag (Alle Fotos), sonst einfache Reihenfolge (Album)
  // - auswahl: Auswahlmodus mit Häkchen (Klick wählt aus statt zu öffnen)
  // - sortieren: Fotos per Ziehen (Maus/Finger) oder Strg+Pfeiltaste verschieben (nur ohne Gruppen)
  import Hourglass from "@lucide/svelte/icons/hourglass";
  import ImageOff from "@lucide/svelte/icons/image-off";
  import Check from "@lucide/svelte/icons/check";
  import Heart from "@lucide/svelte/icons/heart";
  import Play from "@lucide/svelte/icons/play";
  import Film from "@lucide/svelte/icons/film";
  import Circle from "@lucide/svelte/icons/circle";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import { onDestroy, type Snippet } from "svelte";
  import { vorschauAdresse, type FotoKurz } from "../lib/api";
  import { zerlegen, monatsTitel, tagesTitel, datumKurz, dauerText } from "../lib/datum";
  import { T } from "../lib/texte";
  import { zustand } from "../lib/zustand.svelte";

  interface Props {
    fotos: FotoKurz[];
    fokus: number;
    onoeffnen: (index: number) => void;
    beschriftung: string;
    faktor?: number;
    gruppieren?: boolean;
    /** Ausgewählte Foto-Nummern; null = kein Auswahlmodus */
    auswahl?: Set<number> | null;
    /** Foto an `index` an- oder abwählen; `bereich` = mit Umschalttaste (alles dazwischen) */
    onauswaehlen?: (index: number, bereich: boolean) => void;
    onalleauswaehlen?: () => void;
    sortieren?: boolean;
    /** Foto an `von` an die Einfügestelle `nach` (0 … Anzahl) verschieben */
    onverschieben?: (von: number, nach: number) => void;
    /** Umschalt-/Strg-Klick außerhalb des Auswahlmodus: Auswahl mit diesem Foto beginnen */
    onauswahlstarten?: (index: number) => void;
    /** Bereich über den Fotos, der mitrollt (z. B. Unteralben) */
    kopf?: Snippet;
    /** Herz (Favorit) an/aus */
    onherz?: (id: number, an: boolean) => void;
    /** Klick auf ein Monats- oder Tagesdatum: alle Fotos darunter (Index `start` bis vor `ende`) aus- oder abwählen */
    ongruppewaehlen?: (start: number, ende: number) => void;
  }

  let {
    fotos,
    fokus = $bindable(0),
    onoeffnen,
    beschriftung,
    faktor = 1,
    gruppieren = true,
    auswahl = null,
    onauswaehlen,
    onalleauswaehlen,
    sortieren = false,
    onverschieben,
    kopf,
    onauswahlstarten,
    onherz,
    ongruppewaehlen,
  }: Props = $props();

  type Zeile =
    | { art: "monat" | "tag"; text: string; y: number; h: number; start: number; ende: number }
    | { art: "fotos"; start: number; ende: number; y: number; h: number };

  /** Schmale Bildschirme (Handy): weniger Rand, kleinere Kacheln – meist 3 Fotos nebeneinander */
  const SCHMAL = 600;
  const ABSTAND = 6;
  const OBEN = 8; // Abstand der ersten Zeile
  const UEBERHANG = 600; // Pixel, die über/unter dem Sichtbereich vorbereitet werden

  let breite = $state(0);
  let hoehe = $state(0);
  let scrollY = $state(0);
  let scroller: HTMLDivElement | undefined = $state();
  let kaputt = $state(new Set<number>());
  let kopfHoehe = $state(0);
  /** Oberkante der ersten Zeile */
  const oben = $derived(OBEN + (kopf ? kopfHoehe : 0));

  const RAND = $derived(breite > 0 && breite < SCHMAL ? 8 : 16);
  const ziel = $derived((breite > 0 && breite < SCHMAL ? 120 : 168) * faktor);
  const spalten = $derived(Math.max(2, Math.floor((breite - 2 * RAND + ABSTAND) / (ziel + ABSTAND))));
  const kachel = $derived(Math.max(60, (breite - 2 * RAND - (spalten - 1) * ABSTAND) / spalten));

  const aufbau = $derived.by(() => {
    const zeilen: Zeile[] = [];
    const zeileVonFoto = new Int32Array(fotos.length);
    const schmal = breite > 0 && breite < SCHMAL;
    const hMonat = Math.round((schmal ? 58 : 76) * faktor);
    const hTag = Math.round((schmal ? 46 : 52) * faktor);
    const hFotos = kachel + ABSTAND;
    let y = oben;
    if (!gruppieren) {
      for (let s = 0; s < fotos.length; s += spalten) {
        const e = Math.min(fotos.length, s + spalten);
        for (let k = s; k < e; k++) zeileVonFoto[k] = zeilen.length;
        zeilen.push({ art: "fotos", start: s, ende: e, y, h: hFotos });
        y += hFotos;
      }
      return { zeilen, zeileVonFoto, gesamtHoehe: y + 120 };
    }
    let i = 0;
    while (i < fotos.length) {
      const t = zerlegen(fotos[i].zeit);
      const monatsSchluessel = fotos[i].zeit.slice(0, 7);
      let m = i;
      while (m < fotos.length && fotos[m].zeit.slice(0, 7) === monatsSchluessel) m++;
      zeilen.push({ art: "monat", text: monatsTitel(t), y, h: hMonat, start: i, ende: m });
      y += hMonat;
      while (i < fotos.length && fotos[i].zeit.slice(0, 7) === monatsSchluessel) {
        const tagesSchluessel = fotos[i].zeit.slice(0, 10);
        let j = i;
        while (j < fotos.length && fotos[j].zeit.slice(0, 10) === tagesSchluessel) j++;
        zeilen.push({ art: "tag", text: tagesTitel(zerlegen(fotos[i].zeit)), y, h: hTag, start: i, ende: j });
        y += hTag;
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
    // Überschriften (Monat/Tag) direkt über der Zeile mit anzeigen; bei der ersten Zeile auch den Kopf
    let ziel = zeile.y;
    for (let i = zi - 1; i >= 0 && aufbau.zeilen[i].art !== "fotos"; i--) ziel = aufbau.zeilen[i].y;
    ziel = zi === 0 || ziel <= oben ? 0 : ziel - 8;
    if (ziel < scroller.scrollTop) scroller.scrollTop = Math.max(0, ziel);
    else if (zeile.y + zeile.h > scroller.scrollTop + hoehe) scroller.scrollTop = zeile.y + zeile.h - hoehe + 16;
  }

  // Wenn sich der Fokus von außen ändert (z. B. nach der Großansicht), sichtbar machen.
  $effect(() => {
    if (fokus >= 0 && fokus < fotos.length) inSichtBringen(fokus);
  });

  // Fokus im gültigen Bereich halten (z. B. nach dem Entfernen von Fotos)
  $effect(() => {
    if (fotos.length > 0 && fokus >= fotos.length) fokus = fotos.length - 1;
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
    // Tasten in Knöpfen des Kopfbereichs gehören nicht dem Raster
    if ((e.target as HTMLElement).closest(".kopfbereich, .tag-knopf")) return;
    if (fotos.length === 0) return;
    // Sortieren: Strg + Pfeil verschiebt das Foto
    if (sortieren && e.ctrlKey && (e.key === "ArrowLeft" || e.key === "ArrowRight")) {
      e.preventDefault();
      if (e.key === "ArrowLeft" && fokus > 0) onverschieben?.(fokus, fokus - 1);
      if (e.key === "ArrowRight" && fokus < fotos.length - 1) onverschieben?.(fokus, fokus + 2);
      return;
    }
    if (auswahl !== null && e.ctrlKey && (e.key === "a" || e.key === "A")) {
      e.preventDefault();
      onalleauswaehlen?.();
      return;
    }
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
        if (auswahl !== null) onauswaehlen?.(fokus, e.shiftKey);
        else if (!sortieren || e.key === "Enter") onoeffnen(fokus);
        return;
      default:
        return;
    }
    e.preventDefault();
    if (auswahl !== null && e.shiftKey && neu !== fokus) {
      fokus = neu;
      onauswaehlen?.(neu, true);
      return;
    }
    fokus = neu;
  }

  function bildFehler(id: number) {
    kaputt = new Set(kaputt).add(id);
  }

  function kachelKlick(e: MouseEvent, index: number) {
    if (klickUnterdruecken) {
      klickUnterdruecken = false;
      return;
    }
    fokus = index;
    if (auswahl !== null) onauswaehlen?.(index, e.shiftKey);
    else if (sortieren) return; // beim Sortieren nur auswählen (für die Knöpfe)
    else if ((e.shiftKey || e.ctrlKey) && onauswahlstarten) onauswahlstarten(index);
    else onoeffnen(index);
  }

  // ------------------------------------------------------------------ Ziehen zum Sortieren
  interface Ziehen {
    von: number;
    startX: number;
    startY: number;
    x: number;
    y: number;
    aktiv: boolean;
    pointerId: number;
  }
  let ziehen = $state<Ziehen | null>(null);
  let einfuegen = $state<{ k: number; x: number; y: number } | null>(null);
  let klickUnterdruecken = false;
  let rollen = 0;

  // ------------------------------------------------------------------ Lange drücken (Finger): Auswahl beginnen
  // Nur ein Zusatz – der Knopf „Auswählen“ bleibt der sichtbare Weg.
  const LANGE_MS = 500;
  let lange: { timer: ReturnType<typeof setTimeout>; x: number; y: number; pointerId: number } | null = null;

  function langeStarten(e: PointerEvent, index: number) {
    if (e.pointerType !== "touch" || auswahl !== null || sortieren || !onauswahlstarten) return;
    langeAbbrechen();
    const start = onauswahlstarten;
    lange = {
      x: e.clientX,
      y: e.clientY,
      pointerId: e.pointerId,
      timer: setTimeout(() => {
        lange = null;
        klickUnterdruecken = true;
        setTimeout(() => (klickUnterdruecken = false), 800);
        fokus = index;
        start(index);
      }, LANGE_MS),
    };
  }

  function langeBewegt(e: PointerEvent) {
    if (lange && e.pointerId === lange.pointerId && Math.hypot(e.clientX - lange.x, e.clientY - lange.y) > 10) langeAbbrechen();
  }

  function langeAbbrechen() {
    if (lange) clearTimeout(lange.timer);
    lange = null;
  }

  function zeigerRunter(e: PointerEvent, index: number) {
    langeStarten(e, index);
    if (!sortieren || gruppieren || e.button !== 0) return;
    ziehen = { von: index, startX: e.clientX, startY: e.clientY, x: e.clientX, y: e.clientY, aktiv: false, pointerId: e.pointerId };
    window.addEventListener("pointermove", zeigerBewegt);
    window.addEventListener("pointerup", zeigerHoch);
    window.addEventListener("pointercancel", ziehenAbbrechen);
  }

  function zeigerBewegt(e: PointerEvent) {
    if (!ziehen || e.pointerId !== ziehen.pointerId) return;
    ziehen.x = e.clientX;
    ziehen.y = e.clientY;
    if (!ziehen.aktiv && Math.hypot(e.clientX - ziehen.startX, e.clientY - ziehen.startY) > 8) {
      ziehen.aktiv = true;
      fokus = ziehen.von;
      rollenStarten();
    }
    if (ziehen.aktiv) {
      e.preventDefault();
      einfuegeStelleBerechnen();
    }
  }

  function zeigerHoch(e: PointerEvent) {
    if (!ziehen || e.pointerId !== ziehen.pointerId) return;
    const z = ziehen;
    const ziel = einfuegen?.k;
    aufraeumen();
    if (z.aktiv) {
      klickUnterdruecken = true;
      // Der Klick folgt direkt; falls nicht (Finger), Sperre bald wieder lösen
      setTimeout(() => (klickUnterdruecken = false), 50);
      if (ziel !== undefined && ziel !== z.von && ziel !== z.von + 1) onverschieben?.(z.von, ziel);
    }
  }

  function ziehenAbbrechen() {
    aufraeumen();
  }

  function aufraeumen() {
    ziehen = null;
    einfuegen = null;
    cancelAnimationFrame(rollen);
    window.removeEventListener("pointermove", zeigerBewegt);
    window.removeEventListener("pointerup", zeigerHoch);
    window.removeEventListener("pointercancel", ziehenAbbrechen);
  }

  onDestroy(() => {
    aufraeumen();
    langeAbbrechen();
  });

  /** Einfügestelle unter dem Zeiger: zwischen zwei Fotos (0 … Anzahl). */
  function einfuegeStelleBerechnen() {
    if (!ziehen || !scroller || fotos.length === 0) return;
    const r = scroller.getBoundingClientRect();
    const schritt = kachel + ABSTAND;
    const x = ziehen.x - r.left - RAND;
    const y = ziehen.y - r.top + scroller.scrollTop - oben;
    const reihen = Math.ceil(fotos.length / spalten);
    const reihe = Math.min(reihen - 1, Math.max(0, Math.floor(y / schritt)));
    const inReihe = Math.min(spalten, fotos.length - reihe * spalten);
    const spalte = Math.min(inReihe, Math.max(0, Math.round(x / schritt)));
    einfuegen = {
      k: reihe * spalten + spalte,
      x: RAND + spalte * schritt - ABSTAND / 2 - 3,
      y: oben + reihe * schritt,
    };
  }

  /** Am oberen/unteren Rand automatisch weiterrollen. */
  function rollenStarten() {
    const schritt = () => {
      if (!ziehen?.aktiv || !scroller) return;
      const r = scroller.getBoundingClientRect();
      const zone = 80;
      let dy = 0;
      if (ziehen.y < r.top + zone) dy = -Math.ceil((r.top + zone - ziehen.y) / 6);
      else if (ziehen.y > r.bottom - zone) dy = Math.ceil((ziehen.y - (r.bottom - zone)) / 6);
      if (dy !== 0) {
        scroller.scrollTop += dy;
        einfuegeStelleBerechnen();
      }
      rollen = requestAnimationFrame(schritt);
    };
    rollen = requestAnimationFrame(schritt);
  }

  const gezogenesFoto = $derived(ziehen?.aktiv ? fotos[ziehen.von] : null);
</script>

{#snippet gruppenKnopf(z: { text: string; start: number; ende: number }, monat: boolean)}
  {@const alleDa = auswahl !== null && fotos.slice(z.start, z.ende).every((f) => auswahl.has(f.id))}
  <button
    type="button"
    class="tag-knopf"
    class:an={alleDa}
    aria-pressed={auswahl !== null ? alleDa : undefined}
    title={monat
      ? alleDa
        ? T.raster.monatAbwaehlen(z.text)
        : T.raster.monatAuswaehlen(z.text)
      : alleDa
        ? T.raster.tagAbwaehlen(z.text)
        : T.raster.tagAuswaehlen(z.text)}
    onclick={() => ongruppewaehlen?.(z.start, z.ende)}
  >
    {#if alleDa}<CircleCheck size={monat ? 30 : 24} aria-hidden={true} />{:else}<Circle size={monat ? 30 : 24} aria-hidden={true} />{/if}
    <span>{z.text}</span>
    <span class="nur-vorleser"
      >{monat ? (alleDa ? T.raster.monatAbwaehlenKurz : T.raster.monatAuswaehlenKurz) : alleDa ? T.raster.tagAbwaehlenKurz : T.raster.tagAuswaehlenKurz}</span
    >
  </button>
{/snippet}

<div
  class="scroller"
  class:sortieren
  bind:this={scroller}
  bind:clientWidth={breite}
  bind:clientHeight={hoehe}
  onscroll={() => {
    scrollY = scroller!.scrollTop;
    langeAbbrechen();
  }}
  onpointermove={langeBewegt}
  onpointerup={langeAbbrechen}
  onpointercancel={langeAbbrechen}
  oncontextmenu={(e) => {
    // Kein Kontextmenü der WebView nach langem Drücken mit dem Finger
    if (lange !== null || klickUnterdruecken) e.preventDefault();
  }}
  onkeydown={taste}
  style:--raster-rand="{RAND}px"
  tabindex="0"
  role="grid"
  aria-label={beschriftung}
  aria-multiselectable={auswahl !== null ? true : undefined}
>
  <div class="innen" style:height="{aufbau.gesamtHoehe}px">
    {#if kopf}
      <div class="kopfbereich" bind:clientHeight={kopfHoehe}>{@render kopf()}</div>
    {/if}
    {#each sichtbar as z (z.y)}
      {#if z.art === "monat"}
        <h2 class="monat" style:transform="translateY({z.y}px)" style:height="{z.h}px">
          {#if ongruppewaehlen && !sortieren}
            {@render gruppenKnopf(z, true)}
          {:else}
            {z.text}
          {/if}
        </h2>
      {:else if z.art === "tag"}
        <h3 class="tag" style:transform="translateY({z.y}px)" style:height="{z.h}px">
          {#if ongruppewaehlen && !sortieren}
            {@render gruppenKnopf(z, false)}
          {:else}
            {z.text}
          {/if}
        </h3>
      {:else if z.art === "fotos"}
        <div class="reihe" role="row" style:transform="translateY({z.y}px)" style:gap="{ABSTAND}px">
          {#each fotos.slice(z.start, z.ende) as f, k (f.id)}
            {@const index = z.start + k}
            {@const gewaehlt = auswahl?.has(f.id) ?? false}
            <div class="zelle" style:width="{kachel}px" style:height="{kachel}px">
            <button
              type="button"
              class="kachel"
              class:fokus={index === fokus}
              class:gewaehlt
              class:gezogen={ziehen?.aktiv && ziehen.von === index}
              tabindex="-1"
              role="gridcell"
              aria-selected={auswahl !== null ? gewaehlt : undefined}
              aria-label={f.dauer !== undefined
                ? T.raster.videoBeschriftung(datumKurz(f.zeit), dauerText(f.dauer))
                : T.raster.fotoBeschriftung(datumKurz(f.zeit))}
              onclick={(e) => kachelKlick(e, index)}
              onpointerdown={(e) => zeigerRunter(e, index)}
            >
              {#if f.v === 1 && !kaputt.has(f.id)}
                <img src={vorschauAdresse(f.id)} alt="" decoding="async" onerror={() => bildFehler(f.id)} />
              {:else if f.v === 2 || kaputt.has(f.id)}
                {#if f.dauer !== undefined}
                  <span class="platzhalter" title={T.raster.videoKaputt}><Film size={36} aria-hidden={true} /></span>
                {:else}
                  <span class="platzhalter" title={T.raster.kaputt}><ImageOff size={36} aria-hidden={true} /></span>
                {/if}
              {:else}
                <span class="platzhalter warten" title={T.raster.wirdVorbereitet}><Hourglass size={28} aria-hidden={true} /></span>
              {/if}
              {#if f.dauer !== undefined}
                <span class="video-zeichen" aria-hidden="true">
                  <Play size={16} fill="currentColor" strokeWidth={0} />{dauerText(f.dauer)}
                </span>
              {/if}
              {#if auswahl !== null}
                <span class="haken" aria-hidden="true">
                  {#if gewaehlt}<Check size={26} strokeWidth={3.2} />{/if}
                </span>
              {/if}
              <!-- Handy: Herzen nur in der Einzelansicht (Wunsch des Nutzers) -->
              {#if !zustand.handy && f.fav && (!onherz || auswahl !== null || sortieren)}
                <span class="herz an still" aria-hidden="true"><Heart size={24} fill="currentColor" /></span>
              {/if}
            </button>
            {#if onherz && auswahl === null && !sortieren && !zustand.handy}
              <button
                type="button"
                class="herz"
                class:an={f.fav}
                tabindex="-1"
                aria-pressed={f.fav}
                aria-label={f.fav ? T.favoriten.herzAn : T.favoriten.herzAus}
                title={f.fav ? T.favoriten.herzAn : T.favoriten.herzAus}
                onclick={() => onherz(f.id, !f.fav)}
              >
                <Heart size={24} fill={f.fav ? "currentColor" : "none"} strokeWidth={2.4} aria-hidden={true} />
              </button>
            {/if}
            </div>
          {/each}
        </div>
      {/if}
    {/each}
    {#if einfuegen}
      <div class="einfuegen" style:transform="translate({einfuegen.x}px, {einfuegen.y}px)" style:height="{kachel}px"></div>
    {/if}
  </div>
</div>

{#if ziehen?.aktiv && gezogenesFoto}
  <div class="geist" style:transform="translate({ziehen.x - kachel * 0.3}px, {ziehen.y - kachel * 0.3}px)" style:width="{kachel * 0.6}px" style:height="{kachel * 0.6}px">
    {#if gezogenesFoto.v === 1}
      <img src={vorschauAdresse(gezogenesFoto.id)} alt="" />
    {/if}
  </div>
{/if}

<style>
  .scroller {
    position: relative;
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
    outline: none;
    scrollbar-width: auto;
    /* Umschalt-Klick soll Fotos auswählen, nicht Text markieren */
    user-select: none;
  }
  .scroller:focus-visible .kachel.fokus {
    outline: 5px solid var(--fokus);
    outline-offset: 2px;
    z-index: 1;
  }
  .innen {
    position: relative;
  }
  .kopfbereich {
    position: absolute;
    top: 0;
    left: var(--raster-rand);
    right: var(--raster-rand);
  }
  .monat,
  .tag,
  .reihe {
    position: absolute;
    top: 0;
    left: var(--raster-rand);
    right: var(--raster-rand);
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
  /* Handy: kleinere Monatsüberschriften (gleiche Grenze wie SCHMAL) */
  @media (max-width: 600px) {
    .monat {
      font-size: calc(22px * var(--schrift-faktor));
    }
  }
  .reihe {
    display: flex;
  }
  .tag-knopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    margin-left: -8px;
    padding: 0 12px 0 8px;
    border: 2px solid transparent;
    border-radius: 22px;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .tag-knopf :global(svg) {
    color: var(--text-leise);
  }
  .tag-knopf:hover {
    background: var(--hg-flaeche);
    border-color: var(--linie);
    color: var(--text);
  }
  .tag-knopf:hover :global(svg),
  .tag-knopf.an :global(svg) {
    color: var(--akzent);
  }
  .tag-knopf.an {
    color: var(--text);
  }
  .nur-vorleser {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .zelle {
    position: relative;
    flex: none;
  }
  .kachel {
    position: relative;
    width: 100%;
    height: 100%;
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

  /* ---- Herz (Favorit): sichtbar bei Favoriten, sonst beim Darüberfahren ---- */
  .herz {
    position: absolute;
    right: 6px;
    bottom: 6px;
    width: 44px;
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: rgba(0, 0, 0, 0.45);
    color: #fff;
    cursor: pointer;
    opacity: 0;
    transition: opacity 0.12s;
    touch-action: manipulation;
  }
  .herz.an {
    color: #ff4d6d;
    opacity: 1;
  }
  .herz.still {
    pointer-events: none;
  }
  .zelle:hover .herz,
  .herz:focus-visible {
    opacity: 1;
  }
  .herz:hover {
    background: rgba(0, 0, 0, 0.7);
  }
  .herz:focus-visible {
    outline: 4px solid var(--fokus);
  }
  /* Ohne Maus (Finger) immer zeigen */
  @media (hover: none) {
    .herz {
      opacity: 1;
    }
  }

  /* ---- Videos: ▶ und Länge unten links ---- */
  .video-zeichen {
    position: absolute;
    left: 6px;
    bottom: 6px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 2px 9px 2px 7px;
    border-radius: 999px;
    background: rgba(0, 0, 0, 0.68);
    color: #fff;
    font-size: 16px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    line-height: 1.5;
    pointer-events: none;
  }

  /* ---- Auswahl ---- */
  .haken {
    position: absolute;
    top: 8px;
    left: 8px;
    width: 38px;
    height: 38px;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    border: 3px solid #fff;
    background: rgba(0, 0, 0, 0.35);
    color: #fff;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.5);
  }
  .gewaehlt .haken {
    background: #0a4fbf;
    border-color: #fff;
  }
  .gewaehlt::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 6px solid var(--akzent);
    border-radius: 6px;
    pointer-events: none;
  }
  .gewaehlt img {
    transform: scale(0.94);
    border-radius: 4px;
  }

  /* ---- Sortieren ---- */
  .sortieren .kachel {
    cursor: grab;
    touch-action: none; /* Finger zieht das Foto statt zu rollen */
  }
  .kachel.gezogen {
    opacity: 0.3;
  }
  .einfuegen {
    position: absolute;
    top: 0;
    left: 0;
    width: 6px;
    border-radius: 3px;
    background: var(--fokus);
    box-shadow: 0 0 0 2px var(--hg);
    pointer-events: none;
    z-index: 2;
  }
  .geist {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 70;
    pointer-events: none;
    border-radius: 8px;
    overflow: hidden;
    border: 3px solid var(--fokus);
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.4);
    background: var(--platzhalter);
    opacity: 0.9;
  }
  .geist img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
