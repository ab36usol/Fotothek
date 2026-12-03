<script lang="ts">
  // Sichtbarer Fortschritt beim Sichern, beim Hinzufügen und beim Vorbereiten der Vorschaubilder.
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const eintrag = $derived.by(() => {
    const s = zustand.sicherung;
    if (s) {
      if (s.gesamt === 0) return { text: T.fortschritt.sichernStart, anteil: null };
      return { text: T.fortschritt.sichern(s.erledigt, s.gesamt), anteil: s.erledigt / s.gesamt };
    }
    const h = zustand.hinzufuegen;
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
    <div class="balken" class:unbestimmt={eintrag.anteil === null}>
      <div class="fuellung" style:width={eintrag.anteil === null ? "30%" : `${Math.round(eintrag.anteil * 100)}%`}></div>
    </div>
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
  .balken {
    flex: 1;
    height: 14px;
    border-radius: 7px;
    background: var(--hg);
    border: 2px solid var(--linie);
    overflow: hidden;
    position: relative;
  }
  .fuellung {
    height: 100%;
    background: var(--akzent);
    transition: width 0.3s;
  }
  .unbestimmt .fuellung {
    position: absolute;
    animation: hin-und-her 1.4s ease-in-out infinite alternate;
  }
  @keyframes hin-und-her {
    from {
      left: 0;
    }
    to {
      left: 70%;
    }
  }
</style>
