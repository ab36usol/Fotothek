<script lang="ts">
  // Speicherplatz: wie viel Platz die Fotothek braucht, wofür, nach Ordnern, und wie viel Platz die
  // Fotothek-Daten (Alben, Schlagwörter, Kameradaten …) belegen. Dazu der freie Platz auf der Festplatte.
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import HardDrive from "@lucide/svelte/icons/hard-drive";
  import Link2 from "@lucide/svelte/icons/link-2";
  import Smartphone from "@lucide/svelte/icons/smartphone";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import Trash from "@lucide/svelte/icons/trash";
  import Hourglass from "@lucide/svelte/icons/hourglass";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import ChevronUp from "@lucide/svelte/icons/chevron-up";
  import Knopf from "./Knopf.svelte";
  import Wahlen from "./Wahlen.svelte";
  import Kuchen, { type Stueck } from "./Kuchen.svelte";
  import { api, type Speicherplatz, type SpeicherTeil } from "../lib/api";
  import { dateigroesse } from "../lib/kamera";
  import { ordnerName } from "../lib/handy";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  const S = T.speicher;
  /** So viele Ordner bzw. Jahre bekommen eine eigene Farbe, der Rest wird grau zusammengefasst */
  const EINZELN = 6;
  const GRUPPEN = ["jahr", "herkunft"] as const;

  let daten = $state<Speicherplatz | null>(null);
  let laedt = $state(false);
  let fehler = $state(false);
  let gruppe = $state<"jahr" | "herkunft">(localStorage.getItem("fotothek.speicherGruppe") === "herkunft" ? "herkunft" : "jahr");
  let alleOffen = $state(false);

  async function laden() {
    laedt = true;
    fehler = false;
    try {
      daten = await api.speicherplatz();
    } catch (e) {
      console.error(e);
      fehler = true;
    } finally {
      laedt = false;
    }
  }

  $effect(() => {
    laden();
  });

  function gruppeSetzen(g: "jahr" | "herkunft") {
    gruppe = g;
    alleOffen = false;
    localStorage.setItem("fotothek.speicherGruppe", g);
  }

  /** Wofür: feste Farbe je Bereich (die Farbe gehört zum Bereich, nicht zur Größe) */
  const wofuer = $derived.by((): Stueck[] => {
    if (!daten) return [];
    const d = daten;
    const teile: [string, number, number, string | undefined][] = [
      ["fotos", d.fotos.bytes, 1, d.fotos.anzahl > 0 ? S.anzahl(d.fotos.anzahl) : undefined],
      ["videos", d.videos.bytes, 2, undefined],
      ["papierkorb", d.papierkorb.bytes, 3, S.bereichInfo.papierkorb],
      ["vorschau", d.vorschau, 4, S.bereichInfo.vorschau],
      ["karten", d.karten, 5, S.bereichInfo.karten],
      ["daten", d.daten, 6, S.bereichInfo.daten],
      ["sonstiges", d.sonstiges, 0, S.bereichInfo.sonstiges],
    ];
    return teile
      .filter(([, b]) => b > 0)
      .map(([k, b, f, info]) => ({ schluessel: k, name: S.bereiche[k], bytes: b, farbe: f, info }));
  });

  const gruppen = $derived<SpeicherTeil[]>(daten ? (gruppe === "jahr" ? daten.nach_jahr : daten.nach_herkunft) : []);

  /** Die größten Ordner einzeln, der Rest grau */
  const ordnerStuecke = $derived.by((): Stueck[] => {
    const sortiert = [...gruppen].sort((a, b) => b.bytes - a.bytes);
    const einzeln = sortiert.length <= EINZELN + 1 ? sortiert : sortiert.slice(0, EINZELN);
    const rest = sortiert.slice(einzeln.length);
    const v: Stueck[] = einzeln.map((g, i) => ({
      schluessel: g.pfad ?? g.name,
      name: gruppenName(g),
      bytes: g.bytes,
      farbe: i < EINZELN ? i + 1 : 0,
      info: S.anzahl(g.anzahl),
      titel: g.pfad,
    }));
    if (rest.length > 0) {
      v.push({
        schluessel: "__rest",
        name: S.weitere(rest.length, gruppe === "jahr"),
        bytes: rest.reduce((s, g) => s + g.bytes, 0),
        farbe: 0,
        info: S.anzahl(rest.reduce((s, g) => s + g.anzahl, 0)),
      });
    }
    return v;
  });

  /** Auf dem Handy heißen Ordner wie in der Ordnerwahl („Camera“ → „Kamera“) */
  function gruppenName(g: SpeicherTeil): string {
    return zustand.handy && g.pfad ? ordnerName(g.pfad) : g.name;
  }

  const ordnerSumme = $derived(gruppen.reduce((s, g) => s + g.bytes, 0));
  const datenMax = $derived(Math.max(1, ...(daten?.daten_teile.map((t) => t.bytes) ?? [1])));
  const belegtAnteil = $derived(daten?.laufwerk ? 1 - daten.laufwerk.frei / Math.max(1, daten.laufwerk.gesamt) : 0);
  const knapp = $derived(daten?.laufwerk ? daten.laufwerk.frei / Math.max(1, daten.laufwerk.gesamt) < 0.1 : false);
</script>

<div class="rollen speicher-seite">
  <div class="seite">
    <div class="oben">
      <Knopf symbol={RefreshCw} text={S.neuBerechnen} onclick={laden} deaktiviert={laedt} />
    </div>

    {#if fehler}
      <p class="hinweis warnung" role="alert"><TriangleAlert size={26} aria-hidden={true} /><span>{S.fehler}</span></p>
    {/if}

    {#if !daten}
      {#if laedt}
        <p class="laedt" role="status"><Hourglass size={26} aria-hidden={true} /><span>{S.berechnen}</span></p>
      {/if}
    {:else}
      {@const d = daten}
      <section class="kopf" aria-busy={laedt}>
        <p class="leise">{zustand.handy ? S.belegtHandy : S.belegt}</p>
        <p class="gross">{dateigroesse(d.gesamt)}</p>
        {#if !zustand.handy || d.fotos.anzahl + d.videos.anzahl > 0}
          <p>{S.inhalt(d.fotos.anzahl, d.videos.anzahl)}</p>
        {/if}
        {#if d.handy_fotos.anzahl + d.handy_videos.anzahl > 0}
          <p class="zeile">
            <Smartphone size={26} aria-hidden={true} />
            <span>{S.handyFotos(S.inhalt(d.handy_fotos.anzahl, d.handy_videos.anzahl), dateigroesse(d.handy_fotos.bytes + d.handy_videos.bytes), d.handy_fotos.anzahl + d.handy_videos.anzahl === 1)}</span>
          </p>
        {/if}
        {#if d.geteilt > 0}
          <p class="zeile"><Link2 size={26} aria-hidden={true} /><span>{S.geteilt(dateigroesse(d.geteilt))}</span></p>
        {/if}
        {#if d.laufwerk}
          {@const l = d.laufwerk}
          <div class="laufwerk">
            <p class="zeile">
              {#if zustand.handy}<Smartphone size={26} aria-hidden={true} />{:else}<HardDrive size={26} aria-hidden={true} />{/if}
              <span><strong>{zustand.handy ? S.laufwerkHandy : S.laufwerk(l.name)}</strong> – {S.frei(dateigroesse(l.frei), dateigroesse(l.gesamt))}</span>
            </p>
            <div
              class="meter"
              class:knapp
              role="meter"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={Math.round(belegtAnteil * 100)}
              aria-label={(zustand.handy ? S.laufwerkBeschriftungHandy : S.laufwerkBeschriftung)(dateigroesse(l.frei), dateigroesse(l.gesamt))}
            >
              <div class="fuellung" style:width="{Math.max(1, belegtAnteil * 100)}%"></div>
            </div>
            {#if knapp}
              <p class="hinweis warnung"><TriangleAlert size={26} aria-hidden={true} /><span>{zustand.handy ? S.knappHandy : S.knapp}</span></p>
            {/if}
          </div>
        {/if}
      </section>

      <section>
        <h2>{S.wofuerTitel}</h2>
        <Kuchen titel={S.wofuerTitel} stuecke={wofuer} mitte={dateigroesse(d.gesamt)} />
        {#if d.papierkorb.anzahl > 0}
          <div class="aktion">
            <Knopf symbol={Trash} text={S.zumPapierkorb} onclick={() => zustand.zeigen({ art: "papierkorb" })} />
          </div>
        {/if}
      </section>

      <section>
        <h2>{S.ordnerTitel}</h2>
        <div class="wahl-platz">
          <Wahlen beschriftung={S.ordnerWahl} werte={GRUPPEN} gewaehlt={gruppe} waehlen={gruppeSetzen} breite={200}>
            {#snippet inhalt(g)}
              <span class="fett">{g === "jahr" ? S.nachJahr : S.nachHerkunft}</span>
            {/snippet}
          </Wahlen>
        </div>
        <p class="leise">
          {#if zustand.handy}{gruppe === "jahr" ? S.nachJahrInfoHandy : S.nachHerkunftInfoHandy}{:else}{gruppe === "jahr" ? S.nachJahrInfo : S.nachHerkunftInfo}{/if}
        </p>
        {#if gruppen.length === 0}
          <p>{S.keineFotos}</p>
        {:else}
          <Kuchen titel={S.ordnerTitel} stuecke={ordnerStuecke} mitte={dateigroesse(ordnerSumme)} />
          {#if gruppen.length > ordnerStuecke.length}
            <div class="aktion">
              <Knopf
                symbol={alleOffen ? ChevronUp : ChevronDown}
                text={alleOffen ? S.wenigerZeigen : S.alleZeigen(gruppen.length)}
                onclick={() => (alleOffen = !alleOffen)}
              />
            </div>
            {#if alleOffen}
              <table class="alle">
                <tbody>
                  {#each gruppen as g (g.pfad ?? g.name)}
                    <tr>
                      <th scope="row">
                        {gruppenName(g)}
                        {#if g.pfad && !zustand.handy}<small>{g.pfad}</small>{/if}
                      </th>
                      <td>{S.anzahl(g.anzahl)}</td>
                      <td class="zahl">{dateigroesse(g.bytes)}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            {/if}
          {/if}
        {/if}
      </section>

      <section>
        <h2>{S.datenTitel}: {dateigroesse(d.daten)}</h2>
        <p class="leise">{S.datenInfo}</p>
        <ul class="balken">
          {#each d.daten_teile as t (t.name)}
            <li>
              <span class="name">{S.datenTeile[t.name] ?? t.name}</span>
              <span class="spur" aria-hidden="true"><span class="balken-fuellung" style:width="{Math.max(0.5, (t.bytes / datenMax) * 100)}%"></span></span>
              <span class="zahl">{dateigroesse(t.bytes)}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  </div>
</div>

<style>
  /* Farben der Diagramme (geprüft auf Farbsehschwäche und Kontrast), hell und dunkel */
  .speicher-seite {
    --reihe-1: #257de0;
    --reihe-2: #f47230;
    --reihe-3: #00b894;
    --reihe-4: #f2a600;
    --reihe-5: #ee7fac;
    --reihe-6: #008a17;
    --reihe-rest: #767676;
  }
  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-thema="hell"])) .speicher-seite {
      --reihe-1: #338ced;
      --reihe-2: #e76624;
      --reihe-3: #00a888;
      --reihe-4: #d28e05;
      --reihe-5: #e24d8b;
      --reihe-6: #0aac23;
      --reihe-rest: #8a9099;
    }
  }
  :global(:root[data-thema="dunkel"]) .speicher-seite {
    --reihe-1: #338ced;
    --reihe-2: #e76624;
    --reihe-3: #00a888;
    --reihe-4: #d28e05;
    --reihe-5: #e24d8b;
    --reihe-6: #0aac23;
    --reihe-rest: #8a9099;
  }
  .rollen {
    height: 100%;
    overflow-y: auto;
    padding: 8px var(--rand) 48px;
  }
  .seite {
    max-width: 960px;
  }
  .oben {
    display: flex;
    justify-content: flex-end;
    padding-top: 8px;
  }
  section {
    padding: 20px 0 28px;
    border-bottom: 2px solid var(--linie);
  }
  h2 {
    margin: 0 0 12px;
    font-size: var(--schrift-gross);
  }
  p {
    margin: 0 0 10px;
  }
  .leise {
    color: var(--text-leise);
  }
  .gross {
    font-size: 56px;
    font-weight: 700;
    line-height: 1.1;
    margin-bottom: 6px;
  }
  .zeile,
  .laedt,
  .hinweis {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }
  .zeile :global(svg),
  .laedt :global(svg),
  .hinweis :global(svg) {
    flex: none;
  }
  .hinweis.warnung {
    padding: 12px 16px;
    border-radius: var(--rundung);
    border: 2px solid #b45309;
    background: var(--hg-flaeche);
  }
  .laufwerk {
    margin-top: 16px;
    max-width: 640px;
  }
  .meter {
    height: 16px;
    border-radius: 999px;
    background: var(--akzent-hell);
    overflow: hidden;
    margin: 4px 0 12px;
  }
  .fuellung {
    height: 100%;
    border-radius: 999px;
    background: var(--akzent);
  }
  .meter.knapp .fuellung {
    background: #b45309;
  }
  .aktion {
    margin-top: 16px;
  }
  .wahl-platz {
    max-width: 640px;
    margin-bottom: 12px;
  }
  .fett {
    font-weight: 700;
  }
  .alle {
    width: 100%;
    border-collapse: collapse;
    margin-top: 12px;
  }
  .alle th,
  .alle td {
    text-align: left;
    padding: 8px 10px;
    border-bottom: 1px solid var(--linie);
    vertical-align: top;
  }
  .alle th {
    font-weight: 400;
    overflow-wrap: anywhere;
  }
  .alle small {
    display: block;
    color: var(--text-leise);
    font-size: 16px;
  }
  .alle td {
    white-space: nowrap;
  }
  .zahl {
    text-align: right;
    font-variant-numeric: tabular-nums;
    font-weight: 700;
    white-space: nowrap;
  }
  .balken {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .balken li {
    display: grid;
    grid-template-columns: minmax(200px, 22em) 1fr 6em;
    align-items: center;
    gap: 16px;
  }
  .spur {
    height: 14px;
  }
  .balken-fuellung {
    display: block;
    height: 100%;
    border-radius: 0 4px 4px 0;
    background: var(--reihe-1);
  }
  @media (max-width: 760px) {
    .balken li {
      grid-template-columns: 1fr 6em;
    }
    .spur {
      grid-column: 1 / -1;
      grid-row: 2;
    }
  }
</style>
