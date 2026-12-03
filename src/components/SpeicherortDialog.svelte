<script lang="ts">
  // Speicherort ändern: Rückfrage → Fortschritt → Neustart.
  // Während des Umzugs lässt sich das Fenster nicht schließen (sonst gingen Änderungen verloren).
  import X from "@lucide/svelte/icons/x";
  import FolderInput from "@lucide/svelte/icons/folder-input";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { api } from "../lib/api";
  import { zustand, type Speicherort } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { schritt }: { schritt: Speicherort } = $props();

  const titel = $derived(
    schritt.art === "umziehen"
      ? T.speicherort.umziehenTitel
      : schritt.art === "oeffnen"
        ? T.speicherort.oeffnenTitel
        : schritt.art === "laeuft"
          ? T.speicherort.laeuftTitel
          : T.speicherort.fertigTitel,
  );

  function abbrechen() {
    if (schritt.art === "umziehen" || schritt.art === "oeffnen") zustand.speicherort = null;
  }

  async function neuStarten() {
    try {
      await api.neuStarten();
    } catch (e) {
      console.error(e);
      zustand.melden([T.speicherort.selbstNeuStarten], "info", 0);
    }
  }
</script>

<Dialog {titel} onabbrechen={abbrechen}>
  {#if schritt.art === "umziehen"}
    <p>{T.speicherort.umziehenText}</p>
    <p class="pfad"><HardDrive size={26} aria-hidden={true} /><span>{schritt.ordner}</span></p>
    <p>{T.speicherort.umziehenDauer}</p>
    <p class="leise">{T.speicherort.altBleibt}</p>
  {:else if schritt.art === "oeffnen"}
    <p>{T.speicherort.oeffnenText(schritt.fotos)}</p>
    <p class="pfad"><HardDrive size={26} aria-hidden={true} /><span>{schritt.ordner}</span></p>
    <p class="leise">{T.speicherort.oeffnenHinweis}</p>
  {:else if schritt.art === "laeuft"}
    <p role="status" aria-live="polite">
      <strong>{schritt.gesamt === 0 ? T.speicherort.vorbereiten : T.speicherort.laeuft(schritt.erledigt, schritt.gesamt)}</strong>
    </p>
    <div class="balken" class:unbestimmt={schritt.gesamt === 0}>
      <div class="fuellung" style:width={schritt.gesamt === 0 ? "30%" : `${Math.round((schritt.erledigt / schritt.gesamt) * 100)}%`}></div>
    </div>
    <p class="leise">{T.speicherort.nichtAusschalten}</p>
  {:else}
    <p><strong>{schritt.geoeffnet ? T.speicherort.fertigOeffnen : T.speicherort.fertigUmzug}</strong></p>
    {#if schritt.fehlgeschlagen > 0}<p>{T.speicherort.fehlen(schritt.fehlgeschlagen)}</p>{/if}
    <p>{T.speicherort.neuStartenText}</p>
  {/if}
  {#snippet knoepfe()}
    {#if schritt.art === "umziehen" || schritt.art === "oeffnen"}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={abbrechen} />
      <Knopf
        symbol={schritt.art === "umziehen" ? FolderInput : FolderOpen}
        text={schritt.art === "umziehen" ? T.speicherort.umziehenKnopf : T.speicherort.oeffnenKnopf}
        art="haupt"
        onclick={() => zustand.speicherortBestaetigen()}
      />
    {:else if schritt.art === "fertig"}
      <Knopf symbol={RotateCcw} text={T.speicherort.neuStartenKnopf} art="haupt" onclick={neuStarten} />
    {/if}
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 12px;
  }
  .leise {
    color: var(--text-leise);
  }
  .pfad {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    border-radius: 12px;
    background: var(--hg-flaeche);
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .pfad :global(svg) {
    flex: none;
  }
  .balken {
    height: 18px;
    margin-bottom: 16px;
    border-radius: 9px;
    background: var(--hg);
    border: 2px solid var(--linie);
    overflow: hidden;
    position: relative;
  }
  .fuellung {
    height: 100%;
    background: var(--akzent);
    transition: width 0.3s;
  }
  .unbestimmt .fuellung {
    position: absolute;
    animation: hin-und-her 1.4s ease-in-out infinite alternate;
  }
  @keyframes hin-und-her {
    from {
      left: 0;
    }
    to {
      left: 70%;
    }
  }
</style>
