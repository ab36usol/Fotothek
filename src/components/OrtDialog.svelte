<script lang="ts">
  // Ort von Hand festlegen – für ein Foto oder eine Auswahl, ganz ohne Internet:
  // Ort suchen (mitgeliefertes Ortsverzeichnis), Ort von Fotos am selben Tag oder den gemerkten Ort wählen,
  // oder die Karte schieben, bis die Nadel an der richtigen Stelle steht.
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import Search from "@lucide/svelte/icons/search";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import KartenWahl from "./KartenWahl.svelte";
  import { api, type OrtVorschlag } from "../lib/api";
  import { ortName } from "../lib/kamera";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { fotos }: { fotos: number[] } = $props();

  type Stelle = { b: number; l: number };

  let start = $state<{ b: number; l: number; zoom: number } | null>(null);
  let ziel = $state<{ b: number; l: number; zoom: number } | null>(null);
  let stelle = $state<Stelle | null>(null);
  let stelleName = $state<string | null>(null);
  /** Der Nutzer hat etwas gewählt oder die Karte verschoben */
  let gewaehlt = $state(false);
  let keineKarte = $state(false);
  let laeuft = $state(false);

  let suchtext = $state("");
  let treffer = $state<OrtVorschlag[] | null>(null);
  let tagOrte = $state<OrtVorschlag[]>([]);
  let feld: HTMLInputElement | undefined = $state();

  // Startpunkt: bisheriger Ort des Fotos, sonst Orte vom selben Tag, gemerkter Ort, zuletzt gesehene Weltkarte, Mitteleuropa
  $effect(() => {
    const liste = fotos;
    Promise.all([
      fotos.length === 1 ? api.fotoDetails(fotos[0]).catch(() => null) : Promise.resolve(null),
      api.orteVomSelbenTag(liste).catch(() => [] as OrtVorschlag[]),
    ]).then(([d, tag]) => {
      if (liste !== fotos) return;
      tagOrte = tag;
      const g = zustand.gemerkterOrt;
      const k = zustand.karteKamera;
      if (d?.lage) start = { b: d.lage[0], l: d.lage[1], zoom: 14 };
      else if (tag.length) start = { b: tag[0].b, l: tag[0].l, zoom: 11 };
      else if (g) start = { b: g.b, l: g.l, zoom: 11 };
      else if (k) start = { b: k.mitte[1], l: k.mitte[0], zoom: Math.max(k.zoom, 4) };
      else start = { b: 50.5, l: 10.5, zoom: 5 };
      stelle = { b: start.b, l: start.l };
    });
  });

  $effect(() => {
    feld?.focus();
  });

  // Ortsname unter der Nadel
  let nameNr = 0;
  $effect(() => {
    const s = stelle;
    if (!s) return;
    const nr = ++nameNr;
    api
      .ortAn(s.b, s.l)
      .then((n) => {
        if (nr === nameNr) stelleName = ortName(n);
      })
      .catch(() => {});
  });

  // Suche beim Tippen (kurz warten) und mit Enter/Knopf
  let suchNr = 0;
  let warten: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const t = suchtext.trim();
    clearTimeout(warten);
    if (t.length < 2) {
      treffer = null;
      return;
    }
    warten = setTimeout(() => suchen(), 250);
    return () => clearTimeout(warten);
  });

  async function suchen(e?: SubmitEvent) {
    e?.preventDefault();
    const t = suchtext.trim();
    if (t.length < 2) return;
    const nr = ++suchNr;
    try {
      const nahe: [number, number] | null = stelle ? [stelle.b, stelle.l] : null;
      const r = await api.ortSuchen(t, nahe);
      if (nr === suchNr) treffer = r;
    } catch (err) {
      console.error(err);
    }
  }

  function waehlen(b: number, l: number, zoom: number, name: string | null) {
    stelle = { b, l };
    stelleName = name;
    gewaehlt = true;
    ziel = { b, l, zoom };
  }

  function karteStellt(b: number, l: number, vonHand: boolean) {
    stelle = { b, l };
    if (vonHand) gewaehlt = true;
  }

  async function uebernehmen() {
    if (!stelle || laeuft) return;
    laeuft = true;
    const ok = await zustand.ortSetzen(fotos, stelle.b, stelle.l, stelleName);
    laeuft = false;
    if (ok) schliessen();
  }

  function schliessen() {
    zustand.ortDialog = null;
  }

  const name = (v: OrtVorschlag) => ortName(v.name) ?? T.vonHand.ohneNamen;
</script>

<Dialog titel={T.vonHand.ortTitel(fotos.length)} onabbrechen={schliessen} breit>
  <p class="leise">{T.vonHand.ortHinweis}</p>

  <form class="suche" onsubmit={suchen}>
    <label for="ortsuche">{T.vonHand.suchFeld}</label>
    <div class="zeile">
      <input id="ortsuche" type="search" bind:this={feld} bind:value={suchtext} placeholder={T.vonHand.suchBeispiel} autocomplete="off" />
      <Knopf symbol={Search} text={T.vonHand.suchen} typ="submit" />
    </div>
  </form>

  {#if treffer !== null}
    {#if treffer.length === 0}
      <p class="leise">{T.vonHand.nichtsGefunden}</p>
    {:else}
      <ul class="liste">
        {#each treffer as v (`${v.b},${v.l}`)}
          <li>
            <button type="button" class="wahl" onclick={() => waehlen(v.b, v.l, 13, name(v))}>
              <MapPin size={22} aria-hidden={true} /><span>{name(v)}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}

  {#if zustand.gemerkterOrt}
    {@const g = zustand.gemerkterOrt}
    <ul class="liste">
      <li>
        <button type="button" class="wahl" onclick={() => waehlen(g.b, g.l, 15, g.name)}>
          <Bookmark size={22} aria-hidden={true} /><span>{T.vonHand.gemerkt}: {g.name}</span>
        </button>
      </li>
    </ul>
  {/if}

  {#if tagOrte.length > 0}
    <p class="klein">{T.vonHand.vorschlaegeTag}</p>
    <ul class="liste vorschlaege">
      {#each tagOrte as v (`${v.b},${v.l}`)}
        <li>
          <button type="button" class="wahl" onclick={() => waehlen(v.b, v.l, 15, name(v))}>
            <CalendarDays size={22} aria-hidden={true} /><span>{name(v)} <small>({T.vonHand.fotosDort(v.fotos)})</small></span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <p class="status" role="status">
    {#if gewaehlt}
      <MapPin size={24} aria-hidden={true} /><strong>{T.vonHand.nadelBei(stelleName)}</strong>
    {:else}
      {T.vonHand.nochNichtsGewaehlt}
    {/if}
  </p>

  {#if keineKarte}
    <p class="hinweis">{zustand.handy ? T.vonHand.keineKarteHandy : T.vonHand.keineKarte}</p>
  {:else if start}
    <KartenWahl {start} {ziel} onstelle={karteStellt} onfehler={() => (keineKarte = true)} />
    <!-- Tipps zu Maus und Tasten nur am PC -->
    {#if !zustand.handy}<p class="klein">{T.vonHand.karteHinweis}</p>{/if}
  {/if}

  {#snippet knoepfe()}
    <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={schliessen} />
    <Knopf symbol={Check} text={T.vonHand.ortUebernehmen} art="haupt" onclick={uebernehmen} deaktiviert={!gewaehlt || !stelle || laeuft} />
  {/snippet}
</Dialog>

<style>
  .leise {
    margin: 0 0 12px;
    color: var(--text-leise);
  }
  .klein {
    margin: 6px 0 10px;
    font-size: var(--schrift-klein);
    color: var(--text-leise);
  }
  .suche label {
    display: block;
    font-weight: 700;
    margin-bottom: 6px;
  }
  .zeile {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  input {
    flex: 1;
    min-width: 0;
    min-height: var(--knopf-hoehe);
    padding: 6px 14px;
    font-size: var(--schrift-gross);
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg);
    color: var(--text);
  }
  .liste {
    list-style: none;
    margin: 12px 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .vorschlaege {
    margin-top: 4px;
  }
  .wahl {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 6px 14px;
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg-flaeche);
    color: var(--text);
    font-size: var(--schrift);
    text-align: left;
    cursor: pointer;
  }
  .wahl:hover {
    background: var(--hg-flaeche-stark);
  }
  .wahl small {
    font-size: var(--schrift-klein);
    color: var(--text-leise);
  }
  .hinweis {
    padding: 14px;
    border-radius: var(--rundung);
    background: var(--hg-flaeche);
  }
  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 8px 0 10px;
    min-height: 1.5em;
  }
  .status :global(svg) {
    flex: none;
    color: #d0021b;
  }
</style>
