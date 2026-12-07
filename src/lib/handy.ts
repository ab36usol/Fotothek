// Fotos auf dem Handy (nur Android) – kleine Helfer für die Oberfläche.
import { T } from "./texte";

/** Verständlicher Name eines Handy-Ordners („Camera“ → „Kamera“) */
export function ordnerName(pfad: string, name?: string): string {
  const n = name || pfad.split("/").filter(Boolean).pop() || pfad;
  return T.handy.ordnerNamen[n] ?? n;
}
