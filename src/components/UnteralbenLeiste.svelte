<script lang="ts">
  // Oben im Album: die Unteralben als Kacheln und der Schalter „Auch die Fotos aus den Unteralben zeigen“.
  import type { Album } from "../lib/api";
  import AlbumKachel from "./AlbumKachel.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { album }: { album: Album } = $props();

  const kinder = $derived(zustand.kinder(album.id));
</script>

{#if kinder.length > 0}
  <section class="leiste" aria-label={T.alben.unteralbenTitel}>
    <div class="kopf">
      <h2>{T.alben.unteralbenTitel}</h2>
      <label class="schalter">
        <input
          type="checkbox"
          checked={album.unteralben_zeigen}
          onchange={(e) => zustand.unteralbenZeigen(album.id, e.currentTarget.checked)}
        />
        <span>{T.alben.unteralbenZeigen}</span>
      </label>
    </div>
    <ul class="kacheln">
      {#each kinder as k (k.id)}
        <li><AlbumKachel album={k} klein /></li>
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
  .kopf {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 28px;
    margin-bottom: 12px;
  }
  h2 {
    margin: 0;
    font-size: var(--schrift-gross);
  }
  .schalter {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    cursor: pointer;
  }
  .kacheln {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(calc(180px * var(--schrift-faktor)), 100%), 1fr));
    gap: 16px;
  }
</style>
