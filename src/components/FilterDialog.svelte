<script lang="ts">
  // Filtern nach Schlagwörtern (mit/ohne), Alben (ohne), Sternen, Kamera, Objektiv und Brennweite.
  // Jede Wahl gilt sofort.
  import Check from "@lucide/svelte/icons/check";
  import FunnelX from "@lucide/svelte/icons/funnel-x";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";
  import Tag from "@lucide/svelte/icons/tag";
  import BookImage from "@lucide/svelte/icons/book-image";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import BaumWahl from "./BaumWahl.svelte";
  import { Baum } from "../lib/baum";
  import { api, BRENNWEITEN, type Filter, type FilterAuswahl } from "../lib/api";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let auswahl = $state<FilterAuswahl | null>(null);

  $effect(() => {
    api
      .filterAuswahl()
      .then((a) => (auswahl = a))
      .catch((e) => zustand.fehlerMelden(e));
  });

  function setzen(teil: Partial<Filter>) {
    zustand.filterSetzen(teil);
  }

  function schliessen() {
    zustand.filterDialog = false;
  }

  const f = $derived(zustand.filter);
  const anzahl = (n: number) => n.toLocaleString("de-DE");
  const albenBaum = $derived(new Baum(zustand.alben));

  function schlagwortSetzen(id: number, wert: "mit" | "ohne" | null) {
    const mit = f.schlagwoerter_mit.filter((x) => x !== id);
    const ohne = f.schlagwoerter_ohne.filter((x) => x !== id);
    if (wert === "mit") mit.push(id);
    if (wert === "ohne") ohne.push(id);
    setzen({ schlagwoerter_mit: mit, schlagwoerter_ohne: ohne });
  }

  function albumSetzen(id: number, wert: "mit" | "ohne" | null) {
    const ohne = f.alben_ohne.filter((x) => x !== id);
    if (wert === "ohne") ohne.push(id);
    setzen({ alben_ohne: ohne });
  }
  const keineDaten = $derived(
    auswahl !== null && auswahl.kameras.length === 0 && auswahl.objektive.length === 0 && auswahl.sterne[1] === 0 && auswahl.brennweiten.length === 0,
  );
</script>

{#snippet wahl(an: boolean, name: string, info: string | null, waehlen: () => void)}
  <button type="button" class="wahl" class:an role="radio" aria-checked={an} onclick={waehlen}>
    {#if an}
      <CircleCheck size={26} aria-hidden={true} />
    {:else}
      <Circle size={26} aria-hidden={true} />
    {/if}
    <span class="wahl-text">
      <span class="wahl-name">{name}</span>
      {#if info}<span class="wahl-info">{info}</span>{/if}
    </span>
  </button>
{/snippet}

<Dialog titel={T.filter.titel} onabbrechen={schliessen} breit>
  <p class="leise">{T.filter.text}</p>
  {#if zustand.schlagwoerter.length > 0}
    <section>
      <h3>{T.filter.schlagwoerter}</h3>
      <p class="leise">{T.filter.schlagwoerterText}</p>
      <BaumWahl
        baum={zustand.schlagwortBaum}
        info={(s) => T.alben.anzahl(s.gesamt)}
        mit={f.schlagwoerter_mit}
        ohne={f.schlagwoerter_ohne}
        onaendern={schlagwortSetzen}
        symbol={Tag}
        suchPlatzhalter={T.schlagwoerter.suchPlatzhalter}
        suchBeschriftung={T.schlagwoerter.suchBeschriftung}
        keinTreffer={T.schlagwoerter.keinTreffer}
        ohneBeschriftung={T.filter.ohneBeschriftung}
      />
      {#if f.schlagwoerter_mit.length > 1}
        <p class="mehrere-titel">{T.filter.mehrere}</p>
        <div class="liste zwei" role="radiogroup" aria-label={T.filter.mehrere}>
          {@render wahl(!f.schlagwoerter_alle, T.filter.einesDavon, null, () => setzen({ schlagwoerter_alle: false }))}
          {@render wahl(f.schlagwoerter_alle, T.filter.alleDavon, null, () => setzen({ schlagwoerter_alle: true }))}
        </div>
      {/if}
    </section>
  {/if}
  {#if zustand.alben.length > 0}
    <section>
      <h3>{T.filter.alben}</h3>
      <p class="leise">{T.filter.albenText}</p>
      <BaumWahl
        baum={albenBaum}
        info={(a) => T.alben.anzahl(a.anzahl_gesamt)}
        mit={null}
        ohne={f.alben_ohne}
        onaendern={albumSetzen}
        symbol={BookImage}
        suchPlatzhalter={T.filter.albumSuchen}
        suchBeschriftung={T.filter.albumSuchBeschriftung}
        keinTreffer={T.filter.keinAlbum}
        ohneBeschriftung={T.filter.albumOhneBeschriftung}
      />
    </section>
  {/if}
  {#if auswahl === null}
    <p>{T.filter.laedt}</p>
  {:else if keineDaten}
    {#if zustand.schlagwoerter.length === 0 && zustand.alben.length === 0}<p>{T.filter.keineKameradaten}</p>{/if}
  {:else}
    {@const a = auswahl}
    {#if a.sterne[1] > 0}
      <section>
        <h3>{T.filter.sterne}</h3>
        <div class="liste" role="radiogroup" aria-label={T.filter.sterne}>
          {@render wahl(f.sterne_min === null, T.filter.egal, null, () => setzen({ sterne_min: null }))}
          {#each [1, 2, 3, 4, 5] as n (n)}
            {#if a.sterne[n] > 0}
              {@render wahl(f.sterne_min === n, T.filter.mindestens(n), anzahl(a.sterne[n]), () => setzen({ sterne_min: n }))}
            {/if}
          {/each}
        </div>
      </section>
    {/if}
    {#if a.kameras.length > 0}
      <section>
        <h3>{T.filter.kamera}</h3>
        <div class="liste" role="radiogroup" aria-label={T.filter.kamera}>
          {@render wahl(f.kamera === null, T.filter.alleKameras, null, () => setzen({ kamera: null }))}
          {#each a.kameras as k (k.name)}
            {@render wahl(f.kamera === k.name, k.name, anzahl(k.anzahl), () => setzen({ kamera: k.name }))}
          {/each}
        </div>
      </section>
    {/if}
    {#if a.objektive.length > 0}
      <section>
        <h3>{T.filter.objektiv}</h3>
        <div class="liste" role="radiogroup" aria-label={T.filter.objektiv}>
          {@render wahl(f.objektiv === null, T.filter.alleObjektive, null, () => setzen({ objektiv: null }))}
          {#each a.objektive as o (o.name)}
            {@render wahl(f.objektiv === o.name, o.name, anzahl(o.anzahl), () => setzen({ objektiv: o.name }))}
          {/each}
        </div>
      </section>
    {/if}
    {#if a.brennweiten.length > 0}
      <section>
        <h3>{T.filter.brennweite}</h3>
        <div class="liste" role="radiogroup" aria-label={T.filter.brennweite}>
          {@render wahl(f.brennweite === null, T.filter.alleBrennweiten, null, () => setzen({ brennweite: null }))}
          {#each BRENNWEITEN as b (b)}
            {@const n = a.brennweiten.find((x) => x.bereich === b)?.anzahl ?? 0}
            {#if n > 0}
              {@const bw = T.filter.brennweiten[b]}
              {@render wahl(f.brennweite === b, bw.name, `${bw.text} · ${anzahl(n)}`, () => setzen({ brennweite: b }))}
            {/if}
          {/each}
        </div>
        <p class="leise klein">{T.filter.brennweiteHinweis}</p>
      </section>
    {/if}
  {/if}
  {#snippet knoepfe()}
    <Knopf symbol={FunnelX} text={T.knoepfe.filterEntfernen} deaktiviert={!zustand.filterAktiv} onclick={() => zustand.filterEntfernen()} />
    <Knopf symbol={Check} text={T.filter.fertig} art="haupt" onclick={schliessen} />
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 12px;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--schrift);
    margin-top: 8px;
  }
  section {
    margin-bottom: 24px;
  }
  .mehrere-titel {
    margin: 14px 0 8px;
    font-weight: 700;
  }
  .liste.zwei {
    grid-template-columns: repeat(auto-fill, minmax(min(320px, 100%), 1fr));
  }
  h3 {
    margin: 0 0 8px;
    font-size: var(--schrift-gross);
  }
  .liste {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(260px, 100%), 1fr));
    gap: 8px;
  }
  .wahl {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    padding: 6px 14px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    font-size: var(--schrift);
  }
  .wahl:hover {
    background: var(--hg-flaeche);
  }
  .wahl.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  .wahl.an :global(svg) {
    color: var(--akzent);
  }
  .wahl-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .wahl-name {
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .wahl-info {
    color: var(--text-leise);
  }
</style>
