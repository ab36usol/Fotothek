<script lang="ts">
  // Diashow: Fotos nacheinander bildschirmfüllend mit sanftem Überblenden.
  // Steuerung erscheint bei Mausbewegung oder Tippen: Zurück, Pause/Weiter, Vor, Tempo, Zufällig, Beenden.
  // Tasten: Leertaste = Pause/Weiter, Pfeile = blättern, Esc = beenden. Wischen blättert auf dem Touch-Bildschirm.
  import { onDestroy, onMount } from "svelte";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import Pause from "@lucide/svelte/icons/pause";
  import Play from "@lucide/svelte/icons/play";
  import Timer from "@lucide/svelte/icons/timer";
  import Shuffle from "@lucide/svelte/icons/shuffle";
  import X from "@lucide/svelte/icons/x";
  import Calendar from "@lucide/svelte/icons/calendar";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import Music from "@lucide/svelte/icons/music";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import { open } from "@tauri-apps/plugin-dialog";
  import { api, musikAdresse, originalAdresse } from "../lib/api";
  import { datumLang } from "../lib/datum";
  import { ortName } from "../lib/kamera";
  import { T } from "../lib/texte";
  import { auslegen, einpassen, type Lage } from "../lib/bildlage";

  interface Props {
    /** Fotos in Reihenfolge der Ansicht */
    fotos: { id: number; zeit: string }[];
    /** Mit diesem Foto beginnen */
    start: number;
    /** Beim Beenden: zuletzt gezeigtes Foto */
    onende: (id: number) => void;
  }
  let { fotos, start, onende }: Props = $props();

  const TEMPI = [3, 5, 8, 12, 20];

  const gemerktesTempo = Number(localStorage.getItem("fotothek.diashowTempo"));
  let tempo = $state(TEMPI.includes(gemerktesTempo) ? gemerktesTempo : 5);
  let zufall = $state(localStorage.getItem("fotothek.diashowZufall") === "ja");
  let pause = $state(false);

  /** Reihenfolge (Indizes in `fotos`) und Stelle darin */
  let folge = $state<number[]>([]);
  let stelle = $state(0);

  /** Zwei Ebenen zum Überblenden: die sichtbare und die darunter */
  let ebenen = $state<{ adresse: string; id: number; nr: number; nw: number; nh: number }[]>([]);
  /** Größe der Fläche – das Foto wird genau in seiner Zielgröße gezeichnet (keine Querstreifen, siehe bildlage.ts) */
  let bw = $state(0);
  let bh = $state(0);

  function lage(nw: number, nh: number): Lage | null {
    const fit = einpassen(nw, nh, bw, bh);
    return fit === null ? null : auslegen(nw * fit, nh * fit, bw, bh);
  }
  let ebenenNr = 0;
  let fehler = $state(false);
  let ort = $state<string | null>(null);
  let beschreibung = $state<string | null>(null);

  // Musik: ein Lied vom eigenen Computer, läuft in Schleife (an/aus wird gemerkt)
  const MUSIK_ENDUNGEN = ["mp3", "m4a", "aac", "wav", "ogg", "flac"];
  let musikName = $state<string | null>(null);
  let musikAn = $state(localStorage.getItem("fotothek.diashowMusik") !== "aus");
  let musikNr = $state(Number(localStorage.getItem("fotothek.diashowMusikNr")) || 1);
  let musikFehler = $state(false);
  let audio: HTMLAudioElement | undefined = $state();
  let steuerungHoehe = $state(0);

  let steuerung = $state(true);
  let steuerungTimer: ReturnType<typeof setTimeout> | undefined;
  let weiterTimer: ReturnType<typeof setTimeout> | undefined;
  let wurzel: HTMLDivElement | undefined = $state();
  let wachHalten: { release: () => Promise<void> } | null = null;
  let ladeNr = 0;

  function mischen(n: number, zuerst: number): number[] {
    const r = Array.from({ length: n }, (_, i) => i).filter((i) => i !== zuerst);
    for (let i = r.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [r[i], r[j]] = [r[j], r[i]];
    }
    return [zuerst, ...r];
  }

  function folgeBauen(zuerst: number) {
    folge = zufall ? mischen(fotos.length, zuerst) : Array.from({ length: fotos.length }, (_, i) => i);
    stelle = zufall ? 0 : zuerst;
  }

  const aktuell = $derived(fotos[folge[stelle]] ?? fotos[0]);

  /** Bild laden (im Hintergrund), dann überblenden */
  async function zeigen(neueStelle: number) {
    if (fotos.length === 0) return;
    const n = folge.length;
    // Am Ende geht es von vorne los (bei Zufall neu gemischt)
    if (neueStelle >= n) {
      if (zufall) {
        folge = mischen(fotos.length, folge[0]);
        neueStelle = 1 % n;
      } else neueStelle = 0;
    }
    if (neueStelle < 0) neueStelle = n - 1;
    const nr = ++ladeNr;
    const foto = fotos[folge[neueStelle]];
    const adresse = originalAdresse(foto.id);
    const bild = new Image();
    bild.src = adresse;
    try {
      await bild.decode();
    } catch {
      // Nicht lesbar: still überspringen (nach kurzer Zeit, damit es nicht rast)
      if (nr !== ladeNr) return;
      stelle = neueStelle;
      fehler = true;
      planen(1500);
      return;
    }
    if (nr !== ladeNr) return;
    fehler = false;
    stelle = neueStelle;
    ebenen = [...ebenen.slice(-1), { adresse, id: foto.id, nr: ++ebenenNr, nw: 0, nh: 0 }];
    ortLaden(foto.id);
    vorladen(neueStelle + 1);
    planen();
  }

  function vorladen(s: number) {
    const f = fotos[folge[s % Math.max(folge.length, 1)]];
    if (f) new Image().src = originalAdresse(f.id);
  }

  function ortLaden(id: number) {
    ort = null;
    beschreibung = null;
    api
      .fotoDetails(id)
      .then((d) => {
        if (aktuell?.id !== id) return;
        ort = d.ort ? ortName(d.ort) : null;
        beschreibung = d.beschreibung;
      })
      .catch(() => {});
  }

  // Musik spielt, solange die Diashow läuft
  $effect(() => {
    const a = audio;
    if (!a) return;
    if (musikName && musikAn && !pause) {
      a.volume = 0.8;
      a.play().catch(() => {});
    } else a.pause();
  });

  function musikUmschalten() {
    musikAn = !musikAn;
    localStorage.setItem("fotothek.diashowMusik", musikAn ? "an" : "aus");
    steuerungZeigen();
  }

  async function musikWaehlen() {
    clearTimeout(weiterTimer);
    try {
      const pfad = await open({
        multiple: false,
        directory: false,
        filters: [{ name: T.diashow.musikDateien, extensions: MUSIK_ENDUNGEN }],
      });
      if (typeof pfad === "string") {
        musikName = await api.musikSetzen(pfad);
        musikNr = (musikNr % 1000000) + 1;
        localStorage.setItem("fotothek.diashowMusikNr", String(musikNr));
        musikAn = true;
        localStorage.setItem("fotothek.diashowMusik", "an");
        musikFehler = false;
      }
    } catch (e) {
      console.error(e);
      musikFehler = true;
    } finally {
      planen();
      steuerungZeigen();
      wurzel?.focus();
    }
  }

  function planen(ms = tempo * 1000) {
    clearTimeout(weiterTimer);
    if (pause) return;
    weiterTimer = setTimeout(() => zeigen(stelle + 1), ms);
  }

  function vor() {
    zeigen(stelle + 1);
    steuerungZeigen();
  }
  function zurueck() {
    zeigen(stelle - 1);
    steuerungZeigen();
  }
  function pauseUmschalten() {
    pause = !pause;
    if (pause) {
      clearTimeout(weiterTimer);
      steuerung = true;
      clearTimeout(steuerungTimer);
    } else {
      planen();
      steuerungZeigen();
    }
  }
  function tempoWechseln() {
    tempo = TEMPI[(TEMPI.indexOf(tempo) + 1) % TEMPI.length];
    localStorage.setItem("fotothek.diashowTempo", String(tempo));
    planen();
    steuerungZeigen();
  }
  function zufallUmschalten() {
    zufall = !zufall;
    localStorage.setItem("fotothek.diashowZufall", zufall ? "ja" : "nein");
    folgeBauen(folge[stelle] ?? 0);
    steuerungZeigen();
  }

  function steuerungZeigen(dauer = 3000) {
    steuerung = true;
    clearTimeout(steuerungTimer);
    if (!pause) steuerungTimer = setTimeout(() => (steuerung = false), dauer);
  }

  function beenden() {
    onende(aktuell?.id ?? fotos[0]?.id);
  }

  function taste(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      beenden();
    } else if (e.key === "ArrowRight" || e.key === "PageDown") {
      e.preventDefault();
      vor();
    } else if (e.key === "ArrowLeft" || e.key === "PageUp") {
      e.preventDefault();
      zurueck();
    } else if ((e.key === " " || e.key === "p" || e.key === "P") && !(e.target instanceof HTMLButtonElement)) {
      e.preventDefault();
      pauseUmschalten();
    } else steuerungZeigen();
  }

  // Wischen: links/rechts blättert, Tippen zeigt die Steuerung
  let wischStart: { x: number; y: number } | null = null;
  function zeigerRunter(e: PointerEvent) {
    if (e.pointerType === "mouse") return;
    wischStart = { x: e.clientX, y: e.clientY };
  }
  function zeigerHoch(e: PointerEvent) {
    if (!wischStart) return;
    const dx = e.clientX - wischStart.x;
    const dy = e.clientY - wischStart.y;
    wischStart = null;
    if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy)) {
      if (dx < 0) vor();
      else zurueck();
    } else if (steuerung && !pause) steuerung = false;
    else steuerungZeigen();
  }

  onMount(() => {
    api
      .musik()
      .then((n) => (musikName = n))
      .catch(() => {});
    folgeBauen(Math.min(Math.max(start, 0), fotos.length - 1));
    zeigen(stelle);
    steuerungZeigen(3500);
    wurzel?.focus();
    api
      .vollbild(true)
      .catch((e) => console.error(e));
    // Bildschirm während der Diashow nicht abschalten (falls Windows das erlaubt)
    const nav = navigator as Navigator & { wakeLock?: { request: (t: "screen") => Promise<{ release: () => Promise<void> }> } };
    nav.wakeLock
      ?.request("screen")
      .then((w) => (wachHalten = w))
      .catch(() => {});
  });

  // Handy gesperrt oder App kurz verlassen: beim Zurückkommen die Leisten erneut ausblenden
  function zurueckGekommen() {
    if (document.visibilityState === "visible") api.vollbild(true).catch(() => {});
  }
  $effect(() => {
    document.addEventListener("visibilitychange", zurueckGekommen);
    return () => document.removeEventListener("visibilitychange", zurueckGekommen);
  });

  onDestroy(() => {
    clearTimeout(weiterTimer);
    clearTimeout(steuerungTimer);
    ladeNr++;
    wachHalten?.release().catch(() => {});
    api
      .vollbild(false)
      .catch(() => {});
  });
</script>

<div
  class="diashow"
  class:ohne-zeiger={!steuerung}
  bind:this={wurzel}
  bind:clientWidth={bw}
  bind:clientHeight={bh}
  tabindex="-1"
  role="dialog"
  aria-modal="true"
  aria-label={T.diashow.titel}
  onkeydown={taste}
  onmousemove={() => steuerungZeigen()}
  onpointerdown={zeigerRunter}
  onpointerup={zeigerHoch}
>
  {#each ebenen as e, i (e.nr)}
    {@const l = lage(e.nw, e.nh)}
    <img
      class="bild"
      class:oben={i === ebenen.length - 1}
      class:genau={l !== null}
      style:width={l ? `${l.w}px` : null}
      style:height={l ? `${l.h}px` : null}
      style:left={l ? `${l.x}px` : null}
      style:top={l ? `${l.y}px` : null}
      src={e.adresse}
      alt={aktuell ? datumLang(aktuell.zeit) : ""}
      draggable="false"
      onload={(ev) => {
        const img = ev.currentTarget as HTMLImageElement;
        e.nw = img.naturalWidth;
        e.nh = img.naturalHeight;
      }}
    />
  {/each}
  {#if fehler}
    <p class="fehler">{T.grossansicht.nichtAnzeigbar}</p>
  {/if}

  {#if musikName}
    <audio bind:this={audio} src={musikAdresse(musikNr)} loop preload="auto" onerror={() => (musikFehler = true)}></audio>
  {/if}
  {#if musikFehler}
    <p class="musik-fehler" role="alert">{T.diashow.musikFehler}</p>
  {/if}

  {#if aktuell && beschreibung}
    <p class="unterschrift" style:bottom="calc({steuerung ? steuerungHoehe + 40 : 28}px + env(safe-area-inset-bottom))">{beschreibung}</p>
  {/if}

  {#if aktuell}
    <div class="text" class:sichtbar={steuerung}>
      <span><Calendar size={24} aria-hidden={true} />{datumLang(aktuell.zeit)}</span>
      {#if ort}<span><MapPin size={24} aria-hidden={true} />{ort}</span>{/if}
      <span class="nummer">{T.diashow.position(stelle + 1, fotos.length)}</span>
    </div>
  {/if}

  <div class="steuerung" class:sichtbar={steuerung} bind:clientHeight={steuerungHoehe}>
    <button type="button" class="knopf" onclick={zurueck} disabled={fotos.length < 2}>
      <ChevronLeft size={28} aria-hidden={true} /><span>{T.diashow.zurueck}</span>
    </button>
    <button type="button" class="knopf haupt" onclick={pauseUmschalten}>
      {#if pause}
        <Play size={28} aria-hidden={true} /><span>{T.diashow.weiter}</span>
      {:else}
        <Pause size={28} aria-hidden={true} /><span>{T.diashow.pause}</span>
      {/if}
    </button>
    <button type="button" class="knopf" onclick={vor} disabled={fotos.length < 2}>
      <ChevronRight size={28} aria-hidden={true} /><span>{T.diashow.vor}</span>
    </button>
    <button type="button" class="knopf" onclick={tempoWechseln} title={T.diashow.tempoHinweis}>
      <Timer size={26} aria-hidden={true} /><span>{T.diashow.tempo(tempo)}</span>
    </button>
    <button type="button" class="knopf" aria-pressed={zufall} onclick={zufallUmschalten} disabled={fotos.length < 3}>
      <Shuffle size={26} aria-hidden={true} /><span>{zufall ? T.diashow.zufallAn : T.diashow.zufallAus}</span>
    </button>
    {#if musikName}
      <button type="button" class="knopf" aria-pressed={musikAn} onclick={musikUmschalten} title={musikName}>
        {#if musikAn}<Music size={26} aria-hidden={true} />{:else}<VolumeX size={26} aria-hidden={true} />{/if}
        <span>{musikAn ? T.diashow.musikAn : T.diashow.musikAus}</span>
      </button>
      <button type="button" class="knopf" onclick={musikWaehlen} title={T.diashow.musikWaehlenHinweis}>
        <Music size={26} aria-hidden={true} /><span>{T.diashow.musikWechseln}</span>
      </button>
    {:else}
      <button type="button" class="knopf" onclick={musikWaehlen} title={T.diashow.musikWaehlenHinweis}>
        <Music size={26} aria-hidden={true} /><span>{T.diashow.musikWaehlen}</span>
      </button>
    {/if}
    <button type="button" class="knopf" onclick={beenden}>
      <X size={28} aria-hidden={true} /><span>{T.diashow.beenden}</span>
    </button>
  </div>
</div>

<style>
  .diashow {
    position: fixed;
    inset: 0;
    z-index: 60;
    background: #000;
    color: #fff;
    outline: none;
    overflow: hidden;
    touch-action: none;
    user-select: none;
  }
  .ohne-zeiger {
    cursor: none;
  }
  .bild {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    image-orientation: from-image;
    opacity: 0;
    transition: opacity 1s ease;
  }
  .bild.genau {
    inset: auto;
    object-fit: fill;
  }
  .bild.oben {
    opacity: 1;
    animation: einblenden 1s ease;
  }
  @keyframes einblenden {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bild,
    .bild.oben {
      transition: none;
      animation: none;
    }
  }
  .fehler {
    position: absolute;
    inset: 40% 10% auto;
    text-align: center;
    font-size: var(--schrift-gross);
  }
  .unterschrift {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
    max-width: min(900px, calc(100vw - 48px));
    margin: 0;
    padding: 10px 18px;
    border-radius: var(--rundung);
    background: rgba(0, 0, 0, 0.65);
    font-size: var(--schrift-gross);
    text-align: center;
    white-space: pre-line;
    pointer-events: none;
    transition: bottom 0.3s;
  }
  .musik-fehler {
    position: absolute;
    top: calc(20px + env(safe-area-inset-top));
    right: calc(24px + env(safe-area-inset-right));
    max-width: min(520px, calc(100vw - 48px));
    margin: 0;
    padding: 10px 16px;
    border-radius: var(--rundung);
    background: rgba(120, 20, 20, 0.85);
    pointer-events: none;
  }
  .text {
    position: absolute;
    left: calc(24px + env(safe-area-inset-left));
    top: calc(20px + env(safe-area-inset-top));
    display: flex;
    flex-wrap: wrap;
    gap: 8px 20px;
    padding: 10px 16px;
    border-radius: var(--rundung);
    background: rgba(0, 0, 0, 0.6);
    font-size: var(--schrift);
    opacity: 0;
    transition: opacity 0.3s;
    pointer-events: none;
  }
  .text span {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  .nummer {
    color: #d1d5db;
  }
  .steuerung {
    position: absolute;
    left: 50%;
    bottom: calc(24px + env(safe-area-inset-bottom));
    transform: translateX(-50%);
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
    width: max-content;
    max-width: calc(100vw - 32px);
    padding: 12px;
    border-radius: 18px;
    background: rgba(0, 0, 0, 0.7);
    opacity: 0;
    transition: opacity 0.3s;
    pointer-events: none;
  }
  .sichtbar {
    opacity: 1;
    pointer-events: auto;
  }
  .text.sichtbar {
    pointer-events: none;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: var(--knopf-hoehe);
    padding: 0 18px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: rgba(30, 30, 30, 0.9);
    color: #fff;
    font-weight: 700;
    cursor: pointer;
    touch-action: manipulation;
  }
  .knopf.haupt {
    border-color: #8ab4f8;
  }
  .knopf[aria-pressed="true"] {
    border-color: #8ab4f8;
    background: #233752;
  }
  .knopf:hover:not(:disabled) {
    background: rgba(70, 70, 70, 0.95);
  }
  .knopf:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
