// Verbindung zum Programmkern (Rust). Nur lokale Aufrufe, kein Netzwerk.
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { bildStand } from "./bildstand.svelte";
import type { Bearbeitung } from "./bearbeitung";

/** Kurzinfo für das Raster (bewusst klein gehalten, auch bei 20.000+ Fotos). */
export interface FotoKurz {
  id: number;
  /** Aufnahmezeit, Ortszeit "JJJJ-MM-TTTHH:MM:SS" */
  zeit: string;
  /** Vorschau: 0 = in Arbeit, 1 = fertig, 2 = nicht möglich */
  v: 0 | 1 | 2;
  /** Favorit (Herz) */
  fav: boolean;
  /** Nur bei Videos: Länge in Millisekunden */
  dauer?: number;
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
  /** Alben, in denen das Foto ist */
  alben: AlbumKurz[];
  favorit: boolean;
  schlagwoerter: SchlagwortKurz[];
  /** Aufnahmeort in Worten (aus den Koordinaten), falls bekannt */
  ort: OrtName | null;
  /** Breite und Länge (von Hand festgelegt oder von der Kamera) */
  lage: [number, number] | null;
  /** Ursprüngliches Datum, falls das Datum von Hand geändert wurde */
  zeit_vorher: string | null;
  /** Ort von Hand festgelegt */
  ort_von_hand: boolean;
  /** Bearbeitet (das Original bleibt unverändert) */
  bearbeitet: boolean;
  /** Eigene Beschreibung */
  beschreibung: string | null;
  /** Nur bei Videos: Länge in Millisekunden */
  dauer?: number;
}

/** „Heute vor X Jahren“: Fotos von diesem Kalendertag in einem früheren Jahr */
export interface FruehererTag {
  jahr: number;
  /** „JJJJ-MM-TT“ */
  tag: string;
  anzahl: number;
  /** Vorschau (Favoriten zuerst) */
  fotos: FotoKurz[];
  /** Alle Fotos des Tages, zeitlich (für die Diashow) */
  alle: FotoKurz[];
}

/** Ort aus dem Verzeichnis (Ortssuche) oder von Fotos am selben Tag */
export interface OrtVorschlag {
  name: OrtName;
  b: number;
  l: number;
  /** Bei Vorschlägen vom selben Tag: so viele Fotos sind dort */
  fotos: number;
}

/** Stand vor einer Änderung (für „Rückgängig“) */
export interface DatumVorher {
  id: number;
  zeit: string;
  zeit_vorher: string | null;
}
export interface OrtVorher {
  id: number;
  lage: [number, number] | null;
}

export interface OrtName {
  ort: string | null;
  region: string | null;
  land: string | null;
}

/** Schlagwort mit der Zahl seiner Fotos */
export interface Schlagwort {
  id: number;
  name: string;
  /** Übergeordnetes Schlagwort (null = ganz oben) */
  eltern: number | null;
  /** Fotos mit genau diesem Schlagwort */
  anzahl: number;
  /** Fotos mit diesem Schlagwort oder einem darunter */
  gesamt: number;
  /** Nur automatisch aus den Dateien übernommen */
  automatisch: boolean;
}

export interface SchlagwortKurz {
  id: number;
  name: string;
  automatisch: boolean;
}

/** Schlagwort in einer Auswahl: bei wie vielen der Fotos? */
export interface SchlagwortInAuswahl {
  id: number;
  name: string;
  anzahl: number;
}

/** Für „Rückgängig“ beim Entfernen von Schlagwörtern */
export interface SchlagwortEintrag {
  foto_id: number;
  name: string;
  automatisch: boolean;
}

export type Brennweite = "weitwinkel" | "normal" | "tele" | "supertele";
export const BRENNWEITEN: Brennweite[] = ["weitwinkel", "normal", "tele", "supertele"];

/** Filter für Alle Fotos, Favoriten, Schlagwörter und Suche */
export interface Filter {
  kamera: string | null;
  objektiv: string | null;
  sterne_min: number | null;
  brennweite: Brennweite | null;
  /** Nur Fotos mit diesen Schlagwörtern (je samt allen darunter) */
  schlagwoerter_mit: number[];
  /** true = alle gewählten müssen passen, false = mindestens eines */
  schlagwoerter_alle: boolean;
  /** Fotos mit diesen Schlagwörtern ausblenden */
  schlagwoerter_ohne: number[];
  /** Fotos aus diesen Alben (samt Unteralben) ausblenden */
  alben_ohne: number[];
}

/** Ein Foto auf der Karte */
export interface KartenFoto {
  id: number;
  /** Breite, Länge */
  b: number;
  l: number;
  /** Nummer des Ortes im Ortsverzeichnis */
  ort: number | null;
  /** z. B. „IT.16“ */
  region: string | null;
  /** z. B. „IT“ */
  land: string | null;
  zeit: string;
  v: 0 | 1 | 2;
  fav: boolean;
}

/** Eine Detailkarte (Kartenpaket im Ordner „Fotothek Karten“) */
export interface KartenPaket {
  nr: number;
  datei: string;
  name: string;
  stand: string;
  bytes: number;
  min_zoom: number;
  max_zoom: number;
  /** [West, Süd, Ost, Nord] */
  grenzen: [number, number, number, number];
  /** Umriss (GeoJSON-MultiPolygon) */
  gebiet: { type: "MultiPolygon"; coordinates: number[][][][] };
}

/** Etappe Ü: was eine Angaben-Datei enthält bzw. was die Übernahme ändert */
export interface AngabenWeitergegeben {
  fotos: number;
  alben: number;
}

export interface AngabenUebernahme {
  fotos_in_datei: number;
  fotos_gefunden: number;
  alben_neu: number;
  alben_ergaenzt: number;
  album_fotos: number;
  herzen: number;
  schlagwoerter_neu: number;
  schlagwort_vergaben: number;
  schlagwort_fotos: number;
  beschreibungen: number;
  daten: number;
  orte: number;
  bearbeitungen: number;
  sonstiges: number;
}

export interface KartenUebernahme {
  hinzugefuegt: string[];
  ersetzt: string[];
  schon_da: string[];
  unpassend: string[];
}

export interface EntfernteKarte {
  datei: string;
  name: string;
  bytes: number;
}

export interface KartenDaten {
  fotos: KartenFoto[];
  orte: Record<string, { name: string; b: number; l: number }>;
  regionen: Record<string, string>;
  laender: Record<string, string>;
  /** Fotos ohne Ortsangabe */
  ohne_ort: number;
}

/** Ein Tag mit Fotos (Kalender) */
export interface KalenderTag {
  /** „JJJJ-MM-TT“ */
  tag: string;
  anzahl: number;
  /** Titelbild des Tages */
  foto: number;
  v: 0 | 1 | 2;
}

/** Für „Rückgängig“ nach dem Löschen eines Schlagworts */
export interface SchlagwortGeloescht {
  name: string;
  eltern: number | null;
  kinder: number[];
  angelegt: boolean;
  eintraege: SchlagwortEintrag[];
}

export interface Abfrage extends Filter {
  text: string;
  nur_favoriten: boolean;
  schlagwort: number | null;
  /** Nur Fotos von diesem Aufnahmetag („JJJJ-MM-TT“) */
  tag: string | null;
  /** Nur diese Fotos (Fotos an einem Ort der Karte) */
  nur?: number[] | null;
  sortiert_nach: Sortierung;
  umgekehrt: boolean;
}

export interface FilterAuswahl {
  kameras: { name: string; anzahl: number }[];
  objektive: { name: string; anzahl: number }[];
  /** Index n: Fotos mit mindestens n Sternen */
  sterne: number[];
  brennweiten: { bereich: Brennweite; anzahl: number }[];
  favoriten: number;
}

export interface AlleSortierung {
  nach: Sortierung;
  umgekehrt: boolean;
}

/** Wonach ein Album angezeigt wird. „eigene“ = von Hand festgelegte Reihenfolge. */
export type Sortierung =
  | "eigene"
  | "datum"
  | "name"
  | "hinzugefuegt"
  | "bewertung"
  | "kamera"
  | "objektiv"
  | "brennweite"
  | "blende"
  | "belichtungszeit"
  | "iso";

export const SORTIERUNGEN: Sortierung[] = [
  "eigene", "datum", "name", "hinzugefuegt", "bewertung", "kamera", "objektiv", "brennweite", "blende", "belichtungszeit", "iso",
];

export interface Album {
  id: number;
  name: string;
  /** Übergeordnetes Album, null = ganz oben */
  eltern: number | null;
  /** Fotos direkt im Album */
  anzahl: number;
  /** Fotos im Album und allen Unteralben zusammen (jedes einmal) */
  anzahl_gesamt: number;
  /** Foto für die Kachel, null bei leerem Album */
  titelfoto: number | null;
  /** Vorschau-Zustand des Titelfotos (wie FotoKurz.v) */
  titel_v: 0 | 1 | 2;
  erstellt_am: string;
  sortiert_nach: Sortierung;
  umgekehrt: boolean;
  /** Auch die Fotos der Unteralben zeigen */
  unteralben_zeigen: boolean;
}

export interface AlbumKurz {
  id: number;
  name: string;
}

/** Für „Rückgängig“ nach dem Entfernen aus einem Album */
export interface AlbumEintrag {
  album_id: number;
  foto_id: number;
  position: number;
  hinzugefuegt_am: string;
}

export interface ZuAlbenErgebnis {
  neu: number;
  schon_drin: number;
}

/** Kurze Fehlerkennung vom Programmkern */
export type FehlerKennung =
  | "allgemein"
  | "nicht_gefunden"
  | "neuere_version"
  | "name_leer"
  | "name_vorhanden"
  | "ziel_ungueltig"
  | "platte_voll"
  | "in_bibliothek"
  | "nicht_leer"
  | "kein_zugriff";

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

/** Ein Teil der Speicherplatz-Übersicht */
export interface SpeicherTeil {
  /** Schlüssel (Daten-Bereiche) oder Name (Jahr, Ordner) */
  name: string;
  bytes: number;
  anzahl: number;
  /** Nur bei Herkunftsordnern */
  pfad?: string;
}

export interface Speicherplatz {
  gesamt: number;
  fotos: SpeicherTeil;
  videos: SpeicherTeil;
  /** Handy: Fotos und Videos an Ort und Stelle (nicht in `gesamt`, ohne Papierkorb) */
  handy_fotos: SpeicherTeil;
  handy_videos: SpeicherTeil;
  papierkorb: SpeicherTeil;
  vorschau: number;
  daten: number;
  karten: number;
  sonstiges: number;
  /** Fotos/Videos, die sich den Platz mit dem Original teilen (Verknüpfung) */
  geteilt: number;
  laufwerk: { name: string; frei: number; gesamt: number } | null;
  nach_jahr: SpeicherTeil[];
  nach_herkunft: SpeicherTeil[];
  daten_teile: SpeicherTeil[];
}

export interface HinzufuegenErgebnis {
  hinzugefuegt: number;
  schon_vorhanden: number;
  beschaedigt: number;
  nicht_unterstuetzt: number;
  nicht_lesbar: number;
  /** iPhone-Fotos, für die Windows eine Erweiterung fehlt */
  heic_erweiterung_fehlt: number;
  /** Kurze Filme zu iPhone-Live-Fotos (werden ausgelassen) */
  live_fotos: number;
  /** iPhone-Videos (HEVC), die Windows ohne Erweiterung noch nicht zeigen kann (sind aber übernommen) */
  video_erweiterung_fehlt: number;
  kein_platz: boolean;
  /** Lagen im Papierkorb und sind durch das Hinzufügen wieder da */
  aus_papierkorb: number;
  /** Nur wenn direkt in ein Album hinzugefügt wurde */
  album: ZuAlbenErgebnis | null;
  /** Nur wenn Ordner gleich in Alben einsortiert wurden */
  ordner: OrdnerAlbenErgebnis | null;
}

/** Was in einem Ordner steckt (vor dem Hinzufügen) */
export interface OrdnerInfo {
  pfad: string;
  name: string;
  fotos: number;
  /** Unterordner mit Fotos (beliebig tief) */
  unterordner: number;
  /** Einige Unterordner als Beispiel */
  beispiele: string[];
}

export type OrdnerZiel = { art: "neu"; name: string | null } | { art: "vorhanden"; album: number };

export interface OrdnerAlben {
  ziel: OrdnerZiel;
  unteralben: boolean;
}

export interface OrdnerAlbenErgebnis {
  album: number | null;
  alben_neu: number;
  fotos: number;
}

/** Fotos auf dem Handy (nur Android) */
export type HandyErlaubnis = "alle" | "teilweise" | "keine";

export interface HandyInfo {
  erlaubnis: HandyErlaubnis;
  /** Gewählte Ordner; `null`, solange noch nie gewählt wurde */
  ordner: string[] | null;
  /** Ordner, deren neue Fotos von selbst in ein Album kommen */
  ordner_alben: { ordner: string; album: number; erstellt_am: string; unteralben: boolean }[];
}

export interface HandyOrdner {
  pfad: string;
  /** Name laut Android, z. B. „Camera“ */
  name: string;
  anzahl: number;
}

export interface HandyAbgleich {
  neu: number;
  wiedergefunden: number;
  aufgefrischt: number;
  aufgefrischte: number[];
  fehlen: number;
  beschaedigt: number;
  nicht_lesbar: number;
  /** Fotos, die von selbst in das Album ihres Ordners gekommen sind */
  in_alben: number;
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

export interface SicherungErgebnis {
  ordner: string;
  fotos: number;
  kopiert: number;
  fehlgeschlagen: number;
  zeit: string;
}

export interface SicherungFortschritt {
  erledigt: number;
  gesamt: number;
}

/** Was passiert, wenn dieser Ordner als neuer Speicherort gewählt wird? */
export type Zielpruefung =
  | { art: "gleich" }
  | { art: "umziehen"; ordner: string }
  | { art: "oeffnen"; ordner: string; fotos: number };

export interface WeitergabeErgebnis {
  /** Neu angelegter Ordner (nur für „Ordner öffnen“) */
  ordner: string;
  /** Sein Name zum Anzeigen */
  name: string;
  fertig: number;
  fehlgeschlagen: number;
}

export interface Reise {
  /** „von/bis“ */
  schluessel: string;
  /** Vorschlag für den Albumnamen */
  name: string;
  von: string;
  bis: string;
  anzahl: number;
  vorschau: FotoKurz[];
  ids: number[];
}

export interface WegPunkt {
  id: number;
  b: number;
  l: number;
  zeit: string;
}

export interface Speicherkarte {
  laufwerk: string;
  name: string | null;
  ordner: string;
  fotos: number;
}

export interface UmzugErgebnis {
  ordner: string;
  fotos: number;
  fehlgeschlagen: number;
}

export interface EinstellungenInfo {
  bibliothek: string;
  sicherung_ziel: string | null;
  sicherung_zuletzt: string | null;
  /** Nur beim Entwickeln: Bibliothek fest vorgegeben */
  vorgegeben: boolean;
}

export const api = {
  einstellungenInfo: () => invoke<EinstellungenInfo>("einstellungen_info"),
  sicherungErstellen: (ziel: string) => invoke<SicherungErgebnis>("sicherung_erstellen", { ziel }),
  zielPruefen: (ziel: string) => invoke<Zielpruefung>("ziel_pruefen", { ziel }),
  bibliothekUmziehen: (ordner: string) => invoke<UmzugErgebnis>("bibliothek_umziehen", { ordner }),
  bibliothekOeffnen: (ordner: string) => invoke<void>("bibliothek_oeffnen", { ordner }),
  neuStarten: () => invoke<void>("neu_starten"),
  startInfo: () => invoke<StartInfo>("start_info"),
  /** Gewähltes App-Symbol – nur auf dem Handy, auf dem PC `null` */
  appSymbolLesen: () => invoke<string | null>("app_symbol_lesen"),
  appSymbolSetzen: (name: string) => invoke<void>("app_symbol_setzen", { name }),
  /** `null` auf dem PC */
  handyInfo: () => invoke<HandyInfo | null>("handy_info"),
  handyErlaubnisErfragen: () => invoke<HandyErlaubnis>("handy_erlaubnis_erfragen"),
  handyEinstellungenOeffnen: () => invoke<void>("handy_einstellungen_oeffnen"),
  handyOrdnerListe: () => invoke<HandyOrdner[]>("handy_ordner_liste"),
  handyOrdnerSetzen: (ordner: string[]) => invoke<void>("handy_ordner_setzen", { ordner }),
  handyOrdnerInAlben: (ordner: string[], plan: OrdnerAlben) => invoke<OrdnerAlbenErgebnis>("handy_ordner_in_alben", { ordner, plan }),
  handyAbgleichen: () => invoke<HandyAbgleich>("handy_abgleichen"),
  alleFotos: () => invoke<FotoKurz[]>("alle_fotos"),
  fotoDetails: (id: number) => invoke<FotoDetails>("foto_details", { id }),
  alleKameradaten: (id: number) => invoke<Feld[]>("alle_kameradaten", { id }),
  bearbeitung: (id: number) => invoke<Bearbeitung | null>("bearbeitung", { id }),
  bearbeitungSpeichern: (id: number, bearbeitung: Bearbeitung | null) =>
    invoke<Bearbeitung | null>("bearbeitung_speichern", { id, bearbeitung }),
  autoVerbessern: (id: number) => invoke<[number, number, number]>("auto_verbessern", { id }),
  beschreibungSetzen: (id: number, text: string) => invoke<string | null>("beschreibung_setzen", { id, text }),
  heuteVorJahren: (monatTag: string, jahr: number) => invoke<FruehererTag[]>("heute_vor_jahren", { monatTag, jahr }),
  jahresrueckblick: (jahr: number) => invoke<FotoKurz[]>("jahresrueckblick", { jahr }),
  /** Dateiname der gewählten Diashow-Musik (oder null) */
  musik: () => invoke<string | null>("musik"),
  weitergeben: (fotos: number[], ziel: string, weitergabe: { groesse: number; mit_ort: boolean }) =>
    invoke<WeitergabeErgebnis>("weitergeben", { fotos, ziel, weitergabe }),
  /** Handy: vorbereitete Druckseiten mit dem Druckdienst von Android drucken (kehrt zurück, wenn Android fertig ist) */
  handyDrucken: (titel: string) => invoke<void>("handy_drucken", { titel }),
  /** Handy: Kopien anlegen und „Teilen“ von Android öffnen */
  teilen: (fotos: number[], weitergabe: { groesse: number; mit_ort: boolean }, titel: string) =>
    invoke<WeitergabeErgebnis>("teilen", { fotos, weitergabe, titel }),
  ordnerZeigen: (pfad: string) => invoke<void>("ordner_zeigen", { pfad }),
  videoMitWindows: (id: number) => invoke<void>("video_mit_windows", { id }),
  speicherplatz: () => invoke<Speicherplatz>("speicherplatz"),
  /** Vollbild: am PC das Fenster, auf dem Handy ohne Uhrzeit- und Gestenleiste */
  vollbild: (an: boolean) => invoke<void>("vollbild", { an }),
  reisen: () => invoke<Reise[]>("reisen"),
  reiseAblehnen: (schluessel: string) => invoke<void>("reise_ablehnen", { schluessel }),
  speicherkartenBeobachten: () => invoke<void>("speicherkarten_beobachten"),
  reiseweg: (fotos: number[]) => invoke<WegPunkt[]>("reiseweg", { fotos }),
  musikSetzen: (pfad: string | null) => invoke<string | null>("musik_setzen", { pfad }),
  datumSetzen: (fotos: number[], datum: string, uhrzeit: string | null) =>
    invoke<DatumVorher[]>("datum_setzen", { fotos, datum, uhrzeit }),
  datumZuruecksetzen: (fotos: number[]) => invoke<DatumVorher[]>("datum_zuruecksetzen", { fotos }),
  datenWiederherstellen: (liste: DatumVorher[]) => invoke<void>("daten_wiederherstellen", { liste }),
  ortSetzen: (fotos: number[], breite: number, laenge: number) => invoke<OrtVorher[]>("ort_setzen", { fotos, breite, laenge }),
  ortVonHandEntfernen: (fotos: number[]) => invoke<OrtVorher[]>("ort_von_hand_entfernen", { fotos }),
  orteWiederherstellen: (liste: OrtVorher[]) => invoke<void>("orte_wiederherstellen", { liste }),
  ortSuchen: (text: string, nahe: [number, number] | null) => invoke<OrtVorschlag[]>("ort_suchen", { text, nahe }),
  ortAn: (breite: number, laenge: number) => invoke<OrtName>("ort_an", { breite, laenge }),
  orteVomSelbenTag: (fotos: number[]) => invoke<OrtVorschlag[]>("orte_vom_selben_tag", { fotos }),
  histogramm: (id: number) => invoke<Histogramm>("histogramm", { id }),
  fotosHinzufuegen: (pfade: string[], album: number | null = null, ordnerAlben: OrdnerAlben | null = null) =>
    invoke<HinzufuegenErgebnis>("fotos_hinzufuegen", { pfade, album, ordnerAlben }),
  ordnerAnsehen: (pfade: string[]) => invoke<OrdnerInfo[]>("ordner_ansehen", { pfade }),

  alben: () => invoke<Album[]>("alben"),
  albumAnlegen: (name: string, eltern: number | null = null) => invoke<number>("album_anlegen", { name, eltern }),
  albumVerschieben: (album: number, eltern: number | null) => invoke<void>("album_verschieben", { album, eltern }),
  albumUnteralbenZeigen: (album: number, zeigen: boolean) => invoke<void>("album_unteralben_zeigen", { album, zeigen }),
  albumUmbenennen: (album: number, name: string) => invoke<void>("album_umbenennen", { album, name }),
  albumLoeschen: (album: number) => invoke<void>("album_loeschen", { album }),
  albumWiederherstellen: (album: number) => invoke<void>("album_wiederherstellen", { album }),
  albumFotos: (album: number) => invoke<FotoKurz[]>("album_fotos", { album }),
  zuAlbenHinzufuegen: (alben: number[], fotos: number[]) => invoke<ZuAlbenErgebnis>("zu_alben_hinzufuegen", { alben, fotos }),
  ausAlbumEntfernen: (album: number, fotos: number[], mitUnteralben: boolean) =>
    invoke<AlbumEintrag[]>("aus_album_entfernen", { album, fotos, mitUnteralben }),
  albumEintraegeZurueck: (eintraege: AlbumEintrag[]) => invoke<void>("album_eintraege_zurueck", { eintraege }),
  albumReihenfolgeSetzen: (album: number, fotos: number[]) => invoke<void>("album_reihenfolge_setzen", { album, fotos }),
  albumSortierungSetzen: (album: number, nach: Sortierung, umgekehrt: boolean) =>
    invoke<void>("album_sortierung_setzen", { album, nach, umgekehrt }),
  albumTitelfotoSetzen: (album: number, foto: number | null) => invoke<void>("album_titelfoto_setzen", { album, foto }),

  schlagwoerter: () => invoke<Schlagwort[]>("schlagwoerter"),
  schlagwoerterDerFotos: (fotos: number[]) => invoke<SchlagwortInAuswahl[]>("schlagwoerter_der_fotos", { fotos }),
  schlagwortVergeben: (fotos: number[], name: string) => invoke<{ id: number; neu: number }>("schlagwort_vergeben", { fotos, name }),
  schlagwortEntfernen: (fotos: number[], schlagwort: number) =>
    invoke<SchlagwortEintrag[]>("schlagwort_entfernen", { fotos, schlagwort }),
  schlagwortLoeschen: (schlagwort: number) => invoke<SchlagwortGeloescht>("schlagwort_loeschen", { schlagwort }),
  schlagwortWiederherstellen: (geloescht: SchlagwortGeloescht) => invoke<number>("schlagwort_wiederherstellen", { geloescht }),
  schlagwortAnlegen: (name: string, eltern: number | null) => invoke<number>("schlagwort_anlegen", { name, eltern }),
  schlagwortVerschieben: (schlagwort: number, eltern: number | null) => invoke<void>("schlagwort_verschieben", { schlagwort, eltern }),
  schlagwortEintraegeZurueck: (eintraege: SchlagwortEintrag[]) => invoke<void>("schlagwort_eintraege_zurueck", { eintraege }),
  schlagwortUmbenennen: (schlagwort: number, name: string) => invoke<number>("schlagwort_umbenennen", { schlagwort, name }),
  favoritSetzen: (fotos: number[], an: boolean) => invoke<number>("favorit_setzen", { fotos, an }),
  fotosAbfragen: (abfrage: Abfrage) => invoke<FotoKurz[]>("fotos_abfragen", { abfrage }),
  kalender: () => invoke<KalenderTag[]>("kalender"),
  karte: () => invoke<KartenDaten>("karte"),
  kartenpakete: () => invoke<KartenPaket[]>("kartenpakete"),
  kartenpaketeHinzufuegen: (pfade: string[]) => invoke<KartenUebernahme>("kartenpakete_hinzufuegen", { pfade }),
  /** Handy: Dateiauswahl von Android, Karten kopieren und übernehmen (alles leer, wenn nichts gewählt wurde) */
  handyKartenHolen: () => invoke<KartenUebernahme>("handy_karten_holen"),
  angabenWeitergeben: (ziel: string) => invoke<AngabenWeitergegeben>("angaben_weitergeben", { ziel }),
  handyAngabenWeitergeben: () => invoke<AngabenWeitergegeben | null>("handy_angaben_weitergeben"),
  /** PC: Datei aus der Dateiauswahl; Handy: null → Dateiauswahl von Android. null = nichts gewählt */
  angabenLesen: (datei: string | null) => invoke<AngabenUebernahme | null>("angaben_lesen", { datei }),
  angabenUebernehmen: () => invoke<AngabenUebernahme>("angaben_uebernehmen"),
  angabenVerwerfen: () => invoke<void>("angaben_verwerfen"),
  angabenRueckgaengig: () => invoke<void>("angaben_rueckgaengig"),
  kartenpaketEntfernen: (datei: string) => invoke<string>("kartenpaket_entfernen", { datei }),
  kartenpaketZurueckholen: (datei: string) => invoke<void>("kartenpaket_zurueckholen", { datei }),
  kartenpaketeEntfernt: () => invoke<EntfernteKarte[]>("kartenpakete_entfernt"),
  kartenpaketLoeschen: (datei: string) => invoke<void>("kartenpaket_loeschen", { datei }),
  filterAuswahl: () => invoke<FilterAuswahl>("filter_auswahl"),
  alleSortierung: () => invoke<AlleSortierung>("alle_sortierung"),
  alleSortierungSetzen: (sortierung: AlleSortierung) => invoke<void>("alle_sortierung_setzen", { sortierung }),

  inPapierkorb: (fotos: number[]) => invoke<number[]>("in_papierkorb", { fotos }),
  ausPapierkorb: (fotos: number[]) => invoke<number>("aus_papierkorb", { fotos }),
  papierkorb: () => invoke<FotoKurz[]>("papierkorb"),
  papierkorbAnzahl: () => invoke<number>("papierkorb_anzahl"),
  papierkorbLeeren: (fotos: number[] | null) => invoke<{ geloescht: number; fehlgeschlagen: number }>("papierkorb_leeren", { fotos }),
};

export const ereignisse = {
  hinzufuegenFortschritt: (f: (p: HinzufuegenFortschritt) => void): Promise<UnlistenFn> =>
    listen<HinzufuegenFortschritt>("hinzufuegen-fortschritt", (e) => f(e.payload)),
  vorschauFortschritt: (f: (p: VorschauFortschritt) => void): Promise<UnlistenFn> =>
    listen<VorschauFortschritt>("vorschau-fortschritt", (e) => f(e.payload)),
  sicherungFortschritt: (f: (p: SicherungFortschritt) => void): Promise<UnlistenFn> =>
    listen<SicherungFortschritt>("sicherung-fortschritt", (e) => f(e.payload)),
  umzugFortschritt: (f: (p: SicherungFortschritt) => void): Promise<UnlistenFn> =>
    listen<SicherungFortschritt>("umzug-fortschritt", (e) => f(e.payload)),
  speicherkarte: (f: (k: Speicherkarte) => void): Promise<UnlistenFn> =>
    listen<Speicherkarte>("speicherkarte", (e) => f(e.payload)),
  weitergabeFortschritt: (f: (p: SicherungFortschritt) => void): Promise<UnlistenFn> =>
    listen<SicherungFortschritt>("weitergabe-fortschritt", (e) => f(e.payload)),
};

/** „?s=…“ nach dem Bearbeiten, damit das neue Bild geladen wird */
function stand(id: number): string {
  const s = bildStand[id];
  return s ? `?s=${s}` : "";
}

/** Adresse eines Vorschaubilds (eigenes lokales Protokoll „foto“). */
export function vorschauAdresse(id: number): string {
  return convertFileSrc(`v-${id}`, "foto") + stand(id);
}

/** Adresse des großen Bilds (bearbeitet, falls das Foto bearbeitet wurde). */
export function originalAdresse(id: number): string {
  return convertFileSrc(`o-${id}`, "foto") + stand(id);
}

/** Der Film selbst (nur bei Videos; wird stückweise geladen, damit man spulen kann). */
export function filmAdresse(id: number): string {
  return convertFileSrc(`f-${id}`, "foto");
}

/** Großes Bild ohne Bearbeitung (zum Bearbeiten selbst). */
export function unbearbeitetAdresse(id: number): string {
  return convertFileSrc(`u-${id}`, "foto");
}

/** Adresse der Diashow-Musik; `nr` ändert sich, wenn andere Musik gewählt wird. */
export function musikAdresse(nr: number): string {
  return convertFileSrc(`m-${nr}`, "foto");
}

/** Adressvorlage für die Kacheln einer Detailkarte (MapLibre ersetzt {z}/{x}/{y}). */
export function kachelAdresse(nr: number): string {
  return `${convertFileSrc("k", "foto")}/${nr}/{z}/{x}/{y}`;
}
