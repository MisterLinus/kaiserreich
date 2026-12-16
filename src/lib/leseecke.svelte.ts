// Die Lese-Ecke je Arbeitsbereich, einmal geladen und für alle Seiten
// geteilt: Artikelseite, Seitenleiste und die Seite „Lese-Ecke“ zeigen
// denselben Stand. Jede Änderung wird sofort gespeichert und lässt sich mit
// Strg+Z zurücknehmen.
import { ladeLeseEcke, speichereLeseEcke, type LeseEcke, type Leseansicht } from "./kern";

export const leseecken = $state<Record<string, Leseansicht>>({});
const laufend = new Map<string, Promise<Leseansicht>>();

export function ladeLeseecke(bereich: string): Promise<Leseansicht> {
  const schon = laufend.get(bereich);
  if (schon) return schon;
  const anfrage = Promise.resolve(ladeLeseEcke(bereich))
    .then((e) => (leseecken[bereich] = e))
    .finally(() => laufend.delete(bereich));
  laufend.set(bereich, anfrage);
  return anfrage;
}

/** Nur die gespeicherten Angaben, ohne die Artikel zur Anzeige. */
export function rohe(e: Leseansicht | undefined): LeseEcke {
  if (!e) return {};
  // eslint-disable-next-line @typescript-eslint/no-unused-vars
  const { artikel: _, ...rest } = $state.snapshot(e);
  return rest;
}

/** Ändert die Lese-Ecke und speichert sie. Liefert den Stand davor. */
export async function aendereLeseecke(bereich: string, aendern: (e: LeseEcke) => LeseEcke): Promise<LeseEcke> {
  const vorher = rohe(leseecken[bereich] ?? (await ladeLeseecke(bereich)));
  leseecken[bereich] = await speichereLeseEcke(bereich, aendern(structuredClone(vorher)));
  return vorher;
}

/** Setzt einen früheren Stand wieder ein (für Strg+Z). */
export async function setzeLeseecke(bereich: string, stand: LeseEcke) {
  leseecken[bereich] = await speichereLeseEcke(bereich, stand);
}
