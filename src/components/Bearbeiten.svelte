<script lang="ts">
  // Foto bearbeiten ohne Originalverlust: Drehen, Zuschneiden, Helligkeit, Kontrast, Farbstärke, Wärme.
  // Die Vorschau hier zeigt mit derselben Farbmatrix wie der Programmkern genau das spätere Ergebnis.
  // Gespeichert werden nur die Angaben; „Original wiederherstellen“ geht jederzeit.
  import X from "@lucide/svelte/icons/x";
  import Check from "@lucide/svelte/icons/check";
  import History from "@lucide/svelte/icons/history";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import RotateCw from "@lucide/svelte/icons/rotate-cw";
  import Crop from "@lucide/svelte/icons/crop";
  import Eye from "@lucide/svelte/icons/eye";
  import Maximize from "@lucide/svelte/icons/maximize";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import Sun from "@lucide/svelte/icons/sun";
  import Contrast from "@lucide/svelte/icons/contrast";
  import Palette from "@lucide/svelte/icons/palette";
  import Thermometer from "@lucide/svelte/icons/thermometer";
  import WandSparkles from "@lucide/svelte/icons/wand-sparkles";
  import Ruler from "@lucide/svelte/icons/ruler";
  import { onMount } from "svelte";
  import { api, unbearbeitetAdresse } from "../lib/api";
  import { ORIGINAL, gleich, kopie, linksDrehen, rechtsDrehen, svgMatrix, vergroesserung, type Bearbeitung } from "../lib/bearbeitung";
  import { zustand } from "../lib/zustand.svelte";
  import { aussehen } from "../lib/aussehen.svelte";
  import { bildschirm } from "../lib/bildschirm.svelte";
  import { T } from "../lib/texte";

  let { id, endung }: { id: number; endung: string } = $props();

  const B = T.bearbeiten;
  const filterId = `bearbeiten-farbe-${Math.random().toString(36).slice(2)}`;

  /** Gespeicherter Stand (null = Original) und Arbeitskopie */
  let gespeichert = $state<Bearbeitung | null>(null);
  let b = $state<Bearbeitung>(kopie(ORIGINAL));
  let geladen = $state(false);
  let fehler = $state(false);
  let laeuft = $state(false);
  let zuschneiden = $state(false);
  let vergleichen = $state(false);
  /** Gewähltes Seitenverhältnis (Breite / Höhe in Pixeln), null = frei */
  let format = $state<string>("frei");

  /** Größe des Fotos (wie angezeigt, unbearbeitet) */
  let nw = $state(0);
  let nh = $state(0);
  /** Platz für das Foto */
  let bw = $state(0);
  let bh = $state(0);
  let wurzel: HTMLDivElement | undefined = $state();

  onMount(() => {
    api
      .bearbeitung(id)
      .then((g) => {
        gespeichert = g;
        b = kopie(g ?? ORIGINAL);
        geladen = true;
      })
      .catch((e) => {
        console.error(e);
        geladen = true;
      });
    wurzel?.focus();
  });

  const geaendert = $derived(geladen && !gleich(b, gespeichert ?? ORIGINAL));
  const istOriginal = $derived(gleich(b, ORIGINAL));

  // ---- Lage auf dem Bildschirm ----
  const gedrehtQuer = $derived(b.drehung % 180 !== 0);
  const rw = $derived(gedrehtQuer ? nh : nw);
  const rh = $derived(gedrehtQuer ? nw : nh);
  /** Gezeigter Bereich: beim Zuschneiden und Vergleichen das ganze Foto */
  const bereich = $derived<[number, number, number, number]>(zuschneiden || vergleichen ? [0, 0, 1, 1] : b.ausschnitt);
  const drehungGezeigt = $derived(vergleichen ? 0 : b.drehung + b.winkel);
  /** Beim Geraderichten vergrößert, damit keine leeren Ecken zu sehen sind */
  const zoomGezeigt = $derived(vergleichen ? 1 : vergroesserung(b.winkel, rw, rh));
  /** Hilfslinien beim Geraderichten */
  let richten = $state(false);
  const anzeigeW = $derived(vergleichen ? nw : rw);
  const anzeigeH = $derived(vergleichen ? nh : rh);
  const massstab = $derived.by(() => {
    if (!nw || !nh || !bw || !bh) return 0;
    const w = anzeigeW * bereich[2];
    const h = anzeigeH * bereich[3];
    const rand = zuschneiden ? 48 : 24;
    return Math.max(0.01, Math.min((bw - rand) / w, (bh - rand) / h));
  });
  const fensterW = $derived(anzeigeW * bereich[2] * massstab);
  const fensterH = $derived(anzeigeH * bereich[3] * massstab);

  // ---- Drehen ----
  function drehen(rechts: boolean) {
    b = rechts ? rechtsDrehen(b) : linksDrehen(b);
    vergleichen = false;
  }

  // ---- Zuschneiden ----
  const MIN = 0.05;
  const VERHAELTNISSE: Record<string, number | null> = { frei: null, original: -1, quadrat: 1, "4:3": 4 / 3, "3:2": 3 / 2, "16:9": 16 / 9 };

  /** Seitenverhältnis in Pixeln; folgt der Lage des Rahmens (hoch/quer) */
  function verhaeltnis(): number | null {
    const v = VERHAELTNISSE[format];
    if (v === null || v === undefined) return null;
    if (v === -1) return rw / rh;
    const [, , w, h] = b.ausschnitt;
    const hoch = w * rw < h * rh;
    return hoch ? 1 / v : v;
  }

  function formatWaehlen(f: string) {
    format = f;
    const v = verhaeltnis();
    if (v === null) return;
    // Größter Rahmen mit diesem Verhältnis um die Mitte des bisherigen
    const [x, y, w, h] = b.ausschnitt;
    const mx = x + w / 2;
    const my = y + h / 2;
    let nwF = 1;
    let nhF = (rw / v) / rh;
    if (nhF > 1) {
      nhF = 1;
      nwF = (rh * v) / rw;
    }
    const nx = Math.min(Math.max(mx - nwF / 2, 0), 1 - nwF);
    const ny = Math.min(Math.max(my - nhF / 2, 0), 1 - nhF);
    b.ausschnitt = [nx, ny, nwF, nhF];
  }

  function ganzesFoto() {
    b.ausschnitt = [0, 0, 1, 1];
    format = "frei";
  }

  function zuschneidenUmschalten() {
    zuschneiden = !zuschneiden;
    vergleichen = false;
  }

  type Griff = "lo" | "ro" | "lu" | "ru" | "mitte";

  /** Rahmen ändern: Ecke oder ganzer Rahmen um dx, dy (Anteile) */
  function bewegen(griff: Griff, dx: number, dy: number, start: [number, number, number, number]) {
    let [x, y, w, h] = start;
    if (griff === "mitte") {
      x = Math.min(Math.max(x + dx, 0), 1 - w);
      y = Math.min(Math.max(y + dy, 0), 1 - h);
      b.ausschnitt = [x, y, w, h];
      return;
    }
    // Gegenüberliegende Ecke bleibt fest
    let links = x, oben = y, rechts = x + w, unten = y + h;
    if (griff === "lo" || griff === "lu") links = Math.min(Math.max(links + dx, 0), rechts - MIN);
    else rechts = Math.max(Math.min(rechts + dx, 1), links + MIN);
    if (griff === "lo" || griff === "ro") oben = Math.min(Math.max(oben + dy, 0), unten - MIN);
    else unten = Math.max(Math.min(unten + dy, 1), oben + MIN);
    w = rechts - links;
    h = unten - oben;
    const v = verhaeltnis();
    if (v !== null) {
      // Höhe aus der Breite; passt sie nicht, Breite aus der Höhe
      let hNeu = (w * rw) / v / rh;
      let wNeu = w;
      const platzH = griff === "lo" || griff === "ro" ? start[1] + start[3] : 1 - start[1];
      if (hNeu > platzH) {
        hNeu = platzH;
        wNeu = (hNeu * rh * v) / rw;
      }
      w = wNeu;
      h = hNeu;
      if (griff === "lo" || griff === "lu") links = start[0] + start[2] - w;
      if (griff === "lo" || griff === "ro") oben = start[1] + start[3] - h;
    }
    b.ausschnitt = [links, oben, w, h];
  }

  let ziehen: { griff: Griff; x: number; y: number; start: [number, number, number, number] } | null = null;

  function zieheStart(e: PointerEvent, griff: Griff) {
    e.preventDefault();
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    ziehen = { griff, x: e.clientX, y: e.clientY, start: [...b.ausschnitt] as [number, number, number, number] };
  }
  function zieheWeiter(e: PointerEvent) {
    if (!ziehen || !fensterW || !fensterH) return;
    bewegen(ziehen.griff, (e.clientX - ziehen.x) / fensterW, (e.clientY - ziehen.y) / fensterH, ziehen.start);
  }
  function zieheEnde() {
    ziehen = null;
  }

  function griffTaste(e: KeyboardEvent, griff: Griff) {
    const schritt = e.shiftKey ? 0.05 : 0.01;
    const d: Record<string, [number, number]> = { ArrowLeft: [-schritt, 0], ArrowRight: [schritt, 0], ArrowUp: [0, -schritt], ArrowDown: [0, schritt] };
    const v = d[e.key];
    if (!v) return;
    e.preventDefault();
    e.stopPropagation();
    bewegen(griff, v[0], v[1], [...b.ausschnitt] as [number, number, number, number]);
  }

  // ---- Licht und Farbe ----
  const REGLER = [
    { name: "helligkeit", text: B.helligkeit, symbol: Sun },
    { name: "kontrast", text: B.kontrast, symbol: Contrast },
    { name: "farbe", text: B.farbe, symbol: Palette },
    { name: "waerme", text: B.waerme, symbol: Thermometer },
  ] as const;
  const reglerVeraendert = $derived(b.helligkeit !== 0 || b.kontrast !== 0 || b.farbe !== 0 || b.waerme !== 0);
  let verbessertGerade = $state(false);
  async function automatisch() {
    if (verbessertGerade) return;
    verbessertGerade = true;
    try {
      const [h, k, f] = await api.autoVerbessern(id);
      if (h === 0 && k === 0 && f === 0 && !reglerVeraendert) zustand.melden([B.schonGut], "info");
      b.helligkeit = h;
      b.kontrast = k;
      b.farbe = f;
      vergleichen = false;
    } catch (e) {
      console.error(e);
      zustand.melden([B.ladeFehler], "warnung");
    } finally {
      verbessertGerade = false;
    }
  }

  function reglerZurueck() {
    b.helligkeit = 0;
    b.kontrast = 0;
    b.farbe = 0;
    b.waerme = 0;
  }

  // ---- Speichern und Schließen ----
  async function speichern() {
    if (laeuft) return;
    laeuft = true;
    const ok = await zustand.bearbeitungSpeichern(id, istOriginal ? null : kopie(b));
    laeuft = false;
    if (ok) zustand.bearbeiten = null;
  }

  async function original() {
    if (laeuft) return;
    if (gespeichert === null) {
      b = kopie(ORIGINAL);
      return;
    }
    laeuft = true;
    const ok = await zustand.bearbeitungSpeichern(id, null);
    laeuft = false;
    if (ok) zustand.bearbeiten = null;
  }

  async function schliessen() {
    if (geaendert) {
      const ja = await zustand.fragen({ titel: B.verwerfenFrage, text: B.verwerfenText, ja: B.verwerfen });
      if (!ja) return;
    }
    zustand.bearbeiten = null;
  }

  function taste(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      if (zuschneiden) zuschneiden = false;
      else schliessen();
    } else if ((e.ctrlKey && e.key === "s") || (e.ctrlKey && e.key === "S")) {
      e.preventDefault();
      speichern();
    }
  }
</script>

<svg width="0" height="0" class="unsichtbar" aria-hidden="true">
  <filter id={filterId} color-interpolation-filters="sRGB">
    <feColorMatrix type="matrix" values={svgMatrix(b)} />
  </filter>
</svg>

<div class="bearbeiten" bind:this={wurzel} tabindex="-1" role="dialog" aria-modal="true" aria-label={B.titel} onkeydown={taste}>
  <header class="oben">
    <h2>{B.titel}</h2>
    <!-- Auf dem Handy nur mit Bedienhinweisen – dort zählt jeder Platz fürs Foto -->
    {#if aussehen.hinweise || !bildschirm.schmal}<p class="hinweis">{B.hinweis}</p>{/if}
    <div class="knoepfe">
      <button type="button" class="knopf" onclick={schliessen}><X size={26} aria-hidden={true} /><span>{T.knoepfe.abbrechen}</span></button>
      {#if gespeichert !== null || !istOriginal}
        <button type="button" class="knopf" onclick={original} disabled={laeuft}><History size={26} aria-hidden={true} /><span>{B.original}</span></button>
      {/if}
      <button type="button" class="knopf haupt" onclick={speichern} disabled={laeuft || !geaendert}>
        <Check size={26} aria-hidden={true} /><span>{laeuft ? B.speichertGerade : B.speichern}</span>
      </button>
    </div>
  </header>

  <div class="mitte">
    <div class="buehne" bind:clientWidth={bw} bind:clientHeight={bh}>
      {#if fehler}
        <p class="fehler">{B.ladeFehler}</p>
      {/if}
      <!-- Unsichtbar geladen, um die Größe zu kennen -->
      <img
        class="messen"
        src={unbearbeitetAdresse(id)}
        alt=""
        onload={(e) => {
          const i = e.currentTarget as HTMLImageElement;
          nw = i.naturalWidth;
          nh = i.naturalHeight;
        }}
        onerror={() => (fehler = true)}
      />
      {#if massstab > 0 && geladen}
        <div class="fenster" style:width="{fensterW}px" style:height="{fensterH}px">
          <div class="schnitt">
          <div
            class="gedreht"
            style:width="{anzeigeW * massstab}px"
            style:height="{anzeigeH * massstab}px"
            style:left="{-bereich[0] * anzeigeW * massstab}px"
            style:top="{-bereich[1] * anzeigeH * massstab}px"
            style:filter={vergleichen ? "none" : `url(#${filterId})`}
          >
            <img
              src={unbearbeitetAdresse(id)}
              alt={B.titel}
              draggable="false"
              style:width="{nw * massstab}px"
              style:height="{nh * massstab}px"
              style:transform="translate(-50%, -50%) rotate({drehungGezeigt}deg) scale({zoomGezeigt})"
            />
          </div>
          {#if richten && !vergleichen}
            <div class="linien" aria-hidden="true"></div>
          {/if}
          {#if zuschneiden}
            {@const [x, y, w, h] = b.ausschnitt}
            <!-- Außerhalb des Ausschnitts abgedunkelt -->
            <div
              class="schatten"
              style:left="{x * fensterW}px"
              style:top="{y * fensterH}px"
              style:width="{w * fensterW}px"
              style:height="{h * fensterH}px"
            ></div>
          {/if}
          </div>
          {#if zuschneiden}
            {@const [x, y, w, h] = b.ausschnitt}
            <div
              class="rahmen"
              style:left="{x * fensterW}px"
              style:top="{y * fensterH}px"
              style:width="{w * fensterW}px"
              style:height="{h * fensterH}px"
            >
              <button
                type="button"
                class="flaeche"
                aria-label={B.rahmen}
                title={B.zuschneidenHinweis}
                onpointerdown={(e) => zieheStart(e, "mitte")}
                onpointermove={zieheWeiter}
                onpointerup={zieheEnde}
                onpointercancel={zieheEnde}
                onkeydown={(e) => griffTaste(e, "mitte")}
              ></button>
              <span class="drittel" aria-hidden="true"></span>
              {#each ["lo", "ro", "lu", "ru"] as const as g (g)}
                <button
                  type="button"
                  class="griff {g}"
                  aria-label={B.ecke[g]}
                  onpointerdown={(e) => zieheStart(e, g)}
                  onpointermove={zieheWeiter}
                  onpointerup={zieheEnde}
                  onpointercancel={zieheEnde}
                  onkeydown={(e) => griffTaste(e, g)}
                ><span aria-hidden="true"></span></button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>

    <aside class="leiste">
      {#if endung === "gif"}<p class="klein">{B.gifHinweis}</p>{/if}

      <section>
        <h3>{B.drehen}</h3>
        <div class="reihe">
          <button type="button" class="knopf" onclick={() => drehen(false)}><RotateCcw size={24} aria-hidden={true} /><span>{B.links}</span></button>
          <button type="button" class="knopf" onclick={() => drehen(true)}><RotateCw size={24} aria-hidden={true} /><span>{B.rechts}</span></button>
        </div>
        <label class="regler">
          <span class="regler-text"><Ruler size={22} aria-hidden={true} />{B.geradeRichten}<output>{B.grad(b.winkel)}</output></span>
          <input
            type="range"
            min="-10"
            max="10"
            step="0.1"
            bind:value={b.winkel}
            ondblclick={() => (b.winkel = 0)}
            onfocus={() => (richten = true)}
            oninput={() => (richten = true)}
            onblur={() => (richten = false)}
            onpointerdown={() => ((richten = true), (vergleichen = false))}
          />
        </label>
        {#if richten && aussehen.hinweise}<p class="klein">{B.geradeHinweis}</p>{/if}
      </section>

      <section>
        <h3>{B.zuschneiden}</h3>
        <div class="reihe">
          <button type="button" class="knopf" aria-pressed={zuschneiden} onclick={zuschneidenUmschalten}>
            <Crop size={24} aria-hidden={true} /><span>{zuschneiden ? B.zuschneidenFertig : B.zuschneidenAn}</span>
          </button>
          {#if b.ausschnitt[2] < 1 || b.ausschnitt[3] < 1}
            <button type="button" class="knopf" onclick={ganzesFoto}><Maximize size={24} aria-hidden={true} /><span>{B.ganzesFoto}</span></button>
          {/if}
        </div>
        {#if zuschneiden}
          {#if !zustand.handy}<p class="klein">{B.zuschneidenHinweis}</p>{/if}
          <p class="klein fett">{B.format}</p>
          <div class="reihe formate">
            {#each Object.keys(VERHAELTNISSE) as f (f)}
              <button type="button" class="wahl" aria-pressed={format === f} onclick={() => formatWaehlen(f)}>{B.formate[f]}</button>
            {/each}
          </div>
        {/if}
      </section>

      <section>
        <h3>{B.lichtFarbe}</h3>
        <button type="button" class="knopf" onclick={automatisch} disabled={verbessertGerade} title={B.automatischHinweis}>
          <WandSparkles size={24} aria-hidden={true} /><span>{verbessertGerade ? B.automatischLaeuft : B.automatisch}</span>
        </button>
        {#each REGLER as r (r.name)}
          <label class="regler">
            <span class="regler-text"><r.symbol size={22} aria-hidden={true} />{r.text}<output>{B.wert(b[r.name])}</output></span>
            <input type="range" min="-100" max="100" step="1" bind:value={b[r.name]} ondblclick={() => (b[r.name] = 0)} />
          </label>
        {/each}
        {#if reglerVeraendert}
          <button type="button" class="knopf" onclick={reglerZurueck}><Undo2 size={24} aria-hidden={true} /><span>{B.reglerZurueck}</span></button>
        {/if}
      </section>

      {#if !istOriginal}
        <section>
          <button type="button" class="knopf" aria-pressed={vergleichen} onclick={() => ((vergleichen = !vergleichen), (zuschneiden = false))}>
            <Eye size={24} aria-hidden={true} /><span>{vergleichen ? B.vergleichenAus : B.vergleichen}</span>
          </button>
        </section>
      {/if}
    </aside>
  </div>
</div>

<style>
  .unsichtbar {
    position: absolute;
    width: 0;
    height: 0;
  }
  .bearbeiten {
    position: fixed;
    inset: 0;
    z-index: 55;
    display: flex;
    flex-direction: column;
    background: #0b0b0c;
    color: #f3f4f6;
    outline: none;
    /* Handy: Uhrzeit-Leiste, Kamera-Aussparung und Gestenleiste freihalten (auf dem PC 0) */
    padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
  }
  .oben {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 20px;
    padding: 12px 18px;
    border-bottom: 1px solid #333;
  }
  h2 {
    margin: 0;
    font-size: var(--schrift-gross);
  }
  .hinweis {
    margin: 0;
    flex: 1;
    min-width: 16em;
    color: #c9ced6;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .mitte {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .buehne {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
  .messen {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
    pointer-events: none;
  }
  .fenster {
    position: relative;
    flex: none;
  }
  .schnitt {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }
  .schatten {
    position: absolute;
    box-shadow: 0 0 0 9999px rgba(0, 0, 0, 0.6);
    pointer-events: none;
  }
  .gedreht {
    position: absolute;
  }
  .gedreht img {
    position: absolute;
    left: 50%;
    top: 50%;
    max-width: none;
    user-select: none;
  }
  .rahmen {
    position: absolute;
    outline: 2px solid #fff;
  }
  .flaeche {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
    padding: 0;
    background: transparent;
    cursor: move;
    touch-action: none;
  }
  .drittel {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background:
      linear-gradient(to right, transparent calc(33.33% - 0.5px), rgba(255, 255, 255, 0.45) calc(33.33% - 0.5px), rgba(255, 255, 255, 0.45) calc(33.33% + 0.5px), transparent calc(33.33% + 0.5px), transparent calc(66.66% - 0.5px), rgba(255, 255, 255, 0.45) calc(66.66% - 0.5px), rgba(255, 255, 255, 0.45) calc(66.66% + 0.5px), transparent calc(66.66% + 0.5px)),
      linear-gradient(to bottom, transparent calc(33.33% - 0.5px), rgba(255, 255, 255, 0.45) calc(33.33% - 0.5px), rgba(255, 255, 255, 0.45) calc(33.33% + 0.5px), transparent calc(33.33% + 0.5px), transparent calc(66.66% - 0.5px), rgba(255, 255, 255, 0.45) calc(66.66% - 0.5px), rgba(255, 255, 255, 0.45) calc(66.66% + 0.5px), transparent calc(66.66% + 0.5px));
  }
  .linien {
    position: absolute;
    inset: 0;
    pointer-events: none;
    background-image:
      repeating-linear-gradient(to right, transparent 0 calc(12.5% - 1px), rgba(255, 255, 255, 0.7) calc(12.5% - 1px) 12.5%),
      repeating-linear-gradient(to bottom, transparent 0 calc(12.5% - 1px), rgba(255, 255, 255, 0.7) calc(12.5% - 1px) 12.5%);
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.4);
    mix-blend-mode: difference;
  }
  .griff {
    position: absolute;
    width: 48px;
    height: 48px;
    margin: -24px;
    border: 0;
    padding: 0;
    background: transparent;
    touch-action: none;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .griff span {
    width: 22px;
    height: 22px;
    border-radius: 4px;
    background: #fff;
    border: 2px solid #0a4fbf;
  }
  .griff.lo {
    left: 0;
    top: 0;
    cursor: nwse-resize;
  }
  .griff.ro {
    right: 0;
    top: 0;
    cursor: nesw-resize;
  }
  .griff.lu {
    left: 0;
    bottom: 0;
    cursor: nesw-resize;
  }
  .griff.ru {
    right: 0;
    bottom: 0;
    cursor: nwse-resize;
  }
  .griff:focus-visible span,
  .flaeche:focus-visible {
    outline: 3px solid #ffb36b;
    outline-offset: 2px;
  }
  .leiste {
    width: min(380px, 38vw);
    flex: none;
    overflow-y: auto;
    padding: 8px 18px 24px;
    border-left: 1px solid #333;
    background: #121212;
  }
  h3 {
    margin: 18px 0 8px;
    font-size: var(--schrift);
    color: #9ec1ff;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 0 16px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: #1f1f1f;
    color: #fff;
    font-weight: 700;
    text-align: left;
    cursor: pointer;
    touch-action: manipulation;
  }
  .knopf.haupt {
    background: #8ab4f8;
    border-color: #8ab4f8;
    color: #0b1a33;
  }
  .knopf[aria-pressed="true"] {
    border-color: #8ab4f8;
    background: #233752;
  }
  .knopf:hover:not(:disabled) {
    filter: brightness(1.15);
  }
  .knopf:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .wahl {
    min-height: 44px;
    min-width: 44px;
    padding: 0 12px;
    border-radius: var(--rundung);
    border: 2px solid #6b7280;
    background: #1f1f1f;
    color: #fff;
    font-size: var(--schrift-klein);
    cursor: pointer;
  }
  .wahl[aria-pressed="true"] {
    border-color: #8ab4f8;
    background: #233752;
    font-weight: 700;
  }
  .klein {
    margin: 8px 0;
    font-size: var(--schrift-klein);
    color: #c9ced6;
  }
  .fett {
    font-weight: 700;
    color: #f3f4f6;
  }
  .regler {
    display: block;
    margin: 6px 0 12px;
  }
  .regler-text {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  output {
    margin-left: auto;
    font-variant-numeric: tabular-nums;
    color: #c9ced6;
  }
  input[type="range"] {
    width: 100%;
    height: 44px;
    accent-color: #8ab4f8;
    cursor: pointer;
  }
  .fehler {
    position: absolute;
    inset: 40% 10% auto;
    text-align: center;
  }
  @media (max-width: 900px) {
    .mitte {
      flex-direction: column;
    }
    .leiste {
      width: auto;
      max-height: 45vh;
      border-left: 0;
      border-top: 1px solid #333;
    }
  }
</style>
