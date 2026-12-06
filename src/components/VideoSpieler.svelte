<script lang="ts">
  // Video in der Großansicht abspielen: große Knöpfe (Abspielen/Anhalten, 10 Sekunden zurück/vor, Ton),
  // Schieber zum Spulen (auch mit Pfeiltasten, wenn er ausgewählt ist), Zeit „0:12 von 1:05“.
  // Kann das Fenster das Video nicht abspielen (z. B. fehlende HEVC-Erweiterung), gibt es einen freundlichen
  // Hinweis und einen Knopf, der das Video mit dem Abspielprogramm von Windows öffnet.
  import Play from "@lucide/svelte/icons/play";
  import Pause from "@lucide/svelte/icons/pause";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import RotateCw from "@lucide/svelte/icons/rotate-cw";
  import Volume2 from "@lucide/svelte/icons/volume-2";
  import VolumeX from "@lucide/svelte/icons/volume-x";
  import Film from "@lucide/svelte/icons/film";
  import MonitorPlay from "@lucide/svelte/icons/monitor-play";
  import { api, filmAdresse, originalAdresse } from "../lib/api";
  import { dauerText } from "../lib/datum";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  interface Props {
    id: number;
    /** Länge laut Fotothek (Millisekunden) – bis das Video selbst sie meldet */
    dauer: number;
    /** Beschreibung für Vorleseprogramme */
    beschriftung?: string;
  }

  let { id, dauer, beschriftung = "" }: Props = $props();

  let video: HTMLVideoElement | undefined = $state();
  let laeuft = $state(false);
  let zeit = $state(0);
  let gemeldet = $state(0);
  const laenge = $derived(gemeldet > 0 && Number.isFinite(gemeldet) ? gemeldet : dauer / 1000);
  let stumm = $state(localStorage.getItem("fotothek.videoStumm") === "ja");
  let fehler = $state(false);

  export function umschalten() {
    if (!video || fehler) return;
    if (video.paused || video.ended) video.play().catch(() => {});
    else video.pause();
  }

  export function springen(sekunden: number) {
    if (!video || fehler) return;
    video.currentTime = Math.max(0, Math.min(laenge, video.currentTime + sekunden));
    zeit = video.currentTime;
  }

  export function tonUmschalten() {
    stumm = !stumm;
    localStorage.setItem("fotothek.videoStumm", stumm ? "ja" : "nein");
  }

  function stelleSetzen(e: Event) {
    if (!video) return;
    const wert = Number((e.currentTarget as HTMLInputElement).value);
    video.currentTime = wert;
    zeit = wert;
  }

  async function mitWindows() {
    try {
      await api.videoMitWindows(id);
    } catch {
      zustand.melden([T.video.mitWindowsFehler], "warnung", 0);
    }
  }
</script>

<div class="spieler">
  {#if fehler}
    <div class="fehler" role="alert">
      <Film size={64} aria-hidden={true} />
      <p><strong>{T.video.nichtAbspielbar}</strong></p>
      <p>{T.video.erweiterungHinweis}</p>
      <button type="button" class="knopf" onclick={mitWindows}>
        <MonitorPlay size={26} aria-hidden={true} /><span>{T.video.mitWindows}</span>
      </button>
    </div>
  {:else}
    <!-- svelte-ignore a11y_media_has_caption -->
    <video
      bind:this={video}
      src={filmAdresse(id)}
      poster={originalAdresse(id)}
      preload="metadata"
      playsinline
      muted={stumm}
      aria-label={beschriftung}
      onplay={() => (laeuft = true)}
      onpause={() => (laeuft = false)}
      onended={() => (laeuft = false)}
      ontimeupdate={(e) => (zeit = (e.currentTarget as HTMLVideoElement).currentTime)}
      onloadedmetadata={(e) => (gemeldet = (e.currentTarget as HTMLVideoElement).duration)}
      onerror={() => (fehler = true)}
      onclick={umschalten}
    ></video>

    {#if !laeuft}
      <button type="button" class="gross-abspielen" onclick={umschalten}>
        <Play size={44} fill="currentColor" aria-hidden={true} /><span>{T.video.abspielen}</span>
      </button>
    {/if}

    <div class="video-leiste" role="group" aria-label={T.video.stelle}>
      <button type="button" class="knopf" onclick={umschalten}>
        {#if laeuft}
          <Pause size={26} aria-hidden={true} /><span>{T.video.anhalten}</span>
        {:else}
          <Play size={26} aria-hidden={true} /><span>{T.video.abspielen}</span>
        {/if}
      </button>
      <button type="button" class="knopf" onclick={() => springen(-10)} title={T.video.zurueck}>
        <RotateCcw size={24} aria-hidden={true} /><span>{T.video.zurueckKurz}</span>
      </button>
      <input
        class="stelle"
        type="range"
        min="0"
        max={Math.max(laenge, 0.1)}
        step="1"
        value={zeit}
        aria-label={T.video.stelle}
        aria-valuetext={T.video.zeit(dauerText(zeit, true), dauerText(laenge, true))}
        oninput={stelleSetzen}
      />
      <span class="zeit">{T.video.zeit(dauerText(zeit, true), dauerText(laenge, true))}</span>
      <button type="button" class="knopf" onclick={() => springen(10)} title={T.video.vor}>
        <RotateCw size={24} aria-hidden={true} /><span>{T.video.vorKurz}</span>
      </button>
      <button type="button" class="knopf" aria-pressed={stumm} onclick={tonUmschalten}>
        {#if stumm}
          <VolumeX size={24} aria-hidden={true} /><span>{T.video.tonAn}</span>
        {:else}
          <Volume2 size={24} aria-hidden={true} /><span>{T.video.tonAus}</span>
        {/if}
      </button>
    </div>
  {/if}
</div>

<style>
  .spieler {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
  video {
    flex: 1;
    min-height: 0;
    width: calc(100% - 32px);
    object-fit: contain;
    background: #000;
    cursor: pointer;
  }
  .gross-abspielen {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, calc(-50% - 36px));
    display: inline-flex;
    align-items: center;
    gap: 12px;
    min-height: calc(76px * var(--schrift-faktor));
    padding: 0 30px 0 24px;
    border-radius: 999px;
    border: 3px solid #fff;
    background: rgba(0, 0, 0, 0.6);
    color: #fff;
    font-size: var(--schrift-gross);
    font-weight: 700;
    cursor: pointer;
    touch-action: manipulation;
  }
  .gross-abspielen:hover {
    background: rgba(0, 0, 0, 0.8);
  }
  .video-leiste {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px 12px;
    width: 100%;
    padding: 10px 16px;
    background: #111;
    transition: opacity 0.3s;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: var(--knopf-hoehe);
    padding: 0 16px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: rgba(30, 30, 30, 0.85);
    color: #fff;
    font-weight: 700;
    cursor: pointer;
    touch-action: manipulation;
  }
  .knopf:hover {
    background: rgba(70, 70, 70, 0.95);
  }
  .stelle {
    flex: 1 1 240px;
    min-width: 160px;
    height: 44px;
    accent-color: #60a5fa;
    cursor: pointer;
  }
  .zeit {
    min-width: 8.5em;
    text-align: center;
    font-variant-numeric: tabular-nums;
    color: #e5e7eb;
  }
  .fehler {
    text-align: center;
    max-width: 560px;
    padding: 0 24px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    font-size: var(--schrift);
  }
  .fehler p {
    margin: 0;
  }
</style>
