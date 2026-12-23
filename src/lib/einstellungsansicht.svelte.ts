// Wie die Einstellungen erscheinen (0.4.5): als gleich große Quadrate oder
// als Liste, dazu die Suche. Der Rahmen setzt das, die Karten richten sich
// danach. Außerhalb der Einstellungen gibt es keine Ansicht, dort sehen
// Karten aus wie immer.
import { getContext, setContext } from "svelte";
import { SvelteSet } from "svelte/reactivity";

export class Einstellungsansicht {
  liste = $state(false);
  suche = $state("");
  /** Zu diesem Abschnitt führt ein Knopf. Seine Karte geht in der Liste auf. */
  ziel = $state<string | null>(null);
  /** Die Karten, die zur Suche passen. */
  treffer = new SvelteSet<string>();
  /** Das gesuchte Wort, klein geschrieben; leer heißt: keine Suche. */
  wort = $derived(this.suche.trim().toLocaleLowerCase("de"));
}

const SCHLUESSEL = Symbol("einstellungsansicht");
export const setzeAnsicht = (a: Einstellungsansicht) => setContext(SCHLUESSEL, a);
export const holeAnsicht = () => getContext<Einstellungsansicht | undefined>(SCHLUESSEL);
