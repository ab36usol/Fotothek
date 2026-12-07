<script lang="ts">
  // Album-Übersicht: große Kacheln mit Titelbild, Name und Anzahl der Fotos.
  // Gezeigt werden die Alben ganz oben; Unteralben sieht man im jeweiligen Album.
  import BookImage from "@lucide/svelte/icons/book-image";
  import BookPlus from "@lucide/svelte/icons/book-plus";
  import Knopf from "./Knopf.svelte";
  import AlbumKachel from "./AlbumKachel.svelte";
  import ReiseVorschlaege from "./ReiseVorschlaege.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  async function neu() {
    const id = await zustand.neuesAlbum();
    if (id !== null) zustand.zeigen({ art: "album", id });
  }

  /** Pfeiltasten zwischen den Kacheln (zusätzlich zu Tab) */
  function taste(e: KeyboardEvent) {
    const ziel = e.target as HTMLElement;
    if (!ziel.classList.contains("album")) return;
    const alle = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>(".album")];
    const i = alle.indexOf(ziel);
    let n = i;
    if (e.key === "ArrowRight") n = i + 1;
    else if (e.key === "ArrowLeft") n = i - 1;
    else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      // Spaltenzahl aus der Lage der Kacheln
      const oben = alle[0].offsetTop;
      const proReihe = Math.max(1, alle.filter((k) => k.offsetTop === oben).length);
      n = i + (e.key === "ArrowDown" ? proReihe : -proReihe);
    } else return;
    e.preventDefault();
    alle[Math.max(0, Math.min(alle.length - 1, n))]?.focus();
  }
</script>

<div class="seite">
<ReiseVorschlaege />
{#if zustand.alben.length === 0}
  <div class="leer">
    <BookImage size={96} aria-hidden={true} strokeWidth={1.5} />
    <h2>{T.alben.leerTitel}</h2>
    <p>{T.alben.leerText}</p>
    <div class="leer-knoepfe">
      <Knopf symbol={BookPlus} text={T.knoepfe.neuesAlbum} art="haupt" gross onclick={neu} />
    </div>
  </div>
{:else}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <ul class="kacheln" aria-label={T.navigation.alben} onkeydown={taste}>
    {#each zustand.kinder(null) as a (a.id)}
      <li><AlbumKachel album={a} /></li>
    {/each}
  </ul>
{/if}
</div>

<style>
  .seite {
    height: 100%;
    overflow-y: auto;
    padding: 20px var(--rand) 120px;
    box-sizing: border-box;
  }
  .kacheln {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(calc(240px * var(--schrift-faktor)), 100%), 1fr));
    gap: 24px 20px;
    align-content: start;
  }
  .leer {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 12px;
    padding: 24px;
    max-width: 760px;
    margin: 0 auto;
  }
  .leer h2 {
    margin: 8px 0 0;
    font-size: var(--schrift-titel);
  }
  .leer p {
    margin: 0;
    font-size: var(--schrift-gross);
  }
  .leer-knoepfe {
    margin: 20px 0;
  }
</style>
