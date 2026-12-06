<script lang="ts">
  // Oben in der Ansicht „Fotos an einem Ort“: Weltkarte › Italien › Toskana › Lucca – jede Stufe anklickbar.
  import MapIcon from "@lucide/svelte/icons/map";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import type { OrtStufe } from "../lib/kartengruppen";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { weg }: { weg: OrtStufe[] } = $props();
</script>

<nav class="weg" aria-label={T.karte.wegBeschriftung}>
  <button type="button" class="stufe" onclick={() => zustand.zeigen({ art: "karte" })}>
    <MapIcon size={22} aria-hidden={true} /><span>{T.karte.welt}</span>
  </button>
  {#each weg as s, i (s.schluessel + i)}
    <ChevronRight size={20} aria-hidden={true} class="trenner" />
    {#if i < weg.length - 1}
      <button type="button" class="stufe" onclick={() => zustand.zeigen({ art: "ort", weg: weg.slice(0, i + 1) })}>
        <span>{s.name}</span>
      </button>
    {:else}
      <span class="aktuell" aria-current="page">{s.name}</span>
    {/if}
  {/each}
</nav>

<style>
  .weg {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
    padding: 10px 0 12px;
    margin-bottom: 8px;
    border-bottom: 2px solid var(--linie);
  }
  .stufe {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 14px;
    border: 2px solid var(--linie);
    border-radius: 22px;
    background: transparent;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .stufe:hover {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .stufe :global(svg) {
    color: var(--akzent);
  }
  .weg :global(.trenner) {
    color: var(--text-leise);
  }
  .aktuell {
    font-weight: 700;
    padding: 0 6px;
  }
</style>
