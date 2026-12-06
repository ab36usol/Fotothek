<script lang="ts">
  // Liste neben der Karte: Länder → Regionen → Orte (aufklappbar) mit der Zahl der Fotos.
  // Klick auf den Namen: Karte fliegt dorthin. Knopf „Fotos“: zeigt die Fotos dieses Ortes.
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Images from "@lucide/svelte/icons/images";
  import X from "@lucide/svelte/icons/x";
  import type { KartenDaten, KartenFoto } from "../lib/api";
  import { wegVon, type OrtStufe } from "../lib/kartengruppen";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  interface Knoten {
    stufe: OrtStufe;
    weg: OrtStufe[];
    fotos: KartenFoto[];
    kinder: Knoten[];
  }

  let {
    daten,
    onhin,
    onschliessen,
  }: { daten: KartenDaten; onhin: (fotos: KartenFoto[], stufe: OrtStufe) => void; onschliessen: () => void } = $props();

  /** Baum aus den Wegen aller Fotos; größte zuerst */
  const baum = $derived.by(() => {
    const wurzel: Knoten[] = [];
    for (const f of daten.fotos) {
      const weg = wegVon(f, "ort", daten);
      let ebene = wurzel;
      weg.forEach((s, i) => {
        let k = ebene.find((x) => x.stufe.schluessel === s.schluessel);
        if (!k) ebene.push((k = { stufe: s, weg: weg.slice(0, i + 1), fotos: [], kinder: [] }));
        k.fotos.push(f);
        ebene = k.kinder;
      });
    }
    const ordnen = (liste: Knoten[]) => {
      liste.sort((a, b) => b.fotos.length - a.fotos.length || a.stufe.name.localeCompare(b.stufe.name, "de"));
      for (const k of liste) ordnen(k.kinder);
    };
    ordnen(wurzel);
    return wurzel;
  });

  let offen = $state(new Set<string>());
  function umklappen(s: string) {
    const neu = new Set(offen);
    if (neu.has(s)) neu.delete(s);
    else neu.add(s);
    offen = neu;
  }

  /** Sichtbare Zeilen (aufgeklappte Teile des Baums) */
  const zeilen = $derived.by(() => {
    const aus: { k: Knoten; tiefe: number }[] = [];
    const gehen = (liste: Knoten[], tiefe: number) => {
      for (const k of liste) {
        aus.push({ k, tiefe });
        if (offen.has(k.stufe.schluessel) && k.kinder.length > 0) gehen(k.kinder, tiefe + 1);
      }
    };
    gehen(baum, 0);
    return aus;
  });
</script>

<aside class="liste" aria-label={T.karte.ortsliste}>
  <div class="kopf">
    <h2>{T.karte.ortsliste}</h2>
    <button type="button" class="schliessen" onclick={onschliessen} aria-label={T.karte.ortslisteSchliessen} title={T.karte.ortslisteSchliessen}>
      <X size={24} aria-hidden={true} />
    </button>
  </div>
  {#if baum.length === 0}
    <p class="leer">{T.karte.leerTitel}</p>
  {:else}
    <ul>
      {#each zeilen as { k, tiefe } (k.weg.map((s) => s.schluessel).join("/"))}
        {@const auf = offen.has(k.stufe.schluessel)}
        <li style:padding-left="{tiefe * 22}px">
          {#if k.kinder.length > 0}
            <button
              type="button"
              class="klappe"
              aria-expanded={auf}
              aria-label={auf ? T.schlagwoerter.zuklappen(k.stufe.name) : T.schlagwoerter.aufklappen(k.stufe.name)}
              title={auf ? T.schlagwoerter.zuklappen(k.stufe.name) : T.schlagwoerter.aufklappen(k.stufe.name)}
              onclick={() => umklappen(k.stufe.schluessel)}
            >
              {#if auf}<ChevronDown size={22} aria-hidden={true} />{:else}<ChevronRight size={22} aria-hidden={true} />{/if}
            </button>
          {:else}
            <span class="klappe-platz"></span>
          {/if}
          <button type="button" class="name" title={T.karte.hinfliegen(k.stufe.name)} onclick={() => onhin(k.fotos, k.stufe)}>
            <span class="text">{k.stufe.name}</span>
            <span class="zahl">{k.fotos.length.toLocaleString("de-DE")}</span>
          </button>
          <button
            type="button"
            class="fotos"
            aria-label={T.karte.fotosVon(k.stufe.name, k.fotos.length)}
            title={T.karte.fotosVon(k.stufe.name, k.fotos.length)}
            onclick={() => zustand.ortZeigen(k.weg)}
          >
            <Images size={20} aria-hidden={true} /><span>{T.karte.fotosKnopf}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</aside>

<style>
  .liste {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--hg);
    border-right: 2px solid var(--linie);
  }
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 8px 8px 16px;
    border-bottom: 2px solid var(--linie);
  }
  h2 {
    margin: 0;
    font-size: var(--schrift-gross);
  }
  .schliessen {
    width: 44px;
    height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 2px solid transparent;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }
  .schliessen:hover {
    border-color: var(--linie);
    background: var(--hg-flaeche);
  }
  .leer {
    padding: 16px;
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 8px 8px 16px;
    overflow-y: auto;
    flex: 1;
  }
  li {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-bottom: 4px;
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
    border: 2px solid transparent;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
  }
  .klappe:hover {
    background: var(--hg-flaeche);
    border-color: var(--linie);
  }
  .name {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 4px 10px;
    border: 2px solid transparent;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .name:hover {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .text {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .zahl {
    color: var(--text-leise);
    font-size: var(--schrift-klein);
  }
  .fotos {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 10px;
    border: 2px solid var(--linie);
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: var(--schrift-klein);
    cursor: pointer;
  }
  .fotos:hover {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .fotos :global(svg) {
    color: var(--akzent);
  }
</style>
