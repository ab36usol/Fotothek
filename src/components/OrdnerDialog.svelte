<script lang="ts">
  // Rückfrage beim Hinzufügen ganzer Ordner: Sollen die Fotos gleich in ein Album?
  // Vorgewählt ist „neues Album“ mit dem Namen des Ordners – also reichen 2 Klicks (Ordner wählen → Hinzufügen).
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import CircleCheck from "@lucide/svelte/icons/circle-check";
  import Circle from "@lucide/svelte/icons/circle";
  import BookImage from "@lucide/svelte/icons/book-image";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { vorschauAdresse } from "../lib/api";
  import { zustand, type OrdnerFrage } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { frage }: { frage: OrdnerFrage } = $props();

  const eins = $derived(frage.ordner.length === 1);
  const fotos = $derived(frage.ordner.reduce((n, o) => n + o.fotos, 0));
  const unterordner = $derived(frage.ordner.reduce((n, o) => n + o.unterordner, 0));
  const beispiele = $derived(frage.ordner.flatMap((o) => o.beispiele).slice(0, 3));

  let wahl = $state<"neu" | "vorhanden" | "ohne">("neu");
  // svelte-ignore state_referenced_locally
  let name = $state(frage.ordner.length === 1 ? frage.ordner[0].name : "");
  let zielAlbum = $state<number | null>(null);
  let unteralben = $state(true);

  const gibtEs = $derived(
    eins && name.trim() !== "" && zustand.kinder(null).some((a) => a.name.toLocaleLowerCase("de-DE") === name.trim().toLocaleLowerCase("de-DE")),
  );
  const bereit = $derived(
    wahl === "ohne" || (wahl === "vorhanden" && zielAlbum !== null) || (wahl === "neu" && (!eins || name.trim() !== "")),
  );

  function hinzufuegen(e?: SubmitEvent) {
    e?.preventDefault();
    if (!bereit) return;
    if (wahl === "ohne") frage.antwort("ohne");
    else if (wahl === "vorhanden" && zielAlbum !== null) frage.antwort({ ziel: { art: "vorhanden", album: zielAlbum }, unteralben });
    else frage.antwort({ ziel: { art: "neu", name: eins ? name.trim() : null }, unteralben });
  }
</script>

{#snippet option(art: "neu" | "vorhanden" | "ohne", titel: string, aus = false)}
  <button type="button" class="option" class:an={wahl === art} role="radio" aria-checked={wahl === art} disabled={aus} onclick={() => (wahl = art)}>
    {#if wahl === art}
      <CircleCheck size={28} aria-hidden={true} />
    {:else}
      <Circle size={28} aria-hidden={true} />
    {/if}
    <span>{titel}</span>
  </button>
{/snippet}

<Dialog
  titel={frage.nurAlbum ? T.handy.alsAlbumTitel(frage.ordner[0].name) : eins ? T.ordner.titelEins(frage.ordner[0].name) : T.ordner.titelMehrere(frage.ordner.length)} onabbrechen={() => frage.antwort(null)} breit>
  <form id="ordnerformular" onsubmit={hinzufuegen}>
    <p>{T.ordner.gefunden(fotos, unterordner)}</p>
    {#if frage.nurAlbum}
      <p>{T.handy.alsAlbumText}</p>
    {:else}
      <h3>{T.ordner.frage}</h3>
    {/if}
    <div class="optionen" role="radiogroup" aria-label={T.ordner.frage}>
      {@render option("neu", T.ordner.neu)}
      {#if wahl === "neu"}
        <div class="unter">
          {#if eins}
            <label for="ordneralbum">{T.ordner.nameBeschriftung}</label>
            <input id="ordneralbum" type="text" bind:value={name} maxlength="200" autocomplete="off" spellcheck="false" />
            {#if gibtEs}<p class="leise">{T.ordner.nameGibtEs}</p>{/if}
          {:else}
            <p class="leise">{T.ordner.neuMehrere}</p>
          {/if}
        </div>
      {/if}

      {@render option("vorhanden", T.ordner.vorhanden, zustand.alben.length === 0)}
      {#if wahl === "vorhanden"}
        <div class="unter">
          <p class="leise">{T.ordner.vorhandenText}</p>
          <ul class="albenliste" role="radiogroup" aria-label={T.ordner.vorhanden}>
            {#each zustand.baumListe as { album: a, tiefe } (a.id)}
              <li style:margin-left="{tiefe * 28}px">
                <button type="button" class="album" class:an={zielAlbum === a.id} role="radio" aria-checked={zielAlbum === a.id} onclick={() => (zielAlbum = a.id)}>
                  <span class="mini">
                    {#if a.titelfoto !== null && a.titel_v === 1}
                      <img src={vorschauAdresse(a.titelfoto)} alt="" />
                    {:else}
                      <BookImage size={26} aria-hidden={true} />
                    {/if}
                  </span>
                  <span class="name">{a.name}</span>
                  {#if zielAlbum === a.id}<Check size={26} aria-hidden={true} />{/if}
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/if}

      {#if !frage.nurAlbum}
        {@render option("ohne", T.ordner.ohne)}
        {#if wahl === "ohne"}
          <div class="unter"><p class="leise">{T.ordner.ohneText}</p></div>
        {/if}
      {/if}
    </div>

    {#if unterordner > 0 && wahl !== "ohne"}
      <label class="schalter">
        <input type="checkbox" bind:checked={unteralben} />
        <span>
          {T.ordner.unteralben}
          {#if beispiele.length > 0}<span class="leise"> – {T.ordner.beispiele(beispiele)}</span>{/if}
        </span>
      </label>
    {/if}
  </form>
  {#snippet knoepfe()}
    <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => frage.antwort(null)} />
    <button type="submit" form="ordnerformular" class="formular-knopf" disabled={!bereit}>
      <Check size={24} strokeWidth={2.2} aria-hidden={true} /><span>{frage.nurAlbum ? T.handy.einsortieren : T.knoepfe.hinzufuegen}</span>
    </button>
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 12px;
  }
  h3 {
    margin: 4px 0 10px;
    font-size: var(--schrift-gross);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .optionen {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 16px;
  }
  .option {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 6px 16px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    font-weight: 700;
    cursor: pointer;
  }
  .option:hover:not(:disabled) {
    background: var(--hg-flaeche);
  }
  .option.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  .option.an :global(svg) {
    color: var(--akzent);
  }
  .option:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .unter {
    padding: 4px 0 8px 58px;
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
    margin-bottom: 8px;
    font: inherit;
    color: var(--text);
    background: var(--hg);
    border: 2px solid var(--linie);
    border-radius: 10px;
  }
  .albenliste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 320px;
    overflow-y: auto;
  }
  .album {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 56px;
    padding: 4px 14px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    background: transparent;
    text-align: left;
    cursor: pointer;
    font-size: var(--schrift);
  }
  .album:hover {
    background: var(--hg-flaeche);
  }
  .album.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  .mini {
    width: 44px;
    height: 44px;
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
  .schalter {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    margin: 0;
    font-weight: 400;
    cursor: pointer;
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
    cursor: default;
  }
</style>
