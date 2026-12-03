<script lang="ts">
  // Alle Schlagwörter mit der Zahl ihrer Fotos. Ein Klick zeigt die Fotos.
  import Tag from "@lucide/svelte/icons/tag";
  import Tags from "@lucide/svelte/icons/tags";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";
</script>

{#if zustand.schlagwoerter.length === 0}
  <div class="leer">
    <Tags size={96} aria-hidden={true} strokeWidth={1.5} />
    <h2>{T.schlagwoerter.leerTitel}</h2>
    <p>{T.schlagwoerter.leerText}</p>
  </div>
{:else}
  <div class="rollen">
    <ul class="liste" aria-label={T.navigation.schlagwoerter}>
      {#each zustand.schlagwoerter as s (s.id)}
        <li>
          <button type="button" class="eintrag" onclick={() => zustand.zeigen({ art: "schlagwort", id: s.id })}>
            <Tag size={28} aria-hidden={true} />
            <span class="text">
              <span class="name">{s.name}</span>
              <span class="info">{T.alben.anzahl(s.anzahl)}{s.automatisch ? ` · ${T.schlagwoerter.automatisch}` : ""}</span>
            </span>
          </button>
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .rollen {
    height: 100%;
    overflow-y: auto;
    padding: 20px var(--rand) 40px;
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(260px * var(--schrift-faktor)), 1fr));
    gap: 10px;
  }
  .eintrag {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 64px;
    padding: 8px 16px;
    border: 2px solid var(--linie);
    border-radius: 14px;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  .eintrag:hover {
    background: var(--hg-flaeche);
    border-color: var(--akzent);
  }
  .eintrag :global(svg) {
    flex: none;
    color: var(--akzent);
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .name {
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .info {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .leer {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 12px;
    padding: 24px;
    max-width: 760px;
    margin: 0 auto;
  }
  .leer h2 {
    margin: 8px 0 0;
    font-size: var(--schrift-titel);
  }
  .leer p {
    margin: 0;
    font-size: var(--schrift-gross);
  }
</style>
