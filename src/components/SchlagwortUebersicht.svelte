<script lang="ts">
  // Alle Schlagwörter als aufklappbarer Baum (Ober- und Unter-Schlagwörter) mit Suchfeld.
  // Ein Klick auf ein Schlagwort zeigt seine Fotos (samt denen der Unter-Schlagwörter).
  import Tag from "@lucide/svelte/icons/tag";
  import Tags from "@lucide/svelte/icons/tags";
  import Search from "@lucide/svelte/icons/search";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronsUpDown from "@lucide/svelte/icons/chevrons-up-down";
  import ChevronsDownUp from "@lucide/svelte/icons/chevrons-down-up";
  import Plus from "@lucide/svelte/icons/plus";
  import Knopf from "./Knopf.svelte";
  import { falten, zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  let suche = $state("");
  const t = $derived(falten(suche.trim()));
  const baum = $derived(zustand.schlagwortBaum);

  /** Alle Schlagwörter, die Unter-Schlagwörter haben */
  const mitKindern = $derived(zustand.schlagwoerter.filter((s) => baum.kinder(s.id).length > 0).map((s) => s.id));
  const allesOffen = $derived(mitKindern.length > 0 && mitKindern.every((id) => zustand.schlagwoerterOffen.has(id)));

  const zeilen = $derived.by(() => {
    if (t === "") return baum.liste(zustand.schlagwoerterOffen).map((z) => ({ ...z, weg: null as string | null }));
    // Suchen: flache Liste der Treffer mit ihrem Weg („Tiere › Vögel ›“); Treffer am Anfang zuerst
    return baum
      .liste(null)
      .filter((z) => falten(z.k.name).includes(t))
      .sort((a, b) => Number(!falten(b.k.name).startsWith(t)) - Number(!falten(a.k.name).startsWith(t)))
      .map((z) => {
        const p = baum.pfad(z.k.id);
        return {
          ...z,
          tiefe: 0,
          hatKinder: false,
          weg:
            p.length > 1
              ? p
                  .slice(0, -1)
                  .map((k) => k.name)
                  .join(" › ")
              : null,
        };
      });
  });

  function alleUmschalten() {
    zustand.schlagwoerterOffen = allesOffen ? new Set() : new Set(mitKindern);
  }
</script>

{#if zustand.schlagwoerter.length === 0}
  <div class="leer">
    <Tags size={96} aria-hidden={true} strokeWidth={1.5} />
    <h2>{T.schlagwoerter.leerTitel}</h2>
    <p>{T.schlagwoerter.leerText}</p>
    <Knopf symbol={Plus} text={T.knoepfe.neuesSchlagwort} gross onclick={() => zustand.schlagwortNeu(null)} />
  </div>
{:else}
  <div class="rollen">
    <div class="oben">
      <div class="suchfeld">
        <Search size={24} aria-hidden={true} />
        <input type="search" bind:value={suche} placeholder={T.schlagwoerter.suchPlatzhalter} aria-label={T.schlagwoerter.suchBeschriftung} />
      </div>
      {#if mitKindern.length > 0 && t === ""}
        <Knopf
          symbol={allesOffen ? ChevronsDownUp : ChevronsUpDown}
          text={allesOffen ? T.knoepfe.alleZuklappen : T.knoepfe.alleAufklappen}
          art="leise"
          onclick={alleUmschalten}
        />
      {/if}
    </div>

    {#if zeilen.length === 0}
      <p class="kein">{T.schlagwoerter.keinTreffer(suche.trim())}</p>
    {:else}
      <ul class="liste" aria-label={T.navigation.schlagwoerter}>
        {#each zeilen as z (z.k.id)}
          {@const offen = zustand.schlagwoerterOffen.has(z.k.id)}
          <li class="zeile" style:padding-left="{z.tiefe * 36}px">
            {#if z.hatKinder}
              <button
                type="button"
                class="klappe"
                aria-expanded={offen}
                aria-label={offen ? T.schlagwoerter.zuklappen(z.k.name) : T.schlagwoerter.aufklappen(z.k.name)}
                title={offen ? T.schlagwoerter.zuklappen(z.k.name) : T.schlagwoerter.aufklappen(z.k.name)}
                onclick={() => zustand.schlagwortUmklappen(z.k.id)}
              >
                {#if offen}<ChevronDown size={28} aria-hidden={true} />{:else}<ChevronRight size={28} aria-hidden={true} />{/if}
              </button>
            {:else}
              <span class="klappe-platz"></span>
            {/if}
            <button type="button" class="eintrag" onclick={() => zustand.zeigen({ art: "schlagwort", id: z.k.id })}>
              <Tag size={28} aria-hidden={true} />
              <span class="text">
                {#if z.weg}<span class="weg">{z.weg} ›</span>{/if}
                <span class="name">{z.k.name}</span>
                <span class="info"
                  >{T.schlagwoerter.info(z.k.gesamt, baum.kinder(z.k.id).length)}{z.k.automatisch ? ` · ${T.schlagwoerter.automatisch}` : ""}</span
                >
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .rollen {
    height: 100%;
    overflow-y: auto;
    padding: 20px var(--rand) 40px;
  }
  .oben {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    margin-bottom: 16px;
  }
  .suchfeld {
    flex: 1 1 320px;
    max-width: 560px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px;
    border: 2px solid var(--linie);
    border-radius: 14px;
  }
  .suchfeld:focus-within {
    border-color: var(--akzent);
  }
  .suchfeld input {
    flex: 1;
    min-width: 0;
    min-height: 52px;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
  }
  .suchfeld input:focus {
    outline: none;
  }
  .kein {
    font-size: var(--schrift-gross);
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    max-width: 900px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .zeile {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .klappe,
  .klappe-platz {
    flex: none;
    width: 48px;
    height: 48px;
  }
  .klappe {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 2px solid transparent;
    border-radius: 12px;
    background: transparent;
    cursor: pointer;
  }
  .klappe:hover {
    background: var(--hg-flaeche);
    border-color: var(--linie);
  }
  .eintrag {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 60px;
    padding: 6px 16px;
    border: 2px solid var(--linie);
    border-radius: 14px;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  .eintrag:hover {
    background: var(--hg-flaeche);
    border-color: var(--akzent);
  }
  .eintrag :global(svg) {
    flex: none;
    color: var(--akzent);
  }
  .text {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 12px;
    min-width: 0;
  }
  .weg {
    flex-basis: 100%;
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .name {
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .info {
    color: var(--text-leise);
    font-size: var(--schrift);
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
</style>
