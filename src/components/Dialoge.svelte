<script lang="ts">
  // Alle Fenster für Rückfragen und Eingaben. Gesteuert über den gemeinsamen Zustand.
  import X from "@lucide/svelte/icons/x";
  import Trash from "@lucide/svelte/icons/trash";
  import FolderMinus from "@lucide/svelte/icons/folder-minus";
  import FileDown from "@lucide/svelte/icons/file-down";
  import Check from "@lucide/svelte/icons/check";
  import Plus from "@lucide/svelte/icons/plus";
  import BookImage from "@lucide/svelte/icons/book-image";
  import ArrowUpToLine from "@lucide/svelte/icons/arrow-up-to-line";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import SchlagwortDialog from "./SchlagwortDialog.svelte";
  import DatumDialog from "./DatumDialog.svelte";
  import WeitergebenDialog from "./WeitergebenDialog.svelte";
  import DruckDialog from "./DruckDialog.svelte";
  import FilterDialog from "./FilterDialog.svelte";
  import OrdnerDialog from "./OrdnerDialog.svelte";
  import HandyOrdnerDialog from "./HandyOrdnerDialog.svelte";
  import Tag from "@lucide/svelte/icons/tag";
  import Search from "@lucide/svelte/icons/search";
  import { falten, zustand } from "../lib/zustand.svelte";
  import { SORTIERUNGEN, vorschauAdresse, type Sortierung } from "../lib/api";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";
  import { T } from "../lib/texte";

  // ---------- Namen eingeben ----------
  let name = $state("");
  let nameFehler = $state<string | null>(null);
  let speichert = $state(false);

  $effect(() => {
    const f = zustand.namensFrage;
    if (f) {
      name = f.vorgabe;
      nameFehler = null;
      speichert = false;
    }
  });

  async function nameSpeichern(e: SubmitEvent) {
    e.preventDefault();
    const f = zustand.namensFrage;
    if (!f || speichert) return;
    if (name.trim() === "") {
      nameFehler = T.alben.nameLeer;
      return;
    }
    speichert = true;
    const fehler = await f.speichern(name);
    speichert = false;
    if (fehler) nameFehler = fehler;
    else zustand.namensFrage = null;
  }

  function nameAbbrechen() {
    zustand.namensFrage?.abbrechen?.();
    zustand.namensFrage = null;
  }

  // ---------- Zu Album hinzufügen ----------
  let gewaehlt = $state(new Set<number>());
  let neuerName = $state("");
  let neuFehler = $state<string | null>(null);
  let wahlLaeuft = $state(false);

  $effect(() => {
    if (zustand.albumWahl) {
      gewaehlt = new Set();
      neuerName = "";
      neuFehler = null;
      wahlLaeuft = false;
    }
  });

  function umschalten(id: number) {
    const s = new Set(gewaehlt);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    gewaehlt = s;
  }

  async function neuesAlbumInWahl(e: SubmitEvent) {
    e.preventDefault();
    if (neuerName.trim() === "") {
      neuFehler = T.alben.nameLeer;
      return;
    }
    const r = await zustand.albumAnlegenMitNamen(neuerName);
    if ("fehler" in r) {
      neuFehler = r.fehler;
      return;
    }
    neuFehler = null;
    neuerName = "";
    gewaehlt = new Set(gewaehlt).add(r.id);
  }

  // ---------- Sortieren ----------
  const sortierAlbum = $derived(
    zustand.sortierDialog !== null ? zustand.alben.find((a) => a.id === zustand.sortierDialog) ?? null : null,
  );

  /** Sortierung für „Alle Fotos“, Favoriten, Schlagwörter und Suche (statt eines Albums) */
  const sortierAlle = $derived(zustand.sortierDialog === "alle");
  const sortierStand = $derived(
    sortierAlle
      ? zustand.alleSortierung
      : sortierAlbum
        ? { nach: sortierAlbum.sortiert_nach, umgekehrt: sortierAlbum.umgekehrt }
        : null,
  );
  const sortierArten = $derived(sortierAlle ? SORTIERUNGEN.filter((s) => s !== "eigene") : SORTIERUNGEN);

  function sortierungWaehlen(nach: Sortierung) {
    const st = sortierStand;
    if (!st) return;
    // Wahl gilt sofort; das Fenster schließt sich (2 Klicks: „Sortieren“ → Merkmal)
    if (sortierAlle) zustand.alleSortieren(nach, st.umgekehrt);
    else if (sortierAlbum) zustand.albumSortieren(sortierAlbum.id, nach, nach === "eigene" ? false : st.umgekehrt);
    zustand.sortierDialog = null;
  }

  function umkehren(e: Event) {
    const st = sortierStand;
    if (!st) return;
    const an = (e.currentTarget as HTMLInputElement).checked;
    if (sortierAlle) zustand.alleSortieren(st.nach, an);
    else if (sortierAlbum) zustand.albumSortieren(sortierAlbum.id, st.nach, an);
  }

  // ---------- Verschieben ----------
  const verschiebeAlbum = $derived(
    zustand.verschiebenDialog !== null ? zustand.alben.find((a) => a.id === zustand.verschiebenDialog) ?? null : null,
  );
  /** Mögliche Ziele: alle Alben außer dem Album selbst und seinen Unteralben */
  const verschiebeZiele = $derived.by(() => {
    const a = verschiebeAlbum;
    if (!a) return [];
    const aus = new Set([a.id, ...zustand.nachkommen(a.id)]);
    return zustand.baumListe.filter((e) => !aus.has(e.album.id));
  });
  let verschiebtGerade = $state(false);

  async function verschiebenNach(ziel: number | null) {
    const a = verschiebeAlbum;
    if (!a || verschiebtGerade) return;
    if (ziel === a.eltern) {
      zustand.verschiebenDialog = null;
      return;
    }
    verschiebtGerade = true;
    const ok = await zustand.albumVerschieben(a.id, ziel);
    verschiebtGerade = false;
    if (ok) zustand.verschiebenDialog = null;
  }

  // ---------- Schlagwort verschieben ----------
  const verschiebeWort = $derived(
    zustand.schlagwortVerschiebenDialog !== null ? zustand.schlagwoerter.find((s) => s.id === zustand.schlagwortVerschiebenDialog) ?? null : null,
  );
  let wortSuche = $state("");
  $effect(() => {
    if (zustand.schlagwortVerschiebenDialog !== null) wortSuche = "";
  });
  /** Mögliche Ziele: alle Schlagwörter außer dem Schlagwort selbst und denen darunter. Beim Suchen flach mit Weg. */
  const wortZiele = $derived.by(() => {
    const w = verschiebeWort;
    if (!w) return [];
    const baum = zustand.schlagwortBaum;
    const aus = new Set([w.id, ...baum.unten(w.id)]);
    const t = falten(wortSuche.trim());
    return baum
      .liste(null)
      .filter((z) => !aus.has(z.k.id) && (t === "" || falten(z.k.name).includes(t)))
      .map((z) => ({ id: z.k.id, name: z.k.name, tiefe: t === "" ? z.tiefe : 0, weg: t === "" ? null : baum.pfadText(z.k.id) }));
  });
  let wortVerschiebtGerade = $state(false);

  async function wortVerschiebenNach(ziel: number | null) {
    const w = verschiebeWort;
    if (!w || wortVerschiebtGerade) return;
    wortVerschiebtGerade = true;
    const ok = await zustand.schlagwortVerschieben(w.id, ziel);
    wortVerschiebtGerade = false;
    if (ok) zustand.schlagwortVerschiebenDialog = null;
  }

  async function wahlHinzufuegen() {
    const w = zustand.albumWahl;
    if (!w || gewaehlt.size === 0 || wahlLaeuft) return;
    wahlLaeuft = true;
    const ok = await zustand.zuAlbenHinzufuegen([...gewaehlt], w.fotos);
    wahlLaeuft = false;
    if (ok) {
      zustand.albumWahl = null;
      w.danach?.();
    }
  }
</script>

{#if zustand.frage}
  {@const f = zustand.frage}
  <Dialog titel={f.titel} onabbrechen={() => f.antwort(false)}>
    <p>{f.text}</p>
    {#if f.zeilen?.length}
      <ul class="frage-zeilen">
        {#each f.zeilen as z (z)}<li>{z}</li>{/each}
      </ul>
    {/if}
    {#if f.hinweis}<p class="leise">{f.hinweis}</p>{/if}
    {#snippet knoepfe()}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => f.antwort(false)} />
      {#if f.symbol === "uebernehmen"}
        <Knopf symbol={FileDown} text={f.ja} art="haupt" onclick={() => f.antwort(true)} />
      {:else}
        <Knopf symbol={f.symbol === "entfernen" ? FolderMinus : Trash} text={f.ja} art="gefahr" onclick={() => f.antwort(true)} />
      {/if}
    {/snippet}
  </Dialog>
{/if}

{#if zustand.namensFrage}
  {@const f = zustand.namensFrage}
  <Dialog titel={f.titel} onabbrechen={nameAbbrechen}>
    <form id="namensformular" onsubmit={nameSpeichern}>
      <label for="albumname">{f.beschriftung ?? T.alben.nameBeschriftung}</label>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        id="albumname"
        type="text"
        bind:value={name}
        placeholder={f.platzhalter ?? T.alben.namePlatzhalter}
        maxlength="200"
        autocomplete="off"
        spellcheck="false"
        autofocus
        onfocus={(e) => e.currentTarget.select()}
        aria-invalid={nameFehler !== null}
        aria-describedby={nameFehler ? "namensfehler" : undefined}
      />
      {#if nameFehler}
        <p class="fehler" id="namensfehler" role="alert">{nameFehler}</p>
      {/if}
    </form>
    {#snippet knoepfe()}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={nameAbbrechen} />
      <button type="submit" form="namensformular" class="formular-knopf" disabled={speichert}>
        <Check size={24} strokeWidth={2.2} aria-hidden={true} /><span>{f.knopf}</span>
      </button>
    {/snippet}
  </Dialog>
{/if}

{#if zustand.albumWahl}
  {@const w = zustand.albumWahl}
  <Dialog titel={T.alben.wahlTitel} onabbrechen={() => (zustand.albumWahl = null)} breit>
    <p class="leise">{T.alben.wahlText(w.fotos.length)}</p>
    {#if zustand.alben.length === 0}
      <p>{T.alben.keineAlben}</p>
    {:else}
      <ul class="albenliste">
        {#each zustand.baumListe as { album: a, tiefe } (a.id)}
          <li style:margin-left="{tiefe * 28}px">
            <label class:an={gewaehlt.has(a.id)}>
              <input type="checkbox" checked={gewaehlt.has(a.id)} onchange={() => umschalten(a.id)} />
              <span class="mini">
                {#if a.titelfoto !== null && a.titel_v === 1}
                  <img src={vorschauAdresse(a.titelfoto)} alt="" />
                {:else}
                  <BookImage size={26} aria-hidden={true} />
                {/if}
              </span>
              <span class="name">{a.name}</span>
              <span class="anzahl">{T.alben.anzahl(a.anzahl)}</span>
            </label>
          </li>
        {/each}
      </ul>
    {/if}
    <form class="neu" onsubmit={neuesAlbumInWahl}>
      <label for="neuesalbum">{T.alben.neuesAlbumBeschriftung}</label>
      <div class="neu-zeile">
        <!-- svelte-ignore a11y_autofocus -->
        <input
          id="neuesalbum"
          type="text"
          bind:value={neuerName}
          placeholder={T.alben.namePlatzhalter}
          maxlength="200"
          autocomplete="off"
          spellcheck="false"
          autofocus={zustand.alben.length === 0}
          aria-invalid={neuFehler !== null}
        />
        <Knopf symbol={Plus} text={T.knoepfe.anlegen} typ="submit" />
      </div>
      {#if neuFehler}
        <p class="fehler" role="alert">{neuFehler}</p>
      {/if}
    </form>
    {#snippet knoepfe()}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => (zustand.albumWahl = null)} />
      <Knopf
        symbol={Check}
        text={T.knoepfe.hinzufuegen}
        art="haupt"
        deaktiviert={gewaehlt.size === 0 || wahlLaeuft}
        onclick={wahlHinzufuegen}
      />
    {/snippet}
  </Dialog>
{/if}

{#if zustand.verschiebenDialog !== null && verschiebeAlbum}
  {@const a = verschiebeAlbum}
  <Dialog titel={T.alben.verschiebenTitel(a.name)} onabbrechen={() => (zustand.verschiebenDialog = null)} breit>
    <p class="leise">{T.alben.verschiebenText}</p>
    <ul class="zielliste">
      <li>
        <button type="button" class="ziel" class:an={a.eltern === null} disabled={verschiebtGerade} onclick={() => verschiebenNach(null)}>
          <ArrowUpToLine size={26} aria-hidden={true} />
          <span class="ziel-text">
            <span class="ziel-name">{T.alben.ganzOben}</span>
            <span class="ziel-info">{a.eltern === null ? T.alben.hierIstEs : T.alben.ganzObenText}</span>
          </span>
        </button>
      </li>
      {#each verschiebeZiele as { album: z, tiefe } (z.id)}
        <li style:margin-left="{(tiefe + 1) * 28}px">
          <button type="button" class="ziel" class:an={a.eltern === z.id} disabled={verschiebtGerade} onclick={() => verschiebenNach(z.id)}>
            <span class="mini">
              {#if z.titelfoto !== null && z.titel_v === 1}
                <img src={vorschauAdresse(z.titelfoto)} alt="" />
              {:else}
                <BookImage size={26} aria-hidden={true} />
              {/if}
            </span>
            <span class="ziel-text">
              <span class="ziel-name">{z.name}</span>
              {#if a.eltern === z.id}<span class="ziel-info">{T.alben.hierIstEs}</span>{/if}
            </span>
          </button>
        </li>
      {/each}
    </ul>
    {#snippet knoepfe()}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => (zustand.verschiebenDialog = null)} />
    {/snippet}
  </Dialog>
{/if}

{#if zustand.schlagwortVerschiebenDialog !== null && verschiebeWort}
  {@const w = verschiebeWort}
  <Dialog titel={T.schlagwoerter.verschiebenTitel(w.name)} onabbrechen={() => (zustand.schlagwortVerschiebenDialog = null)} breit>
    <p class="leise">{T.schlagwoerter.verschiebenText}</p>
    <div class="wortsuche">
      <Search size={22} aria-hidden={true} />
      <input type="search" bind:value={wortSuche} placeholder={T.schlagwoerter.suchPlatzhalter} aria-label={T.schlagwoerter.suchBeschriftung} />
    </div>
    <ul class="zielliste">
      {#if wortSuche.trim() === ""}
        <li>
          <button type="button" class="ziel" class:an={w.eltern === null} disabled={wortVerschiebtGerade} onclick={() => wortVerschiebenNach(null)}>
            <ArrowUpToLine size={26} aria-hidden={true} />
            <span class="ziel-text">
              <span class="ziel-name">{T.schlagwoerter.ganzOben}</span>
              <span class="ziel-info">{w.eltern === null ? T.schlagwoerter.hierIstEs : T.schlagwoerter.ganzObenText}</span>
            </span>
          </button>
        </li>
      {/if}
      {#each wortZiele as z (z.id)}
        <li style:margin-left="{(z.tiefe + (wortSuche.trim() === "" ? 1 : 0)) * 28}px">
          <button type="button" class="ziel" class:an={w.eltern === z.id} disabled={wortVerschiebtGerade} onclick={() => wortVerschiebenNach(z.id)}>
            <Tag size={26} aria-hidden={true} />
            <span class="ziel-text">
              {#if z.weg}<span class="ziel-info">{z.weg}</span>{:else}<span class="ziel-name">{z.name}</span>{/if}
              {#if w.eltern === z.id}<span class="ziel-info">{T.schlagwoerter.hierIstEs}</span>{/if}
            </span>
          </button>
        </li>
      {:else}
        {#if wortSuche.trim() !== ""}<li class="leise">{T.schlagwoerter.keinTreffer(wortSuche.trim())}</li>{/if}
      {/each}
    </ul>
    {#snippet knoepfe()}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => (zustand.schlagwortVerschiebenDialog = null)} />
    {/snippet}
  </Dialog>
{/if}

{#if zustand.sortierDialog !== null && sortierStand}
  {@const a = sortierStand}
  <Dialog titel={T.sortierung.titel} onabbrechen={() => (zustand.sortierDialog = null)} breit>
    <p class="leise">{sortierAlle ? T.sortierung.textAlle : T.sortierung.text}</p>
    <label class="umkehren" class:aus={a.nach === "eigene"}>
      <input type="checkbox" checked={a.umgekehrt} disabled={a.nach === "eigene"} onchange={umkehren} />
      <span>{T.sortierung.umgekehrt}</span>
    </label>
    <div class="sortierliste" role="radiogroup" aria-label={T.sortierung.titel}>
      {#each sortierArten as s (s)}
        {@const art = T.sortierung.arten[s]}
        {@const an = a.nach === s}
        <button type="button" class="sortierart" class:an role="radio" aria-checked={an} onclick={() => sortierungWaehlen(s)}>
          {#if an}
            <CircleCheck size={28} aria-hidden={true} />
          {:else}
            <Circle size={28} aria-hidden={true} />
          {/if}
          <span class="art-text">
            <span class="art-name">{art.name}</span>
            <span class="art-richtung">{an && a.umgekehrt ? art.umgekehrt : art.normal}</span>
          </span>
        </button>
      {/each}
    </div>
    <p class="leise klein">{T.sortierung.fehlendHinweis}</p>
    {#snippet knoepfe()}
      <Knopf symbol={Check} text={T.sortierung.schliessen} art="haupt" onclick={() => (zustand.sortierDialog = null)} />
    {/snippet}
  </Dialog>
{/if}

{#if zustand.schlagwortDialog}
  <SchlagwortDialog fotos={zustand.schlagwortDialog} />
{/if}

{#if zustand.datumDialog}
  <DatumDialog fotos={zustand.datumDialog} />
{/if}

{#if zustand.weitergebenDialog}
  <WeitergebenDialog fotos={zustand.weitergebenDialog} />
{/if}

{#if zustand.druckDialog}
  <DruckDialog fotos={zustand.druckDialog} />
{/if}

{#if zustand.ortDialog}
  {@const fotos = zustand.ortDialog}
  <!-- Die Karte wird erst geladen, wenn man sie braucht -->
  {#await import("./OrtDialog.svelte") then modul}
    <modul.default {fotos} />
  {/await}
{/if}

{#if zustand.filterDialog}
  <FilterDialog />
{/if}

{#if zustand.ordnerFrage}
  <OrdnerDialog frage={zustand.ordnerFrage} />
{/if}

{#if zustand.handyOrdnerDialog}
  <HandyOrdnerDialog />
{/if}

<style>
  p {
    margin: 0 0 12px;
  }
  .frage-zeilen {
    margin: 0 0 12px;
    padding-left: 1.4em;
    line-height: 1.5;
  }
  .leise {
    color: var(--text-leise);
  }
  label {
    display: block;
    font-weight: 700;
    margin-bottom: 8px;
  }
  input[type="text"] {
    width: 100%;
    min-height: var(--knopf-hoehe);
    padding: 0 14px;
    font: inherit;
    color: var(--text);
    background: var(--hg);
    border: 2px solid var(--linie);
    border-radius: 10px;
  }
  input[type="text"][aria-invalid="true"] {
    border-color: var(--gefahr);
  }
  .fehler {
    margin-top: 10px;
    color: var(--gefahr);
    font-weight: 700;
  }
  .formular-knopf {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    min-height: var(--knopf-hoehe);
    padding: 0 20px;
    border-radius: var(--rundung);
    border: 2px solid var(--akzent);
    background: var(--akzent);
    color: var(--akzent-text);
    font-weight: 700;
    cursor: pointer;
  }
  .formular-knopf:disabled {
    opacity: 0.5;
  }

  .albenliste {
    list-style: none;
    margin: 0 0 20px;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .albenliste label {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 0;
    min-height: 64px;
    padding: 6px 14px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    font-weight: 400;
    cursor: pointer;
  }
  .albenliste label:hover {
    background: var(--hg-flaeche);
  }
  .albenliste label.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  .mini {
    width: 48px;
    height: 48px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 8px;
    overflow: hidden;
    background: var(--platzhalter);
    color: var(--text-leise);
  }
  .mini img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .name {
    flex: 1;
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .anzahl {
    color: var(--text-leise);
    white-space: nowrap;
  }
  .wortsuche {
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 480px;
    padding: 0 12px;
    margin-bottom: 12px;
    border: 2px solid var(--linie);
    border-radius: 12px;
  }
  .wortsuche:focus-within {
    border-color: var(--akzent);
  }
  .wortsuche input {
    flex: 1;
    min-width: 0;
    min-height: 44px;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
  }
  .wortsuche input:focus {
    outline: none;
  }
  .zielliste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .ziel {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 6px 14px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    font-size: var(--schrift);
  }
  .ziel:hover {
    background: var(--hg-flaeche);
  }
  .ziel.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  .ziel-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .ziel-name {
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .ziel-info {
    color: var(--text-leise);
  }
  .sortierliste {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(320px, 100%), 1fr));
    gap: 8px;
    margin-bottom: 12px;
  }
  .sortierart {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 8px 16px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    font-size: var(--schrift);
  }
  .sortierart:hover {
    background: var(--hg-flaeche);
  }
  .sortierart.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  .sortierart.an :global(svg) {
    color: var(--akzent);
  }
  .art-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .art-name {
    font-weight: 700;
  }
  .art-richtung {
    color: var(--text-leise);
  }
  .umkehren {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    margin: 0;
    cursor: pointer;
  }
  .umkehren.aus {
    opacity: 0.55;
    cursor: default;
  }
  .klein {
    font-size: var(--schrift);
  }
  .neu {
    border-top: 2px solid var(--linie);
    padding-top: 16px;
  }
  .neu-zeile {
    display: flex;
    gap: 10px;
  }
</style>
