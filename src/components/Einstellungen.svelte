<script lang="ts">
  // Einstellungen: Aussehen, Speicherort, Sicherung, Detailkarten, Hilfe.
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
  import MapIcon from "@lucide/svelte/icons/map";
  import MapPlus from "@lucide/svelte/icons/map-plus";
  import MapMinus from "@lucide/svelte/icons/map-minus";
  import Trash from "@lucide/svelte/icons/trash";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import ChartPie from "@lucide/svelte/icons/chart-pie";
  import Info from "@lucide/svelte/icons/info";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import { open } from "@tauri-apps/plugin-dialog";
  import Knopf from "./Knopf.svelte";
  import SchriftWahl from "./SchriftWahl.svelte";
  import { aussehen, THEMEN } from "../lib/aussehen.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const THEMA_SYMBOL = { system: Monitor, hell: Sun, dunkel: Moon };

  $effect(() => {
    zustand.einstellungenLaden();
    zustand.detailkartenLaden();
  });

  async function karteWaehlen() {
    const auswahl = await open({
      title: T.detailkarten.waehlen,
      multiple: true,
      directory: false,
      filters: [{ name: T.detailkarten.filter, extensions: ["pmtiles"] }],
    });
    if (auswahl) await zustand.kartenHinzufuegen(Array.isArray(auswahl) ? auswahl : [auswahl]);
  }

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
      <p class="leise abstand">{T.einstellungen.speicherplatzText}</p>
      <Knopf symbol={ChartPie} text={T.einstellungen.speicherplatzKnopf} onclick={() => zustand.zeigen({ art: "speicher" })} />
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
      <h2>{T.detailkarten.titel}</h2>
      <p class="leise">{T.detailkarten.text}</p>
      {#if zustand.kartenPakete.length === 0}
        <p><strong>{T.detailkarten.keine}</strong></p>
      {:else}
        <ul class="karten">
          {#each [...zustand.kartenPakete].sort((a, b) => a.name.localeCompare(b.name, "de")) as p (p.datei)}
            <li>
              <MapIcon size={28} aria-hidden={true} />
              <span class="text">
                <span class="name">{p.name}</span>
                <span class="info">{T.detailkarten.angaben(p.bytes, p.stand)}</span>
              </span>
              <button
                type="button"
                class="zeilenknopf"
                aria-label={T.detailkarten.entfernenName(p.name)}
                disabled={zustand.kartenArbeit}
                onclick={() => zustand.karteEntfernen(p)}
              >
                <MapMinus size={22} aria-hidden={true} /><span>{T.detailkarten.entfernen}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
      {#if zustand.kartenArbeit}
        <p class="hinweis" role="status">{T.detailkarten.laeuft}</p>
      {/if}
      <Knopf symbol={MapPlus} text={T.detailkarten.hinzufuegen} deaktiviert={zustand.kartenArbeit} onclick={karteWaehlen} />

      {#if zustand.kartenEntfernt.length > 0}
        <h3>{T.detailkarten.entfernteTitel}</h3>
        <p class="leise">{T.detailkarten.entfernteText}</p>
        <ul class="karten">
          {#each zustand.kartenEntfernt as k (k.datei)}
            <li class="entfernt">
              <MapIcon size={28} aria-hidden={true} />
              <span class="text">
                <span class="name">{k.name}</span>
                <span class="info">{T.detailkarten.groesse(k.bytes)}</span>
              </span>
              <button type="button" class="zeilenknopf" aria-label={T.detailkarten.zurueckholenName(k.name)} onclick={() => zustand.karteZurueckholen(k)}>
                <Undo2 size={22} aria-hidden={true} /><span>{T.detailkarten.zurueckholen}</span>
              </button>
              <button type="button" class="zeilenknopf gefahr" aria-label={T.detailkarten.loeschenName(k.name)} onclick={() => zustand.karteLoeschen(k)}>
                <Trash size={22} aria-hidden={true} /><span>{T.detailkarten.loeschen}</span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section>
      <h2>{T.einstellungen.hinweise}</h2>
      <p class="leise">{T.einstellungen.kartenHinweisInfo}</p>
      <div class="wahlen" role="radiogroup" aria-label={T.einstellungen.kartenHinweis}>
        {#each [true, false] as wert (wert)}
          {@const an = aussehen.kartenHinweis === wert}
          {@const Symbol = wert ? Info : EyeOff}
          <button type="button" class="wahl" class:an role="radio" aria-checked={an} onclick={() => aussehen.kartenHinweisSetzen(wert)}>
            {#if an}<CircleCheck size={28} aria-hidden={true} />{:else}<Circle size={28} aria-hidden={true} />{/if}
            <Symbol size={26} aria-hidden={true} />
            <span class="text">
              <span class="name">{wert ? T.einstellungen.kartenHinweisAn : T.einstellungen.kartenHinweisAus}</span>
            </span>
          </button>
        {/each}
      </div>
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
  .abstand {
    margin-top: 20px;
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
  h3 {
    margin: 24px 0 4px;
    font-size: calc(19px * var(--schrift-faktor));
  }
  .karten {
    list-style: none;
    margin: 0 0 16px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .karten li {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px;
    min-height: 64px;
    padding: 8px 12px 8px 16px;
    border: 2px solid var(--linie);
    border-radius: 12px;
  }
  .karten li > :global(svg) {
    flex: none;
    color: var(--akzent);
  }
  .karten li.entfernt > :global(svg) {
    color: var(--text-leise);
  }
  .karten .text {
    flex: 1;
    min-width: 180px;
  }
  .zeilenknopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 14px;
    border: 2px solid var(--linie);
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .zeilenknopf:hover:not(:disabled) {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .zeilenknopf.gefahr:hover {
    border-color: var(--gefahr);
  }
  .zeilenknopf.gefahr :global(svg) {
    color: var(--gefahr);
  }
  .zeilenknopf:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .hinweis {
    padding: 10px 16px;
    border-radius: 12px;
    background: var(--akzent-hell);
    font-weight: 700;
  }
</style>
