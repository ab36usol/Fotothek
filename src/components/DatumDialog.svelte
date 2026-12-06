<script lang="ts">
  // Datum von Hand ändern – für ein Foto oder eine Auswahl. Die Fotodatei bleibt unverändert;
  // das ursprüngliche Datum lässt sich jederzeit wiederherstellen.
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import History from "@lucide/svelte/icons/history";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { api, type FotoDetails } from "../lib/api";
  import { datumLang } from "../lib/datum";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { fotos }: { fotos: number[] } = $props();

  let erstes = $state<FotoDetails | null>(null);
  let datum = $state("");
  let uhrzeit = $state("");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let feld: HTMLInputElement | undefined = $state();

  // Bisheriges Datum (des ersten Fotos) als Vorschlag
  $effect(() => {
    const id = fotos[0];
    api
      .fotoDetails(id)
      .then((d) => {
        if (fotos[0] !== id) return;
        erstes = d;
        if (datum === "") datum = d.zeit.slice(0, 10);
        if (uhrzeit === "" && fotos.length === 1) uhrzeit = d.zeit.slice(11, 16);
      })
      .catch((e) => console.error(e));
  });

  $effect(() => {
    feld?.focus();
  });

  function gueltig(d: string): boolean {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(d)) return false;
    const [j, m, t] = d.split("-").map(Number);
    const x = new Date(j, m - 1, t);
    return j >= 1800 && j <= 2200 && x.getFullYear() === j && x.getMonth() === m - 1 && x.getDate() === t;
  }

  async function speichern(e?: SubmitEvent) {
    e?.preventDefault();
    if (laeuft) return;
    if (datum === "") {
      fehler = T.vonHand.datumFehlt;
      return;
    }
    if (!gueltig(datum)) {
      fehler = T.vonHand.datumUngueltig;
      return;
    }
    fehler = null;
    laeuft = true;
    const ok = await zustand.datumSetzen(fotos, datum, uhrzeit.trim() === "" ? null : uhrzeit);
    laeuft = false;
    if (ok) schliessen();
  }

  async function ursprung() {
    if (laeuft) return;
    laeuft = true;
    const ok = await zustand.datumZuruecksetzen(fotos);
    laeuft = false;
    if (ok) schliessen();
  }

  function schliessen() {
    zustand.datumDialog = null;
  }

  const zeigeUrsprung = $derived(fotos.length > 1 || (erstes?.zeit_vorher ?? null) !== null);
</script>

<Dialog titel={T.vonHand.datumTitel(fotos.length)} onabbrechen={schliessen}>
  {#if erstes && fotos.length === 1}
    <p class="bisher">{T.vonHand.bisher(datumLang(erstes.zeit))}</p>
    {#if erstes.zeit_vorher}
      <p class="leise">{T.vonHand.ursprung}: {datumLang(erstes.zeit_vorher)}</p>
    {/if}
  {/if}
  <p class="leise">{T.vonHand.datumHinweis(fotos.length)}</p>

  <form class="felder" onsubmit={speichern}>
    <label>
      <span>{T.vonHand.datumFeld}</span>
      <input type="date" bind:this={feld} bind:value={datum} min="1800-01-01" max="2200-12-31" required />
    </label>
    <label>
      <span>{T.vonHand.uhrzeitFeld}</span>
      <input type="time" bind:value={uhrzeit} />
    </label>
    <!-- Enter im Feld speichert -->
    <button type="submit" hidden aria-hidden="true" tabindex="-1"></button>
  </form>
  <p class="leise">{fotos.length === 1 ? T.vonHand.uhrzeitHinweisEins : T.vonHand.uhrzeitHinweisMehrere}</p>
  {#if fehler}
    <p class="fehler" role="alert">{fehler}</p>
  {/if}

  {#snippet knoepfe()}
    {#if zeigeUrsprung}
      <Knopf symbol={History} text={T.vonHand.datumUrsprung} onclick={ursprung} deaktiviert={laeuft} />
    {/if}
    <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={schliessen} />
    <Knopf symbol={Check} text={T.vonHand.datumSpeichern} art="haupt" onclick={() => speichern()} deaktiviert={laeuft} />
  {/snippet}
</Dialog>

<style>
  .bisher {
    margin: 0 0 6px;
    font-weight: 700;
  }
  .leise {
    margin: 6px 0;
    color: var(--text-leise, inherit);
  }
  .felder {
    display: flex;
    flex-wrap: wrap;
    gap: 16px 24px;
    margin: 18px 0 6px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-weight: 700;
  }
  input {
    min-height: 48px;
    padding: 6px 12px;
    font-size: var(--schrift-gross);
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg);
    color: var(--text);
  }
  .fehler {
    margin: 10px 0 0;
    font-weight: 700;
    color: var(--gefahr, #b42318);
  }
</style>
