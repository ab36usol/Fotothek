<script lang="ts">
  // Einstellungen: Aussehen, Speicherort, Sicherung, Hilfe.
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Sun from "@lucide/svelte/icons/sun";
  import Moon from "@lucide/svelte/icons/moon";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import Hand from "@lucide/svelte/icons/hand";
  import Knopf from "./Knopf.svelte";
  import SchriftWahl from "./SchriftWahl.svelte";
  import { aussehen, THEMEN } from "../lib/aussehen.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const THEMA_SYMBOL = { system: Monitor, hell: Sun, dunkel: Moon };

  $effect(() => {
    zustand.einstellungenLaden();
  });
</script>

<div class="rollen">
  <div class="seite">
    <section>
      <h2>{T.einstellungen.schrift}</h2>
      <p class="leise">{T.einstellungen.schriftText}</p>
      <SchriftWahl />
    </section>

    <section>
      <h2>{T.einstellungen.farben}</h2>
      <p class="leise">{T.einstellungen.farbenText}</p>
      <div class="wahlen" role="radiogroup" aria-label={T.einstellungen.farben}>
        {#each THEMEN as t (t)}
          {@const an = aussehen.thema === t}
          {@const Symbol = THEMA_SYMBOL[t]}
          <button type="button" class="wahl" class:an role="radio" aria-checked={an} onclick={() => aussehen.themaSetzen(t)}>
            {#if an}<CircleCheck size={28} aria-hidden={true} />{:else}<Circle size={28} aria-hidden={true} />{/if}
            <Symbol size={26} aria-hidden={true} />
            <span class="text">
              <span class="name">{T.einstellungen.themen[t]}</span>
              <span class="info">{T.einstellungen.themenInfo[t]}</span>
            </span>
          </button>
        {/each}
      </div>
    </section>

    <section>
      <h2>{T.einstellungen.speicherort}</h2>
      <p class="leise">{T.einstellungen.speicherortText}</p>
      {#if zustand.einstellungen}
        <p class="pfad"><HardDrive size={26} aria-hidden={true} /><span>{zustand.einstellungen.bibliothek}</span></p>
      {/if}
    </section>

    <section>
      <h2>{T.einstellungen.hilfe}</h2>
      <Knopf symbol={Hand} text={T.einstellungen.begruessungZeigen} onclick={() => (zustand.begruessung = true)} />
    </section>
  </div>
</div>

<style>
  .rollen {
    height: 100%;
    overflow-y: auto;
    padding: 8px var(--rand) 48px;
  }
  .seite {
    max-width: 900px;
  }
  section {
    padding: 20px 0 24px;
    border-bottom: 2px solid var(--linie);
  }
  h2 {
    margin: 0 0 4px;
    font-size: var(--schrift-gross);
  }
  p {
    margin: 0 0 12px;
  }
  .leise {
    color: var(--text-leise);
  }
  .wahlen {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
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
  .wahl.an :global(svg:first-child) {
    color: var(--akzent);
  }
  .text {
    display: flex;
    flex-direction: column;
  }
  .name {
    font-weight: 700;
  }
  .info {
    color: var(--text-leise);
    font-size: var(--schrift-klein);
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
</style>
