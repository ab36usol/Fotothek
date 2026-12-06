<script lang="ts">
  // Oben in der Ansicht eines Schlagworts: seine Unter-Schlagwörter zum Anklicken.
  import Tag from "@lucide/svelte/icons/tag";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { id }: { id: number } = $props();

  const kinder = $derived(zustand.schlagwortBaum.kinder(id));
</script>

{#if kinder.length > 0}
  <section class="leiste" aria-label={T.schlagwoerter.unterSchlagwoerter}>
    <h2>{T.schlagwoerter.unterSchlagwoerter}</h2>
    <ul>
      {#each kinder as k (k.id)}
        <li>
          <button type="button" class="chip" onclick={() => zustand.zeigen({ art: "schlagwort", id: k.id })}>
            <Tag size={22} aria-hidden={true} />
            <span class="name">{k.name}</span>
            <span class="info">{T.schlagwoerter.info(k.gesamt, zustand.schlagwortBaum.kinder(k.id).length)}</span>
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  .leiste {
    padding: 12px 0 14px;
    margin-bottom: 8px;
    border-bottom: 2px solid var(--linie);
  }
  h2 {
    margin: 0 0 10px;
    font-size: var(--schrift-gross);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 0 16px 0 12px;
    border: 2px solid var(--linie);
    border-radius: 24px;
    background: transparent;
    cursor: pointer;
  }
  .chip:hover {
    background: var(--hg-flaeche);
    border-color: var(--akzent);
  }
  .chip :global(svg) {
    color: var(--akzent);
  }
  .name {
    font-weight: 700;
  }
  .info {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
</style>
