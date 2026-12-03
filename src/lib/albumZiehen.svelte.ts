// Alben mit der Maus auf ein anderes Album ziehen (wird dessen Unteralbum) oder auf „Alben“
// in der Seitenleiste (kommt nach ganz oben).
//
// Ziehen läuft über Zeiger-Ereignisse statt über HTML-Drag&Drop, weil das Fenster Dateien vom
// Computer selbst annimmt. Ziele tragen das Merkmal `data-album-ziel` (Album-Nummer oder „oben“).
// Mit dem Finger wird nicht gezogen (dort rollt die Liste) – dafür gibt es den Knopf „Verschieben“.
import { zustand } from "./zustand.svelte";

export type Ziel = number | "oben";

class AlbumZiehen {
  /** Album, das gerade gezogen wird (auch vor dem Losziehen schon gesetzt) */
  quelle = $state<number | null>(null);
  /** Maus wurde weit genug bewegt – es wird wirklich gezogen */
  aktiv = $state(false);
  x = $state(0);
  y = $state(0);
  /** Gültiges Ziel unter der Maus, sonst null */
  ziel = $state<Ziel | null>(null);
  /** Die Maus ist über einem Ziel, das nicht geht (z. B. das Album selbst) */
  ungueltig = $state(false);

  private startX = 0;
  private startY = 0;
  private zeiger = -1;
  private klickSperre = false;

  /** An `onpointerdown` einer Album-Kachel oder eines Album-Eintrags hängen. */
  start(e: PointerEvent, album: number) {
    if (e.button !== 0 || e.pointerType === "touch") return;
    if (zustand.auswahl !== null || zustand.sortieren) return;
    this.ende();
    this.quelle = album;
    this.zeiger = e.pointerId;
    this.startX = this.x = e.clientX;
    this.startY = this.y = e.clientY;
    window.addEventListener("pointermove", this.bewegt);
    window.addEventListener("pointerup", this.hoch);
    window.addEventListener("pointercancel", this.abbrechen);
    window.addEventListener("keydown", this.taste, true);
  }

  /** Für `onclick`: true, wenn der Klick zum Ziehen gehörte und ignoriert werden soll. */
  klickSchlucken(): boolean {
    if (!this.klickSperre) return false;
    this.klickSperre = false;
    return true;
  }

  /** Wird `ziel` gerade als Ablageort angeboten? (für die Hervorhebung) */
  istZiel(ziel: Ziel): boolean {
    return this.aktiv && this.ziel === ziel;
  }

  private bewegt = (e: PointerEvent) => {
    if (e.pointerId !== this.zeiger) return;
    this.x = e.clientX;
    this.y = e.clientY;
    if (!this.aktiv && Math.hypot(e.clientX - this.startX, e.clientY - this.startY) > 8) {
      this.aktiv = true;
      document.body.classList.add("zieht-album");
    }
    if (this.aktiv) {
      e.preventDefault();
      this.zielSuchen(e.clientX, e.clientY);
    }
  };

  private zielSuchen(x: number, y: number) {
    const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-album-ziel]");
    const quelle = zustand.alben.find((a) => a.id === this.quelle);
    this.ziel = null;
    this.ungueltig = false;
    if (!el || !quelle) return;
    const wert = el.dataset.albumZiel;
    if (wert === "oben") {
      // Schon ganz oben: nichts zu tun
      if (quelle.eltern !== null) this.ziel = "oben";
      return;
    }
    const id = Number(wert);
    if (!Number.isFinite(id) || id === quelle.eltern) return;
    // Nicht in sich selbst oder in eines seiner Unteralben
    if (id === quelle.id || zustand.nachkommen(quelle.id).includes(id)) {
      this.ungueltig = true;
      return;
    }
    this.ziel = id;
  }

  private hoch = (e: PointerEvent) => {
    if (e.pointerId !== this.zeiger) return;
    const { quelle, ziel, aktiv } = this;
    this.ende();
    if (!aktiv) return;
    // Der Klick folgt gleich auf das Loslassen – er soll das Album nicht öffnen
    this.klickSperre = true;
    setTimeout(() => (this.klickSperre = false), 50);
    if (quelle !== null && ziel !== null) zustand.albumVerschieben(quelle, ziel === "oben" ? null : ziel);
  };

  private abbrechen = () => this.ende();

  private taste = (e: KeyboardEvent) => {
    if (e.key === "Escape" && this.aktiv) {
      e.preventDefault();
      e.stopPropagation();
      this.ende();
    }
  };

  private ende() {
    this.quelle = null;
    this.aktiv = false;
    this.ziel = null;
    this.ungueltig = false;
    this.zeiger = -1;
    document.body.classList.remove("zieht-album");
    window.removeEventListener("pointermove", this.bewegt);
    window.removeEventListener("pointerup", this.hoch);
    window.removeEventListener("pointercancel", this.abbrechen);
    window.removeEventListener("keydown", this.taste, true);
  }
}

export const albumZiehen = new AlbumZiehen();
