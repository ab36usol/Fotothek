<script lang="ts">
  // Großansicht: ein Foto bildschirmfüllend, blättern mit Pfeiltasten, Knöpfen oder Wischen; Esc schließt.
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import X from "@lucide/svelte/icons/x";
  import Calendar from "@lucide/svelte/icons/calendar";
  import ImageOff from "@lucide/svelte/icons/image-off";
  import Camera from "@lucide/svelte/icons/camera";
  import Info from "@lucide/svelte/icons/info";
  import BookImage from "@lucide/svelte/icons/book-image";
  import ListPlus from "@lucide/svelte/icons/list-plus";
  import ImageUp from "@lucide/svelte/icons/image-up";
  import FolderMinus from "@lucide/svelte/icons/folder-minus";
  import Heart from "@lucide/svelte/icons/heart";
  import Tag from "@lucide/svelte/icons/tag";
  import Tags from "@lucide/svelte/icons/tags";
  import Trash from "@lucide/svelte/icons/trash";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import { zustand } from "../lib/zustand.svelte";
  import FotoDetailsBereich from "./FotoDetailsBereich.svelte";
  import { kurzzeile } from "../lib/kamera";
  import Maximize from "@lucide/svelte/icons/maximize";
  import Minimize from "@lucide/svelte/icons/minimize";
  import { onDestroy } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { api, originalAdresse, vorschauAdresse, type FotoDetails, type FotoKurz } from "../lib/api";
  import { datumLang } from "../lib/datum";
  import { T } from "../lib/texte";

  interface Props {
    fotos: FotoKurz[];
    index: number;
    onschliessen: () => void;
  }

  let { fotos, index = $bindable(), onschliessen }: Props = $props();

  const foto = $derived(fotos[index]);
  /** Nur die Nummer: ändert sich nicht, wenn z. B. das Herz umgeschaltet wird */
  const fotoId = $derived(foto?.id);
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
  });

  // Angaben laden – auch neu, wenn sich Alben geändert haben
  $effect(() => {
    const id = fotoId;
    zustand.albenStand;
    zustand.schlagwortStand;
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
      if (n >= 0 && n < fotos.length) {
        const img = new Image();
        img.src = originalAdresse(fotos[n].id);
      }
    }
  });

  $effect(() => {
    wurzel?.focus();
  });

  function zurueck() {
    if (index > 0) index -= 1;
  }
  function weiter() {
    if (index < fotos.length - 1) index += 1;
  }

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
  let steuerungTimer: ReturnType<typeof setTimeout> | undefined;

  async function vollbildSetzen(an: boolean) {
    try {
      await getCurrentWindow().setFullscreen(an);
    } catch (e) {
      console.error(e);
    }
    vollbild = an;
    steuerung = false;
    if (an) steuerungZeigen(3500); // anfangs kurz zeigen, wie man wieder herauskommt
    wurzel?.focus();
  }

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
    if (vollbild) getCurrentWindow().setFullscreen(false).catch(() => {});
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
    if (e.key === "Delete" && !vollbild) {
      if (album) ausAlbum();
      else if (imPapierkorb && foto) zustand.papierkorbLeeren([foto.id]);
      else inPapierkorb();
    }
    else if (e.key === "ArrowLeft") zurueck();
    else if (e.key === "ArrowRight") weiter();
    else if (e.key === "Escape") {
      if (vollbild) vollbildSetzen(false);
      else onschliessen();
    } else if (e.key === "f" || e.key === "F" || e.key === "F11") vollbildSetzen(!vollbild);
    else if ((e.key === "i" || e.key === "I") && !vollbild) detailsUmschalten();
    else if (e.key === "h" || e.key === "H") herz();
    else if (e.key === "Home") index = 0;
    else if (e.key === "End") index = fotos.length - 1;
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  // Wischen (Touch oder gedrückte Maus)
  let startX: number | null = null;
  let startY = 0;
  function zeigerRunter(e: PointerEvent) {
    if (e.pointerType === "mouse") return; // mit der Maus nutzt man die Knöpfe
    startX = e.clientX;
    startY = e.clientY;
  }
  function zeigerHoch(e: PointerEvent) {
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
      steuerungZeigen(); // Tippen im Vollbild zeigt die Knöpfe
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
>
  <div class="oben">
    {#if vollbild}
      <button type="button" class="knopf" onclick={() => vollbildSetzen(false)}>
        <Minimize size={28} aria-hidden={true} /><span>{T.knoepfe.vollbildBeenden}</span>
      </button>
      <span class="position">{T.grossansicht.vollbildHinweis}</span>
    {:else}
      <div class="gruppe">
        <button type="button" class="knopf" onclick={schliessen}>
          <X size={28} aria-hidden={true} /><span>{T.knoepfe.schliessen}</span>
        </button>
        <button type="button" class="knopf" onclick={() => vollbildSetzen(true)}>
          <Maximize size={26} aria-hidden={true} /><span>{T.knoepfe.vollbild}</span>
        </button>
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
  <div class="buehne" onpointerdown={zeigerRunter} onpointerup={zeigerHoch} role="presentation">
    {#if foto}
      {#key foto.id}
        {#if fehler}
          <div class="fehler">
            <ImageOff size={64} aria-hidden={true} />
            <p>{T.grossansicht.nichtAnzeigbar}</p>
          </div>
        {:else}
          {#if !geladen && foto.v === 1}
            <img class="bild unscharf" src={vorschauAdresse(foto.id)} alt="" />
          {/if}
          <img
            class="bild"
            class:versteckt={!geladen}
            src={originalAdresse(foto.id)}
            alt={details ? datumLang(details.zeit) : ""}
            onload={() => (geladen = true)}
            onerror={() => (fehler = true)}
          />
        {/if}
      {/key}
    {/if}

    <button type="button" class="pfeil links" onclick={zurueck} disabled={index === 0}>
      <ChevronLeft size={40} aria-hidden={true} /><span>{T.knoepfe.vorheriges}</span>
    </button>
    <button type="button" class="pfeil rechts" onclick={weiter} disabled={index >= fotos.length - 1}>
      <span>{T.knoepfe.naechstes}</span><ChevronRight size={40} aria-hidden={true} />
    </button>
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
            {#if !details.zeit_aus_aufnahme}
              <span class="leise"> – {T.grossansicht.datumAusDatei}</span>
            {/if}
          </span>
        </div>
        {#if kurzzeile(details.kamera)}
          <div class="zeile leise">
            <Camera size={26} aria-hidden={true} />
            <span>{kurzzeile(details.kamera)}</span>
          </div>
        {/if}
        {#if details.alben.length > 0}
          <div class="zeile leise">
            <BookImage size={26} aria-hidden={true} />
            <span>{T.grossansicht.inAlben} {details.alben.map((a) => a.name).join(" · ")}</span>
          </div>
        {/if}
        {#if details.schlagwoerter.length > 0}
          <div class="zeile leise">
            <Tag size={26} aria-hidden={true} />
            <span>{T.grossansicht.schlagwoerter}: {details.schlagwoerter.map((s) => s.name).join(" · ")}</span>
          </div>
        {/if}
      {/if}
    </div>
    {#if !imPapierkorb}
      <button type="button" class="knopf" onclick={schlagwoerter}>
        <Tags size={26} aria-hidden={true} /><span>{T.knoepfe.schlagwoerter}</span>
      </button>
      <button type="button" class="knopf" onclick={zuAlbum}>
        <ListPlus size={26} aria-hidden={true} /><span>{T.knoepfe.zuAlbum}</span>
      </button>
    {/if}
    <button type="button" class="knopf" aria-pressed={detailsOffen} onclick={detailsUmschalten}>
      <Info size={26} aria-hidden={true} /><span>{detailsOffen ? T.knoepfe.detailsSchliessen : T.knoepfe.details}</span>
    </button>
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
    touch-action: pan-y pinch-zoom;
  }
  .bild {
    position: absolute;
    /* Wie auf dem Handy: Foto füllt den verfügbaren Platz (Seitenverhältnis bleibt) */
    width: calc(100% - 32px);
    height: 100%;
    object-fit: contain;
    image-orientation: from-image;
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

  /* ---- Vollbild: nur das Foto, Knöpfe erscheinen kurz bei Mausbewegung/Tippen ---- */
  .vollbild .info {
    display: none;
  }
  .vollbild .oben {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    background: linear-gradient(rgba(0, 0, 0, 0.7), transparent);
    padding: 20px 24px 40px;
  }
  .vollbild .oben,
  .vollbild .pfeil {
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.3s;
  }
  .vollbild.steuerung .oben,
  .vollbild.steuerung .pfeil:not(:disabled) {
    opacity: 1;
    pointer-events: auto;
  }
  .vollbild:not(.steuerung) {
    cursor: none;
  }
  .vollbild .bild {
    width: 100%;
  }
</style>
