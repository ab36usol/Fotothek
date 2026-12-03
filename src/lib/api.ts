// Verbindung zum Programmkern (Rust). Nur lokale Aufrufe, kein Netzwerk.
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Kurzinfo für das Raster (bewusst klein gehalten, auch bei 20.000+ Fotos). */
export interface FotoKurz {
  id: number;
  /** Aufnahmezeit, Ortszeit "JJJJ-MM-TTTHH:MM:SS" */
  zeit: string;
  /** Vorschau: 0 = in Arbeit, 1 = fertig, 2 = nicht möglich */
  v: 0 | 1 | 2;
}

/** Kameradaten (aus EXIF/XMP). Fehlende Angaben sind null. */
export interface Kameradaten {
  hersteller: string | null;
  modell: string | null;
  seriennummer: string | null;
  objektiv: string | null;
  objektiv_hersteller: string | null;
  objektiv_seriennummer: string | null;
  brennweite: number | null;
  brennweite_kb: number | null;
  blende: number | null;
  belichtungszeit: number | null;
  iso: number | null;
  belichtungskorrektur: number | null;
  blitz: number | null;
  belichtungsprogramm: number | null;
  messmethode: number | null;
  weissabgleich: number | null;
  farbraum: number | null;
  software: string | null;
  fotograf: string | null;
  copyright: string | null;
  titel: string | null;
  beschreibung: string | null;
  bewertung: number | null;
  farbmarkierung: string | null;
  stichwoerter: string[];
  gps_breite: number | null;
  gps_laenge: number | null;
  gps_hoehe: number | null;
  zeitzone: string | null;
  datei_geaendert: string | null;
}

export interface FotoDetails {
  id: number;
  zeit: string;
  zeit_aus_aufnahme: boolean;
  breite: number;
  hoehe: number;
  original_name: string;
  groesse: number;
  endung: string;
  hinzugefuegt_am: string;
  kamera: Kameradaten | null;
}

/** Ein Feld der Experten-Ansicht „Alle Kameradaten“. */
export interface Feld {
  gruppe: "bild" | "aufnahme" | "ort" | "sonstiges";
  name: string;
  wert: string;
  /** Ganzzahliger Rohwert (Aufzählungen) */
  roh: number | null;
  /** Kommazahl (z. B. Belichtungskorrektur) */
  zahl: number | null;
}

export interface Histogramm {
  r: number[];
  g: number[];
  b: number[];
  l: number[];
}

export interface StartInfo {
  anzahl_fotos: number;
}

export interface HinzufuegenErgebnis {
  hinzugefuegt: number;
  schon_vorhanden: number;
  beschaedigt: number;
  nicht_unterstuetzt: number;
  nicht_lesbar: number;
  kein_platz: boolean;
}

export interface HinzufuegenFortschritt {
  phase: "suchen" | "kopieren";
  erledigt: number;
  gesamt: number;
}

export interface VorschauFortschritt {
  fertig: number;
  gesamt: number;
  /** Fotos, deren Vorschau seit der letzten Meldung fertig (oder unmöglich) wurde */
  neu: { id: number; v: 1 | 2 }[];
}

export const api = {
  startInfo: () => invoke<StartInfo>("start_info"),
  alleFotos: () => invoke<FotoKurz[]>("alle_fotos"),
  fotoDetails: (id: number) => invoke<FotoDetails>("foto_details", { id }),
  alleKameradaten: (id: number) => invoke<Feld[]>("alle_kameradaten", { id }),
  histogramm: (id: number) => invoke<Histogramm>("histogramm", { id }),
  fotosHinzufuegen: (pfade: string[]) => invoke<HinzufuegenErgebnis>("fotos_hinzufuegen", { pfade }),
};

export const ereignisse = {
  hinzufuegenFortschritt: (f: (p: HinzufuegenFortschritt) => void): Promise<UnlistenFn> =>
    listen<HinzufuegenFortschritt>("hinzufuegen-fortschritt", (e) => f(e.payload)),
  vorschauFortschritt: (f: (p: VorschauFortschritt) => void): Promise<UnlistenFn> =>
    listen<VorschauFortschritt>("vorschau-fortschritt", (e) => f(e.payload)),
};

/** Adresse eines Vorschaubilds (eigenes lokales Protokoll „foto“). */
export function vorschauAdresse(id: number): string {
  return convertFileSrc(`v-${id}`, "foto");
}

/** Adresse des Originalbilds. */
export function originalAdresse(id: number): string {
  return convertFileSrc(`o-${id}`, "foto");
}
