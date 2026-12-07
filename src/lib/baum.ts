// Bäume aus flachen Listen (Schlagwörter, Alben): Kinder, Weg nach oben, alles darunter,
// und eine eingerückte Liste zum Anzeigen (nur aufgeklappte Zweige).

export interface Knoten {
  id: number;
  name: string;
  eltern: number | null;
}

export interface Zeile<K> {
  k: K;
  tiefe: number;
  hatKinder: boolean;
}

/** Zeile mit dem Weg darüber („Tiere › Vögel“), nur bei Suchtreffern */
export interface AnzeigeZeile<K> extends Zeile<K> {
  weg: string | null;
}

export class Baum<K extends Knoten> {
  private kinderKarte = new Map<number | null, K[]>();
  private nach = new Map<number, K>();

  /** `liste` sollte schon nach Namen sortiert sein – die Reihenfolge bleibt in jeder Ebene erhalten. */
  constructor(liste: K[]) {
    for (const k of liste) this.nach.set(k.id, k);
    for (const k of liste) {
      // Fehlt das übergeordnete, gilt der Eintrag als ganz oben
      const platz = k.eltern !== null && k.eltern !== k.id && this.nach.has(k.eltern) ? k.eltern : null;
      const l = this.kinderKarte.get(platz);
      if (l) l.push(k);
      else this.kinderKarte.set(platz, [k]);
    }
  }

  get(id: number): K | undefined {
    return this.nach.get(id);
  }

  kinder(id: number | null): K[] {
    return this.kinderKarte.get(id) ?? [];
  }

  /** Der Eintrag und alle darüber, von oben nach unten */
  pfad(id: number): K[] {
    const weg: K[] = [];
    const gesehen = new Set<number>();
    let k = this.nach.get(id);
    while (k && !gesehen.has(k.id)) {
      gesehen.add(k.id);
      weg.unshift(k);
      k = k.eltern === null ? undefined : this.nach.get(k.eltern);
    }
    return weg;
  }

  /** „Tiere › Vögel › Amsel“ */
  pfadText(id: number): string {
    return this.pfad(id)
      .map((k) => k.name)
      .join(" › ");
  }

  /** Alle Einträge darunter (beliebig tief), ohne den Eintrag selbst */
  unten(id: number): number[] {
    const aus: number[] = [];
    const gesehen = new Set<number>([id]);
    const stapel = [...this.kinder(id)];
    while (stapel.length > 0) {
      const k = stapel.pop()!;
      if (gesehen.has(k.id)) continue;
      gesehen.add(k.id);
      aus.push(k.id);
      stapel.push(...this.kinder(k.id));
    }
    return aus;
  }

  /** Eingerückte Liste. `offen` = aufgeklappte Einträge; null = alles aufgeklappt. */
  liste(offen: Set<number> | null = null): Zeile<K>[] {
    const aus: Zeile<K>[] = [];
    const gesehen = new Set<number>();
    const zweig = (liste: K[], tiefe: number) => {
      for (const k of liste) {
        if (gesehen.has(k.id)) continue;
        gesehen.add(k.id);
        const kinder = this.kinder(k.id);
        aus.push({ k, tiefe, hatKinder: kinder.length > 0 });
        if (kinder.length > 0 && (offen === null || offen.has(k.id))) zweig(kinder, tiefe + 1);
      }
    };
    zweig(this.kinder(null), 0);
    return aus;
  }

  /**
   * Zum Anzeigen: ohne Suchtext der aufgeklappte Baum; mit Suchtext (schon mit `falten` vereinfacht) eine flache
   * Liste der Treffer mit ihrem Weg – Treffer, die mit dem Suchtext anfangen, zuerst.
   */
  anzeigen(offen: Set<number>, t: string, falten: (s: string) => string): AnzeigeZeile<K>[] {
    if (t === "") return this.liste(offen).map((z) => ({ ...z, weg: null }));
    const vorne = (k: K) => falten(k.name).startsWith(t);
    return this.liste(null)
      .filter((z) => falten(z.k.name).includes(t))
      .sort((a, b) => Number(vorne(b.k)) - Number(vorne(a.k)))
      .map((z) => {
        const oben = this.pfad(z.k.id).slice(0, -1);
        return { ...z, tiefe: 0, hatKinder: false, weg: oben.length > 0 ? oben.map((k) => k.name).join(" › ") : null };
      });
  }
}
