<script lang="ts">
  // Über den Suchergebnissen: passende Alben (als Kacheln) und passende Schlagwörter.
  import Tag from "@lucide/svelte/icons/tag";
  import AlbumKachel from "./AlbumKachel.svelte";
  import { falten, zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const woerter = $derived(falten(zustand.suchtext).split(/[\s,;]+/).filter((w) => w !== ""));

  /** Alben, deren Name (mit den Alben darüber) alle Suchwörter enthält */
  const alben = $derived(
    woerter.length === 0
      ? []
      : zustand.alben
          .filter((a) => {
            const weg = falten(zustand.pfad(a.id).map((x) => x.name).join(" "));
            return woerter.every((w) => weg.includes(w));
          })
          .slice(0, 12),
  );

  const schlagwoerter = $derived(
    woerter.length === 0 ? [] : zustand.schlagwoerter.filter((s) => woerter.every((w) => falten(s.name).includes(w))).slice(0, 20),
  );
</script>

{#if alben.length > 0 || schlagwoerter.length > 0}
  <div class="treffer">
    {#if alben.length > 0}
      <section aria-label={T.suche.alben}>
        <h2>{T.suche.alben}</h2>
        <ul class="kacheln">
          {#each alben as a (a.id)}
            <li><AlbumKachel album={a} klein /></li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if schlagwoerter.length > 0}
      <section aria-label={T.suche.schlagwoerter}>
        <h2>{T.suche.schlagwoerter}</h2>
        <ul class="chips">
          {#each schlagwoerter as s (s.id)}
            <li>
              <button type="button" class="chip" onclick={() => zustand.zeigen({ art: "schlagwort", id: s.id })}>
                <Tag size={22} aria-hidden={true} />
                <span class="name">{s.eltern !== null ? zustand.schlagwortPfad(s.id) : s.name}</span>
                <span class="anzahl">{T.alben.anzahl(s.gesamt)}</span>
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  </div>
{/if}

<style>
  .treffer {
    padding: 12px 0 14px;
    margin-bottom: 8px;
    border-bottom: 2px solid var(--linie);
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  h2 {
    margin: 0 0 10px;
    font-size: var(--schrift-gross);
  }
  .kacheln {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(calc(180px * var(--schrift-faktor)), 100%), 1fr));
    gap: 16px;
  }
  .chips {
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
    border: 2px solid var(--akzent);
    border-radius: 24px;
    background: var(--akzent-hell);
    cursor: pointer;
    font-size: var(--schrift);
  }
  .chip:hover {
    background: var(--hg-flaeche-stark);
  }
  .name {
    font-weight: 700;
  }
  .anzahl {
    color: var(--text-leise);
  }
</style>
