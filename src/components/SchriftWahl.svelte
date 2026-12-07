<script lang="ts">
  // Drei große Knöpfe: Normal / Groß / Sehr groß – mit Schriftprobe. Gilt sofort.
  import Wahlen from "./Wahlen.svelte";
  import { aussehen, SCHRIFTGROESSEN } from "../lib/aussehen.svelte";
  import { T } from "../lib/texte";

  const PROBE: Record<string, number> = { normal: 22, gross: 26, sehrgross: 31 };
</script>

<Wahlen beschriftung={T.einstellungen.schrift} werte={SCHRIFTGROESSEN} gewaehlt={aussehen.schrift} waehlen={(s) => aussehen.schriftSetzen(s)} breite={200}>
  {#snippet inhalt(s)}
    <span class="probe" style:font-size="{PROBE[s]}px" aria-hidden="true">{T.einstellungen.probe}</span>
    <span class="name">{T.einstellungen.schriftgroessen[s]}</span>
  {/snippet}
</Wahlen>

<style>
  .probe {
    font-weight: 700;
    width: 44px;
    text-align: center;
  }
  .name {
    font-weight: 700;
  }
</style>
