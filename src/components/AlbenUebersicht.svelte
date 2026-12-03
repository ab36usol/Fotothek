<script lang="ts">
  // Album-Übersicht: große Kacheln mit Titelbild, Name und Anzahl der Fotos.
  import BookImage from "@lucide/svelte/icons/book-image";
  import BookPlus from "@lucide/svelte/icons/book-plus";
  import Knopf from "./Knopf.svelte";
  import { vorschauAdresse } from "../lib/api";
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
    {#each zustand.alben as a (a.id)}
      <li>
        <button type="button" class="album" onclick={() => zustand.zeigen({ art: "album", id: a.id })}>
          <span class="bild">
            {#if a.titelfoto !== null && a.titel_v === 1}
              <img src={vorschauAdresse(a.titelfoto)} alt="" decoding="async" />
            {:else}
              <BookImage size={64} aria-hidden={true} strokeWidth={1.5} />
            {/if}
          </span>
          <span class="name">{a.name}</span>
          <span class="anzahl">{T.alben.anzahl(a.anzahl)}</span>
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .kacheln {
    list-style: none;
    margin: 0;
    padding: 20px var(--rand) 120px;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(240px * var(--schrift-faktor)), 1fr));
    gap: 24px 20px;
    height: 100%;
    overflow-y: auto;
    align-content: start;
  }
  .album {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
    padding: 0 0 8px;
    border: none;
    background: transparent;
    text-align: left;
    cursor: pointer;
    border-radius: 14px;
  }
  .bild {
    aspect-ratio: 4 / 3;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 14px;
    overflow: hidden;
    background: var(--platzhalter);
    color: var(--text-leise);
    margin-bottom: 6px;
  }
  .bild img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform 0.15s;
  }
  .album:hover .bild img {
    transform: scale(1.03);
  }
  .album:hover .name {
    text-decoration: underline;
  }
  .name {
    font-size: var(--schrift-gross);
    font-weight: 700;
    padding: 0 4px;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .anzahl {
    color: var(--text-leise);
    padding: 0 4px;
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
