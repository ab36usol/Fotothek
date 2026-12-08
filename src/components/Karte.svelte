<script lang="ts">
  // Weltkarte: Übersichtskarte ganz ohne Internet (Daten liegen im Programm), darauf die Fotos als Bündel:
  // weit weg je Land, näher je Region, dann je Ort, ganz nah einzeln. Klick auf ein Bündel zeigt seine Fotos.
  // Vergrößern mit Mausrad, zwei Fingern, Doppelklick, Tasten + / − oder den Knöpfen; verschieben durch Ziehen oder Pfeiltasten.
  import { onDestroy, onMount } from "svelte";
  import * as maplibregl from "maplibre-gl";
  import "maplibre-gl/dist/maplibre-gl.css";
  import arbeiterAdresse from "maplibre-gl/dist/maplibre-gl-worker.mjs?url";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import ZoomOut from "@lucide/svelte/icons/zoom-out";
  import Earth from "@lucide/svelte/icons/earth";
  import MapOff from "@lucide/svelte/icons/map-minus";
  import MapPinOff from "@lucide/svelte/icons/map-pin-off";
  import ListTree from "@lucide/svelte/icons/list-tree";
  import Route from "@lucide/svelte/icons/route";
  import X from "@lucide/svelte/icons/x";
  import OrtListe from "./OrtListe.svelte";
  import { kartenstil, dunkelAktiv } from "../lib/kartenstil";
  import { buendeln, ebeneFuerZoom, teile, wegVon, type Buendel, type Ebene, type OrtStufe } from "../lib/kartengruppen";
  import { api, vorschauAdresse, type KartenDaten, type KartenFoto, type KartenPaket } from "../lib/api";
  import { zustand } from "../lib/zustand.svelte";
  import { T } from "../lib/texte";

  maplibregl.setWorkerUrl(new URL(arbeiterAdresse, location.href).href);

  let bereich: HTMLDivElement | undefined = $state();
  let behaelter: HTMLDivElement | undefined = $state();
  let karte: maplibregl.Map | null = null;
  let bereit = $state(false);
  let fehler = $state(false);
  let zoom = $state(1);

  const START = { mitte: [12, 48] as [number, number], zoom: 3 };
  /** Ohne Detailkarte gibt es bei 14 nichts mehr zu sehen; mit Detailkarte bis auf Straßenebene */
  let MAX_ZOOM = $state(14);
  let pakete: KartenPaket[] = $state([]);
  const MIN_ZOOM = 0.6;
  /** Bündel, die näher als so viele Pixel beieinander liegen, werden eins */
  const ABSTAND = 76;

  onMount(() => {
    // Erst nachsehen, welche Detailkarten es gibt (geht schnell, liest nur die Köpfe der Dateien)
    api
      .kartenpakete()
      .catch((e) => {
        console.error(e);
        return [] as KartenPaket[];
      })
      .then((p) => {
        pakete = p;
        if (p.length) MAX_ZOOM = 17;
        starten();
      });
  });

  function starten() {
    if (!behaelter || zerstoert) return;
    const kamera = zustand.karteKamera ?? START;
    try {
      karte = new maplibregl.Map({
        container: behaelter,
        style: kartenstil(dunkelAktiv(), pakete),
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
    karte.on("load", () => {
      bereit = true;
      neuBuendeln();
    });
    karte.on("zoom", () => (zoom = karte?.getZoom() ?? zoom));
    karte.on("movestart", () => (vorschau = null));
    karte.on("moveend", () => {
      if (!karte) return;
      const m = karte.getCenter();
      zustand.karteKamera = { mitte: [m.lng, m.lat], zoom: karte.getZoom() };
      neuBuendeln();
    });
    karte.on("resize", () => neuBuendeln());
    // Nach einem Wechsel des Kartenstils (Detailkarten) den Reiseweg neu zeichnen
    karte.on("style.load", () => {
      if (bereit) wegZeichnen();
    });
    karte.on("error", (e: { error?: unknown }) => console.error(e.error));
    // Wird die Karte wieder sichtbar (zurück von den Fotos eines Ortes) oder ändert sich die Größe: neu einpassen
    beobachter = new ResizeObserver(() => {
      if (behaelter && behaelter.clientWidth > 0) karte?.resize();
    });
    beobachter.observe(behaelter);
  }
  let beobachter: ResizeObserver | null = null;
  let zerstoert = false;

  // Detailkarten hinzugefügt oder entfernt → neu einlesen und Kartenstil tauschen (Bündel bleiben)
  let gesehenerStand = zustand.kartenStand;
  $effect(() => {
    const stand = zustand.kartenStand;
    if (stand === gesehenerStand) return;
    gesehenerStand = stand;
    api
      .kartenpakete()
      .then((p) => {
        pakete = p;
        MAX_ZOOM = p.length ? 17 : 14;
        if (!karte) return;
        karte.setMaxZoom(MAX_ZOOM);
        karte.setStyle(kartenstil(dunkelAktiv(), p));
      })
      .catch((e) => console.error(e));
  });

  // ---- Reiseweg ----

  const WEG_EBENEN = ["reiseweg-punkte", "reiseweg-linie", "reiseweg-rand"];
  /** Schilder „Anfang“ und „Ende“ (über den Fotobündeln) */
  let wegSchilder: maplibregl.Marker[] = [];

  function schild(text: string, art: string, lage: [number, number]): maplibregl.Marker {
    const el = document.createElement("div");
    el.className = `weg-schild ${art}`;
    el.textContent = text;
    el.style.zIndex = "5";
    return new maplibregl.Marker({ element: el, anchor: "bottom", offset: [0, -46] }).setLngLat(lage);
  }

  function wegZeichnen() {
    const k = karte;
    if (!k) return;
    const w = zustand.reiseweg;
    for (const m of wegSchilder) m.remove();
    wegSchilder = [];
    if (w && w.punkte.length > 1) {
      const a = w.punkte[0];
      const e = w.punkte[w.punkte.length - 1];
      wegSchilder = [schild(T.reisen.anfang, "anfang", [a.l, a.b]).addTo(k), schild(T.reisen.ende, "ende", [e.l, e.b]).addTo(k)];
    }
    try {
      for (const id of WEG_EBENEN) if (k.getLayer(id)) k.removeLayer(id);
      if (k.getSource("reiseweg")) k.removeSource("reiseweg");
      if (!w) return;
      const punkte = w.punkte.map((p) => [p.l, p.b]);
      const n = punkte.length;
      k.addSource("reiseweg", {
        type: "geojson",
        data: {
          type: "FeatureCollection",
          features: [
            { type: "Feature", properties: {}, geometry: { type: "LineString", coordinates: punkte } },
            ...punkte.map((c, i) => ({
              type: "Feature" as const,
              properties: { art: i === 0 ? "anfang" : i === n - 1 ? "ende" : "mitte" },
              geometry: { type: "Point" as const, coordinates: c },
            })),
          ],
        },
      });
      const linie: maplibregl.FilterSpecification = ["==", ["geometry-type"], "LineString"];
      k.addLayer({ id: "reiseweg-rand", type: "line", source: "reiseweg", filter: linie, layout: { "line-join": "round", "line-cap": "round" }, paint: { "line-color": "#ffffff", "line-width": 8 } });
      k.addLayer({ id: "reiseweg-linie", type: "line", source: "reiseweg", filter: linie, layout: { "line-join": "round", "line-cap": "round" }, paint: { "line-color": "#c2185b", "line-width": 4 } });
      k.addLayer({
        id: "reiseweg-punkte",
        type: "circle",
        source: "reiseweg",
        filter: ["==", ["geometry-type"], "Point"],
        paint: {
          "circle-radius": ["match", ["get", "art"], "mitte", 5, 10],
          "circle-color": ["match", ["get", "art"], "anfang", "#1a7f37", "ende", "#c2185b", "#ffffff"],
          "circle-stroke-color": ["match", ["get", "art"], "mitte", "#c2185b", "#ffffff"],
          "circle-stroke-width": 3,
        },
      });
    } catch (e) {
      // Kartenstil lädt noch – gleich noch einmal
      console.error(e);
      k.once("idle", () => wegZeichnen());
    }
  }

  // Neuer Reiseweg: zeichnen und einpassen
  $effect(() => {
    const w = zustand.reiseweg;
    if (!bereit || !karte) return;
    wegZeichnen();
    if (w) {
      const r = new maplibregl.LngLatBounds();
      for (const p of w.punkte) r.extend([p.l, p.b]);
      // Erst nach dem Einrücken für die Ortsliste (sonst bricht diese Bewegung das Einpassen ab)
      const k = karte;
      const t = setTimeout(() => k.fitBounds(r, { padding: 110, maxZoom: 13, duration: 900 }), 350);
      return () => clearTimeout(t);
    }
  });

  onDestroy(() => {
    zerstoert = true;
    beobachter?.disconnect();
    for (const m of marker.values()) m.marker.remove();
    for (const m of wegSchilder) m.remove();
    marker.clear();
    karte?.remove();
    karte = null;
  });

  // ---- Bündel ----

  /** Gruppen je Ebene (ändern sich nur mit den Daten) */
  let teileJeEbene = new Map<Ebene, ReturnType<typeof teile>>();
  let datenStand: KartenDaten | null = null;
  /** Sichtbare Bündel mit ihrer Markierung auf der Karte */
  const marker = new Map<string, { marker: maplibregl.Marker; buendel: Buendel }>();
  /** Beim ersten Öffnen (ohne gemerkten Ausschnitt) auf die eigenen Fotos schauen */
  let ersterBlick = zustand.karteKamera === null;

  $effect(() => {
    const d = zustand.kartenDaten;
    if (d && bereit) neuBuendeln();
  });

  function neuBuendeln() {
    const d = zustand.kartenDaten;
    if (!karte || !bereit || !d || !behaelter) return;
    if (d !== datenStand) {
      datenStand = d;
      teileJeEbene = new Map();
    }
    if (ersterBlick) {
      ersterBlick = false;
      if (d.fotos.length > 0) {
        const r = new maplibregl.LngLatBounds();
        for (const f of d.fotos) r.extend([f.l, f.b]);
        karte.fitBounds(r, { padding: 90, maxZoom: 9, duration: 0 });
        return; // „moveend“ ruft gleich noch einmal
      }
    }
    const ebene = ebeneFuerZoom(karte.getZoom());
    let liste = teileJeEbene.get(ebene);
    if (!liste) teileJeEbene.set(ebene, (liste = teile(d.fotos, ebene)));
    const breite = behaelter.clientWidth;
    const hoehe = behaelter.clientHeight;
    const k = karte;
    const neu = buendeln(
      liste,
      ebene,
      d,
      (l, b) => {
        const p = k.project([l, b]);
        return p.x > -ABSTAND && p.x < breite + ABSTAND && p.y > -ABSTAND && p.y < hoehe + ABSTAND ? p : null;
      },
      ABSTAND,
    );

    // Nur ändern, was sich geändert hat (kein Flackern)
    const bleiben = new Set<string>();
    for (const bu of neu) {
      const id = `${ebene}|${bu.schluessel}|${bu.fotos.length}|${bu.weitere}|${bu.titel.id}|${bu.titel.v}`;
      bleiben.add(id);
      const alt = marker.get(id);
      if (alt) {
        alt.marker.setLngLat([bu.l, bu.b]);
        alt.buendel = bu;
        continue;
      }
      const eintrag = { marker: null as unknown as maplibregl.Marker, buendel: bu };
      const el = element(() => eintrag.buendel);
      eintrag.marker = new maplibregl.Marker({ element: el, anchor: "center" }).setLngLat([bu.l, bu.b]).addTo(karte);
      el.setAttribute("aria-label", T.karte.buendel(bu.name, bu.fotos.length, bu.weitere));
      marker.set(id, eintrag);
    }
    for (const [id, m] of marker) {
      if (!bleiben.has(id)) {
        m.marker.remove();
        marker.delete(id);
      }
    }
  }

  /** Knopf für ein Bündel: rundes Vorschaubild, Anzahl, Name */
  function element(holen: () => Buendel): HTMLButtonElement {
    const bu = holen();
    const el = document.createElement("button");
    el.type = "button";
    el.className = bu.ebene === "stelle" ? "kb kb-klein" : "kb";
    const bild = document.createElement("span");
    bild.className = "kb-bild";
    if (bu.titel.v === 1) {
      const img = document.createElement("img");
      img.src = vorschauAdresse(bu.titel.id);
      img.alt = "";
      img.draggable = false;
      bild.append(img);
    }
    el.append(bild);
    if (bu.fotos.length > 1) {
      const zahl = document.createElement("span");
      zahl.className = "kb-zahl";
      zahl.textContent = bu.fotos.length.toLocaleString("de-DE");
      el.append(zahl);
    }
    if (bu.ebene !== "stelle") {
      const name = document.createElement("span");
      name.className = "kb-name";
      name.textContent = bu.weitere > 0 ? T.karte.undWeitere(bu.name, bu.weitere) : bu.name;
      el.append(name);
    }
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      oeffnen(holen());
    });
    el.addEventListener("dblclick", (e) => e.stopPropagation());
    el.addEventListener("mouseenter", () => vorschauZeigen(holen(), el));
    el.addEventListener("focus", () => vorschauZeigen(holen(), el));
    el.addEventListener("mouseleave", () => (vorschau = null));
    el.addEventListener("blur", () => (vorschau = null));
    return el;
  }

  /** Klick auf ein Bündel: Fotos zeigen – oder bei zusammengefassten Bündeln erst hineinzoomen */
  function oeffnen(bu: Buendel) {
    const d = zustand.kartenDaten;
    if (!karte || !d) return;
    vorschau = null;
    const r = new maplibregl.LngLatBounds();
    for (const f of bu.fotos) r.extend([f.l, f.b]);
    const ausgedehnt = Math.abs(r.getEast() - r.getWest()) > 0.0005 || Math.abs(r.getNorth() - r.getSouth()) > 0.0005;
    const gemischt = bu.weitere > 0 || (bu.ebene === "stelle" && bu.fotos.length > 1);
    if (gemischt && ausgedehnt && karte.getZoom() < MAX_ZOOM - 0.5) {
      karte.fitBounds(r, { padding: 110, maxZoom: Math.min(MAX_ZOOM, karte.getZoom() + 4), duration: 700 });
      return;
    }
    const erstes = bu.fotos[0];
    if (bu.ebene === "stelle" || gemischt) {
      const stelle: OrtStufe = { ebene: "stelle", schluessel: "S", name: T.karte.stelle, ids: bu.fotos.map((f) => f.id) };
      zustand.ortZeigen([...wegVon(erstes, "ort", d), stelle], bu.fotos.length === 1);
      return;
    }
    zustand.ortZeigen(wegVon(erstes, bu.ebene, d));
  }

  // ---- Vorschaukärtchen (beim Darüberfahren oder mit der Tastatur) ----

  let vorschau = $state<{ bu: Buendel; x: number; y: number; oben: boolean } | null>(null);

  function vorschauZeigen(bu: Buendel, el: HTMLElement) {
    if (!bereich || !zustand.kartenDaten) return;
    const a = bereich.getBoundingClientRect();
    const e = el.getBoundingClientRect();
    const x = Math.min(Math.max(e.left + e.width / 2 - a.left, 170), a.width - 170);
    const oben = e.top - a.top > 260;
    vorschau = { bu, x, y: oben ? e.top - a.top - 12 : e.bottom - a.top + 34, oben };
  }

  const vorschauWeg = $derived.by(() => {
    const v = vorschau;
    const d = zustand.kartenDaten;
    if (!v || !d || v.bu.ebene === "land") return "";
    const weg = wegVon(v.bu.fotos[0], v.bu.ebene === "stelle" ? "ort" : v.bu.ebene, d);
    return weg
      .slice(0, v.bu.ebene === "stelle" ? weg.length : -1)
      .map((s) => s.name)
      .join(" › ");
  });

  // ---- Ortsliste ----

  const LISTE_BREITE = 380;
  let listeOffen = $state(localStorage.getItem("fotothek.ortsliste") !== "zu" && window.innerWidth >= 900);

  function listeSetzen(an: boolean) {
    listeOffen = an;
    localStorage.setItem("fotothek.ortsliste", an ? "auf" : "zu");
  }

  // Die Liste liegt links über der Karte: Karte so verschieben, dass ihre Mitte im freien Teil liegt
  $effect(() => {
    const links = listeOffen ? LISTE_BREITE : 0;
    if (bereit) karte?.easeTo({ padding: { left: links, right: 0, top: 0, bottom: 0 }, duration: 300 });
  });

  /** Aus der Liste: Karte zu diesen Fotos bewegen (so nah, dass ihre Bündel getrennt zu sehen sind) */
  function hin(fotos: KartenFoto[], stufe: OrtStufe) {
    if (!karte || fotos.length === 0) return;
    const r = new maplibregl.LngLatBounds();
    for (const f of fotos) r.extend([f.l, f.b]);
    const max = stufe.ebene === "land" ? 6.5 : stufe.ebene === "region" ? 9 : 12;
    karte.fitBounds(r, { padding: 90, maxZoom: max, duration: 900 });
  }

  function zoomen(stufen: number) {
    karte?.easeTo({ zoom: (karte?.getZoom() ?? zoom) + stufen, duration: 300 });
  }

  function ganzeWelt() {
    karte?.flyTo({ center: [12, 30], zoom: 1.2, duration: 800 });
  }
</script>

<div class="bereich" bind:this={bereich}>
  <div class="karte" bind:this={behaelter}></div>

  {#if fehler}
    <div class="hinweis-flaeche">
      <MapOff size={72} aria-hidden={true} strokeWidth={1.5} />
      <h2>{T.karte.fehlerTitel}</h2>
      <p>{zustand.handy ? T.karte.fehlerTextHandy : T.karte.fehlerText}</p>
    </div>
  {:else}
    {#if !bereit}
      <div class="laedt" role="status">{T.karte.laedt}</div>
    {/if}

    {#if listeOffen && zustand.kartenDaten}
      <div class="liste-halter" style:width="{LISTE_BREITE}px">
        <OrtListe daten={zustand.kartenDaten} onhin={hin} onschliessen={() => listeSetzen(false)} />
      </div>
    {/if}

    <div class="steuerung" role="group" aria-label={T.karte.steuerung}>
      {#if !listeOffen}
        <button type="button" class="knopf" onclick={() => listeSetzen(true)}>
          <ListTree size={24} aria-hidden={true} /><span>{T.karte.ortslisteZeigen}</span>
        </button>
      {/if}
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

    {#if vorschau}
      {@const v = vorschau}
      <div class="vorschau" class:oben={v.oben} style:left="{v.x}px" style:top="{v.y}px" aria-hidden="true">
        {#if vorschauWeg}<div class="v-weg">{vorschauWeg}</div>{/if}
        <div class="v-name">{v.bu.weitere > 0 ? T.karte.undWeitere(v.bu.name, v.bu.weitere) : v.bu.name}</div>
        <div class="v-zahl">{T.kalender.fotos(v.bu.fotos.length)}</div>
        <div class="v-bilder">
          {#each v.bu.fotos.filter((f) => f.v === 1).slice(0, 4) as f (f.id)}
            <img src={vorschauAdresse(f.id)} alt="" draggable="false" />
          {/each}
        </div>
      </div>
    {/if}

    {#if zustand.kartenDaten && zustand.kartenDaten.fotos.length === 0}
      <div class="leer-hinweis" role="status" style:left="{listeOffen ? LISTE_BREITE + 16 : 16}px">
        <MapPinOff size={40} aria-hidden={true} />
        <div>
          <strong>{T.karte.leerTitel}</strong>
          <p>{T.karte.leerText}</p>
        </div>
      </div>
    {/if}

    {#if zustand.reiseweg}
      {@const w = zustand.reiseweg}
      <div class="weg-band" role="status" style:left="{listeOffen ? LISTE_BREITE + 16 : 16}px">
        <Route size={28} aria-hidden={true} />
        <div class="weg-text">
          <strong>{T.reisen.wegTitel(w.titel)}</strong>
          <span>
            {T.reisen.wegStationen(w.punkte.length)} ·
            <i class="punkt anfang" aria-hidden="true"></i>{T.reisen.anfang}
            <i class="punkt ende" aria-hidden="true"></i>{T.reisen.ende}
          </span>
        </div>
        <button type="button" class="knopf" onclick={() => (zustand.reiseweg = null)}>
          <X size={22} aria-hidden={true} /><span>{T.reisen.wegAusblenden}</span>
        </button>
      </div>
    {/if}

    <div class="quelle">{pakete.length ? T.karte.quelleDetail : T.karte.quelle}</div>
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
  /* ---- Bündel (Markierungen liegen außerhalb dieser Komponente → global) ---- */
  /* Keine eigene „position“: MapLibre legt die Markierung selbst (absolut) an ihre Stelle */
  .karte :global(.kb) {
    width: 70px;
    height: 70px;
    padding: 0;
    border: none;
    background: none;
    cursor: pointer;
  }
  .karte :global(.kb-klein) {
    width: 56px;
    height: 56px;
  }
  .karte :global(.kb-bild) {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 50%;
    border: 3px solid #ffffff;
    background: var(--platzhalter);
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.45);
    overflow: hidden;
    transition: transform 0.12s;
  }
  .karte :global(.kb-bild img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .karte :global(.kb:hover .kb-bild) {
    transform: scale(1.08);
  }
  .karte :global(.kb:focus-visible) {
    outline: none;
  }
  .karte :global(.kb:focus-visible .kb-bild) {
    outline: 4px solid var(--fokus);
    outline-offset: 2px;
  }
  .karte :global(.kb-zahl) {
    position: absolute;
    top: -6px;
    right: -12px;
    min-width: 30px;
    height: 30px;
    padding: 0 8px;
    border-radius: 15px;
    border: 2px solid #ffffff;
    background: var(--akzent);
    color: var(--akzent-text);
    font: inherit;
    font-size: var(--schrift-klein);
    font-weight: 700;
    line-height: 26px;
    text-align: center;
  }
  .karte :global(.kb-name) {
    position: absolute;
    top: calc(100% + 2px);
    left: 50%;
    transform: translateX(-50%);
    max-width: 200px;
    padding: 0 8px;
    border-radius: 10px;
    background: var(--hg);
    color: var(--text);
    font: inherit;
    font-size: var(--schrift-klein);
    font-weight: 700;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.3);
  }
  .vorschau {
    position: absolute;
    z-index: 2;
    width: 320px;
    transform: translate(-50%, 0);
    padding: 12px 14px;
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.3);
    pointer-events: none;
  }
  .vorschau.oben {
    transform: translate(-50%, -100%);
  }
  .v-weg {
    color: var(--text-leise);
    font-size: var(--schrift-klein);
  }
  .v-name {
    font-size: var(--schrift-gross);
    font-weight: 700;
    overflow-wrap: anywhere;
  }
  .v-zahl {
    color: var(--text-leise);
  }
  .v-bilder {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
    margin-top: 8px;
  }
  .v-bilder:empty {
    display: none;
  }
  .v-bilder img {
    width: 100%;
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 6px;
    background: var(--platzhalter);
  }
  .liste-halter {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    z-index: 3;
    max-width: 85%;
    box-shadow: 4px 0 14px rgba(0, 0, 0, 0.18);
  }

  /* ---- Handy hochkant: Knöpfe in einer Reihe oben (zum Wischen), Ladehinweis darunter, Ortsliste über die ganze Breite ---- */
  @media (max-width: 700px), (max-height: 500px) {
    .steuerung {
      top: 8px;
      left: 8px;
      right: 8px;
      flex-direction: row;
      overflow-x: auto;
      scrollbar-width: none;
    }
    .steuerung .knopf {
      flex: none;
      white-space: nowrap;
    }
    .laedt {
      top: 72px;
      white-space: nowrap;
    }
    .leer-hinweis {
      top: 72px;
      right: 8px;
      left: 8px !important;
    }
    .liste-halter {
      width: 100% !important;
      max-width: none;
    }
  }
  .leer-hinweis {
    position: absolute;
    top: 16px;
    left: 16px;
    max-width: 520px;
    display: flex;
    gap: 14px;
    align-items: flex-start;
    padding: 14px 18px;
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg);
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.2);
  }
  .leer-hinweis :global(svg) {
    flex: none;
    color: var(--akzent);
  }
  .leer-hinweis p {
    margin: 4px 0 0;
  }
  :global(.weg-schild) {
    padding: 4px 14px;
    font-size: var(--schrift);
    border-radius: 999px;
    border: 2px solid #fff;
    color: #fff;
    font-weight: 700;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35);
    pointer-events: none;
  }
  :global(.weg-schild.anfang) {
    background: #1a7f37;
  }
  :global(.weg-schild.ende) {
    background: #c2185b;
  }
  .weg-band {
    position: absolute;
    bottom: 36px;
    max-width: calc(100% - 32px);
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 16px;
    padding: 12px 16px;
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg);
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.2);
  }
  .weg-band > :global(svg) {
    color: #c2185b;
  }
  .weg-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .weg-text span {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-leise);
  }
  .punkt {
    display: inline-block;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: 2px solid #fff;
    box-shadow: 0 0 0 1px #888;
    margin-left: 6px;
  }
  .punkt.anfang {
    background: #1a7f37;
  }
  .punkt.ende {
    background: #c2185b;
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
