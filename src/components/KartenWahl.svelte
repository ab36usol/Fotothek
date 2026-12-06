<script lang="ts">
  // Kleine Karte zum Festlegen eines Ortes: Die Nadel steht immer in der Mitte, man schiebt die Karte darunter.
  // Klick auf die Karte holt diese Stelle in die Mitte. Ganz ohne Internet (Weltkarte im Programm, dazu Detailkarten).
  import { onDestroy, onMount } from "svelte";
  import * as maplibregl from "maplibre-gl";
  import "maplibre-gl/dist/maplibre-gl.css";
  import arbeiterAdresse from "maplibre-gl/dist/maplibre-gl-worker.mjs?url";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import ZoomOut from "@lucide/svelte/icons/zoom-out";
  import { kartenstil, dunkelAktiv } from "../lib/kartenstil";
  import { api, type KartenPaket } from "../lib/api";
  import { T } from "../lib/texte";

  interface Props {
    /** Start: Breite, Länge, Zoom */
    start: { b: number; l: number; zoom: number };
    /** Wohin die Karte fliegen soll (neues Objekt = neuer Flug) */
    ziel: { b: number; l: number; zoom: number } | null;
    /** Die Karte steht still: Stelle unter der Nadel; `vonHand` = vom Nutzer verschoben */
    onstelle: (b: number, l: number, vonHand: boolean) => void;
    onfehler: () => void;
  }

  let { start, ziel, onstelle, onfehler }: Props = $props();

  maplibregl.setWorkerUrl(new URL(arbeiterAdresse, location.href).href);

  let behaelter: HTMLDivElement | undefined = $state();
  let karte: maplibregl.Map | null = null;
  let zerstoert = false;
  let maxZoom = $state(14);
  let zoom = $state(1);
  /** Bewegung durch den Nutzer seit dem letzten Stillstand */
  let vomNutzer = false;

  onMount(() => {
    api
      .kartenpakete()
      .catch(() => [] as KartenPaket[])
      .then((pakete) => {
        if (zerstoert || !behaelter) return;
        maxZoom = pakete.length ? 17 : 14;
        try {
          karte = new maplibregl.Map({
            container: behaelter,
            style: kartenstil(dunkelAktiv(), pakete),
            center: [start.l, start.b],
            zoom: Math.min(start.zoom, maxZoom),
            minZoom: 0.6,
            maxZoom,
            attributionControl: false,
            maplibreLogo: false,
            dragRotate: false,
            pitchWithRotate: false,
            touchPitch: false,
            fadeDuration: 150,
          });
        } catch (e) {
          console.error(e);
          onfehler();
          return;
        }
        karte.touchZoomRotate.disableRotation();
        karte.keyboard.disableRotation();
        karte.getCanvas().setAttribute("aria-label", T.vonHand.karteBeschriftung);
        zoom = karte.getZoom();
        karte.on("movestart", (e: { originalEvent?: unknown }) => {
          if (e.originalEvent) vomNutzer = true;
        });
        karte.on("zoom", () => (zoom = karte?.getZoom() ?? zoom));
        karte.on("moveend", () => {
          if (!karte) return;
          const m = karte.getCenter().wrap();
          onstelle(m.lat, m.lng, vomNutzer);
          vomNutzer = false;
        });
        karte.on("click", (e: maplibregl.MapMouseEvent) => {
          vomNutzer = true;
          karte?.easeTo({ center: e.lngLat, duration: 400 });
        });
        karte.on("error", (e: { error?: unknown }) => console.error(e.error));
        karte.on("load", () => {
          const m = karte?.getCenter().wrap();
          if (m) onstelle(m.lat, m.lng, false);
        });
      });
  });

  // Flug zu einem gewählten Ort
  $effect(() => {
    const z = ziel;
    if (!z || !karte) return;
    karte.flyTo({ center: [z.l, z.b], zoom: Math.min(z.zoom, maxZoom), duration: 900, essential: true });
  });

  onDestroy(() => {
    zerstoert = true;
    karte?.remove();
    karte = null;
  });

  function zoomen(um: number) {
    vomNutzer = true;
    karte?.easeTo({ zoom: (karte?.getZoom() ?? 0) + um, duration: 250 });
  }
</script>

<div class="rahmen">
  <div class="karte" bind:this={behaelter}></div>
  <!-- Nadel: Spitze genau in der Mitte -->
  <div class="nadel" aria-hidden="true"><MapPin size={52} strokeWidth={2.4} /></div>
  <div class="zoom">
    <button type="button" class="rund" onclick={() => zoomen(1)} disabled={zoom >= maxZoom - 0.01} aria-label={T.vonHand.vergroessern} title={T.vonHand.vergroessern}>
      <ZoomIn size={26} aria-hidden={true} />
    </button>
    <button type="button" class="rund" onclick={() => zoomen(-1)} disabled={zoom <= 0.61} aria-label={T.vonHand.verkleinern} title={T.vonHand.verkleinern}>
      <ZoomOut size={26} aria-hidden={true} />
    </button>
  </div>
</div>

<style>
  .rahmen {
    position: relative;
    height: min(46vh, 420px);
    min-height: 240px;
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
    overflow: hidden;
  }
  .karte {
    position: absolute;
    inset: 0;
  }
  .nadel {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -100%);
    pointer-events: none;
    color: #d0021b;
    filter: drop-shadow(0 2px 2px rgba(0, 0, 0, 0.5));
    line-height: 0;
  }
  .nadel :global(svg) {
    fill: #ffffff;
  }
  .zoom {
    position: absolute;
    right: 10px;
    top: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .rund {
    width: 48px;
    height: 48px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 50%;
    border: 2px solid var(--linie);
    background: var(--hg);
    color: var(--text);
    cursor: pointer;
  }
  .rund:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
