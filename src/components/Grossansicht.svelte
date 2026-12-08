<script lang="ts">
  // Großansicht: ein Foto bildschirmfüllend, blättern mit Pfeiltasten, Knöpfen oder Wischen; Esc schließt.
  // Vergrößern: Strg + Mausrad (an der Mausposition), Doppelklick/Doppeltippen, zwei Finger, Tasten + / − / 0
  // oder die Knöpfe. Ein vergrößertes Foto verschiebt man mit gedrückter Maus oder dem Finger.
  // Im Kalender geht es am Ende bzw. Anfang eines Tages direkt zum nächsten bzw. vorigen Tag.
  // Videos: Abspieler statt Bild (Leertaste = Abspielen/Anhalten, Umschalt + Pfeiltaste = 10 Sekunden), ohne Vergrößern.
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import X from "@lucide/svelte/icons/x";
  import Calendar from "@lucide/svelte/icons/calendar";
  import ImageOff from "@lucide/svelte/icons/image-off";
  import Camera from "@lucide/svelte/icons/camera";
  import Info from "@lucide/svelte/icons/info";
  import NotebookPen from "@lucide/svelte/icons/notebook-pen";
  import Share2 from "@lucide/svelte/icons/share-2";
  import Printer from "@lucide/svelte/icons/printer";
  import BookImage from "@lucide/svelte/icons/book-image";
  import ListPlus from "@lucide/svelte/icons/list-plus";
  import ImageUp from "@lucide/svelte/icons/image-up";
  import FolderMinus from "@lucide/svelte/icons/folder-minus";
  import Heart from "@lucide/svelte/icons/heart";
  import Tag from "@lucide/svelte/icons/tag";
  import Tags from "@lucide/svelte/icons/tags";
  import Trash from "@lucide/svelte/icons/trash";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import Film from "@lucide/svelte/icons/film";
  import VideoSpieler from "./VideoSpieler.svelte";
  import { zustand } from "../lib/zustand.svelte";
  import FotoDetailsBereich from "./FotoDetailsBereich.svelte";
  import { kurzzeile, ortName } from "../lib/kamera";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import Maximize from "@lucide/svelte/icons/maximize";
  import Presentation from "@lucide/svelte/icons/presentation";
  import SlidersHorizontal from "@lucide/svelte/icons/sliders-horizontal";
  import Minimize from "@lucide/svelte/icons/minimize";
  import ZoomIn from "@lucide/svelte/icons/zoom-in";
  import ZoomOut from "@lucide/svelte/icons/zoom-out";
  import Shrink from "@lucide/svelte/icons/shrink";
  import { onDestroy, untrack } from "svelte";
  import { api, originalAdresse, vorschauAdresse, type FotoDetails, type FotoKurz } from "../lib/api";
  import { datumLang, dauerText } from "../lib/datum";
  import { T } from "../lib/texte";
  import { auslegen, einpassen } from "../lib/bildlage";

  interface Props {
    fotos: FotoKurz[];
    index: number;
    onschliessen: () => void;
    /** Beschriftung, wenn es vor dem ersten Foto noch weitergeht (z. B. „Voriger Tag: 5. Juli 2024“), sonst null */
    randVor?: string | null;
    /** Beschriftung, wenn es nach dem letzten Foto noch weitergeht, sonst null */
    randNach?: string | null;
    /** Über den Anfang (-1) bzw. das Ende (+1) hinaus blättern */
    onrand?: (richtung: -1 | 1) => Promise<boolean> | boolean;
    /** Name des angezeigten Tages (Kalender) – wird beim Tageswechsel kurz eingeblendet */
    tagHinweis?: string | null;
  }

  let { fotos, index = $bindable(), onschliessen, randVor = null, randNach = null, onrand, tagHinweis = null }: Props = $props();

  const foto = $derived(fotos[index]);
  /** Nur die Nummer: ändert sich nicht, wenn z. B. das Herz umgeschaltet wird */
  const fotoId = $derived(foto?.id);
  const istVideo = $derived(foto?.dauer !== undefined);
  let spieler: VideoSpieler | undefined = $state();
  let details = $state<FotoDetails | null>(null);
  let geladen = $state(false);
  let fehler = $state(false);
  let wurzel: HTMLDivElement | undefined = $state();

  // Bild-Zustand nur beim Wechsel des Fotos zurücksetzen
  $effect(() => {
    if (fotoId === undefined) return;
    geladen = false;
    fehler = false;
    details = null;
    nw = 0;
    nh = 0;
    zoom = 1;
    vx = 0;
    vy = 0;
  });

  // Angaben laden – auch neu, wenn sich Alben geändert haben
  $effect(() => {
    const id = fotoId;
    zustand.albenStand;
    zustand.schlagwortStand;
    zustand.fotoStand;
    if (id === undefined) return;
    api
      .fotoDetails(id)
      .then((d) => {
        if (fotoId === id) details = d;
      })
      .catch(() => {});
  });

  // Nachbarbilder vorladen, damit das Blättern sofort geht.
  $effect(() => {
    for (const n of [index - 1, index + 1]) {
      // Videos nicht vorladen (das Standbild entsteht erst bei Bedarf)
      if (n >= 0 && n < fotos.length && fotos[n].dauer === undefined) {
        const img = new Image();
        img.src = originalAdresse(fotos[n].id);
      }
    }
  });

  $effect(() => {
    wurzel?.focus();
  });

  let randWechsel = false;
  async function ueberRand(richtung: -1 | 1) {
    if (randWechsel || !onrand) return;
    randWechsel = true;
    try {
      await onrand(richtung);
    } finally {
      randWechsel = false;
    }
  }

  function zurueck() {
    if (index > 0) index -= 1;
    else if (randVor) ueberRand(-1);
  }
  function weiter() {
    if (index < fotos.length - 1) index += 1;
    else if (randNach) ueberRand(1);
  }

  // ---- Tageswechsel (Kalender) kurz anzeigen ----
  let tagBanner = $state<string | null>(null);
  let bannerTimer: ReturnType<typeof setTimeout> | undefined;
  let bisherigerTag: string | null | undefined = undefined;
  $effect(() => {
    const t = tagHinweis;
    if (bisherigerTag !== undefined && t !== null && t !== bisherigerTag) {
      tagBanner = t;
      clearTimeout(bannerTimer);
      bannerTimer = setTimeout(() => (tagBanner = null), 2500);
    }
    bisherigerTag = t;
  });

  // ---- Vergrößern ----
  const MAX_ZOOM = 8;
  const SCHRITT = 1.5;
  let zoom = $state(1);
  /** Verschiebung des vergrößerten Fotos in Pixeln */
  let vx = $state(0);
  let vy = $state(0);
  let buehne: HTMLDivElement | undefined = $state();
  const gezoomt = $derived(zoom > 1);
  /** Größe der Bühne und echte Pixelgröße des Fotos (schon richtig gedreht) */
  let bw = $state(0);
  let bh = $state(0);
  let nw = $state(0);
  let nh = $state(0);

  /** Größe des Fotos auf dem Bildschirm bei einer Vergrößerung (null, solange unbekannt) */
  function masse(z: number) {
    const fit = einpassen(nw, nh, bw, bh, vollbild ? 0 : 32);
    return fit === null ? null : { w: nw * fit * z, h: nh * fit * z };
  }

  /* Das Foto wird direkt in der gewünschten Größe gezeichnet, nicht gestreckt (sonst feine Querstreifen, siehe bildlage.ts) */
  const lage = $derived.by(() => {
    const m = masse(zoom);
    if (!m || !geladen) return null;
    return auslegen(m.w, m.h, bw, bh, vx, vy);
  });

  /** Nicht weiter schieben, als das vergrößerte Foto reicht */
  function begrenzen() {
    if (!buehne) return;
    const r = buehne.getBoundingClientRect();
    const m = masse(zoom);
    const mx = m ? Math.max(0, (m.w - r.width) / 2) : ((zoom - 1) * r.width) / 2;
    const my = m ? Math.max(0, (m.h - r.height) / 2) : ((zoom - 1) * r.height) / 2;
    vx = Math.max(-mx, Math.min(mx, vx));
    vy = Math.max(-my, Math.min(my, vy));
  }

  /** Vergrößerung setzen; der Punkt (px, py) auf dem Bildschirm bleibt dabei an seiner Stelle */
  function zoomSetzen(neu: number, px?: number, py?: number) {
    if (!buehne || istVideo) return;
    neu = Math.max(1, Math.min(MAX_ZOOM, neu));
    if (neu < 1.02) neu = 1;
    const r = buehne.getBoundingClientRect();
    const cx = r.left + r.width / 2;
    const cy = r.top + r.height / 2;
    const sx = (px ?? cx) - cx;
    const sy = (py ?? cy) - cy;
    const f = neu / zoom;
    vx = sx - f * (sx - vx);
    vy = sy - f * (sy - vy);
    zoom = neu;
    if (zoom === 1) {
      vx = 0;
      vy = 0;
    } else begrenzen();
    steuerungZeigen();
  }

  function doppelt(x: number, y: number) {
    if (zoom > 1) zoomSetzen(1);
    else zoomSetzen(2.5, x, y);
  }

  // Mausrad: mit Strg vergrößern (auch Zwei-Finger-Zoom auf dem Touchpad), vergrößert ohne Strg verschieben
  $effect(() => {
    const el = wurzel;
    if (!el) return;
    const rad = (e: WheelEvent) => {
      if (e.ctrlKey && !istVideo) {
        e.preventDefault();
        zoomSetzen(zoom * Math.exp(-e.deltaY * 0.0015), e.clientX, e.clientY);
      } else if (zoom > 1 && buehne?.contains(e.target as Node)) {
        e.preventDefault();
        vx -= e.shiftKey ? e.deltaY : e.deltaX;
        vy -= e.shiftKey ? 0 : e.deltaY;
        begrenzen();
      }
    };
    el.addEventListener("wheel", rad, { passive: false });
    return () => el.removeEventListener("wheel", rad);
  });

  // ---- Details-Bereich (bleibt beim Blättern und beim nächsten Öffnen offen) ----
  let detailsOffen = $state(localStorage.getItem("fotothek.detailsOffen") === "ja");
  function detailsUmschalten() {
    detailsOffen = !detailsOffen;
    localStorage.setItem("fotothek.detailsOffen", detailsOffen ? "ja" : "nein");
  }

  // ---- Vollbild: Fenster füllt den Bildschirm, alle Knöpfe und Leisten verschwinden ----
  let vollbild = $state(false);
  /** Im Vollbild kurz sichtbare Steuerung (nach Mausbewegung oder Tippen) */
  let steuerung = $state(false);
  /** Handy, Vollbild: Symbolleisten oben und unten (Doppeltippen ein/aus) – ohne die Ansicht mit Infos */
  let leiste = $state(false);
  let steuerungTimer: ReturnType<typeof setTimeout> | undefined;

  async function vollbildSetzen(an: boolean) {
    try {
      await api.vollbild(an);
    } catch (e) {
      console.error(e);
    }
    vollbild = an;
    steuerung = false;
    leiste = false;
    if (an) steuerungZeigen(3500); // anfangs kurz zeigen, wie man wieder herauskommt
    wurzel?.focus();
  }

  // Handy (Wunsch des Nutzers): Fotos öffnen immer im Vollbild, hochkant wie quer. Die Ansicht mit Infos und Knöpfen
  // gibt es nur hochkant – Finger zusammenziehen bei ganzem Foto; quer geht es von selbst wieder ins Vollbild.
  const quer = window.matchMedia("(orientation: landscape)");
  $effect(() => {
    if (!zustand.handy) return;
    untrack(() => vollbildSetzen(true));
    const gedreht = () => untrack(() => quer.matches && !vollbild && vollbildSetzen(true));
    quer.addEventListener("change", gedreht);
    return () => quer.removeEventListener("change", gedreht);
  });

  // Handy gesperrt oder App kurz verlassen: Android blendet die Leisten wieder ein – beim Zurückkommen erneut ausblenden
  $effect(() => {
    const zurueckGekommen = () => {
      if (vollbild && document.visibilityState === "visible") api.vollbild(true).catch(() => {});
    };
    document.addEventListener("visibilitychange", zurueckGekommen);
    return () => document.removeEventListener("visibilitychange", zurueckGekommen);
  });

  function steuerungZeigen(dauer = 2500) {
    if (!vollbild) return;
    steuerung = true;
    clearTimeout(steuerungTimer);
    steuerungTimer = setTimeout(() => (steuerung = false), dauer);
  }

  function schliessen() {
    if (vollbild) vollbildSetzen(false);
    onschliessen();
  }

  // Beim Verlassen der Großansicht das Vollbild sicher beenden
  onDestroy(() => {
    clearTimeout(steuerungTimer);
    if (vollbild) api.vollbild(false).catch(() => {});
  });

  const album = $derived(zustand.aktuellesAlbum);
  const istTitelbild = $derived(album !== null && foto !== undefined && album.titelfoto === foto.id);

  function zuAlbum() {
    if (foto) zustand.albumWahl = { fotos: [foto.id] };
  }

  function ausAlbum() {
    if (album && foto) zustand.ausAlbumEntfernen(album.id, [foto.id]);
  }

  const imPapierkorb = $derived(zustand.ansicht.art === "papierkorb");

  function herz() {
    if (foto && !imPapierkorb) zustand.favoritSetzen([foto.id], !foto.fav);
  }

  function inPapierkorb() {
    if (foto) zustand.inPapierkorb([foto.id]);
  }

  function schlagwoerter() {
    if (foto) zustand.schlagwortDialog = [foto.id];
  }

  function taste(e: KeyboardEvent) {
    const ziel = e.target as HTMLElement;
    // Der Schieber im Video spult selbst mit den Pfeiltasten
    if (ziel instanceof HTMLInputElement && ziel.type === "range" && /^(Arrow|Page|Home|End)/.test(e.key)) return;
    if (istVideo && spieler) {
      if (e.key === " " && !ziel.closest("button")) spieler.umschalten();
      else if (e.shiftKey && e.key === "ArrowLeft") spieler.springen(-10);
      else if (e.shiftKey && e.key === "ArrowRight") spieler.springen(10);
      else if (e.key === "m" || e.key === "M") spieler.tonUmschalten();
      if (e.key === " " || e.key === "m" || e.key === "M" || (e.shiftKey && /^Arrow(Left|Right)$/.test(e.key))) {
        if (e.key !== " " || !ziel.closest("button")) {
          e.preventDefault();
          e.stopPropagation();
        }
        return;
      }
    }
    if (e.key === "+" || e.key === "=") zoomSetzen(zoom * SCHRITT);
    else if (e.key === "-") zoomSetzen(zoom / SCHRITT);
    else if (e.key === "0") zoomSetzen(1);
    else if (e.key === "Escape" && zoom > 1) zoomSetzen(1);
    else if (e.key === "Delete" && !vollbild) {
      if (album) ausAlbum();
      else if (imPapierkorb && foto) zustand.papierkorbLeeren([foto.id]);
      else inPapierkorb();
    }
    else if (e.key === "ArrowLeft") zurueck();
    else if (e.key === "ArrowRight") weiter();
    else if (e.key === "Escape") {
      // Handy (Zurück-Taste): Vollbild ist dort der Normalfall – also gleich schließen
      if (vollbild && !zustand.handy) vollbildSetzen(false);
      else schliessen();
    } else if (e.key === "f" || e.key === "F" || e.key === "F11") vollbildSetzen(!vollbild);
    else if ((e.key === "i" || e.key === "I") && !vollbild) detailsUmschalten();
    else if (e.key === "h" || e.key === "H") herz();
    else if (e.key === "Home") index = 0;
    else if (e.key === "End") index = fotos.length - 1;
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  // Zeiger: Wischen (Finger), Verschieben (vergrößert, Maus oder Finger), Zwei-Finger-Zoom, Doppeltippen
  const zeiger = new Map<number, { x: number; y: number }>();
  /** `verhaeltnis`: jetziger Fingerabstand zum Anfang (< 1 = Finger zusammengezogen) */
  let pinch: { abstand: number; zoom: number; verhaeltnis: number } | null = null;
  let ziehen: { x: number; y: number; vx: number; vy: number; bewegt: boolean } | null = null;
  let zieht = $state(false);
  let startX: number | null = null;
  let startY = 0;
  let letztesTippen = { zeit: 0, x: 0, y: 0 };

  function zweiZeiger() {
    const [a, b] = [...zeiger.values()];
    return { abstand: Math.hypot(a.x - b.x, a.y - b.y), x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  }

  function zeigerRunter(e: PointerEvent) {
    if ((e.target as HTMLElement).closest("button, input, .video-leiste")) return; // Knöpfe auf dem Foto, Video-Leiste
    if (e.pointerType === "mouse" && e.button !== 0) return;
    zeiger.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (zeiger.size === 2) {
      pinch = { abstand: Math.max(1, zweiZeiger().abstand), zoom, verhaeltnis: 1 };
      startX = null;
      ziehen = null;
      zieht = false;
      return;
    }
    if (zeiger.size > 2) return;
    if (zoom > 1) {
      ziehen = { x: e.clientX, y: e.clientY, vx, vy, bewegt: false };
      zieht = true;
      buehne?.setPointerCapture(e.pointerId);
      return;
    }
    if (e.pointerType === "mouse") return; // ohne Vergrößerung nutzt man mit der Maus die Knöpfe
    startX = e.clientX;
    startY = e.clientY;
  }

  function zeigerBewegen(e: PointerEvent) {
    if (!zeiger.has(e.pointerId)) return;
    zeiger.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pinch && zeiger.size >= 2) {
      const z = zweiZeiger();
      pinch.verhaeltnis = z.abstand / pinch.abstand;
      zoomSetzen(pinch.zoom * pinch.verhaeltnis, z.x, z.y);
    } else if (ziehen) {
      const dx = e.clientX - ziehen.x;
      const dy = e.clientY - ziehen.y;
      if (Math.abs(dx) + Math.abs(dy) > 4) ziehen.bewegt = true;
      vx = ziehen.vx + dx;
      vy = ziehen.vy + dy;
      begrenzen();
    }
  }

  function zeigerAbbrechen(e: PointerEvent) {
    zeiger.delete(e.pointerId);
    if (zeiger.size < 2) pinch = null;
    ziehen = null;
    zieht = false;
    startX = null;
  }

  function tippen(e: PointerEvent) {
    // Zweimal kurz tippen (Finger): vergrößern bzw. wieder ganzes Foto.
    // Handy im Vollbild (Wunsch des Nutzers): Symbolleisten ein-/ausblenden – vergrößert wird mit zwei Fingern.
    if (e.pointerType !== "mouse") {
      const jetzt = performance.now();
      if (jetzt - letztesTippen.zeit < 320 && Math.hypot(e.clientX - letztesTippen.x, e.clientY - letztesTippen.y) < 40) {
        letztesTippen.zeit = 0;
        if (zustand.handy && vollbild) leiste = !leiste;
        else doppelt(e.clientX, e.clientY);
        return;
      }
      letztesTippen = { zeit: jetzt, x: e.clientX, y: e.clientY };
    }
    steuerungZeigen(); // Tippen im Vollbild zeigt die Knöpfe
  }

  function zeigerHoch(e: PointerEvent) {
    if (!zeiger.delete(e.pointerId)) return;
    if (pinch) {
      // Finger zusammenziehen, obwohl das ganze Foto schon zu sehen ist: Vollbild beenden (statt eines Knopfes);
      // auf dem Handy nur hochkant – quer gibt es nur das Vollbild
      if (vollbild && pinch.zoom <= 1 && pinch.verhaeltnis < 0.75 && !(zustand.handy && quer.matches)) vollbildSetzen(false);
      if (zeiger.size < 2) pinch = null;
      startX = null;
      return;
    }
    if (ziehen) {
      const bewegt = ziehen.bewegt;
      ziehen = null;
      zieht = false;
      if (!bewegt) tippen(e);
      return;
    }
    if (startX === null) return;
    const dx = e.clientX - startX;
    const dy = e.clientY - startY;
    startX = null;
    if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy) * 1.5) {
      if (dx < 0) weiter();
      else zurueck();
    } else if (dy > 120 && Math.abs(dy) > Math.abs(dx) * 1.5) {
      schliessen(); // nach unten wischen schließt, wie auf dem Handy
    } else if (Math.abs(dx) < 10 && Math.abs(dy) < 10) {
      tippen(e);
    }
  }
</script>

<div
  class="grossansicht"
  bind:this={wurzel}
  tabindex="-1"
  role="dialog"
  aria-modal="true"
  aria-label={details ? datumLang(details.zeit) : T.programmName}
  onkeydown={taste}
  onpointermove={(e) => {
    if (e.pointerType === "mouse") steuerungZeigen();
  }}
  class:vollbild
  class:steuerung
  class:handy={zustand.handy}
  class:leiste={zustand.handy && vollbild && leiste}
>
  <div class="oben">
    {#if vollbild && !(zustand.handy && leiste)}
      <button type="button" class="knopf" onclick={() => vollbildSetzen(false)}>
        <Minimize size={28} aria-hidden={true} /><span>{T.knoepfe.vollbildBeenden}</span>
      </button>
      <span class="position">{T.grossansicht.vollbildHinweis}</span>
    {:else}
      <div class="gruppe">
        <button type="button" class="knopf" onclick={schliessen}>
          <X size={28} aria-hidden={true} /><span>{T.knoepfe.schliessen}</span>
        </button>
        {#if !vollbild}
          <button type="button" class="knopf" onclick={() => vollbildSetzen(true)}>
            <Maximize size={26} aria-hidden={true} /><span>{T.knoepfe.vollbild}</span>
          </button>
        {/if}
        {#if !imPapierkorb && fotos.length > 1}
          <button type="button" class="knopf" onclick={() => zustand.diashowStarten(index)}>
            <Presentation size={26} aria-hidden={true} /><span>{T.diashow.abHier}</span>
          </button>
        {/if}
        <!-- Auf dem Handy vergrößert man mit zwei Fingern -->
        {#if !gezoomt && !istVideo && !zustand.handy}
          <button type="button" class="knopf" title={T.grossansicht.zoomHinweis} onclick={() => zoomSetzen(SCHRITT)}>
            <ZoomIn size={26} aria-hidden={true} /><span>{T.grossansicht.vergroessern}</span>
          </button>
        {/if}
      </div>
      <div class="gruppe rechts-oben">
        {#if imPapierkorb}
          <button type="button" class="knopf" onclick={() => foto && zustand.ausPapierkorb([foto.id])}>
            <Undo2 size={26} aria-hidden={true} /><span>{T.knoepfe.zurueckholen}</span>
          </button>
          <button type="button" class="knopf gefahr" onclick={() => foto && zustand.papierkorbLeeren([foto.id])}>
            <Trash size={26} aria-hidden={true} /><span>{T.knoepfe.endgueltigLoeschen}</span>
          </button>
        {:else}
        {#if !istVideo}
          <button type="button" class="knopf" onclick={() => foto && (zustand.bearbeiten = { id: foto.id, endung: details?.endung ?? "" })}>
            <SlidersHorizontal size={26} aria-hidden={true} /><span>{T.bearbeiten.knopf}</span>
          </button>
        {/if}
        <button type="button" class="knopf herz" class:an={foto?.fav} aria-pressed={foto?.fav ?? false} onclick={herz}>
          <Heart size={26} fill={foto?.fav ? "currentColor" : "none"} aria-hidden={true} /><span>{foto?.fav ? T.favoriten.herzAn : T.favoriten.herzAus}</span>
        </button>
        {#if album}
          <button type="button" class="knopf" onclick={ausAlbum}>
            <FolderMinus size={26} aria-hidden={true} /><span>{T.knoepfe.ausAlbumEntfernen}</span>
          </button>
          <button
            type="button"
            class="knopf"
            disabled={istTitelbild}
            onclick={() => album && foto && zustand.titelbildSetzen(album.id, foto.id)}
          >
            <ImageUp size={26} aria-hidden={true} /><span>{istTitelbild ? T.alben.titelbild : T.knoepfe.alsTitelbild}</span>
          </button>
        {/if}
        <button type="button" class="knopf" onclick={inPapierkorb}>
          <Trash size={26} aria-hidden={true} /><span>{T.knoepfe.inPapierkorb}</span>
        </button>
        {/if}
        <span class="position">{T.grossansicht.position(index + 1, fotos.length)}</span>
      </div>
    {/if}
  </div>

  <div class="mitte">
  <div
    class="buehne"
    class:gezoomt
    class:zieht
    bind:this={buehne}
    bind:clientWidth={bw}
    bind:clientHeight={bh}
    onpointerdown={zeigerRunter}
    onpointermove={zeigerBewegen}
    onpointerup={zeigerHoch}
    onpointercancel={zeigerAbbrechen}
    ondblclick={(e) => {
      // Finger werden in tippen() behandelt (manche Handys melden Doppeltippen zusätzlich als Doppelklick)
      if (!zustand.handy && !istVideo && !(e.target as HTMLElement).closest("button")) doppelt(e.clientX, e.clientY);
    }}
    role="presentation"
  >
    {#if foto}
      {#key foto.id}
        {#if istVideo}
          <VideoSpieler
            bind:this={spieler}
            id={foto.id}
            dauer={foto.dauer ?? 0}
            beschriftung={details ? datumLang(details.zeit) : ""}
          />
        {:else if fehler}
          <div class="fehler">
            <ImageOff size={64} aria-hidden={true} />
            <p>{T.grossansicht.nichtAnzeigbar}</p>
          </div>
        {:else}
          <div class="zoombar" style:transform={lage ? null : `translate(${vx}px, ${vy}px) scale(${zoom})`}>
            {#if !geladen && foto.v === 1}
              <img class="bild unscharf" src={vorschauAdresse(foto.id)} alt="" draggable="false" />
            {/if}
            <img
              class="bild"
              class:versteckt={!geladen}
              class:genau={lage !== null}
              style:width={lage ? `${lage.w}px` : null}
              style:height={lage ? `${lage.h}px` : null}
              style:left={lage ? `${lage.x}px` : null}
              style:top={lage ? `${lage.y}px` : null}
              src={originalAdresse(foto.id)}
              alt={details ? datumLang(details.zeit) : ""}
              draggable="false"
              onload={(e) => {
                const img = e.currentTarget as HTMLImageElement;
                nw = img.naturalWidth;
                nh = img.naturalHeight;
                geladen = true;
              }}
              onerror={() => (fehler = true)}
            />
          </div>
        {/if}
      {/key}
    {/if}

    {#if tagBanner}
      <div class="tag-banner" role="status">{tagBanner}</div>
    {/if}

    <!-- Auf dem Handy wird gewischt – dort braucht es die Knöpfe nicht (Wunsch des Nutzers) -->
    {#if !zustand.handy}
      <button type="button" class="pfeil links" onclick={zurueck} disabled={index === 0 && !randVor}>
        <ChevronLeft size={40} aria-hidden={true} /><span>{index === 0 && randVor ? randVor : T.knoepfe.vorheriges}</span>
      </button>
      <button type="button" class="pfeil rechts" onclick={weiter} disabled={index >= fotos.length - 1 && !randNach}>
        <span>{index >= fotos.length - 1 && randNach ? randNach : T.knoepfe.naechstes}</span><ChevronRight size={40} aria-hidden={true} />
      </button>
    {/if}

    {#if gezoomt && !zustand.handy}
      <div class="zoomleiste" role="group" aria-label={T.grossansicht.zoomBeschriftung}>
        <button type="button" class="knopf" onclick={() => zoomSetzen(zoom / SCHRITT)}>
          <ZoomOut size={24} aria-hidden={true} /><span>{T.grossansicht.kleiner}</span>
        </button>
        <span class="zoomstufe" aria-live="polite">{T.grossansicht.zoomStufe(Math.round(zoom * 100))}</span>
        <button type="button" class="knopf" disabled={zoom >= MAX_ZOOM} onclick={() => zoomSetzen(zoom * SCHRITT)}>
          <ZoomIn size={24} aria-hidden={true} /><span>{T.grossansicht.groesser}</span>
        </button>
        <button type="button" class="knopf" onclick={() => zoomSetzen(1)}>
          <Shrink size={24} aria-hidden={true} /><span>{T.grossansicht.ganzesFoto}</span>
        </button>
      </div>
    {/if}
  </div>
  {#if detailsOffen && details && !vollbild}
    <FotoDetailsBereich {details} />
  {/if}
  </div>

  <div class="info">
    <div class="info-text">
      {#if details}
        <div class="zeile">
          <Calendar size={26} aria-hidden={true} />
          <span>
            <strong>{datumLang(details.zeit)}</strong>
            {#if details.zeit_vorher}
              <span class="leise"> – {T.vonHand.vonHandGeaendert}</span>
            {:else if !details.zeit_aus_aufnahme}
              <span class="leise"> – {T.grossansicht.datumAusDatei}</span>
            {/if}
          </span>
        </div>
        {#if details.dauer !== undefined}
          <div class="zeile leise">
            <Film size={26} aria-hidden={true} />
            <span>{T.video.zeile(dauerText(details.dauer))}</span>
          </div>
        {/if}
        {#if details.beschreibung}
          <div class="zeile beschreibung">
            <NotebookPen size={26} aria-hidden={true} />
            <span>{details.beschreibung}</span>
          </div>
        {/if}
        {#if details.ort && ortName(details.ort)}
          <div class="zeile leise">
            <MapPin size={26} aria-hidden={true} />
            <span>{ortName(details.ort)}</span>
          </div>
        {/if}
        {#if kurzzeile(details.kamera)}
          <div class="zeile leise nebensache">
            <Camera size={26} aria-hidden={true} />
            <span>{kurzzeile(details.kamera)}</span>
          </div>
        {/if}
        {#if details.alben.length > 0}
          <div class="zeile leise nebensache">
            <BookImage size={26} aria-hidden={true} />
            <span>{T.grossansicht.inAlben} {details.alben.map((a) => a.name).join(" · ")}</span>
          </div>
        {/if}
        {#if details.schlagwoerter.length > 0}
          <div class="zeile leise nebensache">
            <Tag size={26} aria-hidden={true} />
            <span>{T.grossansicht.schlagwoerter}: {details.schlagwoerter.map((s) => s.name).join(" · ")}</span>
          </div>
        {/if}
      {/if}
    </div>
    <div class="info-knoepfe">
    {#if !imPapierkorb}
      <button type="button" class="knopf" onclick={schlagwoerter}>
        <Tags size={26} aria-hidden={true} /><span>{T.knoepfe.schlagwoerter}</span>
      </button>
      <button type="button" class="knopf" onclick={zuAlbum}>
        <ListPlus size={26} aria-hidden={true} /><span>{T.knoepfe.zuAlbum}</span>
      </button>
      <button type="button" class="knopf" onclick={() => foto && (zustand.weitergebenDialog = [foto.id])}>
        <Share2 size={26} aria-hidden={true} /><span>{zustand.handy ? T.weitergeben.knopfHandy : T.weitergeben.knopf}</span>
      </button>
      <button type="button" class="knopf" onclick={() => foto && (zustand.druckDialog = [foto.id])}>
        <Printer size={26} aria-hidden={true} /><span>{T.drucken.knopf}</span>
      </button>
    {/if}
    {#if !vollbild}
      <button type="button" class="knopf" aria-pressed={detailsOffen} onclick={detailsUmschalten}>
        <Info size={26} aria-hidden={true} /><span>{detailsOffen ? T.knoepfe.detailsSchliessen : T.knoepfe.details}</span>
      </button>
    {/if}
    </div>
  </div>
</div>

<style>
  .grossansicht {
    position: fixed;
    inset: 0;
    z-index: 40;
    display: flex;
    flex-direction: column;
    background: #000;
    color: #fff;
    outline: none;
    --linie: #6b7280;
    /* Handy: Uhrzeit-Leiste, Kamera-Aussparung und Gestenleiste freihalten (auf dem PC 0) */
    padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
  }
  .oben {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    padding: 12px 16px;
  }
  .position {
    font-size: var(--schrift);
    color: #e5e7eb;
  }
  .knopf,
  .pfeil {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: var(--knopf-hoehe);
    padding: 0 18px;
    border-radius: var(--rundung);
    border: 2px solid #9ca3af;
    background: rgba(30, 30, 30, 0.85);
    color: #fff;
    font-weight: 700;
    cursor: pointer;
    touch-action: manipulation;
  }
  .knopf.gefahr {
    border-color: #ff8a80;
    color: #ffb4ab;
  }
  .herz.an {
    border-color: #ff4d6d;
  }
  .herz.an :global(svg) {
    color: #ff4d6d;
  }
  .knopf:disabled {
    opacity: 0.6;
    cursor: default;
  }
  .knopf:hover:not(:disabled),
  .pfeil:hover:not(:disabled) {
    background: rgba(70, 70, 70, 0.95);
  }
  .buehne {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    touch-action: none;
    overflow: hidden;
  }
  .buehne.gezoomt {
    cursor: grab;
  }
  .buehne.zieht {
    cursor: grabbing;
  }
  .zoombar {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    /* Kein will-change: sonst bleibt das vergrößerte Foto unscharf (es würde nur das kleine Bild hochgezogen) */
    transform-origin: center center;
  }
  .zoombar img {
    user-select: none;
    -webkit-user-drag: none;
  }
  .zoomleiste {
    position: absolute;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px;
    border-radius: calc(var(--rundung) + 8px);
    background: rgba(0, 0, 0, 0.7);
    cursor: default;
  }
  .zoomstufe {
    min-width: 4.5em;
    text-align: center;
    font-weight: 700;
  }
  .tag-banner {
    position: absolute;
    top: 16px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 1;
    padding: 10px 22px;
    border-radius: 24px;
    background: rgba(0, 0, 0, 0.8);
    border: 2px solid #9ca3af;
    font-size: var(--schrift-gross);
    font-weight: 700;
    pointer-events: none;
  }
  .bild {
    position: absolute;
    /* Wie auf dem Handy: Foto füllt den verfügbaren Platz (Seitenverhältnis bleibt) */
    width: calc(100% - 32px);
    height: 100%;
    object-fit: contain;
    image-orientation: from-image;
  }
  .bild.genau {
    max-width: none;
    max-height: none;
    object-fit: fill;
  }
  .unscharf {
    filter: blur(6px);
  }
  .versteckt {
    opacity: 0;
  }
  .pfeil {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    padding: 0 14px;
  }
  .pfeil:disabled {
    opacity: 0;
    pointer-events: none;
  }
  .links {
    left: 16px;
  }
  .rechts {
    right: 16px;
  }
  .fehler {
    text-align: center;
    max-width: 520px;
    font-size: var(--schrift-gross);
  }
  .mitte {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .info {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 12px 16px;
    min-height: calc(64px * var(--schrift-faktor));
    padding: 12px 24px 14px;
    background: #111;
    border-top: 1px solid #333;
  }
  .info-text {
    flex: 1 1 320px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .zeile {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .zeile.beschreibung span {
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    white-space: pre-line;
  }
  .zeile span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .leise {
    color: #d1d5db;
  }
  .gruppe {
    display: flex;
    gap: 12px;
    align-items: center;
    flex-wrap: wrap;
  }
  .rechts-oben {
    justify-content: flex-end;
    margin-left: auto;
  }
  .info-knoepfe {
    display: contents;
  }

  /* ---- Handy hochkant: Knöpfe in je einer Reihe zum Wischen, das Foto bekommt den Platz ---- */
  @media (max-width: 700px) {
    .oben,
    .info-knoepfe {
      display: flex;
      flex-wrap: nowrap;
      justify-content: flex-start;
      overflow-x: auto;
      scrollbar-width: none;
      gap: 8px;
    }
    .oben {
      padding: 8px 10px;
    }
    .gruppe {
      flex-wrap: nowrap;
      flex: none;
      gap: 8px;
    }
    .rechts-oben {
      margin-left: 0;
    }
    .knopf {
      flex: none;
      padding: 0 12px;
      white-space: nowrap;
    }
    .position {
      white-space: nowrap;
      padding-right: 8px;
    }
    .pfeil {
      top: auto;
      bottom: 10px;
      transform: none;
      min-height: 48px;
      padding: 0 10px;
      background: rgba(0, 0, 0, 0.55);
    }
    .links {
      left: 10px;
    }
    .rechts {
      right: 10px;
    }
    .bild {
      width: 100%;
    }
    .info {
      flex-direction: column;
      align-items: stretch;
      flex-wrap: nowrap;
      gap: 8px;
      padding: 8px 10px 10px;
    }
    .info-text {
      flex: none;
    }
    .nebensache {
      display: none;
    }
    .mitte {
      flex-direction: column;
    }
  }

  /* ---- Vollbild: nur das Foto, Knöpfe erscheinen kurz bei Mausbewegung/Tippen ---- */
  .vollbild .info {
    display: none;
  }
  /* Das Foto reicht bis an den Rand (auf dem Handy auch unter Kamera-Aussparung und Gestenleiste) */
  .grossansicht.vollbild {
    padding: 0;
  }
  /* Handy: im Vollbild weder Knöpfe noch Tipps – beenden mit Finger zusammenziehen oder Zurück (Wunsch des Nutzers) */
  .vollbild.handy:not(.leiste) .oben {
    display: none;
  }
  /* Handy, Vollbild nach Doppeltippen: Symbolleisten liegen über dem Foto (es behält seine Größe), ohne Infos */
  .vollbild.leiste .oben {
    opacity: 1;
    pointer-events: auto;
    padding: calc(12px + env(safe-area-inset-top)) calc(16px + env(safe-area-inset-right)) 28px calc(16px + env(safe-area-inset-left));
  }
  .vollbild.leiste .info {
    display: flex;
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 2;
    min-height: 0;
    border-top: none;
    background: linear-gradient(transparent, rgba(0, 0, 0, 0.7));
    padding: 28px calc(16px + env(safe-area-inset-right)) calc(14px + env(safe-area-inset-bottom)) calc(16px + env(safe-area-inset-left));
  }
  /* … nur das Datum (Wunsch des Nutzers), keine weiteren Infos */
  .vollbild.leiste .info-text {
    flex: none;
    text-shadow: 0 1px 3px rgba(0, 0, 0, 0.8);
  }
  .vollbild.leiste .info-text > :not(:first-child),
  .vollbild.leiste .info-text .zeile .leise {
    display: none;
  }
  .vollbild.leiste .info-text .zeile span {
    white-space: normal;
  }
  /* Handy, Ansicht mit Infos: nur Symbole (der Text bleibt für Vorlesehilfen), etwas Abstand zur Gestenleiste */
  .handy .oben .knopf,
  .handy .info-knoepfe .knopf {
    position: relative;
    min-width: 52px;
    justify-content: center;
    padding: 0 12px;
  }
  .handy .oben .knopf > span,
  .handy .info-knoepfe .knopf > span {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .handy .oben .position {
    display: none;
  }
  .grossansicht.handy:not(.vollbild) {
    padding-bottom: calc(env(safe-area-inset-bottom) + 14px);
  }
  .vollbild .oben {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    background: linear-gradient(rgba(0, 0, 0, 0.7), transparent);
    padding: calc(20px + env(safe-area-inset-top)) calc(24px + env(safe-area-inset-right)) 40px calc(24px + env(safe-area-inset-left));
  }
  .vollbild .oben,
  .vollbild .pfeil,
  .vollbild .zoomleiste {
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.3s;
  }
  .vollbild.steuerung .oben,
  .vollbild.steuerung .zoomleiste,
  .vollbild.steuerung .pfeil:not(:disabled) {
    opacity: 1;
    pointer-events: auto;
  }
  .vollbild:not(.steuerung) {
    cursor: none;
  }
  .vollbild :global(.video-leiste) {
    opacity: 0;
    pointer-events: none;
  }
  .vollbild.steuerung :global(.video-leiste) {
    opacity: 1;
    pointer-events: auto;
  }
  .vollbild .bild {
    width: 100%;
  }
</style>
