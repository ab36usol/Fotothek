// Bildschirmgröße: Auf schmalen Bildschirmen (Handy hochkant) gibt es unten eine Leiste statt der Leiste links.
// Dieselbe Grenze steht in den CSS-Regeln von App.svelte und Karte.svelte – beide gleich halten.
// Niedrig (Handy quer) zählt auch als schmal: Leiste unten statt links, Knopfreihen zum Wischen.
// Großansicht, Details und Fenster richten sich nur nach der Breite (@media (max-width: 700px)).
export const SCHMAL_ABFRAGE = "(max-width: 700px), (max-height: 500px)";

class Bildschirm {
  schmal = $state(false);

  constructor() {
    if (typeof window === "undefined") return;
    const m = window.matchMedia(SCHMAL_ABFRAGE);
    this.schmal = m.matches;
    m.addEventListener("change", (e) => (this.schmal = e.matches));
  }
}

export const bildschirm = new Bildschirm();
