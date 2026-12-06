<script lang="ts">
  // Weltkarte: Übersichtskarte ganz ohne Internet (Daten liegen im Programm).
  // Vergrößern mit Mausrad, zwei Fingern, Doppelklick, Tasten + / − oder den Knöpfen; verschieben durch Ziehen oder Pfeiltasten.
  import { onDestroy, onMount } from "svelte";
  import * as maplibregl from "maplibre-gl";
  import "maplibre-gl/dist/maplibre-gl.css";
  import arbeiterAdresse from "maplibre-gl/dist/maplibre-gl-worker.mjs?url";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import ZoomOut from "@lucide/svelte/icons/zoom-out";
  import Earth from "@lucide/svelte/icons/earth";
  import MapOff from "@lucide/svelte/icons/map-minus";
  import { kartenstil, dunkelAktiv } from "../lib/kartenstil";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  maplibregl.setWorkerUrl(new URL(arbeiterAdresse, location.href).href);

  let behaelter: HTMLDivElement | undefined = $state();
  let karte: maplibregl.Map | null = null;
  let bereit = $state(false);
  let fehler = $state(false);
  let zoom = $state(1);

  const START = { mitte: [12, 48] as [number, number], zoom: 3 };
  const MAX_ZOOM = 12;
  const MIN_ZOOM = 0.6;

  onMount(() => {
    if (!behaelter) return;
    const kamera = zustand.karteKamera ?? START;
    try {
      karte = new maplibregl.Map({
        container: behaelter,
        style: kartenstil(dunkelAktiv()),
        center: kamera.mitte,
        zoom: kamera.zoom,
        minZoom: MIN_ZOOM,
        maxZoom: MAX_ZOOM,
        attributionControl: false,
        maplibreLogo: false,
        dragRotate: false,
        pitchWithRotate: false,
        touchPitch: false,
        renderWorldCopies: true,
        fadeDuration: 150,
      });
    } catch (e) {
      // Keine Grafikbeschleunigung (WebGL) – freundlich melden, Details nur ins Protokoll
      console.error(e);
      fehler = true;
      return;
    }
    karte.touchZoomRotate.disableRotation();
    karte.keyboard.disableRotation();
    karte.getCanvas().setAttribute("aria-label", T.karte.beschriftung);
    zoom = karte.getZoom();
    karte.on("load", () => (bereit = true));
    karte.on("zoom", () => (zoom = karte?.getZoom() ?? zoom));
    karte.on("moveend", () => {
      if (!karte) return;
      const m = karte.getCenter();
      zustand.karteKamera = { mitte: [m.lng, m.lat], zoom: karte.getZoom() };
    });
    karte.on("error", (e: { error?: unknown }) => console.error(e.error));
  });

  onDestroy(() => {
    karte?.remove();
    karte = null;
  });

  function zoomen(stufen: number) {
    karte?.easeTo({ zoom: (karte?.getZoom() ?? zoom) + stufen, duration: 300 });
  }

  function ganzeWelt() {
    karte?.flyTo({ center: [12, 30], zoom: 1.2, duration: 800 });
  }
</script>

<div class="bereich">
  <div class="karte" bind:this={behaelter}></div>

  {#if fehler}
    <div class="hinweis-flaeche">
      <MapOff size={72} aria-hidden={true} strokeWidth={1.5} />
      <h2>{T.karte.fehlerTitel}</h2>
      <p>{T.karte.fehlerText}</p>
    </div>
  {:else}
    {#if !bereit}
      <div class="laedt" role="status">{T.karte.laedt}</div>
    {/if}

    <div class="steuerung" role="group" aria-label={T.karte.steuerung}>
      <button type="button" class="knopf" disabled={zoom >= MAX_ZOOM} onclick={() => zoomen(1)}>
        <ZoomIn size={24} aria-hidden={true} /><span>{T.karte.groesser}</span>
      </button>
      <button type="button" class="knopf" disabled={zoom <= MIN_ZOOM} onclick={() => zoomen(-1)}>
        <ZoomOut size={24} aria-hidden={true} /><span>{T.karte.kleiner}</span>
      </button>
      <button type="button" class="knopf" onclick={ganzeWelt}>
        <Earth size={24} aria-hidden={true} /><span>{T.karte.ganzeWelt}</span>
      </button>
    </div>

    <div class="quelle">{T.karte.quelle}</div>
  {/if}
</div>

<style>
  .bereich {
    position: relative;
    height: 100%;
    min-height: 300px;
    overflow: hidden;
  }
  .karte {
    position: absolute;
    inset: 0;
  }
  .karte :global(.maplibregl-canvas:focus-visible) {
    outline: 4px solid var(--fokus);
    outline-offset: -4px;
  }
  .steuerung {
    position: absolute;
    top: 12px;
    right: 12px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .knopf {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 48px;
    padding: 0 16px 0 12px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    background: var(--hg);
    color: var(--text);
    font: inherit;
    font-weight: 700;
    cursor: pointer;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.18);
  }
  .knopf:hover:not(:disabled) {
    border-color: var(--akzent);
    background: var(--hg-flaeche);
  }
  .knopf:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .knopf :global(svg) {
    color: var(--akzent);
  }
  .laedt {
    position: absolute;
    top: 16px;
    left: 50%;
    transform: translateX(-50%);
    padding: 10px 20px;
    border-radius: 24px;
    background: var(--hg);
    border: 2px solid var(--linie);
    font-weight: 700;
  }
  .quelle {
    position: absolute;
    right: 0;
    bottom: 0;
    padding: 2px 10px;
    border-top-left-radius: 8px;
    background: color-mix(in srgb, var(--hg) 85%, transparent);
    color: var(--text-leise);
    font-size: var(--schrift-klein);
  }
  .hinweis-flaeche {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 24px;
    text-align: center;
    background: var(--hg);
  }
  .hinweis-flaeche h2 {
    margin: 0;
    font-size: var(--schrift-titel);
  }
  .hinweis-flaeche p {
    margin: 0;
    max-width: 640px;
    font-size: var(--schrift-gross);
  }
</style>
