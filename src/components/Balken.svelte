<script lang="ts">
  // Fortschrittsbalken. `anteil` 0–1; null = „läuft, Dauer noch unbekannt“ (Balken wandert hin und her).
  interface Props {
    anteil: number | null;
    /** Höhe in Bildpunkten */
    hoehe?: number;
  }

  let { anteil, hoehe = 14 }: Props = $props();
</script>

<div class="balken" class:unbestimmt={anteil === null} style:height="{hoehe}px" style:border-radius="{hoehe / 2}px">
  <div class="fuellung" style:width={anteil === null ? "30%" : `${Math.round(anteil * 100)}%`}></div>
</div>

<style>
  .balken {
    flex: 1;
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
  @media (prefers-reduced-motion: reduce) {
    .unbestimmt .fuellung {
      animation: none;
    }
  }
</style>
