<script lang="ts">
  // Oben in „Alben“: erkannte Reisen als Vorschlag – als Album anlegen, Reiseweg ansehen oder nicht mehr vorschlagen.
  // Es wird nie etwas von selbst angelegt.
  import Luggage from "@lucide/svelte/icons/luggage";
  import BookPlus from "@lucide/svelte/icons/book-plus";
  import Route from "@lucide/svelte/icons/route";
  import X from "@lucide/svelte/icons/x";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import ImageIcon from "@lucide/svelte/icons/image";
  import { onMount } from "svelte";
  import { vorschauAdresse } from "../lib/api";
  import { MONATE } from "../lib/datum";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const R = T.reisen;
  let alle = $state(false);

  onMount(() => {
    zustand.reisenLaden();
  });

  const liste = $derived(alle ? zustand.reisen : zustand.reisen.slice(0, 3));

  /** „10.–14. Juli 2024“, „30. Juli – 2. August 2024“ … */
  function zeitraum(von: string, bis: string): string {
    const [j1, m1, t1] = von.split("-").map(Number);
    const [j2, m2, t2] = bis.split("-").map(Number);
    const monat = (m: number) => MONATE[m - 1];
    if (von === bis) return `${t1}. ${monat(m1)} ${j1}`;
    if (j1 === j2 && m1 === m2) return `${t1}.–${t2}. ${monat(m1)} ${j1}`;
    if (j1 === j2) return `${t1}. ${monat(m1)} – ${t2}. ${monat(m2)} ${j1}`;
    return `${t1}. ${monat(m1)} ${j1} – ${t2}. ${monat(m2)} ${j2}`;
  }
</script>

{#if zustand.reisen.length > 0}
  <section class="vorschlaege" aria-label={R.titel}>
    <h2><Luggage size={28} aria-hidden={true} /><span>{R.titel}</span></h2>
    <p class="leise">{R.hinweis}</p>
    <ul>
      {#each liste as r (r.schluessel)}
        <li class="reise">
          <button type="button" class="bilder" aria-label={R.tageZeigen(r.name)} onclick={() => zustand.zeigen({ art: "kalender_tag", tag: r.von })}>
            {#each r.vorschau as f (f.id)}
              {#if f.v === 1}
                <img src={vorschauAdresse(f.id)} alt="" draggable="false" loading="lazy" />
              {:else}
                <span class="platz"><ImageIcon size={26} aria-hidden={true} /></span>
              {/if}
            {/each}
          </button>
          <div class="text">
            <strong>{r.name}</strong>
            <span class="leise">{zeitraum(r.von, r.bis)} · {T.kalender.fotos(r.anzahl)}</span>
          </div>
          <div class="knoepfe">
            <button type="button" class="knopf haupt" onclick={() => zustand.reiseAlsAlbum(r)}>
              <BookPlus size={22} aria-hidden={true} /><span>{R.alsAlbum}</span>
            </button>
            <button type="button" class="knopf" onclick={() => zustand.reisewegZeigen(r.name, r.ids)}>
              <Route size={22} aria-hidden={true} /><span>{R.weg}</span>
            </button>
            <button type="button" class="knopf leise-knopf" onclick={() => zustand.reiseAblehnen(r.schluessel)}>
              <X size={22} aria-hidden={true} /><span>{R.ablehnen}</span>
            </button>
          </div>
        </li>
      {/each}
    </ul>
    {#if zustand.reisen.length > 3}
      <button type="button" class="knopf" aria-expanded={alle} onclick={() => (alle = !alle)}>
        {#if alle}
          <ChevronUp size={22} aria-hidden={true} /><span>{R.weniger}</span>
        {:else}
          <ChevronDown size={22} aria-hidden={true} /><span>{R.alle(zustand.reisen.length)}</span>
        {/if}
      </button>
    {/if}
  </section>
{/if}

<style>
  .vorschlaege {
    padding-bottom: 20px;
    margin-bottom: 20px;
    border-bottom: 2px solid var(--linie);
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 0 4px;
    font-size: var(--schrift-gross);
  }
  h2 :global(svg) {
    color: var(--akzent);
  }
  .leise {
    color: var(--text-leise);
  }
  p.leise {
    margin: 0 0 12px;
  }
  ul {
    list-style: none;
    margin: 0 0 12px;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(calc(340px * var(--schrift-faktor)), 100%), 1fr));
    gap: 16px;
  }
  .reise {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg-flaeche);
  }
  .bilder {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
    border-radius: 6px;
  }
  .bilder img,
  .platz {
    width: 100%;
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 6px;
    background: var(--hg);
  }
  .platz {
    display: grid;
    place-items: center;
    color: var(--text-leise);
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .text strong {
    font-size: var(--schrift-gross);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 14px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg);
    color: var(--text);
    font: inherit;
    font-weight: 700;
    cursor: pointer;
  }
  .knopf:hover {
    border-color: var(--akzent);
  }
  .knopf.haupt {
    background: var(--akzent);
    border-color: var(--akzent);
    color: var(--akzent-text);
  }
  .leise-knopf {
    font-weight: 400;
  }
</style>
