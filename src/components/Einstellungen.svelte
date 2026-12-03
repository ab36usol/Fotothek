<script lang="ts">
  // Einstellungen: Aussehen, Speicherort, Sicherung, Hilfe.
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";
  import Monitor from "@lucide/svelte/icons/monitor";
  import Sun from "@lucide/svelte/icons/sun";
  import Moon from "@lucide/svelte/icons/moon";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import Hand from "@lucide/svelte/icons/hand";
  import Usb from "@lucide/svelte/icons/usb";
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import FolderOpen from "@lucide/svelte/icons/folder-open";
  import { open } from "@tauri-apps/plugin-dialog";
  import Knopf from "./Knopf.svelte";
  import SchriftWahl from "./SchriftWahl.svelte";
  import { aussehen, THEMEN } from "../lib/aussehen.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const THEMA_SYMBOL = { system: Monitor, hell: Sun, dunkel: Moon };

  $effect(() => {
    zustand.einstellungenLaden();
  });

  async function sichern() {
    const ziel = await open({
      title: T.sicherung.zielWaehlen,
      directory: true,
      multiple: false,
      defaultPath: zustand.einstellungen?.sicherung_ziel ?? undefined,
    });
    if (typeof ziel === "string") await zustand.sicherungErstellen(ziel);
  }

  async function ortWaehlen() {
    const ziel = await open({ title: T.speicherort.zielWaehlen, directory: true, multiple: false });
    if (typeof ziel === "string") await zustand.speicherortWaehlen(ziel);
  }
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
        <p class="leise">{T.speicherort.erklaerung}</p>
        {#if zustand.einstellungen.vorgegeben}
          <p class="hinweis">{T.speicherort.vorgegeben}</p>
        {/if}
        <Knopf
          symbol={FolderOpen}
          text={T.speicherort.knopf}
          deaktiviert={zustand.einstellungen.vorgegeben || zustand.sicherung !== null || zustand.hinzufuegen !== null}
          onclick={ortWaehlen}
        />
      {/if}
    </section>

    <section>
      <h2>{T.sicherung.titel}</h2>
      <p class="leise">{T.sicherung.text}</p>
      {#if zustand.einstellungen}
        {@const e = zustand.einstellungen}
        {#if e.sicherung_zuletzt}
          <p class="stand">
            <ShieldCheck size={26} aria-hidden={true} />
            <span>
              <strong>{T.sicherung.zuletzt(T.sicherung.wann(e.sicherung_zuletzt))}</strong>
              {#if e.sicherung_ziel}<br /><span class="leise">{T.sicherung.ort(e.sicherung_ziel)}</span>{/if}
            </span>
          </p>
        {:else}
          <p><strong>{T.sicherung.nochNie}</strong></p>
        {/if}
      {/if}
      {#if zustand.sicherung}
        <p class="hinweis" role="status">{T.sicherung.laeuftHinweis}</p>
      {/if}
      <Knopf
        symbol={Usb}
        text={T.sicherung.knopf}
        art="haupt"
        deaktiviert={zustand.sicherung !== null || zustand.hinzufuegen !== null}
        onclick={sichern}
      />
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
  .pfad :global(svg),
  .stand :global(svg) {
    flex: none;
  }
  .stand {
    display: flex;
    align-items: center;
    gap: 12px;
    overflow-wrap: anywhere;
  }
  .stand :global(svg) {
    color: var(--erfolg, var(--akzent));
  }
  .hinweis {
    padding: 10px 16px;
    border-radius: 12px;
    background: var(--akzent-hell);
    font-weight: 700;
  }
</style>
