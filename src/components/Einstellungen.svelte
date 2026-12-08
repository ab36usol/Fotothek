<script lang="ts">
  // Einstellungen: Aussehen, Speicherort, Sicherung, Detailkarten, Hilfe.
  import Monitor from "@lucide/svelte/icons/monitor";
  import Smartphone from "@lucide/svelte/icons/smartphone";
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
  import Images from "@lucide/svelte/icons/images";
  import Folder from "@lucide/svelte/icons/folder";
  import FolderCog from "@lucide/svelte/icons/folder-cog";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import Settings from "@lucide/svelte/icons/settings";
  import FileUp from "@lucide/svelte/icons/file-up";
  import FileDown from "@lucide/svelte/icons/file-down";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import Knopf from "./Knopf.svelte";
  import SchriftWahl from "./SchriftWahl.svelte";
  import Wahlen from "./Wahlen.svelte";
  import AppSymbolBild from "./AppSymbolBild.svelte";
  import { ordnerName } from "../lib/handy";
  import { api } from "../lib/api";
  import { aussehen, THEMEN } from "../lib/aussehen.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const THEMA_SYMBOL = { system: Monitor, hell: Sun, dunkel: Moon };

  $effect(() => {
    zustand.einstellungenLaden();
    zustand.detailkartenLaden();
  });

  // App-Symbol: nur auf dem Handy wählbar (auf dem PC liefert die Abfrage null → Abschnitt bleibt verborgen)
  const APP_SYMBOLE = ["Sofortbild", "Fotostapel"] as const;
  let appSymbol = $state<string | null>(null);
  $effect(() => {
    api.appSymbolLesen().then((s) => (appSymbol = s)).catch(() => (appSymbol = null));
  });

  async function appSymbolWaehlen(name: string) {
    if (name === appSymbol) return;
    try {
      await api.appSymbolSetzen(name);
      appSymbol = name;
      zustand.melden([T.einstellungen.appSymbolGewechselt], "info", 10000);
    } catch (e) {
      zustand.fehlerMelden(e);
    }
  }

  // Fotos auf dem Handy: Lehnt man ab, fragt Android irgendwann nicht mehr – dann helfen nur die Handy-Einstellungen
  let handyAbgelehnt = $state(false);
  $effect(() => {
    zustand.handyLaden();
  });

  async function handyFreigeben() {
    const vorher = zustand.handy?.erlaubnis;
    const erlaubnis = await zustand.handyFreigeben();
    handyAbgelehnt = erlaubnis === vorher && erlaubnis !== "alle";
  }

  async function handyEinstellungen() {
    try {
      await api.handyEinstellungenOeffnen();
    } catch (e) {
      zustand.fehlerMelden(e);
    }
  }

  async function karteWaehlen() {
    if (zustand.handy) return zustand.kartenVomHandy();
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

  // Etappe Ü: am PC die Dateiauswahl von Windows, auf dem Handy die von Android (in Rust/Kotlin)
  async function angabenWeitergeben() {
    if (zustand.handy) return zustand.angabenWeitergeben();
    const heute = new Date();
    const zwei = (n: number) => String(n).padStart(2, "0");
    const ziel = await save({
      title: T.abgleich.speichernTitel,
      defaultPath: `Fotothek-Angaben-${heute.getFullYear()}-${zwei(heute.getMonth() + 1)}-${zwei(heute.getDate())}.fotothek`,
      filters: [{ name: T.abgleich.filter, extensions: ["fotothek"] }],
    });
    if (typeof ziel === "string") await zustand.angabenWeitergeben(ziel);
  }

  async function angabenUebernehmen() {
    if (zustand.handy) return zustand.angabenUebernehmen();
    const datei = await open({
      title: T.abgleich.waehlenTitel,
      multiple: false,
      directory: false,
      filters: [{ name: T.abgleich.filter, extensions: ["fotothek"] }],
    });
    if (typeof datei === "string") await zustand.angabenUebernehmen(datei);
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
      <Wahlen beschriftung={T.einstellungen.farben} werte={THEMEN} gewaehlt={aussehen.thema} waehlen={(t) => aussehen.themaSetzen(t)}>
        {#snippet inhalt(t)}
          {@const Symbol = t === "system" && zustand.handy ? Smartphone : THEMA_SYMBOL[t]}
          <Symbol size={26} aria-hidden={true} />
          <span class="text">
            <span class="name">{t === "system" && zustand.handy ? T.einstellungen.themaSystemHandy : T.einstellungen.themen[t]}</span>
            <span class="info">{t === "system" && zustand.handy ? T.einstellungen.themaSystemHandyInfo : T.einstellungen.themenInfo[t]}</span>
          </span>
        {/snippet}
      </Wahlen>
    </section>

    {#if appSymbol}
      <section>
        <h2>{T.einstellungen.appSymbol}</h2>
        <p class="leise">{T.einstellungen.appSymbolText}</p>
        <Wahlen beschriftung={T.einstellungen.appSymbol} werte={APP_SYMBOLE} gewaehlt={appSymbol} waehlen={appSymbolWaehlen}>
          {#snippet inhalt(n)}
            <AppSymbolBild name={n} groesse={48} />
            <span class="text">
              <span class="name">{T.einstellungen.appSymbole[n]}</span>
              <span class="info">{T.einstellungen.appSymbolInfo[n]}</span>
            </span>
          {/snippet}
        </Wahlen>
      </section>
    {/if}

    {#if zustand.handy}
      {@const h = zustand.handy}
      <section>
        <h2>{T.handy.titel}</h2>
        <p class="leise">{T.handy.text}</p>
        {#if h.erlaubnis !== "alle"}
          <p class="hinweis">{h.erlaubnis === "keine" ? T.handy.keineErlaubnis : T.handy.teilweise}</p>
          {#if handyAbgelehnt}
            <p class="hinweis">{T.handy.abgelehnt}</p>
          {/if}
          <div class="reihe">
            <Knopf
              symbol={Images}
              text={h.erlaubnis === "keine" ? T.handy.freigeben : T.handy.allesFreigeben}
              art="haupt"
              onclick={handyFreigeben}
            />
            {#if handyAbgelehnt}
              <Knopf symbol={Settings} text={T.handy.handyEinstellungen} onclick={handyEinstellungen} />
            {/if}
          </div>
        {/if}
        {#if h.erlaubnis !== "keine"}
          {#if h.ordner && h.ordner.length > 0}
            <p>{T.handy.gewaehlt}</p>
            <ul class="handy-ordner">
              {#each h.ordner as o (o)}
                <li><Folder size={26} aria-hidden={true} /><span>{ordnerName(o)}</span></li>
              {/each}
            </ul>
          {:else}
            <p class="hinweis">{T.handy.keineOrdner}</p>
          {/if}
          <div class="reihe">
            <Knopf symbol={FolderCog} text={T.handy.ordnerWaehlen} onclick={() => (zustand.handyOrdnerDialog = true)} />
            <Knopf
              symbol={RefreshCw}
              text={zustand.handyLaeuft ? T.fortschritt.handySuchen : T.handy.jetztSehen}
              deaktiviert={!h.ordner?.length || zustand.hinzufuegen !== null || zustand.sicherung !== null}
              onclick={() => zustand.handyAbgleichen(true)}
            />
          </div>
        {/if}
      </section>
    {/if}

    <!-- Handy: kein Speicherort-Wechsel; die Sicherung (nur die Angaben) kommt mit Etappe Ü -->
    <section>
      <h2>{zustand.handy ? T.navigation.speicherplatz : T.einstellungen.speicherort}</h2>
      {#if !zustand.handy}
      <p class="leise">{T.einstellungen.speicherortText}</p>
      {/if}
      {#if zustand.einstellungen && !zustand.handy}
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
      <p class="leise abstand">{zustand.handy ? T.einstellungen.speicherplatzTextHandy : T.einstellungen.speicherplatzText}</p>
      <Knopf symbol={ChartPie} text={T.einstellungen.speicherplatzKnopf} onclick={() => zustand.zeigen({ art: "speicher" })} />
    </section>

    {#if !zustand.handy}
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
    {/if}

    <section>
      <h2>{T.abgleich.titel}</h2>
      <p class="leise">{zustand.handy ? T.abgleich.textHandy : T.abgleich.text}</p>
      {#if zustand.angabenArbeit}
        <p class="hinweis" role="status">{T.abgleich.laeuft}</p>
      {/if}
      <div class="reihe">
        <Knopf symbol={FileUp} text={T.abgleich.weitergeben} deaktiviert={zustand.angabenArbeit} onclick={angabenWeitergeben} />
        <Knopf symbol={FileDown} text={T.abgleich.uebernehmen} deaktiviert={zustand.angabenArbeit} onclick={angabenUebernehmen} />
      </div>
    </section>

    <section>
      <h2>{T.detailkarten.titel}</h2>
      <p class="leise">{zustand.handy ? T.detailkarten.textHandy : T.detailkarten.text}</p>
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
        <p class="leise">{zustand.handy ? T.detailkarten.entfernteTextHandy : T.detailkarten.entfernteText}</p>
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
      <p class="leise">{T.einstellungen.hinweiseInfo}</p>
      <Wahlen
        beschriftung={T.einstellungen.hinweiseBeschriftung}
        werte={[true, false]}
        gewaehlt={aussehen.hinweise}
        waehlen={(w) => aussehen.hinweiseSetzen(w)}
      >
        {#snippet inhalt(wert)}
          {@const Symbol = wert ? Info : EyeOff}
          <Symbol size={26} aria-hidden={true} />
          <span class="name">{wert ? T.einstellungen.hinweiseAn : T.einstellungen.hinweiseAus}</span>
        {/snippet}
      </Wahlen>
      {#if aussehen.hinweise}
      <p class="leise abstand">{T.einstellungen.kartenHinweisInfo}</p>
      <Wahlen
        beschriftung={T.einstellungen.kartenHinweis}
        werte={[true, false]}
        gewaehlt={aussehen.kartenHinweis}
        waehlen={(w) => aussehen.kartenHinweisSetzen(w)}
      >
        {#snippet inhalt(wert)}
          {@const Symbol = wert ? Info : EyeOff}
          <Symbol size={26} aria-hidden={true} />
          <span class="name">{wert ? T.einstellungen.kartenHinweisAn : T.einstellungen.kartenHinweisAus}</span>
        {/snippet}
      </Wahlen>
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
  .abstand {
    margin-top: 20px;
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
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    margin-bottom: 12px;
  }
  .handy-ordner {
    list-style: none;
    margin: 0 0 16px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .handy-ordner li {
    display: flex;
    align-items: center;
    gap: 12px;
    font-weight: 700;
  }
  .handy-ordner :global(svg) {
    flex: none;
    color: var(--akzent);
  }
</style>
