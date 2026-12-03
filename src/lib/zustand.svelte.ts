// Gemeinsamer Zustand der Oberfläche.
import { api, ereignisse, type FotoKurz, type HinzufuegenErgebnis } from "./api";
import { T } from "./texte";

export interface Meldung {
  id: number;
  zeilen: string[];
  art: "info" | "erfolg" | "warnung";
  /** Millisekunden bis zum Ausblenden; 0 = bleibt, bis man „OK“ drückt */
  dauer: number;
}

class Zustand {
  fotos = $state<FotoKurz[]>([]);
  geladen = $state(false);
  startFehler = $state(false);

  /** Hinzufügen läuft gerade */
  hinzufuegen = $state<{ phase: "suchen" | "kopieren"; erledigt: number; gesamt: number } | null>(null);
  /** Vorschaubilder werden erzeugt */
  vorschau = $state<{ fertig: number; gesamt: number } | null>(null);

  /** Index in `fotos` für die Großansicht, oder null */
  grossansicht = $state<number | null>(null);

  meldungen = $state<Meldung[]>([]);
  private naechsteMeldung = 1;
  /** Alle seit dem Start gemeldeten Vorschau-Zustände (gegen Zeitlücken beim Laden der Liste) */
  private vorschauBekannt = new Map<number, 1 | 2>();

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
      await this.listeLaden();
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
    // Neue Liste, damit die Ansicht sicher aktualisiert wird.
    this.fotos = this.mitBekanntenVorschauen(this.fotos);
  }

  async fotosHinzufuegen(pfade: string[]) {
    if (pfade.length === 0) return;
    this.hinzufuegen = { phase: "suchen", erledigt: 0, gesamt: 0 };
    let ergebnis: HinzufuegenErgebnis;
    try {
      ergebnis = await api.fotosHinzufuegen(pfade);
    } catch (e) {
      console.error(e);
      this.hinzufuegen = null;
      this.melden([T.fehler.allgemein], "warnung", 0);
      return;
    }
    this.hinzufuegen = null;
    await this.listeLaden();
    this.ergebnisMelden(ergebnis);
  }

  private ergebnisMelden(e: HinzufuegenErgebnis) {
    const zeilen: string[] = [];
    if (e.hinzugefuegt > 0) zeilen.push(T.ergebnis.hinzugefuegt(e.hinzugefuegt));
    if (e.schon_vorhanden > 0) zeilen.push(T.ergebnis.schonVorhanden(e.schon_vorhanden));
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

  melden(zeilen: string[], art: Meldung["art"] = "info", dauer = 6000) {
    const id = this.naechsteMeldung++;
    this.meldungen = [...this.meldungen, { id, zeilen, art, dauer }];
    if (dauer > 0) setTimeout(() => this.meldungSchliessen(id), dauer);
  }

  meldungSchliessen(id: number) {
    this.meldungen = this.meldungen.filter((m) => m.id !== id);
  }
}

export const zustand = new Zustand();
