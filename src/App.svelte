<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { open } from "@tauri-apps/plugin-dialog";
  import ImagePlus from "@lucide/svelte/icons/image-plus";
  import FolderPlus from "@lucide/svelte/icons/folder-plus";
  import Images from "@lucide/svelte/icons/images";
  import Upload from "@lucide/svelte/icons/upload";
  import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
  import BookImage from "@lucide/svelte/icons/book-image";
  import BookPlus from "@lucide/svelte/icons/book-plus";
  import SquareCheck from "@lucide/svelte/icons/square-check";
  import Check from "@lucide/svelte/icons/check";
  import CheckCheck from "@lucide/svelte/icons/check-check";
  import X from "@lucide/svelte/icons/x";
  import Plus from "@lucide/svelte/icons/plus";
  import ListPlus from "@lucide/svelte/icons/list-plus";
  import FolderMinus from "@lucide/svelte/icons/folder-minus";
  import ImageUp from "@lucide/svelte/icons/image-up";
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import ArrowLeftRight from "@lucide/svelte/icons/arrow-left-right";
  import ArrowBigLeft from "@lucide/svelte/icons/arrow-big-left";
  import ArrowBigRight from "@lucide/svelte/icons/arrow-big-right";
  import Pencil from "@lucide/svelte/icons/pencil";
  import Trash from "@lucide/svelte/icons/trash";
  import ArrowUpDown from "@lucide/svelte/icons/arrow-up-down";
  import FolderInput from "@lucide/svelte/icons/folder-input";
  import ChevronRight from "@lucide/svelte/icons/chevron-right";
  import ChevronLeft from "@lucide/svelte/icons/chevron-left";
  import CalendarDays from "@lucide/svelte/icons/calendar-days";
  import Share2 from "@lucide/svelte/icons/share-2";
  import Printer from "@lucide/svelte/icons/printer";
  import Route from "@lucide/svelte/icons/route";
  import Kalender from "./components/Kalender.svelte";
  import MapIcon from "@lucide/svelte/icons/map";
  import MapPin from "@lucide/svelte/icons/map-pin";
  import OrtWeg from "./components/OrtWeg.svelte";
  import { zerlegen as datumZerlegen, datumKurz, monatsTitel, tagLang } from "./lib/datum";
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import Heart from "@lucide/svelte/icons/heart";
  import HeartOff from "@lucide/svelte/icons/heart-off";
  import Tags from "@lucide/svelte/icons/tags";
  import CalendarClock from "@lucide/svelte/icons/calendar-clock";
  import Presentation from "@lucide/svelte/icons/presentation";
  import Diashow from "./components/Diashow.svelte";
  import Bearbeiten from "./components/Bearbeiten.svelte";
  import MapPinPlus from "@lucide/svelte/icons/map-pin-plus";
  import TagPlus from "@lucide/svelte/icons/tag-plus";
  import Search from "@lucide/svelte/icons/search";
  import SearchX from "@lucide/svelte/icons/search-x";
  import Funnel from "@lucide/svelte/icons/funnel";
  import FunnelX from "@lucide/svelte/icons/funnel-x";
  import Undo2 from "@lucide/svelte/icons/undo-2";
  import Settings from "@lucide/svelte/icons/settings";
  import Menu from "@lucide/svelte/icons/menu";
  import FolderCog from "@lucide/svelte/icons/folder-cog";
  import ChartPie from "@lucide/svelte/icons/chart-pie";

  import Knopf from "./components/Knopf.svelte";
  import FotoRaster from "./components/FotoRaster.svelte";
  import AlbenUebersicht from "./components/AlbenUebersicht.svelte";
  import Grossansicht from "./components/Grossansicht.svelte";
  import Fortschritt from "./components/Fortschritt.svelte";
  import Meldungen from "./components/Meldungen.svelte";
  import Dialoge from "./components/Dialoge.svelte";
  import UnteralbenLeiste from "./components/UnteralbenLeiste.svelte";
  import Rueckblick from "./components/Rueckblick.svelte";
  import SchlagwortUebersicht from "./components/SchlagwortUebersicht.svelte";
  import UnterSchlagwortLeiste from "./components/UnterSchlagwortLeiste.svelte";
  import SuchTreffer from "./components/SuchTreffer.svelte";
  import Einstellungen from "./components/Einstellungen.svelte";
  import Speicherplatz from "./components/Speicherplatz.svelte";
  import Begruessung from "./components/Begruessung.svelte";
  import SpeicherortDialog from "./components/SpeicherortDialog.svelte";
  import { aussehen } from "./lib/aussehen.svelte";
  import { bildschirm } from "./lib/bildschirm.svelte";
  import type { Album } from "./lib/api";
  import { albumZiehen } from "./lib/albumZiehen.svelte";
  import { imKalender, zustand } from "./lib/zustand.svelte";
  import { T, mehrzahl } from "./lib/texte";

  let fokus = $state(0);
  let ziehen = $state(false);
  let raster: HTMLDivElement | undefined = $state();
  let suchfeld: HTMLInputElement | undefined = $state();
  /** Zuletzt angeklicktes Foto (für Auswahl mit Umschalttaste) */
  let letzteAuswahl: number | null = null;

  const BILD_ENDUNGEN = ["jpg", "jpeg", "jpe", "png", "webp", "gif", "heic", "heif", "hif", "mov", "mp4", "m4v"];

  // Handy: „Mehr“ zeigt alle Bereiche (die Leiste links) als ganze Seite
  let mehrOffen = $state(false);
  let untenHoehe = $state(0);
  // Höhe der Leiste unten – auch für Meldungen, die darüber erscheinen sollen
  $effect(() => {
    document.documentElement.style.setProperty("--unten-hoehe", `${untenHoehe}px`);
  });
  $effect(() => {
    // Beim Wechsel der Ansicht schließen – außer beim Tippen in die Suche
    if (zustand.ansicht.art !== "suche") mehrOffen = false;
  });
  $effect(() => {
    if (!bildschirm.schmal) mehrOffen = false;
  });
  const imMehr = $derived(["favoriten", "schlagwoerter", "schlagwort", "suche", "papierkorb", "speicher", "einstellungen"].includes(zustand.ansicht.art));

  /**
   * Zurück-Taste von Android (aus MainActivity.kt): wie Esc – Fenster schließen, Auswahl beenden, eine Ebene nach oben.
   * Rückgabe false: nichts mehr zu schließen → Android legt die App in den Hintergrund.
   */
  function zurueck(): boolean {
    const dialoge = document.querySelectorAll<HTMLDialogElement>("dialog[open]");
    const dialog = dialoge[dialoge.length - 1];
    if (dialog) {
      dialog.dispatchEvent(new Event("cancel", { cancelable: true }));
      return true;
    }
    const esc = () => new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    const ebenen = document.querySelectorAll<HTMLElement>('div[role="dialog"][aria-modal="true"]');
    const ebene = ebenen[ebenen.length - 1];
    if (ebene) {
      const e = esc();
      ebene.dispatchEvent(e);
      return true;
    }
    if (mehrOffen) {
      mehrOffen = false;
      return true;
    }
    const e = esc();
    document.body.dispatchEvent(e);
    if (e.defaultPrevented) return true;
    const a = zustand.ansicht;
    if (a.art === "suche") zustand.suchen("");
    else if (a.art === "album") {
      const eltern = zustand.alben.find((x) => x.id === a.id)?.eltern;
      zustand.zeigen(eltern != null ? { art: "album", id: eltern } : { art: "alben" });
    } else if (a.art === "schlagwort") {
      const ober = zustand.schlagwoerter.find((x) => x.id === a.id)?.eltern;
      zustand.zeigen(ober != null ? { art: "schlagwort", id: ober } : { art: "schlagwoerter" });
    } else if (a.art !== "alle") zustand.zeigen({ art: "alle" });
    else return false;
    return true;
  }

  onMount(() => {
    (window as unknown as { fotothekZurueck?: () => boolean }).fotothekZurueck = zurueck;
    zustand.start().then(() => {
      if (!aussehen.begruesst && !zustand.startFehler) zustand.begruessung = true;
    });
    let aufheben: (() => void) | undefined;
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const t = e.payload.type;
        if (t === "enter" || t === "over") ziehen = true;
        else if (t === "leave") ziehen = false;
        else if (t === "drop") {
          ziehen = false;
          // Detailkarten (.pmtiles) gehen zu den Karten, alles andere zu den Fotos
          const istKarte = (p: string) => p.toLowerCase().endsWith(".pmtiles");
          const karten = e.payload.paths.filter(istKarte);
          if (karten.length) zustand.kartenHinzufuegen(karten);
          const rest = e.payload.paths.filter((p) => !istKarte(p));
          if (rest.length) zustand.fotosHinzufuegen(rest);
        }
      })
      .then((f) => (aufheben = f));
    return () => aufheben?.();
  });

  // Neue Ansicht → oben anfangen
  $effect(() => {
    zustand.ansicht;
    fokus = 0;
    letzteAuswahl = null;
  });

  /** Handy: Suchfeld steht auf der Seite „Mehr“ */
  async function sucheAendern() {
    mehrOffen = true;
    await tick();
    suchfeld?.focus();
  }

  /** Handy: statt Dateien auszuwählen die Fotos des Handys freigeben bzw. Ordner wählen (Fotos bleiben, wo sie sind) */
  function handyFotosHolen(): boolean {
    if (!zustand.handy) return false;
    if (zustand.handy.erlaubnis === "keine") zustand.handyFreigeben();
    else zustand.handyOrdnerDialog = true;
    return true;
  }

  async function fotosWaehlen() {
    if (handyFotosHolen()) return;
    const auswahl = await open({
      title: T.dialog.fotosWaehlen,
      multiple: true,
      directory: false,
      filters: [{ name: T.dialog.bilderFilter, extensions: BILD_ENDUNGEN }],
    });
    if (auswahl) zustand.fotosHinzufuegen(Array.isArray(auswahl) ? auswahl : [auswahl]);
  }

  async function ordnerWaehlen() {
    if (handyFotosHolen()) return;
    const auswahl = await open({ title: T.dialog.ordnerWaehlen, directory: true, multiple: false });
    if (auswahl) zustand.fotosHinzufuegen(Array.isArray(auswahl) ? auswahl : [auswahl]);
  }

  function rasterFokussieren() {
    queueMicrotask(() => raster?.querySelector<HTMLElement>(".scroller")?.focus());
  }

  function grossansichtSchliessen() {
    if (zustand.grossansicht !== null) fokus = zustand.grossansicht;
    zustand.grossansicht = null;
    rasterFokussieren(); // Tastatur-Fokus zurück ins Raster
  }

  // ---------------------------------------------------------------- Auswahl
  const auswahlAnzahl = $derived(zustand.auswahl?.size ?? 0);
  const alleGewaehlt = $derived(auswahlAnzahl > 0 && auswahlAnzahl === zustand.sichtbareFotos.length);

  // Handy (Wunsch des Nutzers): Ist das letzte Foto abgewählt, endet die Auswahl von selbst.
  // Nicht beim Auswählen für ein Album – dort beginnt man ja mit keinem Foto.
  let warGewaehlt = false;
  $effect(() => {
    const n = auswahlAnzahl;
    if (zustand.handy && zustand.auswahl !== null && zustand.auswahlFuer === null && warGewaehlt && n === 0) {
      untrack(() => zustand.auswahlBeenden());
    }
    warGewaehlt = n > 0;
  });

  function auswahlStarten() {
    letzteAuswahl = null;
    zustand.auswahlStarten();
    rasterFokussieren();
  }

  function auswaehlen(index: number, bereich: boolean) {
    if (zustand.auswahl === null) return;
    const liste = zustand.sichtbareFotos;
    const s = new Set(zustand.auswahl);
    if (bereich && letzteAuswahl !== null) {
      const [a, b] = letzteAuswahl < index ? [letzteAuswahl, index] : [index, letzteAuswahl];
      for (let i = a; i <= b; i++) s.add(liste[i].id);
    } else {
      const id = liste[index].id;
      if (s.has(id)) s.delete(id);
      else s.add(id);
    }
    letzteAuswahl = index;
    zustand.auswahlSetzen(s);
  }

  /** Umschalt- oder Strg-Klick auf ein Foto: Auswahl beginnt gleich mit diesem Foto */
  function auswahlMitFoto(index: number) {
    if (zustand.auswahl !== null || zustand.sortieren) return;
    letzteAuswahl = null;
    zustand.auswahlStarten();
    auswaehlen(index, false);
  }

  /** Klick auf ein Monats- oder Tagesdatum: alle Fotos darunter auswählen (startet die Auswahl) – oder wieder abwählen */
  function tagWaehlen(start: number, ende: number) {
    if (zustand.sortieren) return;
    if (zustand.auswahl === null) {
      letzteAuswahl = null;
      zustand.auswahlStarten();
    }
    const ids = zustand.sichtbareFotos.slice(start, ende).map((f) => f.id);
    const s = new Set(zustand.auswahl ?? []);
    const alleDa = ids.every((id) => s.has(id));
    for (const id of ids) {
      if (alleDa) s.delete(id);
      else s.add(id);
    }
    letzteAuswahl = ende - 1;
    zustand.auswahlSetzen(s);
  }

  function alleUmschalten() {
    zustand.auswahlSetzen(alleGewaehlt ? new Set() : new Set(zustand.sichtbareFotos.map((f) => f.id)));
  }

  function gewaehlteIds(): number[] {
    // In der Reihenfolge der Ansicht
    const s = zustand.auswahl ?? new Set<number>();
    const sichtbar = zustand.sichtbareFotos.filter((f) => s.has(f.id)).map((f) => f.id);
    if (zustand.auswahlFuer === null) return sichtbar;
    // Fotos für ein Album: auch die, die man vor einer Suche ausgewählt hat
    const da = new Set(sichtbar);
    return [...sichtbar, ...[...s].filter((id) => !da.has(id))];
  }

  /** Sind alle ausgewählten Fotos Favoriten? */
  const auswahlAlleFav = $derived.by(() => {
    const s = zustand.auswahl;
    if (!s || s.size === 0) return false;
    return zustand.sichtbareFotos.filter((f) => s.has(f.id)).every((f) => f.fav);
  });

  function herzFuerAuswahl() {
    const ids = gewaehlteIds();
    if (ids.length > 0) zustand.favoritSetzen(ids, !auswahlAlleFav, true);
  }

  function schlagwoerterFuerAuswahl() {
    const ids = gewaehlteIds();
    if (ids.length > 0) zustand.schlagwortDialog = ids;
  }

  function herz(id: number, an: boolean) {
    zustand.favoritSetzen([id], an);
  }

  function suchtaste(e: KeyboardEvent) {
    if (e.key === "Escape" && zustand.suchtext !== "") {
      e.preventDefault();
      e.stopPropagation();
      zustand.suchen("");
    } else if (e.key === "Enter" || e.key === "ArrowDown") {
      // Weiter zu den Ergebnissen
      e.preventDefault();
      if (mehrOffen) {
        // Handy: Seite „Mehr“ schließen und die Treffer zeigen (Tastatur verschwindet)
        mehrOffen = false;
        suchfeld?.blur();
      }
      rasterFokussieren();
    }
  }

  function zuAlbumDialog() {
    const fotos = gewaehlteIds();
    if (fotos.length === 0) return;
    zustand.albumWahl = { fotos, danach: () => zustand.auswahlBeenden() };
  }

  async function inZielAlbumLegen() {
    const ziel = zustand.auswahlFuer;
    if (ziel === null || auswahlAnzahl === 0) return;
    if (await zustand.zuAlbenHinzufuegen([ziel], gewaehlteIds())) zustand.auswahlBeenden();
  }

  function titelbildAusAuswahl() {
    const album = zustand.aktuellesAlbum;
    const ids = gewaehlteIds();
    if (album && ids.length === 1) {
      zustand.titelbildSetzen(album.id, ids[0]);
      zustand.auswahlBeenden();
    }
  }

  // ---------------------------------------------------------------- Sortieren
  async function verschieben(von: number, nach: number) {
    fokus = await zustand.verschieben(von, nach);
  }

  async function sortierenStarten() {
    await zustand.sortierenStarten();
    fokus = 0;
    rasterFokussieren();
  }

  // ---------------------------------------------------------------- Tastatur (Esc, Entf)
  function taste(e: KeyboardEvent) {
    if (
      zustand.frage ||
      zustand.namensFrage ||
      zustand.albumWahl ||
      zustand.sortierDialog !== null ||
      zustand.verschiebenDialog !== null ||
      zustand.schlagwortVerschiebenDialog !== null ||
      zustand.schlagwortDialog ||
      zustand.datumDialog ||
      zustand.weitergebenDialog ||
      zustand.druckDialog ||
      zustand.diashow ||
      zustand.bearbeiten ||
      zustand.ortDialog ||
      zustand.filterDialog ||
      zustand.ordnerFrage ||
      zustand.handyOrdnerDialog ||
      zustand.begruessung ||
      zustand.speicherort !== null ||
      zustand.grossansicht !== null
    )
      return;
    // Strg+F: ins Suchfeld
    if (e.ctrlKey && (e.key === "f" || e.key === "F")) {
      e.preventDefault();
      suchfeld?.focus();
      suchfeld?.select();
      return;
    }
    // Tasten in Eingabefeldern gehören dem Feld
    if ((e.target as HTMLElement).closest('input[type="text"], input[type="search"], textarea')) return;
    if (e.key === "Escape") {
      if (zustand.auswahl !== null) zustand.auswahlBeenden();
      else if (zustand.sortieren) zustand.sortieren = false;
      else if (zustand.ansicht.art === "kalender_tag") {
        zustand.zeigen({ art: "kalender_monat", monat: zustand.ansicht.tag.slice(0, 7) });
        e.preventDefault();
        return;
      } else if (zustand.ansicht.art === "ort") {
        zustand.zeigen({ art: "karte" });
        e.preventDefault();
        return;
      } else if (zustand.ansicht.art === "kalender_monat") {
        zustand.kalenderZuletzt = zustand.ansicht.monat;
        zustand.zeigen({ art: "kalender" });
        e.preventDefault();
        return;
      } else return;
      e.preventDefault();
      rasterFokussieren();
    } else if (e.key === "Delete" && zustand.aktuellesAlbum && zustand.auswahl !== null && auswahlAnzahl > 0) {
      e.preventDefault();
      zustand.ausAlbumEntfernen(zustand.aktuellesAlbum.id, gewaehlteIds());
    } else if (e.key === "Delete" && zustand.auswahl !== null && auswahlAnzahl > 0 && zielAlbum === null) {
      e.preventDefault();
      if (imPapierkorb) zustand.papierkorbLeeren(gewaehlteIds());
      else zustand.inPapierkorb(gewaehlteIds());
    }
  }

  const beschaeftigt = $derived(zustand.hinzufuegen !== null || zustand.sicherung !== null);
  const album = $derived(zustand.aktuellesAlbum);
  const imAlbum = $derived(zustand.ansicht.art === "album");
  const imPapierkorb = $derived(zustand.ansicht.art === "papierkorb");
  const auswahlModus = $derived(zustand.auswahl !== null);
  const zielAlbum = $derived(zustand.auswahlFuer !== null ? zustand.albumName(zustand.auswahlFuer) : null);
  const elternAlbum = $derived(album?.eltern != null ? zustand.alben.find((a) => a.id === album.eltern) ?? null : null);
  const unteralben = $derived(album ? zustand.kinder(album.id) : []);
  const mitUnter = $derived(album !== null && zustand.mitUnteralben(album));
  /** Fotos, die im Album gerade zu sehen sind */
  const albumAnzahl = $derived(zustand.albumGeladen ? zustand.albumFotos.length : (album?.anzahl ?? 0));
  /** In der Seitenleiste aufgeklappt: das offene Album und alle darüber */
  const aufgeklappt = $derived(new Set(album ? zustand.pfad(album.id).map((a) => a.id) : []));

  const titel = $derived.by(() => {
    if (zielAlbum !== null) return T.auswahl.fuerAlbum(zielAlbum);
    if (auswahlModus) return T.auswahl.titel(auswahlAnzahl);
    if (zustand.sortieren) return T.sortieren.titel;
    if (zustand.ansicht.art === "alben") return T.navigation.alben;
    if (zustand.ansicht.art === "album") return album?.name ?? "";
    if (zustand.ansicht.art === "favoriten") return T.navigation.favoriten;
    if (zustand.ansicht.art === "schlagwoerter") return T.navigation.schlagwoerter;
    if (zustand.ansicht.art === "schlagwort") return zustand.aktuellesSchlagwort?.name ?? "";
    if (zustand.ansicht.art === "suche") return T.suche.titel(zustand.suchtext.trim());
    if (zustand.ansicht.art === "papierkorb") return T.navigation.papierkorb;
    if (zustand.ansicht.art === "einstellungen") return T.navigation.einstellungen;
    if (zustand.ansicht.art === "speicher") return T.navigation.speicherplatz;
    if (zustand.ansicht.art === "kalender") return T.kalender.titel;
    if (zustand.ansicht.art === "karte") return T.karte.titel;
    if (zustand.ansicht.art === "ort") return zustand.ansicht.weg[zustand.ansicht.weg.length - 1]?.name ?? T.karte.titel;
    if (zustand.ansicht.art === "kalender_monat") return monatsTitel(datumZerlegen(zustand.ansicht.monat));
    if (zustand.ansicht.art === "kalender_tag") return tagTitel(zustand.ansicht.tag);
    return T.navigation.alleFotos;
  });

  const untertitel = $derived.by(() => {
    if (zielAlbum !== null) return auswahlAnzahl > 0 ? T.auswahl.titel(auswahlAnzahl) : null;
    if (auswahlModus) return album?.name ?? null;
    if (zustand.sortieren) return album?.name ?? null;
    if (zustand.ansicht.art === "album" && album) {
      const teile: string[] = [];
      if (unteralben.length === 0) teile.push(T.alben.anzahl(albumAnzahl));
      else {
        teile.push(T.alben.kachelText(albumAnzahl, unteralben.length).split(" · ")[0] + (mitUnter ? ` (${T.alben.mitUnteralben})` : ""));
        teile.push(T.alben.anzahlUnteralben(unteralben.length));
      }
      if (album.sortiert_nach !== "eigene" && albumAnzahl >= 2) {
        const art = T.sortierung.arten[album.sortiert_nach];
        teile.push(T.sortierung.untertitel(art.name, album.umgekehrt ? art.umgekehrt : art.normal));
      }
      return teile.join(" · ");
    }
    if (zustand.ansicht.art === "papierkorb")
      return zustand.papierkorbGeladen && zustand.papierkorbFotos.length > 0 ? mehrzahl(zustand.papierkorbFotos.length, "Foto", "Fotos") : null;
    if (zustand.ansicht.art === "schlagwoerter")
      return zustand.schlagwoerter.length > 0 ? mehrzahl(zustand.schlagwoerter.length, "Schlagwort", "Schlagwörter") : null;
    if (zustand.ansicht.art === "kalender" && zustand.kalenderGeladen && zustand.kalenderTage.length > 0)
      return T.kalender.monatInfo(
        zustand.kalenderTage.reduce((s, t) => s + t.anzahl, 0),
        zustand.kalenderTage.length,
      );
    if (zustand.ansicht.art === "kalender_monat") {
      const m = zustand.kalenderMonate.find((x) => x.monat === (zustand.ansicht as { monat: string }).monat);
      return m ? T.kalender.monatInfo(m.anzahl, m.tage) : null;
    }
    if (zustand.ansicht.art === "karte" && zustand.kartenDaten)
      return T.karte.untertitel(zustand.kartenDaten.fotos.length, zustand.kartenDaten.ohne_ort);
    if (zustand.ansicht.art === "ort") {
      const teile = zustand.ansicht.weg.slice(0, -1).map((s) => s.name);
      const weg = teile.length ? teile.join(" › ") : null;
      const zahl = zustand.abfrageGeladen && zustand.abfrageFotos.length > 0 ? mehrzahl(zustand.abfrageFotos.length, "Foto", "Fotos") : null;
      return [weg, zahl].filter(Boolean).join(" · ") || null;
    }
    if (zustand.ansicht.art === "kalender_tag")
      return zustand.abfrageGeladen && zustand.abfrageFotos.length > 0 ? mehrzahl(zustand.abfrageFotos.length, "Foto", "Fotos") : null;
    if (zustand.hatFilter) {
      const teile: string[] = [];
      if (!zustand.brauchtAbfrage) {
        if (zustand.geladen && zustand.fotos.length > 0) teile.push(mehrzahl(zustand.fotos.length, "Foto", "Fotos"));
      } else if (zustand.abfrageGeladen) {
        const mitUnteren = zustand.ansicht.art === "schlagwort" && unterSchlagwoerter.length > 0;
        teile.push(mehrzahl(zustand.abfrageFotos.length, "Foto", "Fotos") + (mitUnteren ? ` (${T.schlagwoerter.mitUnteren})` : ""));
      }
      const st = zustand.alleSortierung;
      if (!(st.nach === "datum" && st.umgekehrt) && teile.length > 0) {
        const art = T.sortierung.arten[st.nach];
        teile.push(T.sortierung.untertitel(art.name, st.umgekehrt ? art.umgekehrt : art.normal));
      }
      return teile.length > 0 ? teile.join(" · ") : null;
    }
    return null;
  });

  /** „Samstag, 6. Juli 2024“ */
  const tagTitel = tagLang;

  // Kalender: Nachbarn zum Blättern
  const kalMonat = $derived(zustand.ansicht.art === "kalender_monat" ? zustand.ansicht.monat : null);
  const kalMonatVor = $derived(kalMonat && zustand.kalenderGeladen ? zustand.kalenderMonatDaneben(kalMonat, -1) : null);
  const kalMonatNach = $derived(kalMonat && zustand.kalenderGeladen ? zustand.kalenderMonatDaneben(kalMonat, 1) : null);
  const kalTag = $derived(zustand.ansicht.art === "kalender_tag" ? zustand.ansicht.tag : null);
  const kalTagVor = $derived(kalTag && zustand.kalenderGeladen ? zustand.kalenderTagDaneben(kalTag, -1) : null);
  const kalTagNach = $derived(kalTag && zustand.kalenderGeladen ? zustand.kalenderTagDaneben(kalTag, 1) : null);

  function kalenderMonatZeigen(monat: string) {
    zustand.kalenderZuletzt = null;
    zustand.zeigen({ art: "kalender_monat", monat });
  }

  function kalenderTagZeigen(tag: string) {
    zustand.kalenderZuletzt = tag;
    zustand.zeigen({ art: "kalender_tag", tag });
  }

  /** Unter-Schlagwörter des offenen Schlagworts */
  const unterSchlagwoerter = $derived(zustand.ansicht.art === "schlagwort" ? zustand.schlagwortBaum.kinder(zustand.ansicht.id) : []);
  /** Übergeordnetes Schlagwort (für „Zurück“) */
  const oberSchlagwort = $derived(
    zustand.aktuellesSchlagwort?.eltern != null ? zustand.schlagwortBaum.get(zustand.aktuellesSchlagwort.eltern) ?? null : null,
  );

  /** Aktive Filter als Chips (ein Klick entfernt den Filter) */
  const filterChips = $derived.by(() => {
    const f = zustand.filter;
    const c: { text: string; weg: () => void }[] = [];
    const wortNamen = (ids: number[]) => ids.map((id) => zustand.schlagwortName(id)).filter((n) => n !== "");
    const albumNamen = (ids: number[]) => ids.map((id) => zustand.albumName(id)).filter((n) => n !== "");
    if (f.schlagwoerter_mit.length > 0)
      c.push({ text: T.filter.chipMit(wortNamen(f.schlagwoerter_mit), f.schlagwoerter_alle), weg: () => zustand.filterSetzen({ schlagwoerter_mit: [] }) });
    if (f.schlagwoerter_ohne.length > 0)
      c.push({ text: T.filter.chipOhne(wortNamen(f.schlagwoerter_ohne)), weg: () => zustand.filterSetzen({ schlagwoerter_ohne: [] }) });
    if (f.alben_ohne.length > 0) c.push({ text: T.filter.chipAlbenOhne(albumNamen(f.alben_ohne)), weg: () => zustand.filterSetzen({ alben_ohne: [] }) });
    if (f.sterne_min !== null) c.push({ text: T.filter.mindestens(f.sterne_min), weg: () => zustand.filterSetzen({ sterne_min: null }) });
    if (f.kamera !== null) c.push({ text: T.filter.chipKamera(f.kamera), weg: () => zustand.filterSetzen({ kamera: null }) });
    if (f.objektiv !== null) c.push({ text: T.filter.chipObjektiv(f.objektiv), weg: () => zustand.filterSetzen({ objektiv: null }) });
    if (f.brennweite !== null) {
      const bw = T.filter.brennweiten[f.brennweite];
      c.push({ text: T.filter.chipBrennweite(`${bw.name} (${bw.text})`), weg: () => zustand.filterSetzen({ brennweite: null }) });
    }
    return c;
  });

  /** Knöpfe für Ansichten mit Filter (Alle Fotos, Favoriten, Schlagwort, Suche) */
  const hatFotos = $derived(zustand.sichtbareFotos.length > 0);
  /** Ansichten mit Fotoraster, aus denen eine Diashow startet */
  const MIT_DIASHOW = ["alle", "album", "favoriten", "schlagwort", "suche", "kalender_tag", "ort"];

  const hinweis = $derived(
    !aussehen.hinweise
      ? null
      : auswahlModus
      ? T.auswahl.hinweis
      : zustand.sortieren
        ? T.sortieren.hinweis
        : imPapierkorb && zustand.papierkorbFotos.length > 0
          ? T.papierkorb.hinweis
          : zustand.ansicht.art === "kalender" && zustand.kalenderTage.length > 0
            ? T.kalender.hinweisJahre
            : zustand.ansicht.art === "kalender_monat"
              ? T.kalender.hinweisMonat
              : zustand.ansicht.art === "karte" && aussehen.kartenHinweis
                ? T.karte.hinweis
                : zustand.ansicht.art === "ort" && zustand.sichtbareFotos.length > 0 && aussehen.kartenHinweis
                  ? T.karte.hinweisOrt
                  : null,
  );
  /** Der Kartenhinweis lässt sich wegklicken (wieder einschalten in den Einstellungen) */
  const kartenHinweisAn = $derived(hinweis !== null && (hinweis === T.karte.hinweis || hinweis === T.karte.hinweisOrt));

  function kartenHinweisWeg() {
    aussehen.kartenHinweisSetzen(false);
    zustand.melden([T.karte.hinweisWiederAn], "info", 6000, {
      text: T.karte.hinweisZuDenEinstellungen,
      ausfuehren: () => zustand.zeigen({ art: "einstellungen" }),
    });
  }
</script>

<svelte:window onkeydown={taste} />

<!-- Ein Zweig der Album-Liste in der Seitenleiste (Unteralben eingerückt) -->
{#snippet albumZweig(liste: Album[], tiefe: number)}
  {#each liste as a (a.id)}
    {@const aktiv = zustand.ansicht.art === "album" && zustand.ansicht.id === a.id}
    {@const kinder = zustand.kinder(a.id)}
    {@const offen = kinder.length > 0 && aufgeklappt.has(a.id)}
    <li>
      <button
        type="button"
        class="album-eintrag"
        class:aktiv
        class:ziel={albumZiehen.istZiel(a.id)}
        class:gezogen={albumZiehen.aktiv && albumZiehen.quelle === a.id}
        aria-current={aktiv ? "page" : undefined}
        aria-expanded={kinder.length > 0 ? offen : undefined}
        title={a.name}
        style:padding-left="{12 + tiefe * 18}px"
        data-album-ziel={a.id}
        onpointerdown={(e) => albumZiehen.start(e, a.id)}
        onclick={() => {
          if (!albumZiehen.klickSchlucken()) zustand.zeigen({ art: "album", id: a.id });
        }}
      >
        <span class="eintrag-name">{a.name}</span>
        {#if kinder.length > 0}
          {#if offen}
            <ChevronDown size={20} aria-hidden={true} />
          {:else}
            <ChevronRight size={20} aria-hidden={true} />
          {/if}
        {/if}
      </button>
      {#if offen}
        <ul class="unterliste">
          {@render albumZweig(kinder, tiefe + 1)}
        </ul>
      {/if}
    </li>
  {/each}
{/snippet}

{#snippet unterKopf()}
  {#if album}<UnteralbenLeiste {album} />{/if}
{/snippet}

{#snippet suchKopf()}
  <SuchTreffer />
{/snippet}

{#snippet ortKopf()}
  {#if zustand.ansicht.art === "ort"}<OrtWeg weg={zustand.ansicht.weg} />{/if}
{/snippet}

{#snippet rueckblickKopf()}
  <Rueckblick />
{/snippet}

{#snippet schlagwortKopf()}
  {#if zustand.ansicht.art === "schlagwort"}<UnterSchlagwortLeiste id={zustand.ansicht.id} />{/if}
{/snippet}

<div class="fenster">
  <nav class="leiste" class:offen={mehrOffen} aria-label={T.navigation.bereiche}>
    <div class="logo">
      <Images size={34} aria-hidden={true} />
      <span>{bildschirm.schmal ? T.navigation.mehrTitel : T.programmName}</span>
      {#if bildschirm.schmal}
        <span class="logo-schliessen">
          <Knopf symbol={X} text={T.knoepfe.schliessen} art="leise" onclick={() => (mehrOffen = false)} />
        </span>
      {/if}
    </div>
    <div class="suche">
      <Search size={22} aria-hidden={true} />
      <input
        type="search"
        bind:this={suchfeld}
        value={zustand.suchtext}
        oninput={(e) => zustand.suchen(e.currentTarget.value)}
        onkeydown={suchtaste}
        placeholder={T.navigation.suchePlatzhalter}
        aria-label={T.navigation.sucheBeschriftung}
        title={T.navigation.sucheBeschriftung}
        autocomplete="off"
        spellcheck="false"
      />
      {#if zustand.suchtext !== ""}
        <button
          type="button"
          class="suche-leeren"
          aria-label={T.navigation.sucheLeeren}
          title={T.navigation.sucheLeeren}
          onclick={() => {
            zustand.suchen("");
            suchfeld?.focus();
          }}
        >
          <X size={22} aria-hidden={true} />
        </button>
      {/if}
    </div>
    <button
      type="button"
      class="bereich"
      class:aktiv={zustand.ansicht.art === "alle" && zielAlbum === null}
      aria-current={zustand.ansicht.art === "alle" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "alle" })}
    >
      <Images size={26} aria-hidden={true} />
      <span>{T.navigation.alleFotos}</span>
    </button>
    <button
      type="button"
      class="bereich"
      class:aktiv={imKalender(zustand.ansicht) && zielAlbum === null}
      aria-current={imKalender(zustand.ansicht) ? "page" : undefined}
      onclick={() => {
        zustand.kalenderZuletzt = null;
        zustand.zeigen({ art: "kalender" });
      }}
    >
      <CalendarDays size={26} aria-hidden={true} />
      <span>{T.navigation.kalender}</span>
    </button>
    <button
      type="button"
      class="bereich"
      class:aktiv={(zustand.ansicht.art === "karte" || zustand.ansicht.art === "ort") && zielAlbum === null}
      aria-current={zustand.ansicht.art === "karte" || zustand.ansicht.art === "ort" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "karte" })}
    >
      <MapIcon size={26} aria-hidden={true} />
      <span>{T.navigation.karte}</span>
    </button>
    <button
      type="button"
      class="bereich"
      class:aktiv={zustand.ansicht.art === "favoriten"}
      aria-current={zustand.ansicht.art === "favoriten" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "favoriten" })}
    >
      <Heart size={26} aria-hidden={true} />
      <span>{T.navigation.favoriten}</span>
    </button>
    <button
      type="button"
      class="bereich"
      class:aktiv={zustand.ansicht.art === "schlagwoerter" || zustand.ansicht.art === "schlagwort"}
      aria-current={zustand.ansicht.art === "schlagwoerter" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "schlagwoerter" })}
    >
      <Tags size={26} aria-hidden={true} />
      <span>{T.navigation.schlagwoerter}</span>
    </button>
    <button
      type="button"
      class="bereich"
      class:aktiv={zustand.ansicht.art === "alben"}
      class:ziel={albumZiehen.istZiel("oben")}
      aria-current={zustand.ansicht.art === "alben" ? "page" : undefined}
      data-album-ziel="oben"
      onclick={() => zustand.zeigen({ art: "alben" })}
    >
      <BookImage size={26} aria-hidden={true} />
      <span>{T.navigation.alben}</span>
    </button>
    {#if zustand.alben.length > 0}
      <ul class="albenliste" aria-label={T.navigation.albenListe}>
        {@render albumZweig(zustand.kinder(null), 0)}
      </ul>
    {/if}
    <div class="leiste-unten">
      <button
        type="button"
        class="bereich"
        class:aktiv={imPapierkorb}
        aria-current={imPapierkorb ? "page" : undefined}
        onclick={() => zustand.zeigen({ art: "papierkorb" })}
      >
        <Trash size={26} aria-hidden={true} />
        <span class="eintrag-name">{T.navigation.papierkorb}</span>
        {#if zustand.papierkorbAnzahl > 0}<span class="zaehler">{zustand.papierkorbAnzahl.toLocaleString("de-DE")}</span>{/if}
      </button>
      <button
        type="button"
        class="bereich"
        class:aktiv={zustand.ansicht.art === "speicher"}
        aria-current={zustand.ansicht.art === "speicher" ? "page" : undefined}
        onclick={() => zustand.zeigen({ art: "speicher" })}
      >
        <ChartPie size={26} aria-hidden={true} />
        <span class="eintrag-name">{T.navigation.speicherplatz}</span>
      </button>
      <button
        type="button"
        class="bereich"
        class:aktiv={zustand.ansicht.art === "einstellungen"}
        aria-current={zustand.ansicht.art === "einstellungen" ? "page" : undefined}
        onclick={() => zustand.zeigen({ art: "einstellungen" })}
      >
        <Settings size={26} aria-hidden={true} />
        <span class="eintrag-name">{T.navigation.einstellungen}</span>
      </button>
    </div>
  </nav>

  <!-- Handy (schmaler Bildschirm): Hauptbereiche unten, „Mehr“ öffnet alle Bereiche -->
  <nav class="unten" aria-label={T.navigation.untenBeschriftung} bind:clientHeight={untenHoehe}>
    <button
      type="button"
      class:aktiv={!mehrOffen && zustand.ansicht.art === "alle" && zielAlbum === null}
      aria-current={!mehrOffen && zustand.ansicht.art === "alle" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "alle" })}
    >
      <Images size={28} aria-hidden={true} /><span>{T.navigation.fotosKurz}</span>
    </button>
    <button
      type="button"
      class:aktiv={!mehrOffen && (zustand.ansicht.art === "alben" || zustand.ansicht.art === "album")}
      aria-current={!mehrOffen && zustand.ansicht.art === "alben" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "alben" })}
    >
      <BookImage size={28} aria-hidden={true} /><span>{T.navigation.alben}</span>
    </button>
    <button
      type="button"
      class:aktiv={!mehrOffen && imKalender(zustand.ansicht)}
      aria-current={!mehrOffen && imKalender(zustand.ansicht) ? "page" : undefined}
      onclick={() => {
        zustand.kalenderZuletzt = null;
        zustand.zeigen({ art: "kalender" });
      }}
    >
      <CalendarDays size={28} aria-hidden={true} /><span>{T.navigation.kalender}</span>
    </button>
    <button
      type="button"
      class:aktiv={!mehrOffen && (zustand.ansicht.art === "karte" || zustand.ansicht.art === "ort")}
      aria-current={!mehrOffen && zustand.ansicht.art === "karte" ? "page" : undefined}
      onclick={() => zustand.zeigen({ art: "karte" })}
    >
      <MapIcon size={28} aria-hidden={true} /><span>{T.navigation.karte}</span>
    </button>
    <button type="button" class:aktiv={mehrOffen || imMehr} aria-expanded={mehrOffen} onclick={() => (mehrOffen = !mehrOffen)}>
      <Menu size={28} aria-hidden={true} /><span>{T.navigation.mehr}</span>
    </button>
  </nav>

  <main class="inhalt">
    <header class="kopf">
      <div class="titel">
        {#if imAlbum && !auswahlModus && !zustand.sortieren}
          {#if elternAlbum}
            <Knopf symbol={ArrowLeft} text={elternAlbum.name} art="leise" onclick={() => zustand.zeigen({ art: "album", id: elternAlbum.id })} />
          {:else}
            <Knopf symbol={ArrowLeft} text={T.knoepfe.alleAlben} art="leise" onclick={() => zustand.zeigen({ art: "alben" })} />
          {/if}
        {/if}
        {#if zustand.ansicht.art === "kalender_monat" && !auswahlModus}
          {@const m = zustand.ansicht.monat}
          <Knopf
            symbol={ArrowLeft}
            text={T.kalender.alleJahre}
            art="leise"
            onclick={() => {
              zustand.kalenderZuletzt = m;
              zustand.zeigen({ art: "kalender" });
            }}
          />
        {/if}
        {#if zustand.ansicht.art === "ort" && !auswahlModus}
          <Knopf symbol={ArrowLeft} text={T.karte.zurKarte} art="leise" onclick={() => zustand.zeigen({ art: "karte" })} />
        {/if}
        {#if zustand.ansicht.art === "kalender_tag" && !auswahlModus}
          {@const m = zustand.ansicht.tag.slice(0, 7)}
          <Knopf symbol={ArrowLeft} text={monatsTitel(datumZerlegen(m))} art="leise" onclick={() => zustand.zeigen({ art: "kalender_monat", monat: m })} />
        {/if}
        {#if zustand.ansicht.art === "schlagwort" && !auswahlModus}
          {#if oberSchlagwort}
            {@const ober = oberSchlagwort}
            <Knopf symbol={ArrowLeft} text={ober.name} art="leise" onclick={() => zustand.zeigen({ art: "schlagwort", id: ober.id })} />
          {:else}
            <Knopf symbol={ArrowLeft} text={T.knoepfe.alleSchlagwoerter} art="leise" onclick={() => zustand.zeigen({ art: "schlagwoerter" })} />
          {/if}
        {/if}
        <div class="titel-text">
          <h1>{titel}</h1>
          {#if untertitel}<span class="unter">{untertitel}</span>{/if}
        </div>
      </div>
      <!-- Handy: nur Symbole (Wunsch des Nutzers) – so passt die Reihe ohne Wischen -->
      <div class="aktionen" class:nur-symbole={zustand.handy}>
        {#if bildschirm.schmal && zustand.ansicht.art === "suche" && zielAlbum === null && !auswahlModus}
          <Knopf symbol={Search} text={T.navigation.sucheAendern} onclick={sucheAendern} />
        {/if}
        {#if zielAlbum !== null}
          <!-- Fotos für ein Album auswählen -->
          <Knopf symbol={Check} text={T.knoepfe.hinzufuegenAnzahl(auswahlAnzahl)} art="haupt" deaktiviert={auswahlAnzahl === 0} onclick={inZielAlbumLegen} />
          {#if !zustand.handy}
            <Knopf symbol={ImagePlus} text={T.knoepfe.vomComputer} onclick={fotosWaehlen} deaktiviert={beschaeftigt} />
          {/if}
          <Knopf symbol={X} text={T.knoepfe.abbrechen} onclick={() => zustand.auswahlBeenden()} />
        {:else if auswahlModus}
          {#if imPapierkorb}
            <Knopf symbol={Undo2} text={T.knoepfe.zurueckholen} art="haupt" deaktiviert={auswahlAnzahl === 0} onclick={() => zustand.ausPapierkorb(gewaehlteIds())} />
            <Knopf symbol={Trash} text={T.knoepfe.endgueltigLoeschen} art="gefahr" deaktiviert={auswahlAnzahl === 0} onclick={() => zustand.papierkorbLeeren(gewaehlteIds())} />
          {:else}
            {#if imAlbum && album}
              <Knopf symbol={FolderMinus} text={T.knoepfe.ausAlbumEntfernen} deaktiviert={auswahlAnzahl === 0} onclick={() => zustand.ausAlbumEntfernen(album.id, gewaehlteIds())} />
              <Knopf symbol={ImageUp} text={T.knoepfe.alsTitelbild} deaktiviert={auswahlAnzahl !== 1} onclick={titelbildAusAuswahl} />
            {/if}
            <Knopf symbol={ListPlus} text={T.knoepfe.zuAlbum} art="haupt" deaktiviert={auswahlAnzahl === 0} onclick={zuAlbumDialog} />
            <Knopf
              symbol={auswahlAlleFav ? HeartOff : Heart}
              text={auswahlAlleFav ? T.knoepfe.favoritAus : T.knoepfe.favoritAn}
              deaktiviert={auswahlAnzahl === 0}
              onclick={herzFuerAuswahl}
            />
            <Knopf symbol={Tags} text={T.knoepfe.schlagwoerter} deaktiviert={auswahlAnzahl === 0} onclick={schlagwoerterFuerAuswahl} />
            <Knopf symbol={Presentation} text={T.diashow.starten} deaktiviert={auswahlAnzahl === 0} onclick={() => zustand.diashowStarten(0, gewaehlteIds())} />
            <Knopf
              symbol={Share2}
              text={zustand.handy ? T.weitergeben.knopfHandy : T.weitergeben.knopf}
              deaktiviert={auswahlAnzahl === 0}
              onclick={() => (zustand.weitergebenDialog = gewaehlteIds())}
            />
            <!-- Drucken folgt auf dem Handy in Etappe A6 (Druckdienst von Android) -->
            {#if !zustand.handy}
              <Knopf symbol={Printer} text={T.drucken.knopf} deaktiviert={auswahlAnzahl === 0} onclick={() => (zustand.druckDialog = gewaehlteIds())} />
            {/if}
            <Knopf symbol={CalendarClock} text={T.vonHand.datumAendern} deaktiviert={auswahlAnzahl === 0} onclick={() => (zustand.datumDialog = gewaehlteIds())} />
            <Knopf symbol={MapPinPlus} text={T.vonHand.ortFestlegen} deaktiviert={auswahlAnzahl === 0} onclick={() => (zustand.ortDialog = gewaehlteIds())} />
            <Knopf symbol={Trash} text={T.knoepfe.inPapierkorb} deaktiviert={auswahlAnzahl === 0} onclick={() => zustand.inPapierkorb(gewaehlteIds())} />
          {/if}
          <Knopf symbol={CheckCheck} text={alleGewaehlt ? T.knoepfe.auswahlAufheben : T.knoepfe.alleAuswaehlen} onclick={alleUmschalten} />
          <Knopf symbol={Check} text={T.knoepfe.fertig} onclick={() => zustand.auswahlBeenden()} />
        {:else if zustand.sortieren}
          <Knopf symbol={ArrowBigLeft} text={T.knoepfe.nachVorne} deaktiviert={fokus <= 0} onclick={() => verschieben(fokus, fokus - 1)} />
          <Knopf symbol={ArrowBigRight} text={T.knoepfe.nachHinten} deaktiviert={fokus >= zustand.albumFotos.length - 1} onclick={() => verschieben(fokus, fokus + 2)} />
          <Knopf symbol={Check} text={T.knoepfe.fertig} art="haupt" onclick={() => (zustand.sortieren = false)} />
        {:else if zustand.ansicht.art === "alben"}
          <Knopf
            symbol={BookPlus}
            text={T.knoepfe.neuesAlbum}
            art="haupt"
            onclick={async () => {
              const id = await zustand.neuesAlbum();
              if (id !== null) zustand.zeigen({ art: "album", id });
            }}
          />
        {:else if zustand.ansicht.art === "kalender_monat"}
          <Knopf
            symbol={ChevronLeft}
            text={kalMonatVor ? monatsTitel(datumZerlegen(kalMonatVor)) : T.kalender.keineFotos}
            deaktiviert={kalMonatVor === null}
            onclick={() => kalMonatVor && kalenderMonatZeigen(kalMonatVor)}
          />
          <Knopf
            symbol={ChevronRight}
            text={kalMonatNach ? monatsTitel(datumZerlegen(kalMonatNach)) : T.kalender.keineFotos}
            deaktiviert={kalMonatNach === null}
            onclick={() => kalMonatNach && kalenderMonatZeigen(kalMonatNach)}
          />
        {:else if zustand.ansicht.art === "ort"}
          {#if hatFotos}
            <Knopf symbol={SquareCheck} text={T.knoepfe.auswaehlen} onclick={auswahlStarten} />
          {/if}
        {:else if zustand.ansicht.art === "kalender_tag"}
          {#if hatFotos}
            <Knopf symbol={SquareCheck} text={T.knoepfe.auswaehlen} onclick={auswahlStarten} />
          {/if}
          <Knopf
            symbol={ChevronLeft}
            text={kalTagVor ? datumKurz(kalTagVor) : T.kalender.keineFotos}
            deaktiviert={kalTagVor === null}
            onclick={() => kalTagVor && kalenderTagZeigen(kalTagVor)}
          />
          <Knopf
            symbol={ChevronRight}
            text={kalTagNach ? datumKurz(kalTagNach) : T.kalender.keineFotos}
            deaktiviert={kalTagNach === null}
            onclick={() => kalTagNach && kalenderTagZeigen(kalTagNach)}
          />
        {:else if zustand.ansicht.art === "schlagwoerter"}
          <Knopf symbol={TagPlus} text={T.knoepfe.neuesSchlagwort} art="haupt" onclick={() => zustand.schlagwortNeu(null)} />
        {:else if imAlbum && album}
          <Knopf symbol={Plus} text={T.knoepfe.fotosHinzufuegen} art="haupt" onclick={() => zustand.auswahlStarten(album.id)} deaktiviert={beschaeftigt} />
          {#if albumAnzahl > 0}
            <Knopf symbol={SquareCheck} text={T.knoepfe.auswaehlen} onclick={auswahlStarten} />
          {/if}
          {#if albumAnzahl > 1}
            <Knopf symbol={ArrowUpDown} text={T.knoepfe.sortieren} onclick={() => (zustand.sortierDialog = album.id)} />
          {/if}
          {#if album.anzahl > 1}
            <Knopf symbol={ArrowLeftRight} text={T.knoepfe.reihenfolge} onclick={sortierenStarten} />
          {/if}
          <Knopf
            symbol={BookPlus}
            text={T.knoepfe.neuesUnteralbum}
            onclick={async () => {
              const id = await zustand.neuesAlbum(album.id);
              if (id !== null) zustand.zeigen({ art: "album", id });
            }}
          />
          <Knopf symbol={FolderInput} text={T.knoepfe.verschieben} onclick={() => (zustand.verschiebenDialog = album.id)} />
          <Knopf symbol={Pencil} text={T.knoepfe.umbenennen} onclick={() => zustand.albumUmbenennen(album.id)} />
          <Knopf symbol={Trash} text={T.knoepfe.albumLoeschen} onclick={() => zustand.albumLoeschen(album.id)} />
        {:else if imPapierkorb}
          {#if zustand.papierkorbFotos.length > 0}
            <Knopf symbol={SquareCheck} text={T.knoepfe.auswaehlen} onclick={auswahlStarten} />
            <Knopf symbol={Undo2} text={T.knoepfe.alleZurueckholen} onclick={() => zustand.ausPapierkorb(zustand.papierkorbFotos.map((f) => f.id))} />
            <Knopf symbol={Trash} text={T.knoepfe.papierkorbLeeren} art="gefahr" onclick={() => zustand.papierkorbLeeren(null)} />
          {/if}
        {:else if zustand.hatFilter}
          {#if hatFotos}
            <Knopf symbol={SquareCheck} text={T.knoepfe.auswaehlen} onclick={auswahlStarten} />
          {/if}
          {#if zustand.fotos.length > 1}
            <Knopf symbol={ArrowUpDown} text={T.knoepfe.sortieren} onclick={() => (zustand.sortierDialog = "alle")} />
            <Knopf symbol={Funnel} text={T.knoepfe.filtern} gedrueckt={zustand.filterAktiv} onclick={() => (zustand.filterDialog = true)} />
          {/if}
          {#if zustand.ansicht.art === "schlagwort"}
            {@const id = zustand.ansicht.id}
            <Knopf symbol={TagPlus} text={T.knoepfe.neuesUnterSchlagwort} onclick={() => zustand.schlagwortNeu(id)} />
            <Knopf symbol={FolderInput} text={T.knoepfe.verschieben} onclick={() => (zustand.schlagwortVerschiebenDialog = id)} />
            <Knopf symbol={Pencil} text={T.knoepfe.umbenennen} onclick={() => zustand.schlagwortUmbenennen(id)} />
            <Knopf symbol={Trash} text={T.knoepfe.schlagwortLoeschen} onclick={() => zustand.schlagwortLoeschen(id)} />
          {/if}
        {/if}
        {#if hatFotos && zielAlbum === null && !auswahlModus && !zustand.sortieren && MIT_DIASHOW.includes(zustand.ansicht.art)}
          <Knopf symbol={Presentation} text={T.diashow.starten} onclick={() => zustand.diashowStarten(0)} />
          {#if zustand.ansicht.art === "album" || zustand.ansicht.art === "kalender_tag"}
            <Knopf symbol={Route} text={T.reisen.reisewegKnopf} onclick={() => zustand.reisewegZeigen(titel, zustand.sichtbareFotos.map((f) => f.id))} />
          {/if}
        {/if}
        {#if zustand.ansicht.art === "alle" && zielAlbum === null && !auswahlModus}
          {#if zustand.handy}
            <Knopf symbol={FolderCog} text={T.handy.ordnerWaehlen} onclick={handyFotosHolen} deaktiviert={beschaeftigt} />
          {:else}
            <Knopf symbol={ImagePlus} text={T.knoepfe.fotosHinzufuegen} art="haupt" onclick={fotosWaehlen} deaktiviert={beschaeftigt} />
            <Knopf symbol={FolderPlus} text={T.knoepfe.ordnerHinzufuegen} onclick={ordnerWaehlen} deaktiviert={beschaeftigt} />
          {/if}
        {/if}
      </div>
    </header>

    {#if hinweis}
      {#if kartenHinweisAn}
        <div class="hinweis mit-schliessen">
          <p>{hinweis}</p>
          <button type="button" class="hinweis-weg" onclick={kartenHinweisWeg}>
            <X size={24} aria-hidden={true} />
            <span>{T.karte.hinweisWeg}</span>
          </button>
        </div>
      {:else}
        <p class="hinweis">{hinweis}</p>
      {/if}
    {/if}

    {#if zustand.hatFilter && zustand.filterAktiv && !auswahlModus}
      <div class="filterleiste" role="group" aria-label={T.filter.beschriftung}>
        <Funnel size={24} aria-hidden={true} />
        {#each filterChips as c (c.text)}
          <button type="button" class="filterchip" aria-label={T.filter.chipEntfernen(c.text)} title={T.filter.chipEntfernen(c.text)} onclick={c.weg}>
            <span>{c.text}</span>
            <X size={20} aria-hidden={true} />
          </button>
        {/each}
        <Knopf symbol={FunnelX} text={T.knoepfe.filterEntfernen} art="leise" onclick={() => zustand.filterEntfernen()} />
      </div>
    {/if}

    <Fortschritt />

    <div class="raster" bind:this={raster}>
      {#if zustand.startFehler}
        <div class="leer">
          <TriangleAlert size={72} aria-hidden={true} />
          <p class="gross">{T.fehler.startFehler}</p>
        </div>
      {:else if !zustand.geladen}
        <!-- lädt -->
      {:else if zustand.ansicht.art === "alben"}
        <AlbenUebersicht />
      {:else if zustand.ansicht.art === "album"}
        {#if zustand.albumGeladen && zustand.albumFotos.length === 0 && album && unteralben.length > 0}
          <!-- Keine Fotos direkt im Album, aber Unteralben -->
          <div class="nur-unteralben">
            <UnteralbenLeiste {album} />
            <div class="leer klein">
              {#if album.unteralben_zeigen}
                <h2>{T.alben.albumLeerTitel}</h2>
                <p>{T.alben.albumLeerText}</p>
              {:else}
                <h2>{T.alben.keineEigenenFotosTitel}</h2>
                <p>{T.alben.keineEigenenFotosText}</p>
              {/if}
              <div class="leer-knoepfe">
                <Knopf symbol={Plus} text={T.knoepfe.fotosHinzufuegen} art="haupt" onclick={() => zustand.auswahlStarten(album.id)} />
              </div>
            </div>
          </div>
        {:else if zustand.albumGeladen && zustand.albumFotos.length === 0}
          <div class="leer">
            <BookImage size={96} aria-hidden={true} strokeWidth={1.5} />
            <h2>{T.alben.albumLeerTitel}</h2>
            <p>{T.alben.albumLeerText}</p>
            {#if album}
              <div class="leer-knoepfe">
                <Knopf symbol={Plus} text={T.knoepfe.fotosHinzufuegen} art="haupt" gross onclick={() => zustand.auswahlStarten(album.id)} />
              </div>
            {/if}
          </div>
        {:else if zustand.albumGeladen}
          <FotoRaster
            fotos={zustand.albumFotos}
            bind:fokus
            beschriftung={album?.name ?? T.navigation.alben}
            gruppieren={false}
            auswahl={zustand.auswahl}
            onauswaehlen={auswaehlen}
            onalleauswaehlen={alleUmschalten}
            sortieren={zustand.sortieren}
            onverschieben={verschieben}
            onoeffnen={(i) => (zustand.grossansicht = i)}
            onauswahlstarten={auswahlMitFoto}
            onherz={herz}
            kopf={unteralben.length > 0 && !auswahlModus && !zustand.sortieren ? unterKopf : undefined}
          />
        {/if}
      {:else if zustand.ansicht.art === "schlagwoerter"}
        <SchlagwortUebersicht />
      {:else if zustand.ansicht.art === "kalender" || zustand.ansicht.art === "kalender_monat"}
        <Kalender />
      {:else if zustand.ansicht.art === "karte"}
        <!-- Die Karte liegt unten (bleibt beim Wechsel zu den Fotos eines Ortes erhalten) -->
      {:else if zustand.ansicht.art === "einstellungen"}
        <Einstellungen />
      {:else if zustand.ansicht.art === "speicher"}
        <Speicherplatz />
      {:else if imPapierkorb}
        {#if !zustand.papierkorbGeladen}
          <!-- lädt -->
        {:else if zustand.papierkorbFotos.length === 0}
          <div class="leer">
            <Trash size={96} aria-hidden={true} strokeWidth={1.5} />
            <h2>{T.papierkorb.leerTitel}</h2>
            <p>{T.papierkorb.leerText}</p>
          </div>
        {:else}
          <FotoRaster
            fotos={zustand.papierkorbFotos}
            bind:fokus
            beschriftung={T.navigation.papierkorb}
            gruppieren={false}
            auswahl={zustand.auswahl}
            onauswaehlen={auswaehlen}
            onalleauswaehlen={alleUmschalten}
            onoeffnen={(i) => (zustand.grossansicht = i)}
            onauswahlstarten={auswahlMitFoto}
          />
        {/if}
      {:else if zustand.ansicht.art === "alle" && zustand.fotos.length === 0}
        <div class="leer">
          <Images size={96} aria-hidden={true} strokeWidth={1.5} />
          <h2>{T.leer.titel}</h2>
          {#if zustand.handy}
            <p>{T.leer.textHandy}</p>
            <div class="leer-knoepfe">
              {#if zustand.handy.erlaubnis === "keine"}
                <Knopf symbol={Images} text={T.handy.freigeben} art="haupt" gross onclick={handyFotosHolen} />
              {:else}
                <Knopf symbol={FolderCog} text={T.handy.ordnerWaehlen} art="haupt" gross onclick={handyFotosHolen} />
              {/if}
            </div>
          {:else}
            <p>{T.leer.text}</p>
            <div class="leer-knoepfe">
              <Knopf symbol={ImagePlus} text={T.knoepfe.fotosHinzufuegen} art="haupt" gross onclick={fotosWaehlen} deaktiviert={beschaeftigt} />
              <Knopf symbol={FolderPlus} text={T.knoepfe.ordnerHinzufuegen} gross onclick={ordnerWaehlen} deaktiviert={beschaeftigt} />
            </div>
            <p class="leise">{T.leer.ziehenHinweis}</p>
          {/if}
        </div>
      {:else if zustand.brauchtAbfrage && !zustand.abfrageGeladen}
        <!-- lädt -->
      {:else if zustand.sichtbareFotos.length === 0}
        {#if zustand.ansicht.art === "suche"}
          <div class="nur-unteralben">
            <SuchTreffer />
            <div class="leer klein">
              <SearchX size={72} aria-hidden={true} strokeWidth={1.5} />
              <h2>{T.suche.leerTitel}</h2>
              <p>{zustand.filterAktiv ? T.filter.leerText : T.suche.leerText}</p>
            </div>
          </div>
        {:else if zustand.filterAktiv}
          <div class="leer">
            <FunnelX size={96} aria-hidden={true} strokeWidth={1.5} />
            <h2>{T.filter.leerTitel}</h2>
            <p>{T.filter.leerText}</p>
            <div class="leer-knoepfe">
              <Knopf symbol={FunnelX} text={T.knoepfe.filterEntfernen} art="haupt" gross onclick={() => zustand.filterEntfernen()} />
            </div>
          </div>
        {:else if zustand.ansicht.art === "ort"}
          <div class="nur-unteralben">
            <OrtWeg weg={zustand.ansicht.weg} />
            <div class="leer klein">
              <MapPin size={72} aria-hidden={true} strokeWidth={1.5} />
              <h2>{T.karte.ortLeerTitel}</h2>
              <p>{T.karte.ortLeerText}</p>
            </div>
          </div>
        {:else if zustand.ansicht.art === "kalender_tag"}
          <div class="leer">
            <CalendarDays size={96} aria-hidden={true} strokeWidth={1.5} />
            <h2>{T.kalender.tagLeerTitel}</h2>
            <p>{T.kalender.tagLeerText}</p>
          </div>
        {:else if zustand.ansicht.art === "schlagwort"}
          <div class="nur-unteralben">
            <UnterSchlagwortLeiste id={zustand.ansicht.id} />
            <div class="leer klein">
              <Tags size={72} aria-hidden={true} strokeWidth={1.5} />
              <h2>{T.schlagwoerter.ansichtLeerTitel}</h2>
              <p>{T.schlagwoerter.ansichtLeerText}</p>
            </div>
          </div>
        {:else if zustand.ansicht.art === "favoriten"}
          <div class="leer">
            <Heart size={96} aria-hidden={true} strokeWidth={1.5} />
            <h2>{T.favoriten.leerTitel}</h2>
            <p>{T.favoriten.leerText}</p>
          </div>
        {:else}
          <div class="leer">
            <SearchX size={96} aria-hidden={true} strokeWidth={1.5} />
            <h2>{T.suche.leerTitel}</h2>
          </div>
        {/if}
      {:else}
        <FotoRaster
          fotos={zustand.sichtbareFotos}
          bind:fokus
          beschriftung={titel}
          gruppieren={zustand.gruppieren}
          auswahl={zustand.auswahl}
          onauswaehlen={auswaehlen}
          onalleauswaehlen={alleUmschalten}
          onoeffnen={(i) => (zustand.grossansicht = i)}
          onauswahlstarten={auswahlMitFoto}
          onherz={herz}
          ongruppewaehlen={tagWaehlen}
          kopf={auswahlModus
            ? undefined
            : zustand.ansicht.art === "suche"
              ? suchKopf
              : zustand.ansicht.art === "ort"
                ? ortKopf
                : unterSchlagwoerter.length > 0
                ? schlagwortKopf
                : zustand.ansicht.art === "alle" && zustand.rueckblick.length > 0 && !zustand.rueckblickAus && !zustand.filterAktiv && !zustand.sortieren
                  ? rueckblickKopf
                  : undefined}
        />
      {/if}
      {#if zustand.ansicht.art === "karte" || zustand.ansicht.art === "ort"}
        <!-- Die Kartenbibliothek ist groß: erst laden, wenn die Karte gebraucht wird (Start bleibt schnell).
             Bei den Fotos eines Ortes bleibt sie unsichtbar erhalten – zurück zur Karte geht dann sofort. -->
        <div class="karte-halter" class:versteckt={zustand.ansicht.art !== "karte"}>
          {#await import("./components/Karte.svelte") then modul}
            <modul.default />
          {/await}
        </div>
      {/if}
    </div>
  </main>
</div>

{#if zustand.grossansicht !== null && zustand.sichtbareFotos.length > 0}
  <Grossansicht
    fotos={zustand.sichtbareFotos}
    bind:index={zustand.grossansicht}
    onschliessen={grossansichtSchliessen}
    randVor={kalTagVor ? T.grossansicht.vorherigerTag(datumKurz(kalTagVor)) : null}
    randNach={kalTagNach ? T.grossansicht.naechsterTag(datumKurz(kalTagNach)) : null}
    onrand={(r) => zustand.kalenderTagInGrossansicht(r)}
    tagHinweis={kalTag ? tagLang(kalTag) : null}
  />
{/if}

{#if zustand.bearbeiten}
  {#key zustand.bearbeiten.id}
    <Bearbeiten id={zustand.bearbeiten.id} endung={zustand.bearbeiten.endung} />
  {/key}
{/if}

{#if zustand.diashow}
  <Diashow fotos={zustand.diashow.fotos} start={zustand.diashow.start} onende={(id) => zustand.diashowBeenden(id)} />
{/if}

{#if albumZiehen.aktiv && albumZiehen.quelle !== null}
  {@const z = albumZiehen.ziel}
  <!-- Beim Ziehen eines Albums: Name und Ziel neben der Maus -->
  <div class="album-geist" style:transform="translate({albumZiehen.x + 18}px, {albumZiehen.y + 14}px)" aria-hidden="true">
    <strong>{zustand.albumName(albumZiehen.quelle)}</strong>
    <span class:ok={z !== null} class:nein={albumZiehen.ungueltig}>
      {z === "oben"
        ? T.alben.ziehenNachOben
        : z !== null
          ? T.alben.ziehenNach(zustand.albumName(z))
          : albumZiehen.ungueltig
            ? T.alben.ziehenGehtNicht
            : T.alben.ziehenHinweis}
    </span>
  </div>
{/if}

{#if ziehen}
  {@const ziel = album?.name ?? zielAlbum}
  <div class="ablegen" aria-live="assertive">
    <div class="ablegen-karte">
      <Upload size={80} aria-hidden={true} />
      <h2>{T.ablegen.titel}</h2>
      <p>{ziel ? T.alben.ablegen(ziel) : T.ablegen.text}</p>
    </div>
  </div>
{/if}

<Dialoge />
{#if zustand.begruessung}
  <Begruessung />
{/if}
{#if zustand.speicherort}
  <SpeicherortDialog schritt={zustand.speicherort} />
{/if}
<Meldungen />

<style>
  .fenster {
    display: flex;
    height: 100%;
  }
  /* Ränder für Uhrzeit-Leiste, Kamera-Aussparung und Gestenleiste des Handys (auf dem PC 0) */
  .leiste {
    width: var(--leiste-breite);
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: max(16px, env(safe-area-inset-top)) 12px max(16px, env(safe-area-inset-bottom)) max(12px, env(safe-area-inset-left));
    overflow-y: auto;
    background: var(--hg-flaeche);
    border-right: 2px solid var(--linie);
    min-height: 0;
  }
  .logo {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px 20px;
    font-size: var(--schrift-gross);
    font-weight: 700;
    color: var(--akzent);
  }
  .bereich {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: var(--knopf-hoehe);
    padding: 0 14px;
    border: 2px solid transparent;
    border-radius: var(--rundung);
    background: transparent;
    font-weight: 700;
    text-align: left;
    cursor: pointer;
  }
  .bereich:hover,
  .album-eintrag:hover {
    background: var(--hg-flaeche-stark);
  }
  .bereich.aktiv,
  .album-eintrag.aktiv {
    background: var(--akzent);
    color: var(--akzent-text);
  }
  .albenliste {
    list-style: none;
    margin: 0 0 0 26px;
    padding: 0 0 0 10px;
    border-left: 2px solid var(--linie);
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
    min-height: 0;
    flex: 0 1 auto;
  }
  .album-eintrag {
    width: 100%;
    min-height: 44px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px 0 12px;
    border: none;
    border-radius: 10px;
    background: transparent;
    text-align: left;
    cursor: pointer;
  }
  .eintrag-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .album-eintrag :global(svg) {
    flex: none;
    opacity: 0.8;
  }
  /* Album hierher ziehen */
  .bereich.ziel,
  .album-eintrag.ziel {
    outline: 4px solid var(--fokus);
    outline-offset: -4px;
    background: var(--akzent-hell);
  }
  .album-eintrag.gezogen {
    opacity: 0.45;
  }
  .album-geist {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 80;
    pointer-events: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-width: 360px;
    padding: 10px 16px;
    border-radius: 12px;
    border: 3px solid var(--fokus);
    background: var(--hg);
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.45);
  }
  .album-geist strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .album-geist span {
    color: var(--text-leise);
  }
  .album-geist span.ok {
    color: var(--text);
    font-weight: 700;
  }
  .album-geist span.nein {
    color: var(--gefahr);
  }
  :global(body.zieht-album),
  :global(body.zieht-album *) {
    cursor: grabbing !important;
    user-select: none;
  }
  .suche {
    position: relative;
    display: flex;
    align-items: center;
    margin: 0 0 10px;
  }
  .suche > :global(svg) {
    position: absolute;
    left: 12px;
    color: var(--text-leise);
    pointer-events: none;
  }
  .suche input {
    width: 100%;
    min-height: var(--knopf-hoehe);
    padding: 0 48px 0 44px;
    font: inherit;
    color: var(--text);
    background: var(--hg);
    border: 2px solid var(--linie);
    border-radius: var(--rundung);
  }
  .suche input::-webkit-search-cancel-button {
    display: none;
  }
  .suche input:focus-visible {
    outline: 4px solid var(--fokus);
    outline-offset: 1px;
  }
  .suche-leeren {
    position: absolute;
    right: 4px;
    width: 44px;
    height: 44px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: none;
    border-radius: 50%;
    background: transparent;
    cursor: pointer;
  }
  .suche-leeren:hover {
    background: var(--hg-flaeche-stark);
  }
  .filterleiste {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 10px;
    padding: 8px var(--rand);
    border-bottom: 2px solid var(--linie);
    background: var(--hg-flaeche);
  }
  .filterchip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 12px 0 16px;
    border: 2px solid var(--akzent);
    border-radius: 22px;
    background: var(--akzent-hell);
    font-weight: 700;
    cursor: pointer;
  }
  .filterchip:hover {
    background: var(--hg-flaeche-stark);
  }
  .leiste-unten {
    margin-top: auto;
    padding-top: 10px;
    border-top: 2px solid var(--linie);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .zaehler {
    min-width: 32px;
    padding: 2px 8px;
    border-radius: 14px;
    background: var(--hg-flaeche-stark);
    color: var(--text);
    font-size: var(--schrift-klein);
    text-align: center;
  }
  .bereich.aktiv .zaehler {
    background: var(--akzent-text);
    color: var(--akzent);
  }
  .unterliste {
    list-style: none;
    margin: 2px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nur-unteralben {
    height: 100%;
    overflow-y: auto;
    padding: 0 var(--rand) 40px;
  }
  .leer.klein {
    height: auto;
    padding-top: 32px;
  }
  .inhalt {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    padding: max(14px, env(safe-area-inset-top)) max(var(--rand), env(safe-area-inset-right)) 14px var(--rand);
    border-bottom: 2px solid var(--linie);
  }
  .titel {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .titel-text {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    column-gap: 14px;
    min-width: 0;
  }
  h1 {
    margin: 0;
    font-size: var(--schrift-titel);
    overflow-wrap: anywhere;
  }
  .unter {
    color: var(--text-leise);
    font-size: var(--schrift);
  }
  .aktionen {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }
  .hinweis {
    margin: 0;
    padding: 10px var(--rand);
    background: var(--akzent-hell);
    border-bottom: 2px solid var(--linie);
  }
  .hinweis.mit-schliessen {
    display: flex;
    align-items: center;
    gap: 16px;
    padding-top: 6px;
    padding-bottom: 6px;
  }
  .mit-schliessen p {
    margin: 0;
    flex: 1;
  }
  .hinweis-weg {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 14px;
    border-radius: var(--rundung);
    border: 2px solid var(--linie);
    background: var(--hg);
    color: var(--text);
    font-weight: 700;
    cursor: pointer;
  }
  .hinweis-weg:hover {
    border-color: var(--akzent);
  }
  .raster {
    flex: 1;
    min-height: 0;
  }
  .karte-halter {
    height: 100%;
  }
  .karte-halter.versteckt {
    display: none;
  }
  .leer {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 12px;
    padding: 24px;
    max-width: 760px;
    margin: 0 auto;
    color: var(--text);
  }
  .leer h2 {
    margin: 8px 0 0;
    font-size: var(--schrift-titel);
  }
  .leer p {
    margin: 0;
    font-size: var(--schrift-gross);
  }
  .leer .leise {
    font-size: var(--schrift);
    color: var(--text-leise);
  }
  .leer-knoepfe {
    display: flex;
    gap: 16px;
    flex-wrap: wrap;
    justify-content: center;
    margin: 20px 0;
  }
  .gross {
    font-size: var(--schrift-gross);
  }
  .ablegen {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    align-items: center;
    justify-content: center;
    background: color-mix(in srgb, var(--akzent) 30%, transparent);
    pointer-events: none;
  }
  .ablegen-karte {
    text-align: center;
    padding: 40px 56px;
    border: 5px dashed var(--akzent);
    border-radius: 24px;
    background: var(--hg);
    max-width: 600px;
  }
  .ablegen-karte h2 {
    font-size: var(--schrift-titel);
    margin: 12px 0 8px;
  }
  .ablegen-karte p {
    font-size: var(--schrift-gross);
    margin: 0;
  }

  /* ---------------- Handy hochkant (Grenze wie in lib/bildschirm.svelte.ts) ---------------- */
  .unten,
  .logo-schliessen {
    display: none;
  }
  @media (max-width: 700px), (max-height: 500px) {
    .fenster {
      flex-direction: column;
    }
    .inhalt {
      flex: 1;
      min-height: 0;
      /* Handy quer: Kamera-Aussparung links oder rechts freihalten (hochkant 0) */
      padding-left: env(safe-area-inset-left, 0px);
      padding-right: env(safe-area-inset-right, 0px);
    }
    /* Leiste unten: 5 große Felder mit Symbol und Text */
    .unten {
      order: 1;
      display: flex;
      flex: none;
      gap: 4px;
      padding: 6px max(6px, env(safe-area-inset-right)) calc(12px + env(safe-area-inset-bottom)) max(6px, env(safe-area-inset-left));
      background: var(--hg-flaeche);
      border-top: 2px solid var(--linie);
    }
    .unten button {
      flex: 1 1 0;
      min-width: 0;
      min-height: 64px;
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: 2px;
      padding: 4px 2px;
      border: none;
      border-radius: var(--rundung);
      background: transparent;
      font-size: 16px;
      font-weight: 700;
      cursor: pointer;
    }
    .unten span {
      max-width: 100%;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    .unten button.aktiv {
      background: var(--akzent);
      color: var(--akzent-text);
    }
    /* „Mehr“: die Leiste mit allen Bereichen, Suche und Alben als ganze Seite über dem Inhalt */
    .leiste {
      display: none;
    }
    .leiste.offen {
      display: flex;
      position: fixed;
      top: 0;
      left: 0;
      right: 0;
      bottom: var(--unten-hoehe);
      z-index: 30;
      width: auto;
      border-right: none;
      padding-bottom: 16px;
    }
    .logo {
      padding-bottom: 12px;
    }
    .logo-schliessen {
      display: block;
      margin-left: auto;
      font-size: var(--schrift);
    }
    .kopf {
      gap: 8px;
      padding: max(8px, env(safe-area-inset-top)) 12px 8px;
    }
    .titel {
      width: 100%;
    }
    h1 {
      font-size: calc(22px * var(--schrift-faktor));
    }
    /* Knopfreihe: eine Zeile zum Wischen statt vieler Zeilen über den Fotos */
    .aktionen {
      width: 100%;
      flex-wrap: nowrap;
      overflow-x: auto;
      gap: 8px;
      scrollbar-width: none;
    }
    .aktionen > :global(*) {
      flex: none;
    }
    .aktionen:empty {
      display: none;
    }
    /* Text bleibt für Vorlesehilfen, ist aber nicht zu sehen */
    .aktionen.nur-symbole :global(.knopf) {
      position: relative;
      min-width: 52px;
      justify-content: center;
      padding: 0 12px;
    }
    .aktionen.nur-symbole :global(.knopf > span) {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }
    .leer h2 {
      font-size: calc(24px * var(--schrift-faktor));
    }
    .leer p {
      font-size: var(--schrift);
    }
  }
</style>
