// Text aus dem Zwischenspeicher einer Kampagne auf dem Weg in einen Artikel
// (0.6.9). Der Editor hängt ihn an, speichert ihn aber erst, wenn man es sagt.
import { SvelteMap } from "svelte/reactivity";

export interface Mitbringsel {
  text: string;
  /** Nur für die Spielleitung sichtbar. */
  geheim: boolean;
  /** Der Artikel entstand gerade dafür. Wird nichts gespeichert, geht er in den Papierkorb. */
  neu: boolean;
  /** Läuft, sobald der Text im Artikel gespeichert ist. */
  onfertig: () => Promise<void>;
  /** Aus welchem Ereignis es stammt. So hakt es auch ein späteres „Fertig“ ab (0.6.13). */
  aus?: { kampagne: string; ereignis: string };
  /** Kam noch etwas für denselben Artikel dazu, bevor der Editor es abholte (0.6.11). */
  weitere?: Mitbringsel[];
}
/** Unter der Seite des Editors, der ihn abholt. */
export const mitbringsel = new SvelteMap<string, Mitbringsel>();
/** Legt etwas für einen Editor bereit. Wartet dort schon etwas, kommt es dazu und ersetzt es nicht. */
export function bringeMit(seite: string, m: Mitbringsel) {
  const da = mitbringsel.get(seite);
  mitbringsel.set(seite, da ? { ...da, weitere: [...(da.weitere ?? []), m] } : m);
}
