// Gemeinsamer Zustand der Oberfläche.
import { api, ereignisse, type Album, type FehlerKennung, type FotoKurz, type HinzufuegenErgebnis, type Sortierung } from "./api";
import { T } from "./texte";

export interface Meldung {
  id: number;
  zeilen: string[];
  art: "info" | "erfolg" | "warnung";
  /** Millisekunden bis zum Ausblenden; 0 = bleibt, bis man „OK“ drückt */
  dauer: number;
  /** Zusätzlicher Knopf, z. B. „Rückgängig“ */
  aktion?: { text: string; ausfuehren: () => void };
}

export type Ansicht = { art: "alle" } | { art: "alben" } | { art: "album"; id: number };

/** Rückfrage vor dem Löschen/Entfernen */
export interface Frage {
  titel: string;
  text: string;
  ja: string;
  /** Symbol des Bestätigen-Knopfs: Mülleimer (löschen) oder Ordner-Minus (nur aus dem Album nehmen) */
  symbol?: "loeschen" | "entfernen";
  antwort: (ja: boolean) => void;
}

/** Eingabe eines Namens (neues Album, umbenennen). `speichern` liefert eine Fehlermeldung oder null. */
export interface NamensFrage {
  titel: string;
  knopf: string;
  vorgabe: string;
  speichern: (name: string) => Promise<string | null>;
  abbrechen?: () => void;
}

/** Dialog „Zu Album hinzufügen“ */
export interface AlbumWahl {
  fotos: number[];
  /** Wird nach erfolgreichem Hinzufügen aufgerufen */
  danach?: () => void;
}

/** Wie lange „Rückgängig“ angeboten wird */
const RUECKGAENGIG_MS = 10000;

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

  /** Index in `sichtbareFotos` für die Großansicht, oder null */
  grossansicht = $state<number | null>(null);
  /** Zählt bei jeder Album-Änderung hoch (damit z. B. die Großansicht ihre Angaben neu lädt) */
  albenStand = $state(0);

  frage = $state<Frage | null>(null);
  namensFrage = $state<NamensFrage | null>(null);
  albumWahl = $state<AlbumWahl | null>(null);
  /** Album, dessen Sortier-Fenster offen ist */
  sortierDialog = $state<number | null>(null);

  meldungen = $state<Meldung[]>([]);
  private naechsteMeldung = 1;
  /** Alle seit dem Start gemeldeten Vorschau-Zustände (gegen Zeitlücken beim Laden der Liste) */
  private vorschauBekannt = new Map<number, 1 | 2>();

  /** Fotos der aktuellen Ansicht (für Raster und Großansicht) */
  sichtbareFotos = $derived(this.ansicht.art === "album" ? this.albumFotos : this.fotos);

  aktuellesAlbum = $derived(
    this.ansicht.art === "album" ? this.alben.find((a) => a.id === (this.ansicht as { id: number }).id) ?? null : null,
  );

  async start() {
    try {
      await ereignisse.hinzufuegenFortschritt((p) => {
        // Verspätete Meldungen nach dem Ende ignorieren
        if (this.hinzufuegen !== null) this.hinzufuegen = p;
      });
      await ereignisse.vorschauFortschritt((p) => {
        this.vorschau = p.fertig < p.gesamt ? { fertig: p.fertig, gesamt: p.gesamt } : null;
        if (p.neu.length > 0) this.vorschauStatusSetzen(p.neu);
      });
      await Promise.all([this.listeLaden(), this.albenLaden()]);
      this.geladen = true;
    } catch (e) {
      console.error(e);
      this.startFehler = true;
    }
  }

  private async listeLaden() {
    const liste = await api.alleFotos();
    this.fotos = this.mitBekanntenVorschauen(liste);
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
    if (ansicht.art === "album") {
      this.albumGeladen = false;
      this.albumFotos = [];
      this.albumLaden(ansicht.id);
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

  albumName(id: number): string {
    return this.alben.find((a) => a.id === id)?.name ?? "";
  }

  // ---------------------------------------------------------------- Auswahl

  auswahlStarten(fuerAlbum: number | null = null) {
    this.sortieren = false;
    this.auswahlFuer = fuerAlbum;
    if (fuerAlbum !== null && this.ansicht.art !== "alle") {
      this.ansicht = { art: "alle" };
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
  neuesAlbum(): Promise<number | null> {
    return new Promise((fertig) => {
      this.namensFrage = {
        titel: T.alben.neuTitel,
        knopf: T.knoepfe.anlegen,
        vorgabe: "",
        abbrechen: () => fertig(null),
        speichern: async (name) => {
          try {
            const neu = await api.albumAnlegen(name);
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
    const ja = await this.fragen({ titel: T.alben.loeschenFrage(name), text: T.alben.loeschenText, ja: T.knoepfe.albumLoeschen });
    if (!ja) return;
    try {
      await api.albumLoeschen(id);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    if (this.ansicht.art === "album" && this.ansicht.id === id) this.zeigen({ art: "alben" });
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
    const ja = await this.fragen({
      titel: T.alben.entfernenFrage(fotos.length, name),
      text: T.alben.entfernenText(fotos.length),
      ja: T.knoepfe.ausAlbumEntfernen,
      symbol: "entfernen",
    });
    if (!ja) return;
    let weg;
    try {
      weg = await api.ausAlbumEntfernen(album, fotos);
    } catch (e) {
      return this.fehlerMelden(e);
    }
    if (this.auswahl !== null) this.auswahl = new Set();
    await this.albenAktualisieren();
    this.melden([T.alben.entfernt(weg.length, name)], "info", RUECKGAENGIG_MS, {
      text: T.knoepfe.rueckgaengig,
      ausfuehren: async () => {
        try {
          await api.albumEintraegeZurueck(album, weg);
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

  /** „Reihenfolge ändern“: Dazu muss die eigene Reihenfolge zu sehen sein. */
  async sortierenStarten() {
    const album = this.aktuellesAlbum;
    if (!album) return;
    this.auswahl = null;
    if (album.sortiert_nach !== "eigene") {
      await this.albumSortieren(album.id, "eigene", false);
      this.melden([T.sortierung.eigeneWirdGezeigt], "info", 6000);
    }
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

  async fotosHinzufuegen(pfade: string[]) {
    if (pfade.length === 0) return;
    // Im offenen Album (oder bei der Auswahl für ein Album) landen neue Fotos gleich dort
    const album = this.ansicht.art === "album" ? this.ansicht.id : this.auswahlFuer;
    this.hinzufuegen = { phase: "suchen", erledigt: 0, gesamt: 0 };
    let ergebnis: HinzufuegenErgebnis;
    try {
      ergebnis = await api.fotosHinzufuegen(pfade, album);
    } catch (e) {
      console.error(e);
      this.hinzufuegen = null;
      this.melden([T.fehler.allgemein], "warnung", 0);
      return;
    }
    this.hinzufuegen = null;
    await this.listeLaden();
    if (album !== null) {
      await this.albenAktualisieren();
      // Bei der Auswahl für ein Album direkt zurück ins Album
      if (this.auswahlFuer === album) this.auswahlBeenden();
    }
    this.ergebnisMelden(ergebnis, album);
  }

  private ergebnisMelden(e: HinzufuegenErgebnis, album: number | null) {
    const zeilen: string[] = [];
    if (e.hinzugefuegt > 0) zeilen.push(T.ergebnis.hinzugefuegt(e.hinzugefuegt));
    if (e.schon_vorhanden > 0) zeilen.push(T.ergebnis.schonVorhanden(e.schon_vorhanden));
    if (album !== null && e.album && e.album.neu + e.album.schon_drin > 0) zeilen.push(T.alben.imAlbum(this.albumName(album)));
    if (e.beschaedigt > 0) zeilen.push(T.ergebnis.beschaedigt(e.beschaedigt));
    if (e.nicht_lesbar > 0) zeilen.push(T.ergebnis.nichtLesbar(e.nicht_lesbar));
    if (e.nicht_unterstuetzt > 0) zeilen.push(T.ergebnis.nichtUnterstuetzt(e.nicht_unterstuetzt));
    if (e.kein_platz) zeilen.push(T.ergebnis.nichtGenugPlatz);
    if (zeilen.length === 0) zeilen.push(T.ergebnis.keineGefunden);

    const problem = e.beschaedigt + e.nicht_lesbar + e.nicht_unterstuetzt > 0 || e.kein_platz;
    const art = problem ? "warnung" : e.hinzugefuegt > 0 ? "erfolg" : "info";
    // Bei Problemen bleibt die Meldung stehen, bis man sie gelesen hat.
    this.melden(zeilen, art, problem ? 0 : 8000);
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
