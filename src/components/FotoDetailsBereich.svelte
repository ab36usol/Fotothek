<script lang="ts">
  // Seitenbereich „Details zum Foto“: alle Kameradaten verständlich, Histogramm, Experten-Liste.
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import { api, type Feld, type FotoDetails, type Histogramm } from "../lib/api";
  import { datumLang, datumMittel } from "../lib/datum";
  import * as K from "../lib/kamera";
  import { T } from "../lib/texte";
  import HistogrammBild from "./HistogrammBild.svelte";

  let { details }: { details: FotoDetails } = $props();

  const Z = T.details.zeilen;
  const A = T.details.abschnitte;

  let histogramm = $state<Histogramm | null>(null);
  let alleOffen = $state(false);
  let alleFelder = $state<Feld[] | null>(null);

  // Histogramm und Experten-Liste je Foto neu laden
  $effect(() => {
    const id = details.id;
    histogramm = null;
    alleFelder = null;
    api.histogramm(id).then((h) => {
      if (details.id === id) histogramm = h;
    }).catch(() => {});
  });

  $effect(() => {
    const id = details.id;
    if (alleOffen && alleFelder === null) {
      api.alleKameradaten(id).then((f) => {
        if (details.id === id) alleFelder = f;
      }).catch(() => (alleFelder = []));
    }
  });

  type Zeile = [string, string | null | undefined];
  const k = $derived(details.kamera);

  const abschnitte = $derived.by(() => {
    const out: { titel: string; zeilen: Zeile[] }[] = [];
    const add = (titel: string, zeilen: Zeile[]) => {
      const gefuellt = zeilen.filter(([, w]) => w != null && w !== "");
      if (gefuellt.length) out.push({ titel, zeilen: gefuellt });
    };
    add(A.aufnahme, [
      [Z.datum, datumLang(details.zeit) + (details.zeit_aus_aufnahme ? "" : ` (${T.grossansicht.datumAusDatei})`)],
      [Z.zeitzone, k?.zeitzone],
    ]);
    if (k) {
      add(A.kamera, [
        [Z.modell, K.kameraName(k)],
        [Z.seriennummer, k.seriennummer],
      ]);
      add(A.objektiv, [
        [Z.modell, k.objektiv],
        [Z.hersteller, k.objektiv_hersteller],
        [Z.seriennummer, k.objektiv_seriennummer],
      ]);
      add(A.belichtung, [
        [Z.blende, k.blende != null ? K.blende(k.blende) : null],
        [Z.zeit, k.belichtungszeit != null ? K.belichtungszeit(k.belichtungszeit) : null],
        [Z.iso, k.iso != null ? K.iso(k.iso) : null],
        [Z.brennweite, K.brennweite(k)],
        [Z.korrektur, k.belichtungskorrektur != null ? K.korrektur(k.belichtungskorrektur) : null],
        [Z.programm, k.belichtungsprogramm != null ? K.programm(k.belichtungsprogramm) : null],
        [Z.messung, k.messmethode != null ? K.messmethode(k.messmethode) : null],
        [Z.blitz, k.blitz != null ? K.blitz(k.blitz) : null],
        [Z.weissabgleich, k.weissabgleich != null ? K.weissabgleich(k.weissabgleich) : null],
        [Z.farbraum, k.farbraum != null ? K.farbraum(k.farbraum) : null],
      ]);
      add(A.bewertung, [
        [Z.sterne, k.bewertung != null ? K.sterne(k.bewertung) : null],
        [Z.farbmarkierung, k.farbmarkierung],
        [Z.titel, k.titel],
        [Z.beschreibung, k.beschreibung],
        [Z.stichwoerter, k.stichwoerter.length ? k.stichwoerter.join(", ") : null],
      ]);
      add(A.urheber, [
        [Z.fotograf, k.fotograf],
        [Z.copyright, k.copyright],
        [Z.software, k.software],
      ]);
      add(A.ort, [
        [Z.ort, details.ort ? K.ortName(details.ort) : null],
        [Z.koordinaten, K.ort(k)],
      ]);
    }
    add(A.datei, [
      [Z.name, details.original_name],
      [Z.format, details.endung.toUpperCase()],
      [Z.groesse, K.dateigroesse(details.groesse)],
      [Z.pixel, K.pixel(details.breite, details.hoehe)],
      [Z.geaendert, k?.datei_geaendert ? datumMittel(k.datei_geaendert) : null],
      [Z.hinzugefuegt, datumMittel(details.hinzugefuegt_am)],
    ]);
    return out;
  });

  const gruppiert = $derived.by(() => {
    const g = new Map<string, Feld[]>();
    for (const f of alleFelder ?? []) {
      if (!g.has(f.gruppe)) g.set(f.gruppe, []);
      g.get(f.gruppe)!.push(f);
    }
    return [...g.entries()];
  });

  const kameraAbschnitteVorhanden = $derived(abschnitte.length > 2);
</script>

<aside class="details" aria-label={T.details.titel}>
  <h2>{T.details.titel}</h2>

  {#if !k || !kameraAbschnitteVorhanden}
    <p class="hinweis">{T.details.keineKameradaten}</p>
  {/if}

  {#each abschnitte as a, i (a.titel)}
    <section>
      <h3>{a.titel}</h3>
      <dl>
        {#each a.zeilen as [name, wert]}
          <dt>{name}</dt>
          <dd>{wert}</dd>
        {/each}
      </dl>
    </section>
    {#if i === 0}
      <section>
        <h3>{A.histogramm}</h3>
        {#if histogramm}
          <HistogrammBild daten={histogramm} />
        {:else}
          <p class="hinweis">{T.details.histogrammLaedt}</p>
        {/if}
      </section>
    {/if}
  {/each}

  <section>
    <button type="button" class="aufklappen" aria-expanded={alleOffen} onclick={() => (alleOffen = !alleOffen)}>
      {#if alleOffen}
        <ChevronUp size={24} aria-hidden={true} /><span>{T.knoepfe.wenigerKameradaten}</span>
      {:else}
        <ChevronDown size={24} aria-hidden={true} /><span>{T.knoepfe.alleKameradaten}</span>
      {/if}
    </button>
    {#if alleOffen && alleFelder}
      {#if alleFelder.length === 0}
        <p class="hinweis">{T.details.keineKameradaten}</p>
      {/if}
      {#each gruppiert as [gruppe, felder] (gruppe)}
        <h3>{T.details.gruppen[gruppe] ?? gruppe}</h3>
        <dl class="alle">
          {#each felder as f}
            <dt title={f.name}>{T.feldnamen[f.name] ?? f.name}</dt>
            <dd>{K.feldWert(f)}</dd>
          {/each}
        </dl>
      {/each}
    {/if}
  </section>
</aside>

<style>
  .details {
    width: min(420px, 40vw);
    flex: none;
    overflow-y: auto;
    padding: 16px 20px 32px;
    background: #121212;
    border-left: 1px solid #333;
    color: #f3f4f6;
  }
  h2 {
    margin: 0 0 8px;
    font-size: var(--schrift-gross);
  }
  h3 {
    margin: 20px 0 6px;
    font-size: var(--schrift);
    color: #9ec1ff;
  }
  dl {
    display: grid;
    /* gleiche Spaltenbreite in allen Abschnitten, damit die Werte untereinander stehen */
    grid-template-columns: minmax(9.5em, max-content) 1fr;
    gap: 4px 14px;
    margin: 0;
  }
  dt {
    color: #c9ced6;
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .alle {
    font-size: var(--schrift-klein);
  }
  .hinweis {
    color: #c9ced6;
    margin: 8px 0;
  }
  .aufklappen {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-top: 20px;
    min-height: var(--knopf-hoehe);
    padding: 0 16px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: #1f1f1f;
    color: #fff;
    font-weight: 700;
    cursor: pointer;
  }
  .aufklappen:hover {
    background: #2d2d2d;
  }
</style>
