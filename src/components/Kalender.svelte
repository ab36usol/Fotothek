<script lang="ts">
  // Kalender: Jahre mit ihren 12 Monaten (Stufe 1) und ein Monatsblatt mit den Tagen (Stufe 2).
  // Die Fotos eines Tages (Stufe 3) zeigt das gewohnte Fotoraster in App.svelte.
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import ImageIcon from "@lucide/svelte/icons/image";
  import Sparkles from "@lucide/svelte/icons/sparkles";
  import { tick } from "svelte";
  import { vorschauAdresse } from "../lib/api";
  import { MONATE, datumKurz } from "../lib/datum";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const ansicht = $derived(zustand.ansicht);
  const zwei = (n: number) => String(n).padStart(2, "0");
  const heute = (() => {
    const d = new Date();
    return `${d.getFullYear()}-${zwei(d.getMonth() + 1)}-${zwei(d.getDate())}`;
  })();

  // ---------- Monatsblatt ----------
  const monat = $derived(ansicht.art === "kalender_monat" ? ansicht.monat : null);

  /** Zellen des Monatsblatts: null = leer (vor dem 1. bzw. nach dem letzten Tag) */
  const zellen = $derived.by(() => {
    if (!monat) return [];
    const jahr = Number(monat.slice(0, 4));
    const m = Number(monat.slice(5, 7));
    const versatz = (new Date(jahr, m - 1, 1).getDay() + 6) % 7; // Montag = 0
    const tage = new Date(jahr, m, 0).getDate();
    const aus: (string | null)[] = Array(versatz).fill(null);
    for (let t = 1; t <= tage; t++) aus.push(`${monat}-${zwei(t)}`);
    while (aus.length % 7 !== 0) aus.push(null);
    return aus;
  });

  let blatt: HTMLDivElement | undefined = $state();

  function fokussieren(tag: string) {
    blatt?.querySelector<HTMLButtonElement>(`button[data-tag="${tag}"]`)?.focus();
  }

  /** Nächster Tag mit Fotos in diesem Monat, in Schritten von `schritt` Tagen */
  function tagMitFotos(von: string, schritt: number): string | null {
    const jahr = Number(von.slice(0, 4));
    const m = Number(von.slice(5, 7));
    let d = new Date(jahr, m - 1, Number(von.slice(8, 10)));
    for (;;) {
      d = new Date(d.getFullYear(), d.getMonth(), d.getDate() + schritt);
      if (d.getMonth() !== m - 1 || d.getFullYear() !== jahr) return null;
      const t = `${d.getFullYear()}-${zwei(d.getMonth() + 1)}-${zwei(d.getDate())}`;
      if (zustand.kalenderKarte.has(t)) return t;
    }
  }

  function monatWechseln(richtung: -1 | 1) {
    if (!monat) return;
    const ziel = zustand.kalenderMonatDaneben(monat, richtung);
    if (ziel) {
      zustand.kalenderZuletzt = null;
      zustand.zeigen({ art: "kalender_monat", monat: ziel });
    }
  }

  function blattTaste(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement).closest<HTMLElement>("button[data-tag]")?.dataset.tag;
    let ziel: string | null = null;
    switch (e.key) {
      case "ArrowRight": if (tag) ziel = tagMitFotos(tag, 1); break;
      case "ArrowLeft": if (tag) ziel = tagMitFotos(tag, -1); break;
      case "ArrowDown": if (tag) ziel = tagMitFotos(tag, 7) ?? tagMitFotos(tag, 1); break;
      case "ArrowUp": if (tag) ziel = tagMitFotos(tag, -7) ?? tagMitFotos(tag, -1); break;
      case "PageUp": e.preventDefault(); monatWechseln(-1); return;
      case "PageDown": e.preventDefault(); monatWechseln(1); return;
      default: return;
    }
    e.preventDefault();
    if (ziel) fokussieren(ziel);
  }

  // Wischen mit dem Finger (oder Ziehen mit der Maus) blättert den Monat
  let wischStart: { x: number; y: number } | null = null;
  let gewischt = false;
  function zeigerRunter(e: PointerEvent) {
    wischStart = { x: e.clientX, y: e.clientY };
    gewischt = false;
  }
  function zeigerHoch(e: PointerEvent) {
    if (!wischStart) return;
    const dx = e.clientX - wischStart.x;
    const dy = e.clientY - wischStart.y;
    wischStart = null;
    if (Math.abs(dx) > 70 && Math.abs(dx) > 1.5 * Math.abs(dy)) {
      gewischt = true;
      monatWechseln(dx < 0 ? 1 : -1);
    }
  }

  function tagOeffnen(tag: string) {
    if (gewischt) {
      gewischt = false;
      return;
    }
    zustand.kalenderZuletzt = tag;
    zustand.zeigen({ art: "kalender_tag", tag });
  }

  function monatOeffnen(m: string) {
    zustand.kalenderZuletzt = m;
    zustand.zeigen({ art: "kalender_monat", monat: m });
  }

  // Beim Öffnen: den zuletzt gewählten Monat bzw. Tag wieder in den Blick nehmen, sonst den ersten mit Fotos
  $effect(() => {
    const art = ansicht.art;
    const geladen = zustand.kalenderGeladen;
    const zuletzt = zustand.kalenderZuletzt;
    void monat;
    if (!geladen) return;
    tick().then(() => {
      if (art === "kalender_monat") {
        const ziel =
          (zuletzt && blatt?.querySelector<HTMLButtonElement>(`button[data-tag="${zuletzt}"]`)) ||
          blatt?.querySelector<HTMLButtonElement>("button[data-tag]");
        ziel?.focus();
      } else if (art === "kalender" && zuletzt) {
        const k = document.querySelector<HTMLButtonElement>(`button[data-monat="${zuletzt}"]`);
        k?.focus();
        k?.scrollIntoView({ block: "center" });
      }
    });
  });
</script>

{#if !zustand.kalenderGeladen}
  <!-- lädt -->
{:else if zustand.kalenderTage.length === 0}
  <div class="leer">
    <CalendarDays size={96} aria-hidden={true} strokeWidth={1.5} />
    <h2>{T.kalender.leerTitel}</h2>
    <p>{T.kalender.leerText}</p>
  </div>
{:else if ansicht.art === "kalender"}
  <div class="rollen">
    {#each zustand.kalenderJahre as j (j.jahr)}
      <section class="jahr">
        <div class="jahr-kopf">
          <h2>{j.jahr} <span class="leise">· {T.kalender.fotos(j.anzahl)}</span></h2>
          <button type="button" class="rueckblick" title={T.erinnerungen.jahresrueckblickHinweis(j.jahr)} onclick={() => zustand.jahresrueckblick(j.jahr)}>
            <Sparkles size={22} aria-hidden={true} /><span>{T.erinnerungen.jahresrueckblick} {j.jahr}</span>
          </button>
        </div>
        <ul class="monate" aria-label={T.kalender.monatsListe(j.jahr)}>
          {#each MONATE as name, i (name)}
            {@const m = j.monate.get(i + 1)}
            <li>
              {#if m}
                <button
                  type="button"
                  class="monat"
                  data-monat={m.monat}
                  aria-label={T.kalender.monatBeschriftung(`${name} ${j.jahr}`, m.anzahl)}
                  onclick={() => monatOeffnen(m.monat)}
                >
                  <span class="monat-bild">
                    {#if m.v === 1}
                      <img src={vorschauAdresse(m.foto)} alt="" loading="lazy" decoding="async" />
                    {:else}
                      <ImageIcon size={32} aria-hidden={true} />
                    {/if}
                  </span>
                  <span class="monat-name">{name}</span>
                  <span class="monat-zahl">{T.kalender.fotos(m.anzahl)}</span>
                </button>
              {:else}
                <div class="monat leer-monat" aria-label={T.kalender.monatBeschriftung(`${name} ${j.jahr}`, 0)} role="img">
                  <span class="monat-bild"></span>
                  <span class="monat-name">{name}</span>
                  <span class="monat-zahl">–</span>
                </div>
              {/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  </div>
{:else if ansicht.art === "kalender_monat"}
  <div class="rollen">
    <div
      class="blatt"
      bind:this={blatt}
      role="grid"
      tabindex="-1"
      aria-label={T.navigation.kalender}
      onkeydown={blattTaste}
      onpointerdown={zeigerRunter}
      onpointerup={zeigerHoch}
    >
      <div class="kopfzeile" role="row">
        {#each T.kalender.wochentageKurz as w, i (w)}
          <span class="wochentag" role="columnheader"><abbr title={T.kalender.wochentageLang[i]}>{w}</abbr></span>
        {/each}
      </div>
      {#each { length: zellen.length / 7 } as _, woche (woche)}
        <div class="woche" role="row">
          {#each zellen.slice(woche * 7, woche * 7 + 7) as tag, i (tag ?? `leer-${woche}-${i}`)}
            {#if tag === null}
              <span class="zelle aussen" role="gridcell"></span>
            {:else}
              {@const k = zustand.kalenderKarte.get(tag)}
              {@const nr = Number(tag.slice(8, 10))}
              {#if k}
                <span class="zelle" role="gridcell">
                  <button
                    type="button"
                    class="tag-knopf"
                    class:heute={tag === heute}
                    data-tag={tag}
                    aria-label={T.kalender.tagBeschriftung(datumKurz(tag), k.anzahl)}
                    onclick={() => tagOeffnen(tag)}
                  >
                    {#if k.v === 1}
                      <img src={vorschauAdresse(k.foto)} alt="" decoding="async" />
                    {/if}
                    <span class="nr">{nr}</span>
                    <span class="zahl">{k.anzahl}</span>
                  </button>
                </span>
              {:else}
                <span class="zelle ohne" class:heute={tag === heute} role="gridcell">
                  <span class="nr">{nr}</span>
                  {#if tag === heute}<span class="heute-text">{T.kalender.heute}</span>{/if}
                </span>
              {/if}
            {/if}
          {/each}
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .rollen {
    height: 100%;
    overflow-y: auto;
    padding: 16px var(--rand) 40px;
  }
  .leise {
    color: var(--text-leise);
    font-weight: 400;
  }
  /* ---------- Jahre ---------- */
  .jahr {
    margin-bottom: 28px;
  }
  .jahr-kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 20px;
    margin: 0 0 12px;
  }
  .jahr h2 {
    margin: 0;
    font-size: var(--schrift-titel);
  }
  .rueckblick {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 14px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg);
    color: var(--text);
    font: inherit;
    font-weight: 700;
    cursor: pointer;
  }
  .rueckblick:hover {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .rueckblick :global(svg) {
    color: var(--akzent);
  }
  .monate {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(calc(150px * var(--schrift-faktor)), 100%), 1fr));
    gap: 12px;
  }
  .monat {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
    padding: 6px 6px 10px;
    border: 2px solid var(--linie);
    border-radius: 14px;
    background: transparent;
    text-align: left;
    font: inherit;
    color: inherit;
  }
  button.monat {
    cursor: pointer;
  }
  button.monat:hover {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .monat-bild {
    aspect-ratio: 4 / 3;
    border-radius: 9px;
    overflow: hidden;
    background: var(--platzhalter);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-leise);
  }
  .monat-bild img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .monat-name {
    font-weight: 700;
    padding: 0 4px;
  }
  .monat-zahl {
    color: var(--text-leise);
    font-size: var(--schrift);
    padding: 0 4px;
  }
  .leer-monat {
    opacity: 0.55;
    border-style: dashed;
  }
  .leer-monat .monat-bild {
    background: transparent;
  }
  /* ---------- Monatsblatt ---------- */
  .blatt {
    max-width: 1100px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    touch-action: pan-y;
  }
  .blatt:focus {
    outline: none;
  }
  .kopfzeile,
  .woche {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 6px;
  }
  .wochentag {
    text-align: center;
    font-weight: 700;
    color: var(--text-leise);
    padding: 4px 0;
  }
  .wochentag abbr {
    text-decoration: none;
  }
  .zelle {
    position: relative;
    aspect-ratio: 1 / 0.85;
    min-height: 56px;
    border-radius: 12px;
  }
  .zelle.ohne {
    border: 2px solid var(--linie);
    color: var(--text-leise);
  }
  .zelle.aussen {
    border: none;
  }
  .tag-knopf {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    padding: 0;
    border: 2px solid var(--akzent);
    border-radius: 12px;
    overflow: hidden;
    background: var(--hg-flaeche);
    cursor: pointer;
    color: inherit;
    font: inherit;
  }
  .tag-knopf img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .tag-knopf:hover {
    border-width: 4px;
  }
  .nr {
    position: absolute;
    top: 6px;
    left: 8px;
    font-weight: 700;
  }
  .tag-knopf .nr,
  .tag-knopf .zahl {
    padding: 1px 8px;
    border-radius: 10px;
    background: var(--hg);
    color: var(--text);
  }
  .tag-knopf .nr {
    top: 5px;
    left: 5px;
  }
  .zahl {
    position: absolute;
    right: 5px;
    bottom: 5px;
    font-size: var(--schrift);
    font-weight: 700;
  }
  .heute {
    outline: 3px dashed var(--akzent);
    outline-offset: 2px;
  }
  .heute-text {
    position: absolute;
    left: 8px;
    bottom: 6px;
    font-size: var(--schrift);
  }
  .leer {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 12px;
    padding: 24px;
    max-width: 760px;
    margin: 0 auto;
  }
  .leer h2 {
    margin: 8px 0 0;
    font-size: var(--schrift-titel);
  }
  .leer p {
    margin: 0;
    font-size: var(--schrift-gross);
  }
</style>
