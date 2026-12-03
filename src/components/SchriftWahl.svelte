<script lang="ts">
  // Drei große Knöpfe: Normal / Groß / Sehr groß – mit Schriftprobe. Gilt sofort.
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";
  import { aussehen, SCHRIFTGROESSEN } from "../lib/aussehen.svelte";
  import { T } from "../lib/texte";

  const PROBE: Record<string, number> = { normal: 22, gross: 26, sehrgross: 31 };
</script>

<div class="wahlen" role="radiogroup" aria-label={T.einstellungen.schrift}>
  {#each SCHRIFTGROESSEN as s (s)}
    {@const an = aussehen.schrift === s}
    <button type="button" class="wahl" class:an role="radio" aria-checked={an} onclick={() => aussehen.schriftSetzen(s)}>
      {#if an}<CircleCheck size={28} aria-hidden={true} />{:else}<Circle size={28} aria-hidden={true} />{/if}
      <span class="probe" style:font-size="{PROBE[s]}px" aria-hidden="true">{T.einstellungen.probe}</span>
      <span class="name">{T.einstellungen.schriftgroessen[s]}</span>
    </button>
  {/each}
</div>

<style>
  .wahlen {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
  }
  .wahl {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 64px;
    padding: 8px 16px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    cursor: pointer;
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
  .probe {
    font-weight: 700;
    width: 44px;
    text-align: center;
  }
  .name {
    font-weight: 700;
  }
</style>
