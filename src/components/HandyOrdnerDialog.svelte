<script lang="ts">
  // Handy: Welche Ordner soll die Fotothek zeigen? (Die Fotos bleiben, wo sie sind.)
  import Check from "@lucide/svelte/icons/check";
  import X from "@lucide/svelte/icons/x";
  import Folder from "@lucide/svelte/icons/folder";
  import BookPlus from "@lucide/svelte/icons/book-plus";
  import BookImage from "@lucide/svelte/icons/book-image";
  import Dialog from "./Dialog.svelte";
  import Knopf from "./Knopf.svelte";
  import { api, type HandyOrdner } from "../lib/api";
  import { ordnerName } from "../lib/handy";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let liste = $state<HandyOrdner[] | null>(null);
  let gewaehlt = $state(new Set<string>());

  $effect(() => {
    api
      .handyOrdnerListe()
      .then((l) => {
        const bisher = zustand.handy?.ordner;
        // Noch nie gewählt: „Kamera“ vorschlagen
        const start = bisher ?? l.filter((o) => /\/DCIM\/Camera$/i.test(o.pfad)).map((o) => o.pfad);
        // Gewählte Ordner, die es (gerade) nicht gibt, bleiben gewählt
        const fehlend = start.filter((p) => !l.some((o) => o.pfad === p)).map((p) => ({ pfad: p, name: "", anzahl: 0 }));
        liste = [...l, ...fehlend];
        gewaehlt = new Set(start);
      })
      .catch((e) => {
        console.error(e);
        liste = [];
      });
  });

  function umschalten(pfad: string) {
    const neu = new Set(gewaehlt);
    if (neu.has(pfad)) neu.delete(pfad);
    else neu.add(pfad);
    gewaehlt = neu;
  }

  function schliessen() {
    zustand.handyOrdnerDialog = false;
  }

  /** Gewählte Ordner, die schon so gespeichert sind (nur die können zum Album werden) */
  const gespeichert = $derived(new Set(zustand.handy?.ordner ?? []));
  /** Ordner → Name seines Albums (nur Alben, die es noch gibt) */
  const albumVon = $derived(
    new Map(
      (zustand.handy?.ordner_alben ?? []).flatMap((v) => {
        const a = zustand.alben.find((x) => x.id === v.album && x.erstellt_am === v.erstellt_am);
        return a ? [[v.ordner, a.name] as const] : [];
      }),
    ),
  );

  function geaendert() {
    return gewaehlt.size !== gespeichert.size || [...gewaehlt].some((p) => !gespeichert.has(p));
  }

  async function uebernehmen() {
    schliessen();
    await zustand.handyOrdnerSetzen([...gewaehlt]);
  }

  async function alsAlbum(pfad: string) {
    schliessen();
    // Andere Änderungen an der Auswahl nicht verlieren
    if (geaendert()) await zustand.handyOrdnerSetzen([...gewaehlt]);
    await zustand.handyOrdnerAlsAlbum(pfad);
  }
</script>

<Dialog titel={T.handy.dialogTitel} onabbrechen={schliessen} breit>
  <p class="leise">{T.handy.dialogText}</p>
  {#if liste === null}
    <p>{T.handy.ordnerLaden}</p>
  {:else if liste.length === 0}
    <p>{T.handy.keineGefunden}</p>
  {:else}
    <ul class="liste">
      {#each liste as o (o.pfad)}
        <li class:an={gewaehlt.has(o.pfad)}>
          <label>
            <input type="checkbox" checked={gewaehlt.has(o.pfad)} onchange={() => umschalten(o.pfad)} />
            <Folder size={28} aria-hidden={true} />
            <span class="name">{ordnerName(o.pfad, o.name)}</span>
            {#if o.anzahl > 0}
              <span class="anzahl">{T.handy.anzahl(o.anzahl)}</span>
            {/if}
          </label>
          {#if gewaehlt.has(o.pfad) && gespeichert.has(o.pfad)}
            {@const album = albumVon.get(o.pfad)}
            {#if album !== undefined}
              <p class="album"><BookImage size={22} aria-hidden={true} /><span>{T.handy.imAlbum(album)}</span></p>
            {:else}
              <div class="album">
                <Knopf symbol={BookPlus} text={T.handy.alsAlbum} art="leise" onclick={() => alsAlbum(o.pfad)} />
              </div>
            {/if}
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#snippet knoepfe()}
    <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={schliessen} />
    <Knopf symbol={Check} text={T.handy.uebernehmen} art="haupt" deaktiviert={liste === null} onclick={uebernehmen} />
  {/snippet}
</Dialog>

<style>
  .leise {
    color: var(--text-leise);
    margin: 0 0 14px;
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  li {
    border: 2px solid var(--linie);
    border-radius: 12px;
  }
  li.an {
    border-color: var(--akzent);
    background: var(--akzent-hell);
  }
  label {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 0;
    min-height: 64px;
    padding: 6px 14px;
    border-radius: 10px;
    font-weight: 400;
    cursor: pointer;
  }
  li:not(.an) label:hover {
    background: var(--hg-flaeche);
  }
  label :global(svg),
  .album :global(svg) {
    flex: none;
    color: var(--akzent);
  }
  .album {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    padding: 0 14px 10px 56px;
    color: var(--text-leise);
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
</style>
