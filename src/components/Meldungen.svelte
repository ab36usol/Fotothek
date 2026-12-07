<script lang="ts">
  // Freundliche Hinweise unten im Fenster („3 Fotos waren schon vorhanden.“).
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Info from "@lucide/svelte/icons/info";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const symbole = { erfolg: CircleCheck, info: Info, warnung: TriangleAlert };
</script>

<div class="stapel" aria-live="polite">
  {#each zustand.meldungen as m (m.id)}
    {@const Symbol = symbole[m.art]}
    <div class="meldung {m.art}" role="status">
      <Symbol size={30} aria-hidden={true} />
      <div class="zeilen">
        {#each m.zeilen as z}
          <p>{z}</p>
        {/each}
      </div>
      {#if m.aktion}
        {@const aktion = m.aktion}
        <button
          type="button"
          class="aktion"
          onclick={() => {
            zustand.meldungSchliessen(m.id);
            aktion.ausfuehren();
          }}
        >
          <Undo2 size={24} aria-hidden={true} /><span>{aktion.text}</span>
        </button>
      {/if}
      <button type="button" class="ok" onclick={() => zustand.meldungSchliessen(m.id)}>{T.knoepfe.ok}</button>
    </div>
  {/each}
</div>

<style>
  .stapel {
    position: fixed;
    left: 50%;
    /* Über der Leiste unten (Handy) bzw. der Gestenleiste */
    bottom: calc(24px + max(var(--unten-hoehe, 0px), env(safe-area-inset-bottom)));
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    gap: 12px;
    width: min(680px, calc(100vw - 32px));
    z-index: 50;
    pointer-events: none;
  }
  .meldung {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 16px 18px;
    border-radius: var(--rundung);
    background: var(--hg);
    color: var(--text);
    border: 3px solid var(--linie);
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.25);
  }
  .erfolg {
    border-color: var(--erfolg);
  }
  .erfolg > :global(svg) {
    color: var(--erfolg);
  }
  .warnung {
    border-color: var(--gefahr);
  }
  .warnung > :global(svg) {
    color: var(--gefahr);
  }
  .zeilen {
    flex: 1;
  }
  p {
    margin: 2px 0;
  }
  .aktion {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: var(--knopf-hoehe);
    padding: 0 18px;
    border-radius: var(--rundung);
    border: 2px solid var(--akzent);
    background: var(--akzent);
    color: var(--akzent-text);
    font-weight: 700;
    cursor: pointer;
    white-space: nowrap;
  }
  .ok {
    min-width: 88px;
    min-height: var(--knopf-hoehe);
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg-flaeche);
    font-weight: 700;
    cursor: pointer;
  }
</style>
