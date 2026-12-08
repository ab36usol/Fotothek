<script lang="ts">
  // Seitenbereich „Details zum Foto“: alle Kameradaten verständlich, Histogramm, Experten-Liste.
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import CalendarClock from "@lucide/svelte/icons/calendar-clock";
  import MapPinPlus from "@lucide/svelte/icons/map-pin-plus";
  import MapPinX from "@lucide/svelte/icons/map-pin-x";
  import Bookmark from "@lucide/svelte/icons/bookmark";
  import ClipboardPaste from "@lucide/svelte/icons/clipboard-paste";
  import Check from "@lucide/svelte/icons/check";
  import X from "@lucide/svelte/icons/x";
  import { zustand } from "../lib/zustand.svelte";
  import { api, type Feld, type FotoDetails, type Histogramm } from "../lib/api";
  import { datumLang, datumMittel, dauerText } from "../lib/datum";
  import * as K from "../lib/kamera";
  import { T } from "../lib/texte";
  import HistogrammBild from "./HistogrammBild.svelte";

  let { details }: { details: FotoDetails } = $props();

  const Z = T.details.zeilen;
  const A = T.details.abschnitte;

  // Eigene Beschreibung: Feld folgt dem gespeicherten Stand, bis man tippt
  let beschreibung = $state("");
  let speichertGerade = $state(false);
  // Nur bei anderem Foto oder anderem gespeichertem Text neu füllen (nicht, wenn z. B. ein Herz gesetzt wird)
  const gespeichertId = $derived(details.id);
  const gespeichertText = $derived(details.beschreibung ?? "");
  $effect(() => {
    void gespeichertId;
    beschreibung = gespeichertText;
  });
  const beschreibungGeaendert = $derived(beschreibung.trim() !== (details.beschreibung ?? "").trim());

  async function beschreibungSpeichern() {
    if (!beschreibungGeaendert || speichertGerade) return;
    speichertGerade = true;
    await zustand.beschreibungSetzen(details.id, beschreibung);
    speichertGerade = false;
  }

  function beschreibungTaste(e: KeyboardEvent) {
    // Tasten der Großansicht (Pfeile, Entf, H …) gelten hier nicht
    e.stopPropagation();
    if (e.key === "Escape") {
      beschreibung = details.beschreibung ?? "";
      (e.currentTarget as HTMLElement).blur();
    } else if (e.key === "Enter" && e.ctrlKey) {
      e.preventDefault();
      beschreibungSpeichern();
    }
  }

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
      [
        Z.datum,
        datumLang(details.zeit) +
          (details.zeit_vorher ? ` (${T.vonHand.vonHandGeaendert})` : details.zeit_aus_aufnahme ? "" : ` (${T.grossansicht.datumAusDatei})`),
      ],
      [T.vonHand.ursprung, details.zeit_vorher ? datumLang(details.zeit_vorher) : null],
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
    }
    // Ort immer zeigen – auch ohne Kameradaten, damit man ihn festlegen kann
    const lage = details.lage;
    add(A.ort, [
      [
        Z.ort,
        lage
          ? (details.ort ? K.ortName(details.ort) : null) ?? T.vonHand.ohneNamen
          : T.vonHand.keinOrt,
      ],
      [Z.koordinaten, lage ? (k && !details.ort_von_hand ? K.ort(k) : K.koordinaten(lage[0], lage[1])) : null],
      [Z.herkunft, details.ort_von_hand ? T.vonHand.ortVonHand : null],
    ]);
    add(A.datei, [
      [Z.name, details.original_name],
      [Z.format, details.endung.toUpperCase()],
      [Z.groesse, K.dateigroesse(details.groesse)],
      [Z.pixel, K.pixel(details.breite, details.hoehe)],
      [Z.laenge, details.dauer !== undefined ? dauerText(details.dauer) : null],
      [Z.bearbeitet, details.bearbeitet ? T.details.bearbeitetJa : null],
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

  // Aufnahme, Ort und Datei gibt es immer – erst weitere Abschnitte kommen aus den Kameradaten
  const kameraAbschnitteVorhanden = $derived(abschnitte.length > 3);

  const gemerkt = $derived(zustand.gemerkterOrt);
  const gemerktIstHier = $derived(
    gemerkt !== null && details.lage !== null && Math.abs(gemerkt.b - details.lage[0]) < 1e-7 && Math.abs(gemerkt.l - details.lage[1]) < 1e-7,
  );

  function ortMerken() {
    const lage = details.lage;
    if (!lage) return;
    zustand.ortMerken(lage[0], lage[1], (details.ort ? K.ortName(details.ort) : null) ?? K.koordinaten(lage[0], lage[1]));
  }
</script>

<aside class="details" aria-label={T.details.titel}>
  <h2>{T.details.titel}</h2>

  <section>
    <h3><label for="beschreibung-{details.id}">{T.beschreibung.titel}</label></h3>
    <textarea
      id="beschreibung-{details.id}"
      bind:value={beschreibung}
      rows="3"
      maxlength="2000"
      placeholder={T.beschreibung.platzhalter}
      onkeydown={beschreibungTaste}
    ></textarea>
    {#if beschreibungGeaendert}
      <div class="aktionen">
        <button type="button" class="aktion" onclick={beschreibungSpeichern} disabled={speichertGerade}>
          <Check size={24} aria-hidden={true} /><span>{T.beschreibung.speichern}</span>
        </button>
        <button type="button" class="aktion" onclick={() => (beschreibung = details.beschreibung ?? "")}>
          <X size={24} aria-hidden={true} /><span>{T.beschreibung.verwerfen}</span>
        </button>
      </div>
    {:else}
      <p class="hinweis klein">{T.beschreibung.hinweis}</p>
    {/if}
  </section>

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
      {#if a.titel === A.aufnahme}
        <div class="aktionen">
          <button type="button" class="aktion" onclick={() => (zustand.datumDialog = [details.id])}>
            <CalendarClock size={24} aria-hidden={true} /><span>{T.vonHand.datumAendern}</span>
          </button>
        </div>
      {:else if a.titel === A.ort}
        <div class="aktionen">
          <button type="button" class="aktion" onclick={() => (zustand.ortDialog = [details.id])}>
            <MapPinPlus size={24} aria-hidden={true} /><span>{details.lage ? T.vonHand.ortAendern : T.vonHand.ortFestlegen}</span>
          </button>
          {#if gemerkt && !gemerktIstHier}
            <button type="button" class="aktion" onclick={() => gemerkt && zustand.ortSetzen([details.id], gemerkt.b, gemerkt.l, gemerkt.name)}>
              <ClipboardPaste size={24} aria-hidden={true} /><span>{T.vonHand.ortEinfuegen(gemerkt.name)}</span>
            </button>
          {/if}
          {#if details.lage && !gemerktIstHier}
            <button type="button" class="aktion" onclick={ortMerken}>
              <Bookmark size={24} aria-hidden={true} /><span>{T.vonHand.ortMerken}</span>
            </button>
          {/if}
          {#if details.ort_von_hand}
            <button type="button" class="aktion" onclick={() => zustand.ortEntfernen([details.id])}>
              <MapPinX size={24} aria-hidden={true} /><span>{T.vonHand.ortEntfernen}</span>
            </button>
          {/if}
        </div>
      {/if}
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
  /* Handy hochkant: unter dem Foto statt daneben */
  @media (max-width: 700px) {
    .details {
      width: auto;
      max-height: 55%;
      border-left: none;
      border-top: 1px solid #333;
      padding: 12px 12px 24px;
    }
    dl {
      grid-template-columns: minmax(7em, max-content) 1fr;
    }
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
  textarea {
    width: 100%;
    box-sizing: border-box;
    min-height: 88px;
    padding: 10px 12px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: #1f1f1f;
    color: #fff;
    font: inherit;
    resize: vertical;
  }
  textarea::placeholder {
    color: #b4b9c2;
  }
  textarea:focus-visible {
    outline: 3px solid #8ab4f8;
    outline-offset: 2px;
  }
  .klein {
    font-size: var(--schrift-klein);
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
  .aktionen {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 10px;
  }
  .aktion {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 4px 14px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: #1f1f1f;
    color: #fff;
    font-weight: 700;
    text-align: left;
    cursor: pointer;
    touch-action: manipulation;
  }
  .aktion:hover {
    background: #2d2d2d;
  }
</style>
