// Gemeinsamer Zustand der Oberfläche.
import { bildGeaendert } from "./bildstand.svelte";
import type { Bearbeitung } from "./bearbeitung";
import {
  api,
  ereignisse,
  type Abfrage,
  type Album,
  type AlleSortierung,
  type EinstellungenInfo,
  type FehlerKennung,
  type Filter,
  type FotoKurz,
  type HandyErlaubnis,
  type HandyInfo,
  type FruehererTag,
  type Reise,
  type WegPunkt,
  type HinzufuegenErgebnis,
  type KalenderTag,
  type KartenDaten,
  type KartenPaket,
  type KartenUebernahme,
  type AngabenUebernahme,
  type EntfernteKarte,
  type OrdnerAlben,
  type OrdnerInfo,
  type Schlagwort,
  type SchlagwortEintrag,
  type SchlagwortGeloescht,
  type Sortierung,
} from "./api";
import { Baum } from "./baum";
import { passt, type OrtStufe } from "./kartengruppen";
import { T } from "./texte";
import { ordnerName } from "./handy";

export interface Meldung {
  id: number;
  zeilen: string[];
  art: "info" | "erfolg" | "warnung";
  /** Millisekunden bis zum Ausblenden; 0 = bleibt, bis man „OK“ drückt */
  dauer: number;
  /** Zusätzlicher Knopf, z. B. „Rückgängig“ */
  aktion?: { text: string; ausfuehren: () => void };
}

export type Ansicht =
  | { art: "alle" }
  | { art: "alben" }
  | { art: "album"; id: number }
  | { art: "favoriten" }
  | { art: "schlagwoerter" }
  | { art: "schlagwort"; id: number }
  | { art: "suche" }
  | { art: "papierkorb" }
  | { art: "einstellungen" }
  | { art: "speicher" }
  | { art: "kalender" }
  | { art: "kalender_monat"; monat: string }
  | { art: "kalender_tag"; tag: string }
  | { art: "karte" }
  /** Fotos an einem Ort der Karte; `weg` = [Italien, Toskana, Lucca] */
  | { art: "ort"; weg: OrtStufe[] };

/** Ein Monat im Kalender („JJJJ-MM“) mit seinen Fotos */
export interface KalenderMonat {
  monat: string;
  anzahl: number;
  tage: number;
  /** Titelbild: das des Tages mit den meisten Fotos */
  foto: number;
  v: 0 | 1 | 2;
}

/** Ist die Ansicht ein Teil des Kalenders? */
export function imKalender(a: Ansicht): boolean {
  return a.art === "kalender" || a.art === "kalender_monat" || a.art === "kalender_tag";
}

const KEIN_FILTER: Filter = {
  kamera: null,
  objektiv: null,
  sterne_min: null,
  brennweite: null,
  schlagwoerter_mit: [],
  schlagwoerter_alle: false,
  schlagwoerter_ohne: [],
  alben_ohne: [],
};

/** Für einfache Vergleiche beim Suchen: klein, Umlaute wie Grundbuchstaben */
export function falten(s: string): string {
  return s
    .toLocaleLowerCase("de-DE")
    .replace(/ß/g, "ss")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");
}

/** Rückfrage vor dem Löschen/Entfernen */
export interface Frage {
  titel: string;
  text: string;
  ja: string;
  /** Symbol des Bestätigen-Knopfs: Mülleimer (löschen), Ordner-Minus (nur aus dem Album nehmen) oder
   *  Übernehmen (Angaben eines anderen Geräts – nichts Gefährliches, daher als Hauptknopf) */
  symbol?: "loeschen" | "entfernen" | "uebernehmen";
  /** Aufzählung unter dem Text (z. B. was übernommen wird) */
  zeilen?: string[];
  /** Hinweis unter der Aufzählung */
  hinweis?: string;
  antwort: (ja: boolean) => void;
}

/** Eingabe eines Namens (neues Album, umbenennen). `speichern` liefert eine Fehlermeldung oder null. */
export interface NamensFrage {
  titel: string;
  knopf: string;
  vorgabe: string;
  /** Beschriftung des Eingabefelds (Standard: Name des Albums) */
  beschriftung?: string;
  platzhalter?: string;
  speichern: (name: string) => Promise<string | null>;
  abbrechen?: () => void;
}

/** Dialog „Zu Album hinzufügen“ */
export interface AlbumWahl {
  fotos: number[];
  /** Wird nach erfolgreichem Hinzufügen aufgerufen */
  danach?: () => void;
}

/** Rückfrage beim Hinzufügen von Ordnern: in ein Album? (null = abgebrochen, "ohne" = ohne Album) */
export interface OrdnerFrage {
  ordner: OrdnerInfo[];
  /** Handy: ein schon gewählter Ordner soll (nachträglich) ein Album werden – ohne „nur hinzufügen“ */
  nurAlbum?: boolean;
  antwort: (plan: OrdnerAlben | "ohne" | null) => void;
}

/** Ablauf beim Ändern des Speicherorts */
export type Speicherort =
  | { art: "umziehen"; ordner: string }
  | { art: "oeffnen"; ordner: string; fotos: number }
  | { art: "laeuft"; erledigt: number; gesamt: number }
  | { art: "fertig"; fehlgeschlagen: number; geoeffnet: boolean };

/** Wie lange „Rückgängig“ angeboten wird */
const RUECKGAENGIG_MS = 10000;
const TAG_MS = 24 * 60 * 60 * 1000;

/** Heutiges Datum „JJJJ-MM-TT“ (Ortszeit) */
function heuteText(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

function kennung(e: unknown): FehlerKennung {
  return typeof e === "string" ? (e as FehlerKennung) : "allgemein";
}

const deutsch = new Intl.Collator("de-DE", { sensitivity: "base", numeric: true });

class Zustand {
  fotos = $state<FotoKurz[]>([]);
  geladen = $state(false);
  startFehler = $state(false);

  ansicht = $state<Ansicht>({ art: "alle" });
  alben = $state<Album[]>([]);
  /** Fotos des gerade gezeigten Albums, in Album-Reihenfolge */
  albumFotos = $state<FotoKurz[]>([]);
  albumGeladen = $state(false);

  /** Auswahlmodus: Nummern der ausgewählten Fotos; null = kein Auswahlmodus */
  auswahl = $state<Set<number> | null>(null);
  /** Fotos für dieses Album aus „Alle Fotos“ auswählen (Album-Nummer) */
  auswahlFuer = $state<number | null>(null);
  /** Reihenfolge im Album ändern */
  sortieren = $state(false);

  /** Hinzufügen läuft gerade */
  hinzufuegen = $state<{ phase: "suchen" | "kopieren"; erledigt: number; gesamt: number } | null>(null);
  /** Vorschaubilder werden erzeugt */
  vorschau = $state<{ fertig: number; gesamt: number } | null>(null);
  /** Laufende Sicherung */
  sicherung = $state<{ erledigt: number; gesamt: number } | null>(null);
  /** Speicherort ändern (Fenster mit Rückfrage, Fortschritt, Neustart) */
  speicherort = $state<Speicherort | null>(null);
  /** Fotos auf dem Handy: Erlaubnis und gewählte Ordner; null auf dem PC */
  handy = $state<HandyInfo | null>(null);
  /** Das laufende Hinzufügen ist das Durchsehen der Handy-Ordner */
  handyLaeuft = $state(false);
  private handyZuletzt = 0;
  /** Fenster „Welche Ordner soll die Fotothek zeigen?“ */
  handyOrdnerDialog = $state(false);

  /** Index in `sichtbareFotos` für die Großansicht, oder null */
  grossansicht = $state<number | null>(null);
  /** Zählt bei jeder Album-Änderung hoch (damit z. B. die Großansicht ihre Angaben neu lädt) */
  albenStand = $state(0);

  frage = $state<Frage | null>(null);
  namensFrage = $state<NamensFrage | null>(null);
  albumWahl = $state<AlbumWahl | null>(null);
  /** Album, dessen Sortier-Fenster offen ist („alle“ = Sortierung für Alle Fotos, Favoriten, Suche …) */
  sortierDialog = $state<number | "alle" | null>(null);
  /** Fotos, deren Schlagwörter gerade bearbeitet werden */
  schlagwortDialog = $state<number[] | null>(null);
  /** Foto, das gerade bearbeitet wird */
  bearbeiten = $state<{ id: number; endung: string } | null>(null);
  /** Laufende Diashow: Fotos (Reihenfolge der Ansicht) und Startfoto */
  diashow = $state<{ fotos: { id: number; zeit: string }[]; start: number } | null>(null);
  /** Fotos, deren Datum bzw. Ort gerade von Hand festgelegt wird */
  datumDialog = $state<number[] | null>(null);
  ortDialog = $state<number[] | null>(null);
  /** Fotos, die gerade weitergegeben bzw. gedruckt werden */
  weitergebenDialog = $state<number[] | null>(null);
  druckDialog = $state<number[] | null>(null);
  /** „Ort merken“ – zum Einfügen bei anderen Fotos */
  gemerkterOrt = $state<{ b: number; l: number; name: string } | null>(null);
  /** Zählt Änderungen an Datum oder Ort (Details neu laden) */
  fotoStand = $state(0);
  filterDialog = $state(false);
  ordnerFrage = $state<OrdnerFrage | null>(null);
  /** Begrüßung (beim ersten Start oder aus den Einstellungen) */
  begruessung = $state(false);
  einstellungen = $state<EinstellungenInfo | null>(null);
  /** Detailkarten (Einstellungen) */
  kartenPakete = $state<KartenPaket[]>([]);
  kartenEntfernt = $state<EntfernteKarte[]>([]);
  /** Eine Karte wird gerade übernommen */
  kartenArbeit = $state(false);
  /** Etappe Ü: Angaben werden gerade gespeichert oder übernommen */
  angabenArbeit = $state(false);
  /** Zählt bei jeder Änderung der Detailkarten hoch (die Karte zeichnet sich dann neu) */
  kartenStand = $state(0);

  // ---- Schlagwörter, Favoriten, Suche, Filter ----
  schlagwoerter = $state<Schlagwort[]>([]);
  /** Zählt bei jeder Schlagwort-Änderung hoch (Großansicht lädt neu) */
  schlagwortStand = $state(0);
  suchtext = $state("");
  filter = $state<Filter>({ ...KEIN_FILTER });
  alleSortierung = $state<AlleSortierung>({ nach: "datum", umgekehrt: true });
  /** Fotos für Favoriten, Schlagwort, Suche und gefilterte/umsortierte „Alle Fotos“ */
  abfrageFotos = $state<FotoKurz[]>([]);
  abfrageGeladen = $state(false);
  private abfrageNr = 0;
  papierkorbFotos = $state<FotoKurz[]>([]);
  papierkorbGeladen = $state(false);
  papierkorbAnzahl = $state(0);
  private suchTimer: ReturnType<typeof setTimeout> | undefined;
  /** Album, für das „Verschieben“ offen ist */
  verschiebenDialog = $state<number | null>(null);
  /** Schlagwort, für das „Verschieben“ offen ist */
  schlagwortVerschiebenDialog = $state<number | null>(null);
  // ---- Kalender ----
  kalenderTage = $state<KalenderTag[]>([]);
  kalenderGeladen = $state(false);
  /** Zuletzt geöffneter Monat bzw. Tag – bekommt beim Zurückgehen den Fokus */
  kalenderZuletzt = $state<string | null>(null);
  /** Zuletzt gezeigter Kartenausschnitt (beim Zurückkehren zur Karte wieder derselbe) */
  karteKamera = $state<{ mitte: [number, number]; zoom: number } | null>(null);
  /** Fotos mit Ort und die Namen dazu (für Karte und Orts-Ansicht) */
  kartenDaten = $state<KartenDaten | null>(null);
  /** Nach dem Laden der Orts-Ansicht gleich das erste Foto groß zeigen (Klick auf ein einzelnes Foto der Karte) */
  private grossNachLaden = false;
  /** Aufgeklappte Schlagwörter in der Übersicht */
  schlagwoerterOffen = $state(new Set<number>());

  meldungen = $state<Meldung[]>([]);
  private naechsteMeldung = 1;
  /** Alle seit dem Start gemeldeten Vorschau-Zustände (gegen Zeitlücken beim Laden der Liste) */
  private vorschauBekannt = new Map<number, 1 | 2>();

  filterAktiv = $derived(
    this.filter.kamera !== null ||
      this.filter.objektiv !== null ||
      this.filter.sterne_min !== null ||
      this.filter.brennweite !== null ||
      this.filter.schlagwoerter_mit.length > 0 ||
      this.filter.schlagwoerter_ohne.length > 0 ||
      this.filter.alben_ohne.length > 0,
  );

  /** Schlagwörter als Baum (Ober- und Unter-Schlagwörter) */
  schlagwortBaum = $derived(new Baum(this.schlagwoerter));

  /** Standard bei „Alle Fotos“: neueste zuerst (dann reicht die schnelle Liste) */
  private standardSortierung = $derived(this.alleSortierung.nach === "datum" && this.alleSortierung.umgekehrt);

  /** Braucht die Ansicht eine eigene Abfrage (statt der Liste aller Fotos)? */
  brauchtAbfrage = $derived(
    this.ansicht.art === "favoriten" ||
      this.ansicht.art === "schlagwort" ||
      this.ansicht.art === "kalender_tag" ||
      this.ansicht.art === "ort" ||
      this.ansicht.art === "suche" ||
      (this.ansicht.art === "alle" && (this.filterAktiv || !this.standardSortierung)),
  );

  /** Fotos der aktuellen Ansicht (für Raster und Großansicht) */
  sichtbareFotos = $derived(
    this.ansicht.art === "album"
      ? this.albumFotos
      : this.ansicht.art === "papierkorb"
        ? this.papierkorbFotos
        : this.brauchtAbfrage
          ? this.abfrageFotos
          : this.fotos,
  );

  /** Ansicht mit Filter- und Sortierknöpfen */
  hatFilter = $derived(["alle", "favoriten", "schlagwort", "suche"].includes(this.ansicht.art));

  /** Nach Monat und Tag gruppieren, wenn nach Datum sortiert */
  gruppieren = $derived(this.alleSortierung.nach === "datum" && this.ansicht.art !== "kalender_tag");

  /** Tage mit Fotos nach „JJJJ-MM-TT“ */
  kalenderKarte = $derived(new Map(this.kalenderTage.map((t) => [t.tag, t])));

  /** Monate mit Fotos, ältester zuerst */
  kalenderMonate = $derived.by(() => {
    const aus: KalenderMonat[] = [];
    let groesster = 0;
    for (const t of this.kalenderTage) {
      const m = t.tag.slice(0, 7);
      let letzter = aus[aus.length - 1];
      if (!letzter || letzter.monat !== m) {
        letzter = { monat: m, anzahl: 0, tage: 0, foto: t.foto, v: t.v };
        aus.push(letzter);
        groesster = 0;
      }
      letzter.anzahl += t.anzahl;
      letzter.tage += 1;
      if (t.anzahl > groesster) {
        groesster = t.anzahl;
        letzter.foto = t.foto;
        letzter.v = t.v;
      }
    }
    return aus;
  });

  /** Jahre mit Fotos, neuestes zuerst – je mit seinen Monaten */
  kalenderJahre = $derived.by(() => {
    const jahre = new Map<number, { jahr: number; anzahl: number; monate: Map<number, KalenderMonat> }>();
    for (const m of this.kalenderMonate) {
      const j = Number(m.monat.slice(0, 4));
      let e = jahre.get(j);
      if (!e) {
        e = { jahr: j, anzahl: 0, monate: new Map() };
        jahre.set(j, e);
      }
      e.anzahl += m.anzahl;
      e.monate.set(Number(m.monat.slice(5, 7)), m);
    }
    return [...jahre.values()].sort((a, b) => b.jahr - a.jahr);
  });

  aktuellesSchlagwort = $derived(
    this.ansicht.art === "schlagwort" ? this.schlagwoerter.find((s) => s.id === (this.ansicht as { id: number }).id) ?? null : null,
  );

  aktuellesAlbum = $derived(
    this.ansicht.art === "album" ? this.alben.find((a) => a.id === (this.ansicht as { id: number }).id) ?? null : null,
  );

  /** Unteralben je Album (null = ganz oben), nach Namen sortiert */
  private kinderKarte = $derived.by(() => {
    const ids = new Set(this.alben.map((a) => a.id));
    const karte = new Map<number | null, Album[]>();
    for (const a of this.alben) {
      // Ein Album, dessen übergeordnetes Album fehlt, gilt als ganz oben
      const platz = a.eltern !== null && ids.has(a.eltern) ? a.eltern : null;
      const liste = karte.get(platz);
      if (liste) liste.push(a);
      else karte.set(platz, [a]);
    }
    return karte;
  });

  /** Unteralben eines Albums (null = Alben ganz oben) */
  kinder(id: number | null): Album[] {
    return this.kinderKarte.get(id) ?? [];
  }

  /** Das Album und alle Alben darüber, von oben nach unten */
  pfad(id: number): Album[] {
    const weg: Album[] = [];
    const gesehen = new Set<number>();
    let a = this.alben.find((x) => x.id === id);
    while (a && !gesehen.has(a.id)) {
      gesehen.add(a.id);
      weg.unshift(a);
      const eltern = a.eltern;
      a = eltern === null ? undefined : this.alben.find((x) => x.id === eltern);
    }
    return weg;
  }

  /** Alle Unteralben (beliebig tief) eines Albums, ohne das Album selbst */
  nachkommen(id: number): number[] {
    const aus: number[] = [];
    const stapel = [...this.kinder(id)];
    while (stapel.length > 0) {
      const a = stapel.pop()!;
      if (aus.includes(a.id) || a.id === id) continue;
      aus.push(a.id);
      stapel.push(...this.kinder(a.id));
    }
    return aus;
  }

  /** Alle Alben in Baum-Reihenfolge mit Einrücktiefe (für Listen in Fenstern) */
  baumListe = $derived.by(() => {
    const aus: { album: Album; tiefe: number }[] = [];
    const gesehen = new Set<number>();
    const zweig = (liste: Album[], tiefe: number) => {
      for (const a of liste) {
        if (gesehen.has(a.id)) continue;
        gesehen.add(a.id);
        aus.push({ album: a, tiefe });
        zweig(this.kinder(a.id), tiefe + 1);
      }
    };
    zweig(this.kinder(null), 0);
    return aus;
  });

  /** Zeigt das offene Album gerade auch die Fotos seiner Unteralben? */
  mitUnteralben(album: Album): boolean {
    return album.unteralben_zeigen && this.kinder(album.id).length > 0;
  }

  async start() {
    try {
      await ereignisse.hinzufuegenFortschritt((p) => {
        // Verspätete Meldungen nach dem Ende ignorieren
        if (this.hinzufuegen !== null) this.hinzufuegen = p;
      });
      await ereignisse.sicherungFortschritt((p) => {
        if (this.sicherung !== null) this.sicherung = p;
      });
      await ereignisse.speicherkarte((k) =>
        this.melden([T.speicherkarte.gefunden(k.name, k.laufwerk, k.fotos)], "info", 0, {
          text: T.speicherkarte.uebernehmen,
          ausfuehren: () => this.fotosHinzufuegen([k.ordner], true),
        }),
      );
      await ereignisse.umzugFortschritt((p) => {
        if (this.speicherort?.art === "laeuft") this.speicherort = { art: "laeuft", ...p };
      });
      await ereignisse.vorschauFortschritt((p) => {
        this.vorschau = p.fertig < p.gesamt ? { fertig: p.fertig, gesamt: p.gesamt } : null;
        if (p.neu.length > 0) this.vorschauStatusSetzen(p.neu);
      });
      await Promise.all([
        this.listeLaden(),
        this.albenLaden(),
        this.schlagwoerterLaden(),
        api.alleSortierung().then((s) => (this.alleSortierung = s)),
        api.papierkorbAnzahl().then((n) => (this.papierkorbAnzahl = n)),
      ]);
      await this.abfrageLaden(); // falls „Alle Fotos“ anders sortiert ist
      this.geladen = true;
      api.speicherkartenBeobachten().catch((e) => console.error(e));
      await this.handyLaden();
      if (this.handy) {
        this.handyAbgleichen();
        // Zurück in der App (z. B. nach einem neuen Foto mit der Kamera): nach Neuem sehen
        document.addEventListener("visibilitychange", () => {
          if (document.visibilityState === "visible" && Date.now() - this.handyZuletzt > 30_000) this.handyAbgleichen();
        });
      }
      setTimeout(() => this.sicherungErinnern(), 4000);
    } catch (e) {
      console.error(e);
      this.startFehler = true;
    }
  }

  private async listeLaden() {
    const liste = await api.alleFotos();
    this.fotos = this.mitBekanntenVorschauen(liste);
    this.rueckblickLaden();
  }

  private mitBekanntenVorschauen(liste: FotoKurz[]): FotoKurz[] {
    return liste.map((f) => {
      const v = this.vorschauBekannt.get(f.id);
      return v !== undefined && v !== f.v ? { ...f, v } : f;
    });
  }

  private vorschauStatusSetzen(neu: { id: number; v: 1 | 2 }[]) {
    for (const n of neu) this.vorschauBekannt.set(n.id, n.v);
    // Neue Listen, damit die Ansicht sicher aktualisiert wird.
    this.fotos = this.mitBekanntenVorschauen(this.fotos);
    if (this.ansicht.art === "album") this.albumFotos = this.mitBekanntenVorschauen(this.albumFotos);
    if (this.abfrageFotos.length > 0) this.abfrageFotos = this.mitBekanntenVorschauen(this.abfrageFotos);
    if (this.papierkorbFotos.length > 0) this.papierkorbFotos = this.mitBekanntenVorschauen(this.papierkorbFotos);
    if (this.alben.some((a) => a.titelfoto !== null && this.vorschauBekannt.has(a.titelfoto) && a.titel_v === 0)) {
      this.alben = this.alben.map((a) =>
        a.titelfoto !== null && this.vorschauBekannt.has(a.titelfoto) ? { ...a, titel_v: this.vorschauBekannt.get(a.titelfoto)! } : a,
      );
    }
  }

  // ---------------------------------------------------------------- Ansichten

  zeigen(ansicht: Ansicht) {
    this.auswahl = null;
    this.auswahlFuer = null;
    this.sortieren = false;
    this.grossansicht = null;
    this.ansicht = ansicht;
    this.filter = { ...KEIN_FILTER };
    if (ansicht.art !== "suche") {
      this.suchtext = "";
      clearTimeout(this.suchTimer);
    }
    this.abfrageFotos = [];
    this.abfrageGeladen = false;
    if (ansicht.art === "album") {
      this.albumGeladen = false;
      this.albumFotos = [];
      this.albumLaden(ansicht.id);
    }
    if (ansicht.art === "schlagwoerter" || ansicht.art === "schlagwort") this.schlagwoerterLaden().catch((e) => this.fehlerMelden(e));
    if (imKalender(ansicht)) this.kalenderLaden();
    if (ansicht.art === "karte") this.kartenLaden();
    if (ansicht.art === "papierkorb") {
      this.papierkorbGeladen = false;
      this.papierkorbFotos = [];
      this.papierkorbLaden();
    }
    this.abfrageLaden();
  }

  async einstellungenLaden() {
    try {
      this.einstellungen = await api.einstellungenInfo();
    } catch (e) {
      console.error(e);
    }
  }

  // ---------------------------------------------------------------- Detailkarten

  async detailkartenLaden() {
    try {
      [this.kartenPakete, this.kartenEntfernt] = await Promise.all([api.kartenpakete(), api.kartenpaketeEntfernt()]);
    } catch (e) {
      console.error(e);
    }
  }

  private async detailkartenGeaendert() {
    await this.detailkartenLaden();
    this.kartenStand++;
  }

  /** Karten-Dateien übernehmen (Knopf oder ins Fenster gezogen) */
  async kartenHinzufuegen(pfade: string[]) {
    if (pfade.length === 0) return;
    if (this.kartenArbeit) {
      this.melden([T.detailkarten.laeuft], "info", 5000);
      return;
    }
    this.kartenArbeit = true;
    try {
      await this.kartenErgebnisMelden(await api.kartenpaketeHinzufuegen(pfade));
    } catch (e) {
      this.melden([this.ortFehler(e)], "warnung", 0);
    } finally {
      this.kartenArbeit = false;
    }
  }

  /** Handy: Karten über die Dateiauswahl von Android holen (z. B. aus „Downloads“ oder von einem USB-Stick) */
  async kartenVomHandy() {
    if (this.kartenArbeit) {
      this.melden([T.detailkarten.laeuft], "info", 5000);
      return;
    }
    this.kartenArbeit = true;
    try {
      const e = await api.handyKartenHolen();
      if (e.hinzugefuegt.length + e.ersetzt.length + e.schon_da.length + e.unpassend.length > 0) await this.kartenErgebnisMelden(e);
    } catch (e) {
      this.melden([kennung(e) === "platte_voll" ? T.detailkarten.platzHandy : this.ortFehler(e)], "warnung", 0);
    } finally {
      this.kartenArbeit = false;
    }
  }

  private async kartenErgebnisMelden(e: KartenUebernahme) {
    await this.detailkartenGeaendert();
    const zeilen: string[] = [];
    if (e.hinzugefuegt.length) zeilen.push(T.detailkarten.hinzugefuegt(e.hinzugefuegt));
    if (e.ersetzt.length) zeilen.push(T.detailkarten.ersetzt(e.ersetzt));
    if (e.schon_da.length) zeilen.push(T.detailkarten.schonDa(e.schon_da));
    if (e.unpassend.length) zeilen.push(T.detailkarten.unpassend(e.unpassend));
    const gut = e.hinzugefuegt.length + e.ersetzt.length > 0;
    this.melden(zeilen, e.unpassend.length ? "warnung" : gut ? "erfolg" : "info", e.unpassend.length ? 0 : 8000);
  }

  // ---------------------------------------------------------------- Mit anderem Gerät abgleichen (Etappe Ü)

  /** Angaben in eine Datei speichern. PC: `ziel` aus „Speichern unter“; Handy: „Speichern unter“ von Android. */
  async angabenWeitergeben(ziel?: string) {
    if (this.angabenArbeit) return;
    this.angabenArbeit = true;
    try {
      const z = ziel !== undefined ? await api.angabenWeitergeben(ziel) : await api.handyAngabenWeitergeben();
      if (z) this.melden([T.abgleich.gespeichert(z.fotos, z.alben), T.abgleich.gespeichertWeiter], "erfolg", 10000);
    } catch (e) {
      console.error(e);
      this.melden([T.abgleich.nichtGespeichert], "warnung", 0);
    } finally {
      this.angabenArbeit = false;
    }
  }

  /** Angaben aus einer Datei übernehmen: lesen, Vorschau als Rückfrage, übernehmen, „Rückgängig“.
   *  PC: `datei` aus der Dateiauswahl; Handy: ohne `datei` öffnet sich die Dateiauswahl von Android. */
  async angabenUebernehmen(datei?: string) {
    if (this.angabenArbeit) return;
    this.angabenArbeit = true;
    try {
      let v: AngabenUebernahme | null;
      try {
        v = await api.angabenLesen(datei ?? null);
      } catch (e) {
        console.error(e);
        this.melden([kennung(e) === "neuere_version" ? T.abgleich.neuer : T.abgleich.ungueltig], "warnung", 0);
        return;
      }
      if (!v) return;
      const aenderungen = T.abgleich.zeilen(v);
      if (aenderungen.length === 0 && v.sonstiges === 0) {
        await api.angabenVerwerfen();
        this.melden([v.fotos_gefunden === 0 ? T.abgleich.keineFotos : T.abgleich.nichtsNeues], "info", 0);
        return;
      }
      const ja = await this.fragen({
        titel: T.abgleich.frageTitel,
        text: T.abgleich.gefunden(v.fotos_gefunden, v.fotos_in_datei) + (aenderungen.length ? " " + T.abgleich.dazu : ""),
        zeilen: aenderungen,
        hinweis: T.abgleich.frageHinweis,
        ja: T.abgleich.ja,
        symbol: "uebernehmen",
      });
      if (!ja) {
        await api.angabenVerwerfen();
        return;
      }
      let e: AngabenUebernahme;
      try {
        e = await api.angabenUebernehmen();
      } catch (f) {
        console.error(f);
        this.melden([T.abgleich.nichtUebernommen], "warnung", 0);
        return;
      }
      await this.nachAngaben();
      this.melden([T.abgleich.fertig, ...T.abgleich.zeilen(e, true)], "erfolg", RUECKGAENGIG_MS, {
        text: T.knoepfe.rueckgaengig,
        ausfuehren: async () => {
          try {
            await api.angabenRueckgaengig();
            await this.nachAngaben();
            this.melden([T.abgleich.zurueck], "info", 4000);
          } catch (f) {
            this.fehlerMelden(f);
          }
        },
      });
    } finally {
      this.angabenArbeit = false;
    }
  }

  /** Nach dem Übernehmen von Angaben alles neu laden (Alben, Herzen, Schlagwörter, Daten, Orte) */
  private async nachAngaben() {
    await this.nachPapierkorb();
    if (imKalender(this.ansicht)) await this.kalenderLaden().catch((e) => console.error(e));
    if (this.ansicht.art === "karte") await this.kartenLaden().catch((e) => console.error(e));
  }

  async karteEntfernen(p: KartenPaket) {
    const ja = await this.fragen({
      titel: T.detailkarten.frage(p.name),
      text: T.detailkarten.frageText,
      ja: T.detailkarten.entfernen,
      symbol: "entfernen",
    });
    if (!ja) return;
    let imPapierkorb: string;
    try {
      imPapierkorb = await api.kartenpaketEntfernen(p.datei);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    await this.detailkartenGeaendert();
    this.melden([T.detailkarten.entfernt(p.name)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: () => this.karteZurueckholen({ datei: imPapierkorb, name: p.name, bytes: p.bytes }),
    });
  }

  async karteZurueckholen(k: EntfernteKarte) {
    try {
      await api.kartenpaketZurueckholen(k.datei);
    } catch (e) {
      if (kennung(e) === "name_vorhanden") return this.melden([T.detailkarten.nameVorhanden(k.name)], "info", 0);
      return this.fehlerMelden(e);
    }
    await this.detailkartenGeaendert();
    this.melden([T.detailkarten.zurueck(k.name)], "erfolg");
  }

  async karteLoeschen(k: EntfernteKarte) {
    const ja = await this.fragen({
      titel: T.detailkarten.loeschenFrage(k.name),
      text: T.detailkarten.loeschenText,
      ja: T.detailkarten.loeschen,
      symbol: "loeschen",
    });
    if (!ja) return;
    try {
      await api.kartenpaketLoeschen(k.datei);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    await this.detailkartenLaden();
    this.melden([T.detailkarten.geloescht(k.name)], "info");
  }

  /** Verständlicher Text zu Fehlern beim Sichern und Umziehen */
  ortFehler(e: unknown): string {
    const k = kennung(e);
    if (k === "platte_voll") return T.fehler.platteVoll;
    if (k === "nicht_gefunden") return T.fehler.nichtErreichbar;
    if (k === "kein_zugriff") return T.fehler.keinZugriff;
    if (k === "in_bibliothek") return T.sicherung.inBibliothek;
    if (k === "nicht_leer") return T.speicherort.nichtLeer;
    if (k === "neuere_version") return T.speicherort.neuereVersion;
    console.error(e);
    return T.fehler.allgemein;
  }

  /** Neuer Speicherort gewählt: prüfen und passende Rückfrage zeigen */
  async speicherortWaehlen(ziel: string) {
    if (this.sicherung !== null || this.hinzufuegen !== null) {
      this.melden([this.sicherung !== null ? T.sicherung.bitteWarten : T.sicherung.erstHinzufuegen], "info", 5000);
      return;
    }
    try {
      const p = await api.zielPruefen(ziel);
      if (p.art === "gleich") this.melden([T.speicherort.gleich], "info", 6000);
      else this.speicherort = p;
    } catch (e) {
      this.melden([this.ortFehler(e)], "warnung", 0);
    }
  }

  /** „Umziehen“ bzw. „Öffnen“ wurde bestätigt */
  async speicherortBestaetigen() {
    const s = this.speicherort;
    if (s === null || (s.art !== "umziehen" && s.art !== "oeffnen")) return;
    try {
      if (s.art === "umziehen") {
        this.speicherort = { art: "laeuft", erledigt: 0, gesamt: 0 };
        const erg = await api.bibliothekUmziehen(s.ordner);
        this.speicherort = { art: "fertig", fehlgeschlagen: erg.fehlgeschlagen, geoeffnet: false };
      } else {
        await api.bibliothekOeffnen(s.ordner);
        this.speicherort = { art: "fertig", fehlgeschlagen: 0, geoeffnet: true };
      }
    } catch (e) {
      this.speicherort = null;
      this.melden([this.ortFehler(e)], "warnung", 0);
    }
  }

  /** Sicherung in den gewählten Ordner (oder auf den USB-Stick) */
  async sicherungErstellen(ziel: string) {
    if (this.sicherung !== null) return;
    if (this.hinzufuegen !== null) {
      this.melden([T.sicherung.erstHinzufuegen], "info", 5000);
      return;
    }
    this.sicherung = { erledigt: 0, gesamt: 0 };
    try {
      const erg = await api.sicherungErstellen(ziel);
      const zeilen = [T.sicherung.fertig, T.sicherung.neu(erg.kopiert)];
      if (erg.fehlgeschlagen > 0) zeilen.push(T.sicherung.fehlen(erg.fehlgeschlagen));
      this.melden(zeilen, erg.fehlgeschlagen > 0 ? "warnung" : "erfolg", erg.fehlgeschlagen > 0 ? 0 : 8000);
    } catch (e) {
      this.melden([this.ortFehler(e)], "warnung", 0);
    } finally {
      this.sicherung = null;
      await this.einstellungenLaden();
    }
  }

  // ---------------------------------------------------------------- Papierkorb

  private async papierkorbLaden() {
    try {
      const liste = await api.papierkorb();
      this.papierkorbAnzahl = liste.length;
      if (this.ansicht.art !== "papierkorb") return;
      this.papierkorbFotos = this.mitBekanntenVorschauen(liste);
      this.papierkorbGeladen = true;
      this.grossansichtBegrenzen();
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Großansicht nach dem Verschwinden von Fotos im gültigen Bereich halten */
  private grossansichtBegrenzen() {
    if (this.grossansicht === null) return;
    const n = this.sichtbareFotos.length;
    if (n === 0) this.grossansicht = null;
    else if (this.grossansicht >= n) this.grossansicht = n - 1;
  }

  /** Nach Papierkorb-Änderungen: alle betroffenen Listen neu laden */
  private async nachPapierkorb() {
    this.albenStand++;
    this.schlagwortStand++;
    await Promise.all([
      this.listeLaden(),
      this.albenLaden(),
      this.schlagwoerterLaden(),
      this.ansicht.art === "album" ? this.albumLaden(this.ansicht.id) : Promise.resolve(),
      this.ansicht.art === "papierkorb" ? this.papierkorbLaden() : api.papierkorbAnzahl().then((n) => (this.papierkorbAnzahl = n)),
      this.abfrageLaden(),
    ]).catch((e) => this.fehlerMelden(e));
    this.grossansichtBegrenzen();
  }

  /** Fotos in den Papierkorb legen (mit Rückfrage und „Rückgängig“). Liefert true, wenn es geschehen ist. */
  async inPapierkorb(fotos: number[]): Promise<boolean> {
    if (fotos.length === 0) return false;
    const ja = await this.fragen({
      titel: T.papierkorb.frage(fotos.length),
      text: T.papierkorb.frageText(fotos.length),
      ja: T.knoepfe.inPapierkorb,
    });
    if (!ja) return false;
    let weg: number[];
    try {
      weg = await api.inPapierkorb(fotos);
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
    // Sofort ausblenden, dann alles neu laden
    const s = new Set(weg);
    this.fotos = this.fotos.filter((f) => !s.has(f.id));
    this.albumFotos = this.albumFotos.filter((f) => !s.has(f.id));
    this.abfrageFotos = this.abfrageFotos.filter((f) => !s.has(f.id));
    if (this.auswahl !== null) this.auswahl = new Set();
    this.grossansichtBegrenzen();
    await this.nachPapierkorb();
    this.melden([T.papierkorb.hineingelegt(weg.length)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          const n = await api.ausPapierkorb(weg);
          await this.nachPapierkorb();
          this.melden([T.papierkorb.zurueckgeholt(n)], "erfolg", 4000);
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
    return true;
  }

  /** Fotos aus dem Papierkorb zurückholen */
  async ausPapierkorb(fotos: number[]) {
    if (fotos.length === 0) return;
    try {
      const n = await api.ausPapierkorb(fotos);
      if (this.auswahl !== null) this.auswahl = new Set();
      await this.nachPapierkorb();
      this.melden([T.papierkorb.zurueckgeholt(n)], "erfolg", 5000);
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Endgültig löschen: alle im Papierkorb (null) oder nur die angegebenen – mit deutlicher Rückfrage */
  async papierkorbLeeren(fotos: number[] | null) {
    const anzahl = fotos?.length ?? this.papierkorbAnzahl;
    if (anzahl === 0) return;
    const ja = await this.fragen({
      titel: fotos === null ? T.papierkorb.leerenFrage : T.papierkorb.loeschenFrage(anzahl),
      text: T.papierkorb.leerenText(anzahl),
      ja: T.knoepfe.endgueltigLoeschen,
    });
    if (!ja) return;
    try {
      const e = await api.papierkorbLeeren(fotos);
      if (this.auswahl !== null) this.auswahl = new Set();
      await this.nachPapierkorb();
      const zeilen: string[] = [];
      if (e.geloescht > 0) zeilen.push(T.papierkorb.geloescht(e.geloescht));
      if (e.fehlgeschlagen > 0) zeilen.push(T.papierkorb.fehlgeschlagen(e.fehlgeschlagen));
      if (zeilen.length > 0) this.melden(zeilen, e.fehlgeschlagen > 0 ? "warnung" : "erfolg", e.fehlgeschlagen > 0 ? 0 : 6000);
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Fotos für Favoriten, Schlagwort, Suche oder gefilterte „Alle Fotos“ laden */
  async abfrageLaden() {
    if (!this.brauchtAbfrage) return;
    const nr = ++this.abfrageNr;
    const a = this.ansicht;
    let nur: number[] | null = null;
    if (a.art === "ort") {
      if (!this.kartenDaten) await this.kartenLaden();
      if (nr !== this.abfrageNr) return;
      const stufe = a.weg[a.weg.length - 1];
      nur = stufe.ids ?? (this.kartenDaten?.fotos ?? []).filter((f) => passt(f, stufe)).map((f) => f.id);
    }
    const abfrage: Abfrage = {
      ...this.filter,
      text: a.art === "suche" ? this.suchtext : "",
      nur_favoriten: a.art === "favoriten",
      schlagwort: a.art === "schlagwort" ? a.id : null,
      tag: a.art === "kalender_tag" ? a.tag : null,
      nur,
      // Ein Tag im Kalender: vom Morgen zum Abend
      sortiert_nach: a.art === "kalender_tag" ? "datum" : this.alleSortierung.nach,
      umgekehrt: a.art === "kalender_tag" ? false : this.alleSortierung.umgekehrt,
    };
    try {
      const liste = await api.fotosAbfragen(abfrage);
      if (nr !== this.abfrageNr) return; // inzwischen neu gefragt
      this.abfrageFotos = this.mitBekanntenVorschauen(liste);
      this.abfrageGeladen = true;
      if (this.grossNachLaden) {
        this.grossNachLaden = false;
        if (this.abfrageFotos.length > 0) this.grossansicht = 0;
      }
      if (this.grossansicht !== null && this.ansicht.art !== "album") {
        if (this.abfrageFotos.length === 0) this.grossansicht = null;
        else if (this.grossansicht >= this.abfrageFotos.length) this.grossansicht = this.abfrageFotos.length - 1;
      }
    } catch (e) {
      if (nr === this.abfrageNr) this.fehlerMelden(e);
    }
  }

  /** Suchfeld: sucht beim Tippen (kurz verzögert). Leeres Feld → zurück zu „Alle Fotos“. */
  suchen(text: string) {
    this.suchtext = text;
    clearTimeout(this.suchTimer);
    const fuerAlbum = this.auswahlFuer !== null;
    if (text.trim() === "") {
      if (this.ansicht.art === "suche") this.ansichtWechseln({ art: "alle" }, fuerAlbum);
      return;
    }
    if (this.ansicht.art !== "suche") this.ansichtWechseln({ art: "suche" }, fuerAlbum);
    this.suchTimer = setTimeout(() => this.abfrageLaden(), 250);
  }

  /** Ansicht wechseln, ohne die Auswahl für ein Album zu verlieren */
  private ansichtWechseln(ansicht: Ansicht, auswahlBehalten: boolean) {
    if (!auswahlBehalten) {
      this.auswahl = null;
      this.auswahlFuer = null;
    }
    this.sortieren = false;
    this.grossansicht = null;
    this.ansicht = ansicht;
    this.abfrageFotos = [];
    this.abfrageGeladen = false;
    if (ansicht.art !== "suche") this.abfrageLaden();
  }

  /** Filter ändern (nur die angegebenen Teile) */
  filterSetzen(teil: Partial<Filter>) {
    this.filter = { ...this.filter, ...teil };
    this.abfrageLaden();
  }

  filterEntfernen() {
    this.filter = { ...KEIN_FILTER };
    this.abfrageLaden();
  }

  /** Sortierung für Alle Fotos, Favoriten, Schlagwörter und Suche */
  async alleSortieren(nach: Sortierung, umgekehrt: boolean) {
    this.alleSortierung = { nach, umgekehrt };
    this.abfrageLaden();
    try {
      await api.alleSortierungSetzen({ nach, umgekehrt });
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  async albenLaden() {
    const liste = await api.alben();
    liste.sort((a, b) => deutsch.compare(a.name, b.name));
    this.alben = liste.map((a) =>
      a.titelfoto !== null && this.vorschauBekannt.has(a.titelfoto) ? { ...a, titel_v: this.vorschauBekannt.get(a.titelfoto)! } : a,
    );
  }

  private async albumLaden(id: number) {
    try {
      const liste = await api.albumFotos(id);
      if (this.ansicht.art !== "album" || this.ansicht.id !== id) return;
      this.albumFotos = this.mitBekanntenVorschauen(liste);
      this.albumGeladen = true;
      // Großansicht nach dem Entfernen im gültigen Bereich halten
      if (this.grossansicht !== null) {
        if (this.albumFotos.length === 0) this.grossansicht = null;
        else if (this.grossansicht >= this.albumFotos.length) this.grossansicht = this.albumFotos.length - 1;
      }
    } catch (e) {
      if (kennung(e) === "nicht_gefunden") {
        this.melden([T.alben.albumWeg], "info");
        this.zeigen({ art: "alben" });
        await this.albenLaden();
      } else this.fehlerMelden(e);
    }
  }

  /** Nach jeder Änderung an Alben: Liste und ggf. das offene Album neu laden. */
  private async albenAktualisieren() {
    this.albenStand++;
    await this.albenLaden();
    if (this.ansicht.art === "album") await this.albumLaden(this.ansicht.id);
  }

  // ---------------------------------------------------------------- Favoriten

  private favoritLokal(ids: Set<number>, an: boolean) {
    const neu = (l: FotoKurz[]) => (l.some((f) => ids.has(f.id) && f.fav !== an) ? l.map((f) => (ids.has(f.id) ? { ...f, fav: an } : f)) : l);
    this.fotos = neu(this.fotos);
    this.albumFotos = neu(this.albumFotos);
    this.abfrageFotos = neu(this.abfrageFotos);
  }

  istFavorit(id: number): boolean {
    return (this.sichtbareFotos.find((f) => f.id === id) ?? this.fotos.find((f) => f.id === id))?.fav ?? false;
  }

  /** Herz an/aus. Mit `melden` (Auswahl mehrerer Fotos) gibt es eine Meldung mit „Rückgängig“. */
  async favoritSetzen(fotos: number[], an: boolean, melden = false) {
    const geaendert = fotos.filter((id) => this.istFavorit(id) !== an);
    this.favoritLokal(new Set(fotos), an); // sofort zeigen, dann speichern
    try {
      await api.favoritSetzen(fotos, an);
    } catch (e) {
      this.favoritLokal(new Set(geaendert), !an);
      return this.fehlerMelden(e);
    }
    if (!melden || geaendert.length === 0) return;
    this.melden([an ? T.favoriten.gesetzt(geaendert.length) : T.favoriten.entfernt(geaendert.length)], "erfolg", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        this.favoritLokal(new Set(geaendert), !an);
        try {
          await api.favoritSetzen(geaendert, !an);
          this.melden([T.favoriten.zurueck], "erfolg", 4000);
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
  }

  // ---------------------------------------------------------------- Bearbeiten

  /** Bearbeitung speichern (`null` = Original wiederherstellen), mit „Rückgängig“ */
  async bearbeitungSpeichern(id: number, b: Bearbeitung | null): Promise<boolean> {
    let vorher: Bearbeitung | null;
    try {
      vorher = await api.bearbeitungSpeichern(id, b);
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
    bildGeaendert(id);
    this.fotoStand++;
    this.melden([b ? T.bearbeiten.gespeichert : T.bearbeiten.originalWieder], "erfolg", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await api.bearbeitungSpeichern(id, vorher);
          bildGeaendert(id);
          this.fotoStand++;
          this.melden([T.vonHand.rueckgaengigGemacht], "info", 4000);
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
    return true;
  }

  // ---------------------------------------------------------------- Diashow

  /** Diashow mit den Fotos der Ansicht (oder nur den ausgewählten), ab `start` */
  diashowStarten(start = 0, nurIds: number[] | null = null) {
    const alle = this.sichtbareFotos.map((f) => ({ id: f.id, zeit: f.zeit }));
    const fotos = nurIds ? alle.filter((f) => nurIds.includes(f.id)) : alle;
    if (fotos.length === 0) return;
    this.diashow = { fotos, start: Math.min(Math.max(start, 0), fotos.length - 1) };
  }

  /** Diashow beenden; war die Großansicht offen, zeigt sie das zuletzt gesehene Foto */
  diashowBeenden(letztes: number) {
    this.diashow = null;
    if (this.grossansicht !== null) {
      const i = this.sichtbareFotos.findIndex((f) => f.id === letztes);
      if (i >= 0) this.grossansicht = i;
    }
  }

  /** Diashow mit einer eigenen Liste (Rückblicke) */
  diashowMit(fotos: FotoKurz[]) {
    if (fotos.length === 0) return;
    this.diashow = { fotos: fotos.map((f) => ({ id: f.id, zeit: f.zeit })), start: 0 };
  }

  // ---------------------------------------------------------------- Reisen

  /** Erkannte Reisen (Vorschläge) */
  reisen = $state<Reise[]>([]);
  /** Reiseweg, der auf der Karte gezeigt wird */
  reiseweg = $state<{ titel: string; punkte: WegPunkt[] } | null>(null);

  async reisenLaden() {
    try {
      this.reisen = await api.reisen();
    } catch (e) {
      console.error(e);
    }
  }

  reiseAlsAlbum(r: Reise) {
    this.namensFrage = {
      titel: T.reisen.albumTitel,
      knopf: T.knoepfe.anlegen,
      vorgabe: r.name,
      speichern: async (name) => {
        let id: number;
        try {
          id = await api.albumAnlegen(name);
        } catch (e) {
          return this.nameFehler(e);
        }
        try {
          await api.zuAlbenHinzufuegen([id], r.ids);
          await this.albenAktualisieren();
          this.reisen = this.reisen.filter((x) => x.schluessel !== r.schluessel);
          this.melden([T.reisen.angelegt(name, r.ids.length)], "erfolg", 8000, {
            text: T.reisen.albumOeffnen,
            ausfuehren: () => this.zeigen({ art: "album", id }),
          });
        } catch (e) {
          this.fehlerMelden(e);
        }
        return null;
      },
    };
  }

  async reiseAblehnen(schluessel: string) {
    try {
      await api.reiseAblehnen(schluessel);
      this.reisen = this.reisen.filter((x) => x.schluessel !== schluessel);
      this.melden([T.reisen.abgelehnt], "info", 5000);
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Reiseweg dieser Fotos auf der Karte zeigen */
  async reisewegZeigen(titel: string, ids: number[]) {
    try {
      const punkte = await api.reiseweg(ids);
      if (punkte.length < 2) {
        this.melden([T.reisen.keinWeg], "info", 6000);
        return;
      }
      this.reiseweg = { titel, punkte };
      this.grossansicht = null;
      this.zeigen({ art: "karte" });
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  // ---------------------------------------------------------------- Erinnerungen

  /** „Heute vor X Jahren“ (leer, wenn es nichts gibt) */
  rueckblick = $state<FruehererTag[]>([]);
  /** Für heute ausgeblendet */
  rueckblickAus = $state(localStorage.getItem("fotothek.rueckblickAus") === heuteText());
  private rueckblickNr = 0;

  async rueckblickLaden() {
    const nr = ++this.rueckblickNr;
    const heute = heuteText();
    if (localStorage.getItem("fotothek.rueckblickAus") !== heute) this.rueckblickAus = false;
    try {
      const r = await api.heuteVorJahren(heute.slice(5), Number(heute.slice(0, 4)));
      if (nr === this.rueckblickNr) this.rueckblick = r;
    } catch (e) {
      console.error(e);
    }
  }

  rueckblickAusblenden() {
    localStorage.setItem("fotothek.rueckblickAus", heuteText());
    this.rueckblickAus = true;
  }

  async jahresrueckblick(jahr: number) {
    try {
      const liste = await api.jahresrueckblick(jahr);
      if (liste.length === 0) this.melden([T.erinnerungen.rueckblickLeer], "info", 5000);
      else this.diashowMit(liste);
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Beim Start: freundlich ans Sichern erinnern (höchstens alle 14 Tage, erst ab 20 Fotos) */
  private async sicherungErinnern() {
    // Handy: Sicherung folgt in Etappe A6
    if (this.fotos.length < 20 || this.begruessung || this.handy) return;
    const gefragt = Number(localStorage.getItem("fotothek.sicherungGefragt") ?? 0);
    if (Date.now() - gefragt < 14 * TAG_MS) return;
    let info: EinstellungenInfo;
    try {
      info = await api.einstellungenInfo();
    } catch {
      return;
    }
    const zuletzt = info.sicherung_zuletzt ? Date.parse(info.sicherung_zuletzt) : NaN;
    if (!Number.isNaN(zuletzt) && Date.now() - zuletzt < 90 * TAG_MS) return;
    localStorage.setItem("fotothek.sicherungGefragt", String(Date.now()));
    const S = T.sicherungErinnerung;
    const text = Number.isNaN(zuletzt) ? S.nie : S.langeHer(Math.floor((Date.now() - zuletzt) / TAG_MS));
    this.melden([text], "info", 0, { text: S.jetzt, ausfuehren: () => this.zeigen({ art: "einstellungen" }) });
  }

  /** Eigene Beschreibung speichern (leer = keine) – mit „Rückgängig“ */
  async beschreibungSetzen(id: number, text: string): Promise<boolean> {
    try {
      const vorher = await api.beschreibungSetzen(id, text);
      await this.nachVonHand();
      this.rueckgaengigAngebot(text.trim() === "" ? T.beschreibung.entfernt : T.beschreibung.gespeichert, async () => {
        await api.beschreibungSetzen(id, vorher ?? "");
      });
      return true;
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
  }

  // ---------------------------------------------------------------- Datum und Ort von Hand

  /** Nach einer Änderung von Datum oder Ort: Listen neu laden; das offene Foto der Großansicht bleibt offen */
  private async nachVonHand() {
    const offen = this.grossansicht !== null ? this.sichtbareFotos[this.grossansicht]?.id : undefined;
    this.fotoStand++;
    try {
      if (this.kartenDaten || this.ansicht.art === "karte" || this.ansicht.art === "ort") await this.kartenLaden();
      await Promise.all([
        this.listeLaden(),
        this.ansicht.art === "album" ? this.albumLaden(this.ansicht.id) : Promise.resolve(),
        imKalender(this.ansicht) ? this.kalenderLaden() : Promise.resolve(),
        this.abfrageLaden(),
      ]);
    } catch (e) {
      this.fehlerMelden(e);
    }
    if (offen !== undefined && this.grossansicht !== null) {
      const i = this.sichtbareFotos.findIndex((f) => f.id === offen);
      if (i >= 0) this.grossansicht = i;
    }
    this.grossansichtBegrenzen();
  }

  private rueckgaengigAngebot(zeile: string, zurueck: () => Promise<void>) {
    this.melden([zeile], "erfolg", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await zurueck();
          await this.nachVonHand();
          this.melden([T.vonHand.rueckgaengigGemacht], "info", 4000);
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
  }

  /** Neues Datum („JJJJ-MM-TT“, Uhrzeit „HH:MM“ oder null = jeweils behalten) */
  async datumSetzen(fotos: number[], datum: string, uhrzeit: string | null): Promise<boolean> {
    try {
      const vorher = await api.datumSetzen(fotos, datum, uhrzeit);
      await this.nachVonHand();
      this.rueckgaengigAngebot(T.vonHand.datumGeaendert(vorher.length), () => api.datenWiederherstellen(vorher));
      return true;
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
  }

  async datumZuruecksetzen(fotos: number[]): Promise<boolean> {
    try {
      const vorher = await api.datumZuruecksetzen(fotos);
      if (vorher.length === 0) {
        this.melden([T.vonHand.datumNieGeaendert], "info", 5000);
        return true;
      }
      await this.nachVonHand();
      this.rueckgaengigAngebot(T.vonHand.datumZurueck(vorher.length), () => api.datenWiederherstellen(vorher));
      return true;
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
  }

  /** Ort von Hand festlegen; `name` nur für die Meldung */
  async ortSetzen(fotos: number[], b: number, l: number, name: string | null): Promise<boolean> {
    try {
      const vorher = await api.ortSetzen(fotos, b, l);
      await this.nachVonHand();
      this.rueckgaengigAngebot(T.vonHand.ortGesetzt(vorher.length, name), () => api.orteWiederherstellen(vorher));
      return true;
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
  }

  /** Ort von Hand entfernen (mit Rückfrage und „Rückgängig“) */
  async ortEntfernen(fotos: number[]) {
    const ja = await this.fragen({
      titel: T.vonHand.ortEntfernenFrage(fotos.length),
      text: T.vonHand.ortEntfernenText,
      ja: T.vonHand.ortEntfernen,
    });
    if (!ja) return;
    try {
      const vorher = await api.ortVonHandEntfernen(fotos);
      if (vorher.length === 0) {
        this.melden([T.vonHand.ortNieGesetzt], "info", 5000);
        return;
      }
      await this.nachVonHand();
      this.rueckgaengigAngebot(T.vonHand.ortEntfernt(vorher.length), () => api.orteWiederherstellen(vorher));
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  ortMerken(b: number, l: number, name: string) {
    this.gemerkterOrt = { b, l, name };
    this.melden([T.vonHand.ortGemerkt(name)], "info", 6000);
  }

  // ---------------------------------------------------------------- Karte

  async kartenLaden() {
    try {
      this.kartenDaten = await api.karte();
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Fotos eines Ortes zeigen; `gross` = gleich das erste Foto groß öffnen */
  ortZeigen(weg: OrtStufe[], gross = false) {
    this.zeigen({ art: "ort", weg });
    this.grossNachLaden = gross;
  }

  // ---------------------------------------------------------------- Kalender

  async kalenderLaden() {
    try {
      this.kalenderTage = await api.kalender();
      this.kalenderGeladen = true;
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  /** Voriger (-1) oder nächster (+1) Monat mit Fotos, sonst null */
  kalenderMonatDaneben(monat: string, richtung: -1 | 1): string | null {
    const liste = this.kalenderMonate;
    if (richtung < 0) {
      for (let i = liste.length - 1; i >= 0; i--) if (liste[i].monat < monat) return liste[i].monat;
    } else {
      for (const m of liste) if (m.monat > monat) return m.monat;
    }
    return null;
  }

  /** Großansicht im Kalender: am Ende bzw. Anfang eines Tages direkt zum nächsten bzw. vorigen Tag mit Fotos
   *  (erstes bzw. letztes Foto). Die Großansicht bleibt dabei offen. */
  async kalenderTagInGrossansicht(richtung: -1 | 1): Promise<boolean> {
    const a = this.ansicht;
    if (a.art !== "kalender_tag") return false;
    const ziel = this.kalenderTagDaneben(a.tag, richtung);
    if (!ziel) return false;
    let liste: FotoKurz[];
    try {
      liste = await api.fotosAbfragen({
        ...KEIN_FILTER,
        text: "",
        nur_favoriten: false,
        schlagwort: null,
        tag: ziel,
        sortiert_nach: "datum",
        umgekehrt: false,
      });
    } catch (e) {
      this.fehlerMelden(e);
      return false;
    }
    if (liste.length === 0 || this.ansicht !== a) return false;
    this.abfrageNr++; // ältere Antworten verwerfen
    this.ansicht = { art: "kalender_tag", tag: ziel };
    this.kalenderZuletzt = ziel;
    this.abfrageFotos = this.mitBekanntenVorschauen(liste);
    this.abfrageGeladen = true;
    this.grossansicht = richtung > 0 ? 0 : liste.length - 1;
    return true;
  }

  /** Voriger (-1) oder nächster (+1) Tag mit Fotos, sonst null */
  kalenderTagDaneben(tag: string, richtung: -1 | 1): string | null {
    const liste = this.kalenderTage;
    if (richtung < 0) {
      for (let i = liste.length - 1; i >= 0; i--) if (liste[i].tag < tag) return liste[i].tag;
    } else {
      for (const t of liste) if (t.tag > tag) return t.tag;
    }
    return null;
  }

  // ---------------------------------------------------------------- Schlagwörter

  async schlagwoerterLaden() {
    this.schlagwoerter = await api.schlagwoerter();
  }

  schlagwortName(id: number): string {
    return this.schlagwoerter.find((s) => s.id === id)?.name ?? "";
  }

  /** Nach jeder Änderung an Schlagwörtern */
  private async schlagwoerterAktualisieren() {
    this.schlagwortStand++;
    await this.schlagwoerterLaden();
    // Gelöschte Schlagwörter aus dem Filter nehmen
    const da = new Set(this.schlagwoerter.map((s) => s.id));
    const f = this.filter;
    if (f.schlagwoerter_mit.some((id) => !da.has(id)) || f.schlagwoerter_ohne.some((id) => !da.has(id))) {
      this.filter = {
        ...f,
        schlagwoerter_mit: f.schlagwoerter_mit.filter((id) => da.has(id)),
        schlagwoerter_ohne: f.schlagwoerter_ohne.filter((id) => da.has(id)),
      };
    }
    const a = this.ansicht;
    if (a.art === "schlagwort" && !this.schlagwoerter.some((s) => s.id === a.id)) {
      this.zeigen({ art: "schlagwoerter" });
      return;
    }
    if (a.art === "schlagwort" || a.art === "suche" || this.filterAktiv) await this.abfrageLaden();
  }

  /** Schlagwort an Fotos vergeben. Liefert eine Fehlermeldung oder null. */
  async schlagwortVergeben(fotos: number[], name: string): Promise<string | null> {
    if (name.trim() === "") return T.schlagwoerter.nameLeer;
    let r;
    try {
      r = await api.schlagwortVergeben(fotos, name);
    } catch (e) {
      const k = kennung(e);
      if (k === "name_leer") return T.schlagwoerter.nameLeer;
      console.error(e);
      return T.fehler.allgemein;
    }
    await this.schlagwoerterAktualisieren();
    const anzeige = this.schlagwortName(r.id) || name.trim();
    if (fotos.length > 1) this.melden([r.neu > 0 ? T.schlagwoerter.vergeben(anzeige, r.neu) : T.schlagwoerter.schonDa(anzeige)], r.neu > 0 ? "erfolg" : "info", 4000);
    return null;
  }

  /** Schlagwort von Fotos entfernen. Mit `melden` gibt es eine Meldung mit „Rückgängig“; Rückgabe für eigenes „Rückgängig“. */
  async schlagwortEntfernen(fotos: number[], id: number, melden = true): Promise<SchlagwortEintrag[] | null> {
    const name = this.schlagwortName(id);
    let weg: SchlagwortEintrag[];
    try {
      weg = await api.schlagwortEntfernen(fotos, id);
    } catch (e) {
      this.fehlerMelden(e);
      return null;
    }
    await this.schlagwoerterAktualisieren();
    if (!melden) return weg;
    this.melden([T.schlagwoerter.entfernt(name || weg[0]?.name || "", weg.length)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: () => this.schlagwortZurueck(weg),
    });
    return weg;
  }

  async schlagwortZurueck(weg: SchlagwortEintrag[], melden = true) {
    try {
      await api.schlagwortEintraegeZurueck(weg);
      await this.schlagwoerterAktualisieren();
      if (melden) this.melden([T.schlagwoerter.zurueckgeholt], "erfolg", 4000);
    } catch (e) {
      this.fehlerMelden(e);
    }
  }

  async schlagwortLoeschen(id: number) {
    const s = this.schlagwoerter.find((x) => x.id === id);
    if (!s) return;
    const unter = this.schlagwortBaum.kinder(id).map((k) => k.name);
    const eltern = s.eltern === null ? null : this.schlagwortName(s.eltern) || null;
    const text = [T.schlagwoerter.loeschenText(s.anzahl)];
    if (unter.length > 0) text.push(T.schlagwoerter.loeschenUnter(unter, eltern));
    const ja = await this.fragen({ titel: T.schlagwoerter.loeschenFrage(s.name), text: text.join(" "), ja: T.knoepfe.schlagwortLoeschen });
    if (!ja) return;
    let weg: SchlagwortGeloescht;
    try {
      weg = await api.schlagwortLoeschen(id);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    const zurueckZu = this.ansicht.art === "schlagwort" && this.ansicht.id === id;
    if (zurueckZu) this.zeigen(s.eltern !== null ? { art: "schlagwort", id: s.eltern } : { art: "schlagwoerter" });
    await this.schlagwoerterAktualisieren();
    this.melden([T.schlagwoerter.geloescht(s.name)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          const neu = await api.schlagwortWiederherstellen(weg);
          await this.schlagwoerterAktualisieren();
          if (zurueckZu) this.zeigen({ art: "schlagwort", id: neu });
          this.melden([T.schlagwoerter.zurueckgeholt], "erfolg", 4000);
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
  }

  /** Weg eines Schlagworts als Text: „Tiere › Hund“ */
  schlagwortPfad(id: number): string {
    return this.schlagwortBaum.pfadText(id);
  }

  /** Neues Schlagwort (ganz oben oder unter `eltern`) über das Namensfenster anlegen. */
  schlagwortNeu(eltern: number | null = null) {
    this.namensFrage = {
      titel: eltern === null ? T.schlagwoerter.neuTitel : T.schlagwoerter.neuUnterTitel(this.schlagwortName(eltern)),
      knopf: T.knoepfe.anlegen,
      vorgabe: "",
      beschriftung: T.schlagwoerter.nameBeschriftung,
      platzhalter: eltern === null ? T.schlagwoerter.neuPlatzhalter : T.schlagwoerter.neuUnterPlatzhalter,
      speichern: async (name) => {
        let neu: number;
        try {
          neu = await api.schlagwortAnlegen(name, eltern);
        } catch (e) {
          const k = kennung(e);
          if (k === "name_leer") return T.schlagwoerter.nameLeer;
          if (k === "name_vorhanden") {
            const da = this.schlagwoerter.find((x) => falten(x.name) === falten(name.trim()));
            return T.schlagwoerter.nameVorhanden(da ? this.schlagwortPfad(da.id) : name.trim());
          }
          console.error(e);
          return T.fehler.allgemein;
        }
        if (eltern !== null) this.schlagwoerterOffen = new Set([...this.schlagwoerterOffen, eltern]);
        await this.schlagwoerterAktualisieren();
        this.melden([T.schlagwoerter.angelegt(this.schlagwortPfad(neu) || name.trim())], "erfolg", 4000);
        return null;
      },
    };
  }

  /** Schlagwort unter ein anderes einsortieren (null = ganz nach oben). Mit „Rückgängig“. */
  async schlagwortVerschieben(id: number, ziel: number | null): Promise<boolean> {
    const name = this.schlagwortName(id);
    const vorher = this.schlagwoerter.find((s) => s.id === id)?.eltern ?? null;
    if (ziel === vorher) return true;
    try {
      await api.schlagwortVerschieben(id, ziel);
    } catch (e) {
      if (kennung(e) === "ziel_ungueltig") this.melden([T.schlagwoerter.zielUngueltig], "warnung", 0);
      else this.fehlerMelden(e);
      return false;
    }
    if (ziel !== null) this.schlagwoerterOffen = new Set([...this.schlagwoerterOffen, ...this.schlagwortBaum.pfad(ziel).map((k) => k.id)]);
    await this.schlagwoerterAktualisieren();
    this.melden([T.schlagwoerter.verschoben(name, ziel === null ? null : this.schlagwortPfad(ziel))], "erfolg", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await api.schlagwortVerschieben(id, vorher);
          await this.schlagwoerterAktualisieren();
          this.melden([T.schlagwoerter.zurueckVerschoben(name)], "erfolg", 4000);
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
    return true;
  }

  /** Schlagwort in der Übersicht auf- oder zuklappen */
  schlagwortUmklappen(id: number) {
    const s = new Set(this.schlagwoerterOffen);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    this.schlagwoerterOffen = s;
  }

  schlagwortUmbenennen(id: number) {
    this.namensFrage = {
      titel: T.schlagwoerter.umbenennenTitel,
      knopf: T.knoepfe.speichern,
      vorgabe: this.schlagwortName(id),
      beschriftung: T.schlagwoerter.nameBeschriftung,
      platzhalter: T.schlagwoerter.eingabePlatzhalter,
      speichern: async (name) => {
        let neu: number;
        try {
          neu = await api.schlagwortUmbenennen(id, name);
        } catch (e) {
          const k = kennung(e);
          if (k === "name_leer") return T.schlagwoerter.nameLeer;
          console.error(e);
          return T.fehler.allgemein;
        }
        if (neu !== id) {
          // Mit einem vorhandenen Schlagwort zusammengeführt
          if (this.ansicht.art === "schlagwort" && this.ansicht.id === id) this.zeigen({ art: "schlagwort", id: neu });
          await this.schlagwoerterAktualisieren();
          this.melden([T.schlagwoerter.zusammengefuehrt(this.schlagwortName(neu))], "erfolg");
        } else await this.schlagwoerterAktualisieren();
        return null;
      },
    };
  }

  albumName(id: number): string {
    return this.alben.find((a) => a.id === id)?.name ?? "";
  }

  // ---------------------------------------------------------------- Auswahl

  auswahlStarten(fuerAlbum: number | null = null) {
    this.sortieren = false;
    this.auswahlFuer = fuerAlbum;
    if (fuerAlbum !== null && this.ansicht.art !== "alle") {
      this.ansicht = { art: "alle" };
      this.abfrageFotos = [];
      this.abfrageGeladen = false;
      this.abfrageLaden();
    }
    this.auswahl = new Set();
  }

  auswahlBeenden() {
    const zurueck = this.auswahlFuer;
    this.auswahl = null;
    this.auswahlFuer = null;
    // Nach „Fotos für Album auswählen“ zurück ins Album
    if (zurueck !== null) this.zeigen({ art: "album", id: zurueck });
  }

  auswahlSetzen(ids: Set<number>) {
    if (this.auswahl !== null) this.auswahl = ids;
  }

  // ---------------------------------------------------------------- Rückfragen

  fragen(f: Omit<Frage, "antwort">): Promise<boolean> {
    return new Promise((ok) => {
      this.frage = {
        ...f,
        antwort: (ja) => {
          this.frage = null;
          ok(ja);
        },
      };
    });
  }

  private nameFehler(e: unknown): string {
    const k = kennung(e);
    if (k === "name_vorhanden") return T.alben.nameVorhanden;
    if (k === "name_leer") return T.alben.nameLeer;
    console.error(e);
    return T.fehler.allgemein;
  }

  // ---------------------------------------------------------------- Alben bearbeiten

  /** Fragt nach dem Namen und legt das Album an. Liefert die neue Nummer (oder null bei Abbruch). */
  neuesAlbum(eltern: number | null = null): Promise<number | null> {
    return new Promise((fertig) => {
      this.namensFrage = {
        titel: eltern === null ? T.alben.neuTitel : T.alben.neuUnterTitel(this.albumName(eltern)),
        knopf: T.knoepfe.anlegen,
        vorgabe: "",
        abbrechen: () => fertig(null),
        speichern: async (name) => {
          try {
            const neu = await api.albumAnlegen(name, eltern);
            await this.albenAktualisieren();
            fertig(neu);
            return null;
          } catch (e) {
            return this.nameFehler(e);
          }
        },
      };
    });
  }

  /** Legt ein Album direkt mit Namen an (Dialog „Zu Album hinzufügen“). Fehlertext oder Nummer. */
  async albumAnlegenMitNamen(name: string): Promise<{ id: number } | { fehler: string }> {
    try {
      const id = await api.albumAnlegen(name);
      await this.albenAktualisieren();
      return { id };
    } catch (e) {
      return { fehler: this.nameFehler(e) };
    }
  }

  albumUmbenennen(id: number) {
    this.namensFrage = {
      titel: T.alben.umbenennenTitel,
      knopf: T.knoepfe.speichern,
      vorgabe: this.albumName(id),
      speichern: async (name) => {
        try {
          await api.albumUmbenennen(id, name);
          await this.albenAktualisieren();
          return null;
        } catch (e) {
          return this.nameFehler(e);
        }
      },
    };
  }

  async albumLoeschen(id: number) {
    const name = this.albumName(id);
    const unter = this.nachkommen(id);
    const eltern = this.alben.find((a) => a.id === id)?.eltern ?? null;
    const ja = await this.fragen(
      unter.length === 0
        ? { titel: T.alben.loeschenFrage(name), text: T.alben.loeschenText, ja: T.knoepfe.albumLoeschen }
        : { titel: T.alben.loeschenFrageMitUnter(name, unter.length), text: T.alben.loeschenTextMitUnter, ja: T.knoepfe.albumLoeschen },
    );
    if (!ja) return;
    try {
      await api.albumLoeschen(id);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    // War das gelöschte Album (oder eines seiner Unteralben) offen → eine Ebene höher
    if (this.ansicht.art === "album" && (this.ansicht.id === id || unter.includes(this.ansicht.id))) {
      this.zeigen(eltern !== null && this.alben.some((a) => a.id === eltern) ? { art: "album", id: eltern } : { art: "alben" });
    }
    await this.albenAktualisieren();
    this.melden([T.alben.geloescht(name)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await api.albumWiederherstellen(id);
          await this.albenAktualisieren();
          this.melden([T.alben.wiederhergestellt(this.albumName(id) || name)], "erfolg");
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
  }

  async zuAlbenHinzufuegen(alben: number[], fotos: number[]): Promise<boolean> {
    if (alben.length === 0 || fotos.length === 0) return false;
    let e;
    try {
      e = await api.zuAlbenHinzufuegen(alben, fotos);
    } catch (err) {
      this.fehlerMelden(err);
      return false;
    }
    await this.albenAktualisieren();
    const zeilen: string[] = [];
    if (alben.length === 1) {
      const name = this.albumName(alben[0]);
      if (e.neu > 0) zeilen.push(T.alben.hinzugefuegt(e.neu, name));
      if (e.schon_drin > 0) zeilen.push(T.alben.schonDrin(e.schon_drin));
    } else {
      zeilen.push(T.alben.hinzugefuegtMehrere(fotos.length, alben.length));
    }
    this.melden(zeilen, e.neu > 0 ? "erfolg" : "info");
    return true;
  }

  async ausAlbumEntfernen(album: number, fotos: number[]) {
    if (fotos.length === 0) return;
    const name = this.albumName(album);
    const a = this.alben.find((x) => x.id === album);
    // Zeigt das Album auch die Fotos der Unteralben, verschwinden sie dort ebenfalls
    const mitUnter = a !== undefined && this.mitUnteralben(a);
    const ja = await this.fragen({
      titel: mitUnter ? T.alben.entfernenFrageMitUnter(fotos.length, name) : T.alben.entfernenFrage(fotos.length, name),
      text: T.alben.entfernenText(fotos.length),
      ja: T.knoepfe.ausAlbumEntfernen,
      symbol: "entfernen",
    });
    if (!ja) return;
    let weg;
    try {
      weg = await api.ausAlbumEntfernen(album, fotos, mitUnter);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    if (this.auswahl !== null) this.auswahl = new Set();
    await this.albenAktualisieren();
    const anzahl = new Set(weg.map((e) => e.foto_id)).size;
    this.melden([T.alben.entfernt(anzahl, name)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await api.albumEintraegeZurueck(weg);
          await this.albenAktualisieren();
          this.melden([T.alben.zurueckgeholt], "erfolg");
        } catch (e) {
          this.fehlerMelden(e);
        }
      },
    });
  }

  /** Anzeige-Sortierung eines Albums ändern (die eigene Reihenfolge bleibt dabei erhalten). */
  async albumSortieren(album: number, nach: Sortierung, umgekehrt: boolean) {
    try {
      await api.albumSortierungSetzen(album, nach, umgekehrt);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    await this.albenAktualisieren();
  }

  /** Im Album auch die Fotos der Unteralben zeigen (an/aus). */
  async unteralbenZeigen(album: number, zeigen: boolean) {
    try {
      await api.albumUnteralbenZeigen(album, zeigen);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    await this.albenAktualisieren();
  }

  /** Album in ein anderes verschieben (null = ganz oben). */
  async albumVerschieben(album: number, ziel: number | null): Promise<boolean> {
    const name = this.albumName(album);
    const zielName = ziel === null ? null : this.albumName(ziel);
    const vorher = this.alben.find((a) => a.id === album)?.eltern ?? null;
    try {
      await api.albumVerschieben(album, ziel);
    } catch (e) {
      const k = kennung(e);
      if (k === "name_vorhanden") this.melden([T.alben.nameVorhandenZiel(zielName)], "warnung", 0);
      else this.fehlerMelden(e);
      return false;
    }
    await this.albenAktualisieren();
    this.melden([T.alben.verschoben(name, zielName)], "erfolg", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await api.albumVerschieben(album, vorher);
          await this.albenAktualisieren();
          this.melden([T.alben.zurueckVerschoben(name)], "erfolg", 4000);
        } catch (e) {
          if (kennung(e) === "name_vorhanden") this.melden([T.alben.nameVorhandenZiel(vorher === null ? null : this.albumName(vorher))], "warnung", 0);
          else this.fehlerMelden(e);
        }
      },
    });
    return true;
  }

  /** „Reihenfolge ändern“: Dazu muss die eigene Reihenfolge zu sehen sein. */
  async sortierenStarten() {
    const album = this.aktuellesAlbum;
    if (!album) return;
    this.auswahl = null;
    // Die eigene Reihenfolge gibt es nur für die Fotos direkt im Album
    const mitUnter = this.mitUnteralben(album);
    if (mitUnter) {
      try {
        await api.albumUnteralbenZeigen(album.id, false);
      } catch (e) {
        return this.fehlerMelden(e);
      }
    }
    if (album.sortiert_nach !== "eigene") await this.albumSortieren(album.id, "eigene", false);
    else if (mitUnter) await this.albenAktualisieren();
    if (mitUnter) this.melden([T.sortierung.nurEigeneWirdGezeigt], "info", 8000);
    else if (album.sortiert_nach !== "eigene") this.melden([T.sortierung.eigeneWirdGezeigt], "info", 6000);
    this.sortieren = true;
  }

  async titelbildSetzen(album: number, foto: number) {
    try {
      await api.albumTitelfotoSetzen(album, foto);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    await this.albenAktualisieren();
    this.melden([T.alben.titelbildGesetzt(this.albumName(album))], "erfolg", 4000);
  }

  /** Foto an Position `von` im offenen Album an die Einfügestelle `nach` (0 … Anzahl) verschieben. */
  async verschieben(von: number, nach: number): Promise<number> {
    if (this.ansicht.art !== "album") return von;
    const album = this.ansicht.id;
    const liste = [...this.albumFotos];
    if (von < 0 || von >= liste.length) return von;
    const ziel = nach > von ? nach - 1 : nach;
    if (ziel === von) return von;
    const [f] = liste.splice(von, 1);
    liste.splice(ziel, 0, f);
    this.albumFotos = liste; // sofort zeigen, dann speichern
    try {
      await api.albumReihenfolgeSetzen(album, liste.map((x) => x.id));
      this.albenStand++;
      // Titelbild (erstes Foto) kann sich geändert haben
      this.albenLaden();
    } catch (e) {
      this.fehlerMelden(e);
      await this.albumLaden(album);
    }
    return ziel;
  }

  // ---------------------------------------------------------------- Hinzufügen

  /** `ohneOrdnerFrage`: z. B. Speicherkarte – ihre Ordner („100CANON“) sollen keine Alben werden */
  async fotosHinzufuegen(pfade: string[], ohneOrdnerFrage = false) {
    if (pfade.length === 0 || this.speicherort !== null) return;
    if (ohneOrdnerFrage && this.hinzufuegen !== null) return; // läuft schon
    if (this.sicherung !== null) {
      this.melden([T.sicherung.bitteWarten], "info", 5000);
      return;
    }
    // Im offenen Album (oder bei der Auswahl für ein Album) landen neue Fotos gleich dort
    const album = this.ansicht.art === "album" ? this.ansicht.id : this.auswahlFuer;
    // Ganze Ordner (außerhalb eines Albums): fragen, ob sie gleich in ein Album sollen
    let plan: OrdnerAlben | null = null;
    let ordnerAnzahl = 0;
    if (album === null && !ohneOrdnerFrage) {
      if (this.hinzufuegen !== null) return; // läuft schon
      this.hinzufuegen = { phase: "suchen", erledigt: 0, gesamt: 0 };
      let ordner: OrdnerInfo[] = [];
      try {
        ordner = (await api.ordnerAnsehen(pfade)).filter((o) => o.fotos > 0);
      } catch (e) {
        console.error(e);
      }
      this.hinzufuegen = null;
      ordnerAnzahl = ordner.length;
      if (ordner.length > 0) {
        const antwort = await new Promise<OrdnerAlben | "ohne" | null>((ok) => {
          this.ordnerFrage = {
            ordner,
            antwort: (a) => {
              this.ordnerFrage = null;
              ok(a);
            },
          };
        });
        if (antwort === null) return; // abgebrochen
        if (antwort !== "ohne") plan = antwort;
      }
    }
    this.hinzufuegen = { phase: "suchen", erledigt: 0, gesamt: 0 };
    let ergebnis: HinzufuegenErgebnis;
    try {
      ergebnis = await api.fotosHinzufuegen(pfade, album, plan);
    } catch (e) {
      console.error(e);
      this.hinzufuegen = null;
      this.melden([T.fehler.allgemein], "warnung", 0);
      return;
    }
    this.hinzufuegen = null;
    await this.nachHinzufuegenLaden();
    if (ergebnis.aus_papierkorb > 0) {
      this.albenStand++;
      await this.albenLaden().catch((e) => console.error(e));
      this.papierkorbAnzahl = await api.papierkorbAnzahl().catch(() => this.papierkorbAnzahl);
    }
    await this.abfrageLaden();
    if (album !== null || ergebnis.ordner) {
      await this.albenAktualisieren();
      // Bei der Auswahl für ein Album direkt zurück ins Album
      if (album !== null && this.auswahlFuer === album) this.auswahlBeenden();
    }
    this.ergebnisMelden(ergebnis, album, plan?.ziel.art === "neu" && ordnerAnzahl > 1);
  }

  /** Nach neuen oder veränderten Fotos alles neu laden, was davon abhängt */
  private async nachHinzufuegenLaden() {
    await this.listeLaden();
    // Neue Fotos können Schlagwörter aus der Datei mitbringen
    await this.schlagwoerterLaden().catch((e) => console.error(e));
    if (imKalender(this.ansicht)) await this.kalenderLaden();
    if (this.ansicht.art === "karte") await this.kartenLaden();
  }

  // ---------------------------------------------------------------- Fotos auf dem Handy

  async handyLaden() {
    try {
      this.handy = await api.handyInfo();
    } catch (e) {
      console.error(e);
    }
  }

  /** Nach der Erlaubnis fragen; beim ersten Mal wird der Kamera-Ordner gewählt. */
  async handyFreigeben(): Promise<HandyErlaubnis> {
    let erlaubnis: HandyErlaubnis = "keine";
    try {
      erlaubnis = await api.handyErlaubnisErfragen();
      if (erlaubnis !== "keine" && this.handy?.ordner == null) {
        const liste = await api.handyOrdnerListe();
        const kamera = liste.filter((o) => /\/DCIM\/Camera$/i.test(o.pfad));
        await api.handyOrdnerSetzen(kamera.map((o) => o.pfad));
      }
    } catch (e) {
      this.fehlerMelden(e);
    }
    await this.handyLaden();
    if (erlaubnis !== "keine") this.handyAbgleichen();
    return erlaubnis;
  }

  /** Ordner wählen. Für neu gewählte Ordner kommt – wie am PC – die Frage, ob die Fotos gleich in ein Album sollen. */
  async handyOrdnerSetzen(pfade: string[]) {
    const vorher = new Set(this.handy?.ordner ?? []);
    const neue = pfade.filter((p) => !vorher.has(p));
    let ordner: OrdnerInfo[] = [];
    let plan: OrdnerAlben | null = null;
    if (neue.length > 0) {
      try {
        ordner = (await api.ordnerAnsehen(neue)).filter((o) => o.fotos > 0).map((o) => ({ ...o, name: ordnerName(o.pfad) }));
      } catch (e) {
        console.error(e);
      }
      if (ordner.length > 0) {
        const antwort = await new Promise<OrdnerAlben | "ohne" | null>((ok) => {
          this.ordnerFrage = {
            ordner,
            antwort: (a) => {
              this.ordnerFrage = null;
              ok(a);
            },
          };
        });
        if (antwort === null) return; // abgebrochen: Ordner bleiben wie vorher
        if (antwort !== "ohne") plan = antwort;
      }
    }
    try {
      await api.handyOrdnerSetzen(pfade);
    } catch (e) {
      this.fehlerMelden(e);
      return;
    }
    await this.handyLaden();
    await this.handyAbgleichen(true);
    if (plan) await this.handyOrdnerInAlben(ordner, plan);
  }

  /** Einen schon gewählten Handy-Ordner nachträglich zum Album machen; danach wächst das Album mit dem Ordner mit. */
  async handyOrdnerAlsAlbum(pfad: string) {
    let ordner: OrdnerInfo[] = [];
    try {
      ordner = (await api.ordnerAnsehen([pfad])).filter((o) => o.fotos > 0).map((o) => ({ ...o, name: ordnerName(o.pfad) }));
    } catch (e) {
      console.error(e);
    }
    if (ordner.length === 0) {
      this.melden([T.handy.keineGefunden], "info", 6000);
      return;
    }
    const antwort = await new Promise<OrdnerAlben | "ohne" | null>((ok) => {
      this.ordnerFrage = {
        ordner,
        nurAlbum: true,
        antwort: (a) => {
          this.ordnerFrage = null;
          ok(a);
        },
      };
    });
    if (antwort === null || antwort === "ohne") return;
    await this.handyOrdnerInAlben(ordner, antwort);
  }

  /** Nach dem Durchsehen: Handy-Ordner in Alben einsortieren (nur Verweise, die Fotos bleiben, wo sie sind) */
  private async handyOrdnerInAlben(ordner: OrdnerInfo[], plan: OrdnerAlben) {
    let erstes: number | null = null;
    let fotos = 0;
    try {
      for (const o of ordner) {
        // Bei mehreren Ordnern heißt jedes neue Album wie sein Ordner („Camera“ → „Kamera“)
        const p: OrdnerAlben = plan.ziel.art === "neu" && ordner.length > 1 ? { ...plan, ziel: { art: "neu", name: o.name } } : plan;
        const e = await api.handyOrdnerInAlben([o.pfad], p);
        erstes ??= e.album;
        fotos += e.fotos;
      }
    } catch (e) {
      this.fehlerMelden(e);
      return;
    }
    await this.albenAktualisieren();
    await this.handyLaden(); // Verbindung Ordner → Album
    if (fotos === 0) return;
    if (ordner.length > 1 && plan.ziel.art === "neu") this.melden([T.ordner.inAlben], "erfolg", 8000);
    else if (erstes !== null) {
      const ziel = erstes;
      this.melden([T.ordner.imAlbum(this.albumName(ziel), this.kinder(ziel).length > 0)], "erfolg", 8000, {
        text: T.ordner.albumOeffnen,
        ausfuehren: () => this.zeigen({ art: "album", id: ziel }),
      });
    }
  }

  /** Die gewählten Ordner durchsehen. `vonHand`: auf Knopfdruck – dann auch melden, wenn es nichts Neues gibt. */
  async handyAbgleichen(vonHand = false) {
    const h = this.handy;
    if (!h || h.erlaubnis === "keine" || !h.ordner?.length) return;
    if (this.hinzufuegen !== null || this.sicherung !== null || this.speicherort !== null) return;
    this.handyLaeuft = true;
    this.hinzufuegen = { phase: "suchen", erledigt: 0, gesamt: 0 };
    try {
      const e = await api.handyAbgleichen();
      this.handyZuletzt = Date.now();
      for (const id of e.aufgefrischte) bildGeaendert(id);
      if (e.neu + e.wiedergefunden + e.aufgefrischt > 0) {
        await this.nachHinzufuegenLaden();
        await this.abfrageLaden();
        if (e.aufgefrischt > 0) this.fotoStand++;
      }
      if (e.in_alben > 0) await this.albenAktualisieren();
      const zeilen: string[] = [];
      if (e.neu > 0) zeilen.push(T.handy.neu(e.neu));
      else if (vonHand) zeilen.push(T.handy.nichtsNeues);
      if (vonHand && e.fehlen > 0) zeilen.push(T.handy.fehlen(e.fehlen));
      if (e.beschaedigt > 0) zeilen.push(T.ergebnis.beschaedigt(e.beschaedigt));
      if (e.nicht_lesbar > 0) zeilen.push(T.handy.nichtLesbar(e.nicht_lesbar));
      if (zeilen.length > 0) this.melden(zeilen, e.neu > 0 ? "erfolg" : "info", 8000);
    } catch (e) {
      console.error(e);
      if (vonHand) this.melden([T.fehler.allgemein], "warnung", 0);
    } finally {
      this.hinzufuegen = null;
      this.handyLaeuft = false;
    }
  }

  /** `jeOrdnerEinAlbum`: mehrere Ordner wurden zu eigenen Alben */
  private ergebnisMelden(e: HinzufuegenErgebnis, album: number | null, jeOrdnerEinAlbum = false) {
    const zeilen: string[] = [];
    let aktion: Meldung["aktion"];
    if (e.hinzugefuegt > 0) zeilen.push(T.ergebnis.hinzugefuegt(e.hinzugefuegt));
    if (e.schon_vorhanden > 0) zeilen.push(T.ergebnis.schonVorhanden(e.schon_vorhanden));
    if (e.aus_papierkorb > 0) zeilen.push(T.papierkorb.ausPapierkorb(e.aus_papierkorb));
    if (album !== null && e.album && e.album.neu + e.album.schon_drin > 0) zeilen.push(T.alben.imAlbum(this.albumName(album)));
    const ziel = e.ordner?.album ?? null;
    if (e.ordner && e.ordner.fotos > 0 && ziel !== null) {
      if (jeOrdnerEinAlbum) zeilen.push(T.ordner.inAlben);
      else {
        zeilen.push(T.ordner.imAlbum(this.albumName(ziel), this.kinder(ziel).length > 0));
        aktion = { text: T.ordner.albumOeffnen, ausfuehren: () => this.zeigen({ art: "album", id: ziel }) };
      }
    }
    if (e.beschaedigt > 0) zeilen.push(T.ergebnis.beschaedigt(e.beschaedigt));
    if (e.nicht_lesbar > 0) zeilen.push(T.ergebnis.nichtLesbar(e.nicht_lesbar));
    if (e.nicht_unterstuetzt > 0) zeilen.push(T.ergebnis.nichtUnterstuetzt(e.nicht_unterstuetzt));
    if (e.heic_erweiterung_fehlt > 0) zeilen.push(T.ergebnis.heicErweiterungFehlt(e.heic_erweiterung_fehlt));
    if (e.video_erweiterung_fehlt > 0) zeilen.push(T.ergebnis.videoErweiterungFehlt(e.video_erweiterung_fehlt));
    if (e.live_fotos > 0) zeilen.push(T.ergebnis.liveFotos(e.live_fotos));
    if (e.kein_platz) zeilen.push(T.ergebnis.nichtGenugPlatz);
    if (zeilen.length === 0) zeilen.push(T.ergebnis.keineGefunden);

    const problem =
      e.beschaedigt + e.nicht_lesbar + e.nicht_unterstuetzt + e.heic_erweiterung_fehlt + e.video_erweiterung_fehlt > 0 || e.kein_platz;
    const art = problem ? "warnung" : e.hinzugefuegt > 0 ? "erfolg" : "info";
    // Bei Problemen bleibt die Meldung stehen, bis man sie gelesen hat.
    this.melden(zeilen, art, problem ? 0 : aktion ? 12000 : 8000, aktion);
  }

  // ---------------------------------------------------------------- Meldungen

  melden(zeilen: string[], art: Meldung["art"] = "info", dauer = 6000, aktion?: Meldung["aktion"]) {
    const id = this.naechsteMeldung++;
    this.meldungen = [...this.meldungen, { id, zeilen, art, dauer, aktion }];
    if (dauer > 0) setTimeout(() => this.meldungSchliessen(id), dauer);
  }

  meldungSchliessen(id: number) {
    this.meldungen = this.meldungen.filter((m) => m.id !== id);
  }

  fehlerMelden(e: unknown) {
    console.error(e);
    this.melden([T.fehler.allgemein], "warnung", 0);
  }
}

export const zustand = new Zustand();
