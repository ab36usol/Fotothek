<script lang="ts" generics="W">
  // Eine Gruppe großer Auswahlknöpfe, von denen genau einer gewählt ist (wie Radioknöpfe, aber groß und gut zu treffen).
  // Den Inhalt jedes Knopfes (Symbol, Name, Erklärung) liefert die aufrufende Seite.
  import type { Snippet } from "svelte";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";

  interface Props {
    beschriftung: string;
    werte: readonly W[];
    gewaehlt: W;
    waehlen: (w: W) => void;
    inhalt: Snippet<[W]>;
    /** Mindestbreite eines Knopfes in Bildpunkten */
    breite?: number;
  }

  let { beschriftung, werte, gewaehlt, waehlen, inhalt, breite = 260 }: Props = $props();
</script>

<div class="wahlen" role="radiogroup" aria-label={beschriftung} style:--breite="{breite}px">
  {#each werte as w (w)}
    {@const an = gewaehlt === w}
    <button type="button" class="wahl" class:an role="radio" aria-checked={an} onclick={() => waehlen(w)}>
      <span class="haken">
        {#if an}<CircleCheck size={28} aria-hidden={true} />{:else}<Circle size={28} aria-hidden={true} />{/if}
      </span>
      {@render inhalt(w)}
    </button>
  {/each}
</div>

<style>
  .wahlen {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(var(--breite), 100%), 1fr));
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
    color: var(--text);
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
  .haken {
    display: flex;
    flex: none;
  }
  .wahl.an .haken {
    color: var(--akzent);
  }
</style>
