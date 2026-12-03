<script lang="ts">
  // Eine Album-Kachel: Titelbild, Name, Anzahl der Fotos (und Unteralben). Ein Klick öffnet das Album.
  import BookImage from "@lucide/svelte/icons/book-image";
  import Library from "@lucide/svelte/icons/library";
  import { vorschauAdresse, type Album } from "../lib/api";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let { album, klein = false }: { album: Album; klein?: boolean } = $props();

  const unteralben = $derived(zustand.kinder(album.id).length);
</script>

<button type="button" class="album" class:klein onclick={() => zustand.zeigen({ art: "album", id: album.id })}>
  <span class="bild">
    {#if album.titelfoto !== null && album.titel_v === 1}
      <img src={vorschauAdresse(album.titelfoto)} alt="" decoding="async" />
    {:else}
      <BookImage size={klein ? 48 : 64} aria-hidden={true} strokeWidth={1.5} />
    {/if}
    {#if unteralben > 0}
      <!-- Zeichen: enthält Unteralben -->
      <span class="stapel" aria-hidden="true"><Library size={22} /></span>
    {/if}
  </span>
  <span class="name">{album.name}</span>
  <span class="anzahl">{T.alben.kachelText(album.anzahl_gesamt, unteralben)}</span>
</button>

<style>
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
    position: relative;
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
  .stapel {
    position: absolute;
    right: 8px;
    bottom: 8px;
    display: flex;
    padding: 6px;
    border-radius: 10px;
    background: rgba(0, 0, 0, 0.6);
    color: #fff;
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
  .klein .name {
    font-size: var(--schrift);
  }
  .anzahl {
    color: var(--text-leise);
    padding: 0 4px;
  }
</style>
