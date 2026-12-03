<script lang="ts">
  // Alle Fenster für Rückfragen und Eingaben. Gesteuert über den gemeinsamen Zustand.
  import X from "@lucide/svelte/icons/x";
  import Trash from "@lucide/svelte/icons/trash";
  import FolderMinus from "@lucide/svelte/icons/folder-minus";
  import Check from "@lucide/svelte/icons/check";
  import Plus from "@lucide/svelte/icons/plus";
  import BookImage from "@lucide/svelte/icons/book-image";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { vorschauAdresse } from "../lib/api";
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
    {#snippet knoepfe()}
      <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => f.antwort(false)} />
      <Knopf symbol={f.symbol === "entfernen" ? FolderMinus : Trash} text={f.ja} art="gefahr" onclick={() => f.antwort(true)} />
    {/snippet}
  </Dialog>
{/if}

{#if zustand.namensFrage}
  {@const f = zustand.namensFrage}
  <Dialog titel={f.titel} onabbrechen={nameAbbrechen}>
    <form id="namensformular" onsubmit={nameSpeichern}>
      <label for="albumname">{T.alben.nameBeschriftung}</label>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        id="albumname"
        type="text"
        bind:value={name}
        placeholder={T.alben.namePlatzhalter}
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
        {#each zustand.alben as a (a.id)}
          <li>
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

<style>
  p {
    margin: 0 0 12px;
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
  input[type="checkbox"] {
    width: 28px;
    height: 28px;
    flex: none;
    accent-color: var(--akzent);
    cursor: pointer;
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
  .neu {
    border-top: 2px solid var(--linie);
    padding-top: 16px;
  }
  .neu-zeile {
    display: flex;
    gap: 10px;
  }
</style>
