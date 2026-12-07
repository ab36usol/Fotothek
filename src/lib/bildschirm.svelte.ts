// Bildschirmgröße: Auf schmalen Bildschirmen (Handy hochkant) gibt es unten eine Leiste statt der Leiste links.
// Dieselbe Grenze steht in den CSS-Regeln (@media (max-width: 700px)) – beide gleich halten.
export const SCHMAL_ABFRAGE = "(max-width: 700px)";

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
