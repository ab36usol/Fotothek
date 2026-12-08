// Schriftgröße und Farben – auf diesem Computer gemerkt und schon vor dem ersten Bild angewendet.

export type Schriftgroesse = "normal" | "gross" | "sehrgross";
export type Thema = "system" | "hell" | "dunkel";

export const SCHRIFTGROESSEN: Schriftgroesse[] = ["normal", "gross", "sehrgross"];
export const THEMEN: Thema[] = ["system", "hell", "dunkel"];

const FAKTOR: Record<Schriftgroesse, number> = { normal: 1, gross: 1.2, sehrgross: 1.4 };

function lesen<T extends string>(schluessel: string, erlaubt: T[], standard: T): T {
  const w = localStorage.getItem(schluessel);
  return erlaubt.includes(w as T) ? (w as T) : standard;
}

class Aussehen {
  schrift = $state<Schriftgroesse>(lesen("fotothek.schrift", SCHRIFTGROESSEN, "normal"));
  thema = $state<Thema>(lesen("fotothek.thema", THEMEN, "system"));
  /** Bedienhinweise (Streifen oben: Auswahl, Sortieren, Papierkorb, Kalender, Karte) zeigen? Standard: an */
  hinweise = $state<boolean>(localStorage.getItem("fotothek.hinweise") !== "aus");
  /** Bedienhinweis oben auf der Karte zeigen? Standard: aus */
  kartenHinweis = $state<boolean>(localStorage.getItem("fotothek.kartenHinweis") === "an");

  /** Auf die Seite anwenden (beim Start und nach jeder Änderung) */
  anwenden() {
    const root = document.documentElement;
    root.style.setProperty("--schrift-faktor", String(FAKTOR[this.schrift]));
    if (this.thema === "system") delete root.dataset.thema;
    else root.dataset.thema = this.thema;
  }

  schriftSetzen(s: Schriftgroesse) {
    this.schrift = s;
    localStorage.setItem("fotothek.schrift", s);
    this.anwenden();
  }

  themaSetzen(t: Thema) {
    this.thema = t;
    localStorage.setItem("fotothek.thema", t);
    this.anwenden();
  }

  hinweiseSetzen(an: boolean) {
    this.hinweise = an;
    localStorage.setItem("fotothek.hinweise", an ? "an" : "aus");
  }

  kartenHinweisSetzen(an: boolean) {
    this.kartenHinweis = an;
    localStorage.setItem("fotothek.kartenHinweis", an ? "an" : "aus");
  }

  /** Begrüßung beim ersten Start schon gesehen? */
  get begruesst(): boolean {
    return localStorage.getItem("fotothek.begruesst") === "ja";
  }

  begruessungGesehen() {
    localStorage.setItem("fotothek.begruesst", "ja");
  }
}

export const aussehen = new Aussehen();
