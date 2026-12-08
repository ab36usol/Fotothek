<script lang="ts">
  // Fotos weitergeben: Kopien (mit Bearbeitung, wahlweise verkleinert, Ort nur auf Wunsch) in einen neuen Ordner.
  // Die Fotos in der Fotothek bleiben unverändert.
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import FolderOutput from "@lucide/svelte/icons/folder-output";
  import Share2 from "@lucide/svelte/icons/share-2";
  import { onDestroy } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { api, ereignisse, type WeitergabeErgebnis } from "../lib/api";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { fotos }: { fotos: number[] } = $props();

  const W = T.weitergeben;
  const GROESSEN = [
    { wert: 1600, text: W.klein, hinweis: W.kleinHinweis },
    { wert: 2560, text: W.mittel, hinweis: W.mittelHinweis },
    { wert: 0, text: W.voll, hinweis: W.vollHinweis },
  ];
  const gemerkt = Number(localStorage.getItem("fotothek.weitergabeGroesse") ?? 1600);
  let groesse = $state(GROESSEN.some((g) => g.wert === gemerkt) ? gemerkt : 1600);
  let mitOrt = $state(false);
  let laeuft = $state(false);
  let fortschritt = $state<{ erledigt: number; gesamt: number } | null>(null);
  let ergebnis = $state<WeitergabeErgebnis | null>(null);

  let aufheben: (() => void) | undefined;
  ereignisse.weitergabeFortschritt((p) => (fortschritt = p)).then((f) => (aufheben = f));
  onDestroy(() => aufheben?.());

  /** Handy: Kopien anlegen, dann öffnet Android „Teilen“ – der Dialog geht gleich zu */
  async function teilen() {
    if (laeuft) return;
    localStorage.setItem("fotothek.weitergabeGroesse", String(groesse));
    laeuft = true;
    fortschritt = { erledigt: 0, gesamt: fotos.length };
    try {
      const e = await api.teilen(fotos, { groesse, mit_ort: mitOrt }, W.teilenMit);
      laeuft = false;
      if (e.fehlgeschlagen > 0) zustand.melden([W.fehlgeschlagen(e.fehlgeschlagen)], "warnung", 0);
      schliessen();
    } catch (e) {
      laeuft = false;
      zustand.melden([zustand.ortFehler(e)], "warnung", 0);
    }
  }

  async function starten() {
    if (zustand.handy) return teilen();
    if (laeuft) return;
    const ziel = await open({ directory: true, multiple: false, title: W.ordnerTitel, defaultPath: localStorage.getItem("fotothek.weitergabeOrdner") ?? undefined });
    if (typeof ziel !== "string") return;
    localStorage.setItem("fotothek.weitergabeOrdner", ziel);
    localStorage.setItem("fotothek.weitergabeGroesse", String(groesse));
    laeuft = true;
    fortschritt = { erledigt: 0, gesamt: fotos.length };
    try {
      ergebnis = await api.weitergeben(fotos, ziel, { groesse, mit_ort: mitOrt });
    } catch (e) {
      zustand.melden([zustand.ortFehler(e)], "warnung", 0);
    } finally {
      laeuft = false;
    }
  }

  function zeigen() {
    if (ergebnis) api.ordnerZeigen(ergebnis.ordner).catch((e) => zustand.fehlerMelden(e));
  }

  function schliessen() {
    if (laeuft) return;
    zustand.weitergebenDialog = null;
  }
</script>

<Dialog titel={zustand.handy ? W.titelHandy(fotos.length) : W.titel(fotos.length)} onabbrechen={schliessen}>
  {#if ergebnis}
    <p class="fertig" role="status">{W.fertig(ergebnis.fertig, ergebnis.name)}</p>
    {#if ergebnis.fehlgeschlagen > 0}
      <p class="warnung">{W.fehlgeschlagen(ergebnis.fehlgeschlagen)}</p>
    {/if}
    <p class="leise">{W.fertigHinweis}</p>
  {:else if laeuft}
    <p class="fertig" role="status">{W.laeuft(fortschritt?.erledigt ?? 0, fortschritt?.gesamt ?? fotos.length)}</p>
    <progress max={fortschritt?.gesamt ?? fotos.length} value={fortschritt?.erledigt ?? 0}></progress>
  {:else}
    <p class="leise">{zustand.handy ? W.hinweisHandy : W.hinweis}</p>
    <fieldset>
      <legend>{W.groesse}</legend>
      {#each GROESSEN as g (g.wert)}
        <label class="wahl" class:an={groesse === g.wert}>
          <input type="radio" name="groesse" value={g.wert} bind:group={groesse} />
          <span><strong>{g.text}</strong><small>{g.hinweis}</small></span>
        </label>
      {/each}
    </fieldset>
    <label class="wahl" class:an={mitOrt}>
      <input type="checkbox" bind:checked={mitOrt} />
      <span><strong>{W.mitOrt}</strong><small>{mitOrt ? W.mitOrtHinweis : W.ohneOrtHinweis}</small></span>
    </label>
  {/if}

  {#snippet knoepfe()}
    {#if ergebnis}
      <Knopf symbol={FolderOpen} text={W.ordnerZeigen} onclick={zeigen} />
      <Knopf symbol={Check} text={T.knoepfe.fertig} art="haupt" onclick={schliessen} />
    {:else}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={schliessen} deaktiviert={laeuft} />
      {#if zustand.handy}
        <Knopf symbol={Share2} text={W.startenHandy} art="haupt" onclick={starten} deaktiviert={laeuft} />
      {:else}
        <Knopf symbol={FolderOutput} text={W.starten} art="haupt" onclick={starten} deaktiviert={laeuft} />
      {/if}
    {/if}
  {/snippet}
</Dialog>

<style>
  .leise {
    margin: 0 0 12px;
    color: var(--text-leise);
  }
  .fertig {
    margin: 0 0 12px;
    font-weight: 700;
    font-size: var(--schrift-gross);
  }
  .warnung {
    font-weight: 700;
    color: var(--gefahr, #b42318);
  }
  progress {
    width: 100%;
    height: 20px;
  }
  fieldset {
    border: none;
    margin: 0 0 12px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  legend {
    font-weight: 700;
    margin-bottom: 8px;
  }
  .wahl {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 8px 14px;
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
  .wahl span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .wahl small {
    font-size: var(--schrift-klein);
    color: var(--text-leise);
  }
</style>
