<script lang="ts" generics="K extends Knoten">
  // Auswahl aus einem Baum (Schlagwörter oder Alben) für den Filter: Suchfeld, aufklappbare Liste,
  // je Eintrag die Knöpfe „Mit“ und/oder „Ohne“. Oben stehen die gewählten Einträge (ein Klick entfernt).
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Check from "@lucide/svelte/icons/check";
  import Ban from "@lucide/svelte/icons/ban";
  import Search from "@lucide/svelte/icons/search";
  import X from "@lucide/svelte/icons/x";
  import type { Component } from "svelte";
  import type { Baum, Knoten } from "../lib/baum";
  import { falten } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  type Wert = "mit" | "ohne" | null;

  interface Props {
    baum: Baum<K>;
    /** Zusatz unter dem Namen, z. B. „12 Fotos“ */
    info: (k: K) => string;
    /** Gewählte „Mit“-Einträge; null = es gibt keinen „Mit“-Knopf */
    mit: number[] | null;
    ohne: number[];
    onaendern: (id: number, wert: Wert) => void;
    symbol: Component<{ size?: number; "aria-hidden"?: boolean }>;
    suchPlatzhalter: string;
    suchBeschriftung: string;
    keinTreffer: (text: string) => string;
    ohneBeschriftung: (name: string) => string;
  }

  let { baum, info, mit, ohne, onaendern, symbol: Symbol, suchPlatzhalter, suchBeschriftung, keinTreffer, ohneBeschriftung }: Props =
    $props();

  let suche = $state("");
  let offen = $state(new Set<number>());

  function umklappen(id: number) {
    const s = new Set(offen);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    offen = s;
  }

  const t = $derived(falten(suche.trim()));
  /** Beim Suchen: flache Liste der Treffer (mit Weg), sonst der aufgeklappte Baum */
  const zeilen = $derived.by(() => {
    if (t === "") return baum.liste(offen).map((z) => ({ ...z, weg: null as string | null }));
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

  function wert(id: number): Wert {
    if (mit?.includes(id)) return "mit";
    if (ohne.includes(id)) return "ohne";
    return null;
  }

  const gewaehlt = $derived(
    [...(mit ?? []).map((id) => ({ id, w: "mit" as const })), ...ohne.map((id) => ({ id, w: "ohne" as const }))].filter((g) => baum.get(g.id)),
  );
</script>

{#if gewaehlt.length > 0}
  <div class="gewaehlt">
    <span class="leise">{T.filter.gewaehlt}</span>
    {#each gewaehlt as g (g.id)}
      {@const name = baum.get(g.id)?.name ?? ""}
      <button
        type="button"
        class="chip"
        class:ohne={g.w === "ohne"}
        aria-label={T.filter.gewaehltEntfernen(name)}
        title={T.filter.gewaehltEntfernen(name)}
        onclick={() => onaendern(g.id, null)}
      >
        {#if g.w === "mit"}<Check size={20} aria-hidden={true} />{:else}<Ban size={20} aria-hidden={true} />{/if}
        <span>{g.w === "mit" ? T.filter.mit : T.filter.ohne}: {baum.pfadText(g.id)}</span>
        <X size={20} aria-hidden={true} />
      </button>
    {/each}
  </div>
{/if}

<div class="suchfeld">
  <Search size={22} aria-hidden={true} />
  <input type="search" bind:value={suche} placeholder={suchPlatzhalter} aria-label={suchBeschriftung} />
</div>

<div class="liste">
  {#if zeilen.length === 0}
    <p class="leise kein">{keinTreffer(suche.trim())}</p>
  {:else}
    <ul>
      {#each zeilen as z (z.k.id)}
        {@const w = wert(z.k.id)}
        <li class="zeile" class:an={w !== null} style:padding-left="{z.tiefe * 28}px">
          {#if z.hatKinder}
            <button
              type="button"
              class="klappe"
              aria-expanded={offen.has(z.k.id)}
              aria-label={offen.has(z.k.id) ? T.schlagwoerter.zuklappen(z.k.name) : T.schlagwoerter.aufklappen(z.k.name)}
              onclick={() => umklappen(z.k.id)}
            >
              {#if offen.has(z.k.id)}<ChevronDown size={24} aria-hidden={true} />{:else}<ChevronRight size={24} aria-hidden={true} />{/if}
            </button>
          {:else}
            <span class="klappe-platz"></span>
          {/if}
          <span class="symbol"><Symbol size={24} aria-hidden={true} /></span>
          <span class="text">
            {#if z.weg}<span class="weg">{z.weg} ›</span>{/if}
            <span class="name">{z.k.name}</span>
            <span class="info">{info(z.k)}</span>
          </span>
          <span class="knoepfe">
            {#if mit !== null}
              <button
                type="button"
                class="wahl"
                class:an={w === "mit"}
                aria-pressed={w === "mit"}
                aria-label={T.filter.mitBeschriftung(z.k.name)}
                onclick={() => onaendern(z.k.id, w === "mit" ? null : "mit")}
              >
                <Check size={20} aria-hidden={true} />
                <span>{T.filter.mit}</span>
              </button>
            {/if}
            <button
              type="button"
              class="wahl ohne"
              class:an={w === "ohne"}
              aria-pressed={w === "ohne"}
              aria-label={ohneBeschriftung(z.k.name)}
              onclick={() => onaendern(z.k.id, w === "ohne" ? null : "ohne")}
            >
              <Ban size={20} aria-hidden={true} />
              <span>{T.filter.ohne}</span>
            </button>
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .leise {
    color: var(--text-leise);
  }
  .gewaehlt {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 12px;
    border: 2px solid var(--akzent);
    border-radius: 22px;
    background: var(--akzent-hell);
    cursor: pointer;
    font-size: var(--schrift);
    font-weight: 700;
  }
  .chip.ohne {
    border-color: var(--gefahr);
    background: transparent;
  }
  .chip:hover {
    background: var(--hg-flaeche);
  }
  .suchfeld {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 12px;
    border: 2px solid var(--linie);
    border-radius: 12px;
    margin-bottom: 8px;
    max-width: 480px;
  }
  .suchfeld:focus-within {
    border-color: var(--akzent);
  }
  .suchfeld input {
    flex: 1;
    min-width: 0;
    min-height: 44px;
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
  }
  .suchfeld input:focus {
    outline: none;
  }
  .liste {
    max-height: calc(320px * var(--schrift-faktor));
    overflow-y: auto;
    border: 2px solid var(--linie);
    border-radius: 12px;
    padding: 4px;
  }
  .kein {
    margin: 12px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .zeile {
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 52px;
    border-radius: 10px;
  }
  .zeile.an {
    background: var(--hg-flaeche);
  }
  .klappe,
  .klappe-platz {
    flex: none;
    width: 44px;
    height: 44px;
  }
  .klappe {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: 10px;
    background: transparent;
    cursor: pointer;
  }
  .klappe:hover {
    background: var(--hg-flaeche);
  }
  .symbol {
    flex: none;
    display: inline-flex;
    color: var(--akzent);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 10px;
    padding: 4px 0;
  }
  .weg {
    color: var(--text-leise);
    font-size: var(--schrift);
    flex-basis: 100%;
  }
  .name {
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .info {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .knoepfe {
    flex: none;
    display: flex;
    gap: 6px;
    padding-right: 4px;
  }
  .wahl {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    min-width: 44px;
    padding: 0 12px;
    border: 2px solid var(--linie);
    border-radius: 10px;
    background: transparent;
    cursor: pointer;
    font-size: var(--schrift);
  }
  .wahl:hover {
    border-color: var(--akzent);
  }
  .wahl.an {
    border-color: var(--akzent);
    background: var(--akzent);
    color: var(--akzent-text);
    font-weight: 700;
  }
  .wahl.ohne.an {
    border-color: var(--gefahr);
    background: var(--gefahr);
    color: var(--gefahr-text);
  }
</style>
