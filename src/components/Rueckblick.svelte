<script lang="ts">
  // Oben in „Alle Fotos“: Fotos, die heute vor einem oder mehreren Jahren aufgenommen wurden.
  // Ein Klick zeigt die Fotos des Tages, „Diashow“ spielt sie ab; „Heute ausblenden“ blendet das Band bis morgen aus.
  import CalendarHeart from "@lucide/svelte/icons/calendar-heart";
  import Play from "@lucide/svelte/icons/play";
  import EyeOff from "@lucide/svelte/icons/eye-off";
  import ImageIcon from "@lucide/svelte/icons/image";
  import { vorschauAdresse } from "../lib/api";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const E = T.erinnerungen;
  const jahrJetzt = new Date().getFullYear();
  /** Höchstens so viele Jahre zeigen (die jüngsten) */
  const tage = $derived(zustand.rueckblick.slice(0, 4));
</script>

<section class="rueckblick" aria-label={E.titel}>
  <div class="kopf">
    <h2>
      <CalendarHeart size={28} aria-hidden={true} />
      <span>{tage.length === 1 ? E.vorJahren(jahrJetzt - tage[0].jahr) : E.titel}</span>
    </h2>
    <button type="button" class="knopf leise" onclick={() => zustand.rueckblickAusblenden()}>
      <EyeOff size={22} aria-hidden={true} /><span>{E.ausblenden}</span>
    </button>
  </div>
  <ul class="jahre">
    {#each tage as t (t.jahr)}
      {@const vor = jahrJetzt - t.jahr}
      <li class="jahr">
        <button
          type="button"
          class="bilder"
          aria-label={E.tagBeschriftung(vor, t.jahr, t.anzahl)}
          onclick={() => zustand.zeigen({ art: "kalender_tag", tag: t.tag })}
        >
          <span class="beschriftung">{vor === 1 ? "1 Jahr" : `${vor} Jahre`} · {t.jahr}</span>
          <span class="reihe">
            {#each t.fotos.slice(0, 4) as f (f.id)}
              {#if f.v === 1}
                <img src={vorschauAdresse(f.id)} alt="" draggable="false" loading="lazy" />
              {:else}
                <span class="platz"><ImageIcon size={28} aria-hidden={true} /></span>
              {/if}
            {/each}
            {#if t.anzahl > 4}<span class="mehr">{E.mehr(t.anzahl - 4)}</span>{/if}
          </span>
        </button>
        <button type="button" class="knopf" title={E.alleAnsehenHinweis} onclick={() => zustand.diashowMit(t.alle)}>
          <Play size={22} aria-hidden={true} /><span>{E.alleAnsehen}</span>
        </button>
      </li>
    {/each}
  </ul>
</section>

<style>
  .rueckblick {
    padding: 12px 0 16px;
    margin-bottom: 8px;
    border-bottom: 2px solid var(--linie);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 16px;
    margin-bottom: 10px;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    font-size: var(--schrift-gross);
  }
  h2 :global(svg) {
    color: var(--akzent);
  }
  .jahre {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }
  .jahr {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-start;
  }
  .bilder {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg-flaeche);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .bilder:hover {
    border-color: var(--akzent);
    background: var(--hg-flaeche-stark);
  }
  .beschriftung {
    font-weight: 700;
  }
  .reihe {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .reihe img,
  .platz {
    width: 88px;
    height: 88px;
    object-fit: cover;
    border-radius: 6px;
    background: var(--hg);
  }
  .platz {
    display: grid;
    place-items: center;
    color: var(--text-leise);
  }
  .mehr {
    min-width: 56px;
    text-align: center;
    font-weight: 700;
    color: var(--text-leise);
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
    background: var(--hg-flaeche);
  }
  .knopf.leise {
    font-weight: 400;
  }
</style>
