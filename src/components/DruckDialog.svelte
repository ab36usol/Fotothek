<script lang="ts">
  // Fotos drucken: Anordnung wählen (1, 2 oder 4 Fotos je Seite oder Übersicht), wahlweise mit Datum und Beschreibung.
  // Die Seiten werden unsichtbar vorbereitet und dann mit dem Drucken-Fenster von Windows gedruckt
  // (auf dem Handy mit dem Druckdienst von Android – dort bleiben die Seiten stehen, bis Android fertig ist).
  import X from "@lucide/svelte/icons/x";
  import Printer from "@lucide/svelte/icons/printer";
  import { onDestroy, onMount, tick } from "svelte";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { api, originalAdresse, vorschauAdresse } from "../lib/api";
  import { datumLang } from "../lib/datum";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { fotos }: { fotos: number[] } = $props();

  const D = T.drucken;
  type Art = "eins" | "zwei" | "vier" | "uebersicht";
  const ARTEN: { art: Art; je: number; text: string; hinweis: string }[] = [
    { art: "eins", je: 1, text: D.eins, hinweis: D.einsHinweis },
    { art: "zwei", je: 2, text: D.zwei, hinweis: D.zweiHinweis },
    { art: "vier", je: 4, text: D.vier, hinweis: D.vierHinweis },
    { art: "uebersicht", je: 12, text: D.uebersicht, hinweis: D.uebersichtHinweis },
  ];
  const gemerkt = localStorage.getItem("fotothek.druckArt") as Art | null;
  function startArt(): Art {
    if (gemerkt && ARTEN.some((a) => a.art === gemerkt)) return gemerkt;
    return fotos.length === 1 ? "eins" : "vier";
  }
  let art = $state<Art>(startArt());
  let mitText = $state(localStorage.getItem("fotothek.druckText") !== "nein");
  let laeuft = $state(false);

  const je = $derived(ARTEN.find((a) => a.art === art)?.je ?? 1);
  const seitenZahl = $derived(Math.ceil(fotos.length / je));

  /** Angaben je Foto (Datum, Beschreibung) */
  let texte = $state<Record<number, { datum: string; beschreibung: string | null }>>({});
  /** Gedruckte Seiten – erst beim Drucken gefüllt */
  let seiten = $state<number[][]>([]);
  let bereich: HTMLDivElement | undefined = $state();

  onMount(() => {
    // Der Druckbereich gehört direkt in <body>, damit beim Drucken alles andere verschwinden kann
    if (bereich) document.body.appendChild(bereich);
  });
  onDestroy(() => bereich?.remove());

  async function drucken() {
    if (laeuft) return;
    laeuft = true;
    localStorage.setItem("fotothek.druckArt", art);
    localStorage.setItem("fotothek.druckText", mitText ? "ja" : "nein");
    try {
      if (mitText) {
        const fehlend = fotos.filter((id) => !texte[id]);
        const details = await Promise.all(fehlend.map((id) => api.fotoDetails(id).catch(() => null)));
        const neu = { ...texte };
        details.forEach((d, i) => {
          if (d) neu[fehlend[i]] = { datum: datumLang(d.zeit), beschreibung: d.beschreibung };
        });
        texte = neu;
      }
      const s: number[][] = [];
      for (let i = 0; i < fotos.length; i += je) s.push(fotos.slice(i, i + je));
      seiten = s;
      await tick();
      // Warten, bis alle Bilder geladen sind (höchstens 60 Sekunden)
      const bilder = [...(bereich?.querySelectorAll("img") ?? [])];
      await Promise.race([
        Promise.all(bilder.map((b) => b.decode().catch(() => {}))),
        new Promise((r) => setTimeout(r, 60000)),
      ]);
      if (zustand.handy) await api.handyDrucken(D.auftrag);
      else window.print();
      zustand.druckDialog = null;
    } catch (e) {
      zustand.fehlerMelden(e);
    } finally {
      laeuft = false;
    }
  }

  function schliessen() {
    if (!laeuft) zustand.druckDialog = null;
  }
</script>

<Dialog titel={D.titel(fotos.length)} onabbrechen={schliessen}>
  <fieldset>
    <legend>{D.anordnung}</legend>
    {#each ARTEN as a (a.art)}
      <label class="wahl" class:an={art === a.art}>
        <input type="radio" name="anordnung" value={a.art} bind:group={art} />
        <span class="muster {a.art}" aria-hidden="true">
          {#each { length: a.je } as _, i (i)}<i></i>{/each}
        </span>
        <span class="worte"><strong>{a.text}</strong><small>{a.hinweis}</small></span>
      </label>
    {/each}
  </fieldset>
  <label class="wahl" class:an={mitText}>
    <input type="checkbox" bind:checked={mitText} />
    <span class="worte"><strong>{D.mitText}</strong></span>
  </label>
  <p class="leise">{laeuft ? D.bereitet : D.seiten(seitenZahl)}</p>

  {#snippet knoepfe()}
    <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={schliessen} deaktiviert={laeuft} />
    <Knopf symbol={Printer} text={laeuft ? D.bereitet : D.drucken} art="haupt" onclick={drucken} deaktiviert={laeuft} />
  {/snippet}
</Dialog>

<div class="druck-seiten" bind:this={bereich} aria-hidden="true">
  {#each seiten as seite, s (s)}
    <section class="seite {art}">
      {#each seite as id (id)}
        <figure>
          <div class="bild">
            <img src={art === "uebersicht" ? vorschauAdresse(id) : originalAdresse(id)} alt="" />
          </div>
          {#if mitText && texte[id]}
            <figcaption>
              <span>{texte[id].datum}</span>
              {#if texte[id].beschreibung && art !== "uebersicht"}<span class="beschreibung">{texte[id].beschreibung}</span>{/if}
            </figcaption>
          {/if}
        </figure>
      {/each}
    </section>
  {/each}
</div>

<style>
  fieldset {
    border: none;
    margin: 0 0 12px;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(240px, 100%), 1fr));
    gap: 8px;
  }
  legend {
    font-weight: 700;
    margin-bottom: 8px;
  }
  .wahl {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 56px;
    padding: 8px 12px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    cursor: pointer;
  }
  .wahl.an {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .wahl input {
    width: 24px;
    height: 24px;
    flex: none;
    accent-color: var(--akzent);
  }
  .worte {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .worte small {
    font-size: var(--schrift-klein);
    color: var(--text-leise);
  }
  .leise {
    color: var(--text-leise);
    margin: 10px 0 0;
  }
  /* Kleines Seitenbild als Muster */
  .muster {
    flex: none;
    width: 34px;
    height: 46px;
    padding: 3px;
    box-sizing: border-box;
    border: 2px solid var(--text-leise);
    border-radius: 3px;
    display: grid;
    gap: 2px;
  }
  .muster i {
    background: var(--akzent);
    border-radius: 1px;
  }
  .muster.zwei {
    grid-template-rows: 1fr 1fr;
  }
  .muster.vier {
    grid-template-columns: 1fr 1fr;
  }
  .muster.uebersicht {
    grid-template-columns: repeat(3, 1fr);
    gap: 1px;
  }

  /* ---------- Druck ---------- */
  .druck-seiten {
    display: none;
  }
  @media print {
    :global(body > *:not(.druck-seiten)) {
      display: none !important;
    }
    :global(html),
    :global(body) {
      background: #fff !important;
      height: auto !important;
      overflow: visible !important;
    }
    .druck-seiten {
      display: block;
      color: #000;
      font-family: inherit;
    }
  }
  @page {
    size: A4 portrait;
    margin: 12mm;
  }
  .seite {
    width: 186mm;
    height: 272mm;
    box-sizing: border-box;
    display: grid;
    gap: 6mm;
    break-after: page;
    page-break-after: always;
    overflow: hidden;
  }
  .seite:last-child {
    break-after: auto;
    page-break-after: auto;
  }
  /* --h: höchste Bildhöhe, damit Datum und Beschreibung direkt darunter Platz haben */
  .seite.eins {
    grid-template-rows: 1fr;
    --h: 250mm;
  }
  .seite.zwei {
    grid-template-rows: 1fr 1fr;
    --h: 118mm;
  }
  .seite.vier {
    grid-template-columns: 1fr 1fr;
    grid-template-rows: 1fr 1fr;
    --h: 118mm;
  }
  .seite.uebersicht {
    grid-template-columns: repeat(3, 1fr);
    grid-template-rows: repeat(4, 1fr);
    gap: 4mm;
    --h: 56mm;
  }
  figure {
    margin: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    gap: 2mm;
  }
  .bild {
    display: flex;
    justify-content: center;
    max-width: 100%;
  }
  .bild img {
    max-width: 100%;
    max-height: var(--h);
  }
  figcaption {
    display: flex;
    flex-direction: column;
    text-align: center;
    font-size: 11pt;
  }
  .uebersicht figcaption {
    font-size: 8pt;
  }
  .beschreibung {
    font-style: italic;
  }
</style>
