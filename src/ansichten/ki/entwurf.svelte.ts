// Angefangener Text zu einem Vorschlag der KI (0.5.0, Schritt 4). Er übersteht
// den Wechsel zu einer anderen Seite und zurück, etwa zum Nachlesen im Artikel.
// Er steht nur im Speicher dieses Fensters und geht mit ihm verloren.

import { SvelteMap } from "svelte/reactivity";

class Entwurf {
  /** Der bearbeitete Text. Ohne ihn gilt der Vorschlag. */
  eigener = $state<string | null>(null);
  /** Der Wunsch, mit dem die Stelle neu geschrieben werden soll. */
  wunsch = $state<string | null>(null);
}
const alle = new Map<string, Entwurf>();

export function kientwurf(bereich: string, akte: string, nr: number): Entwurf {
  const schluessel = `${bereich}:${akte}:${nr}`;
  const da = alle.get(schluessel) ?? new Entwurf();
  alle.set(schluessel, da);
  return da;
}
/** Filter und Suche der KI-Seiten, je Arbeitsbereich, damit man nach einem Blick in den Artikel dort weitermacht. */
export const gemerkt = new SvelteMap<string, string>();
export function vergissKientwuerfe() {
  alle.clear();
  gemerkt.clear();
}
