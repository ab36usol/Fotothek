// Stand der Bilder je Foto: steigt nach dem Bearbeiten. Er hängt als „?s=…“ an den Bildadressen,
// damit das Fenster das neue Bild lädt (die Antworten dürfen sonst für immer zwischengespeichert werden).
export const bildStand: Record<number, number> = $state({});

export function bildGeaendert(id: number) {
  bildStand[id] = (bildStand[id] ?? 0) + 1;
}
