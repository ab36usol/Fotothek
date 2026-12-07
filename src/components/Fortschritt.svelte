<script lang="ts">
  // Sichtbarer Fortschritt beim Sichern, beim Hinzufügen und beim Vorbereiten der Vorschaubilder.
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";
  import Balken from "./Balken.svelte";

  const eintrag = $derived.by(() => {
    const s = zustand.sicherung;
    if (s) {
      if (s.gesamt === 0) return { text: T.fortschritt.sichernStart, anteil: null };
      return { text: T.fortschritt.sichern(s.erledigt, s.gesamt), anteil: s.erledigt / s.gesamt };
    }
    const h = zustand.hinzufuegen;
    if (h && zustand.handyLaeuft) {
      // Durchsehen der Handy-Ordner: nur zeigen, wenn wirklich etwas gelesen wird (sonst flackert es bei jedem Start)
      if (h.phase === "suchen" || h.gesamt === 0) return null;
      return { text: T.fortschritt.handyLesen(h.erledigt, h.gesamt), anteil: h.erledigt / h.gesamt };
    }
    if (h) {
      if (h.phase === "suchen" || h.gesamt === 0) return { text: T.fortschritt.suchen, anteil: null };
      return { text: T.fortschritt.hinzufuegen(h.erledigt, h.gesamt), anteil: h.erledigt / h.gesamt };
    }
    const v = zustand.vorschau;
    if (v && v.gesamt > 0) {
      return { text: T.fortschritt.vorbereiten(v.fertig, v.gesamt), anteil: v.fertig / v.gesamt };
    }
    return null;
  });
</script>

{#if eintrag}
  <div class="fortschritt" role="status" aria-live="polite">
    <span class="text">{eintrag.text}</span>
    <Balken anteil={eintrag.anteil} />
  </div>
{/if}

<style>
  .fortschritt {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 10px var(--rand);
    background: var(--akzent-hell);
    border-bottom: 2px solid var(--linie);
  }
  .text {
    font-weight: 700;
    white-space: nowrap;
  }
  /* Handy hochkant: Text darf umbrechen, der Balken steht darunter */
  @media (max-width: 700px) {
    .fortschritt {
      flex-wrap: wrap;
      gap: 6px 16px;
    }
    .text {
      white-space: normal;
      flex: 1 1 100%;
    }
    .fortschritt > :global(:last-child) {
      flex: 1 1 100%;
    }
  }
</style>
