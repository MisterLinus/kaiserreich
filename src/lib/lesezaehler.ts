// Zählt, wie lange ein Artikel wirklich gelesen wird (Schritt 13, E-131):
// nur Sekunden, in denen das Fenster vorne und der Artikel zu sehen ist.
// Ab 10 Sekunden zählt er als gelesen; danach geht die weitere Lesezeit
// gesammelt alle 30 Sekunden und beim Verlassen an den Kern. Wer vorher
// weggeht, hat nichts gelesen.

export const LESEN_AB = 10;
const NACHREICHEN = 30;

export type Melder = (sekunden: number, neu: boolean) => void;

export class Lesezaehler {
  #melde: Melder;
  #aktiv = 0;
  #offen = 0;
  #gelesen = false;

  constructor(melde: Melder) {
    this.#melde = melde;
  }

  get gelesen() {
    return this.#gelesen;
  }

  /** Eine Sekunde ist vergangen; `aktiv`, wenn der Artikel dabei vorne war. */
  sekunde(aktiv: boolean) {
    if (!aktiv) return;
    this.#aktiv++;
    this.#offen++;
    if (!this.#gelesen && this.#aktiv >= LESEN_AB) {
      this.#gelesen = true;
      this.#melde(this.#offen, true);
      this.#offen = 0;
    } else if (this.#gelesen && this.#offen >= NACHREICHEN) {
      this.#melde(this.#offen, false);
      this.#offen = 0;
    }
  }

  /** Der Artikel wird verlassen: Was noch offen ist, geht mit. */
  ende() {
    if (this.#gelesen && this.#offen > 0) this.#melde(this.#offen, false);
    this.#offen = 0;
  }
}

/** Ob gerade wirklich gelesen werden kann: App vorne, Seite sichtbar, Element zu sehen. */
export function istAktiv(element: HTMLElement | undefined): boolean {
  if (typeof document === "undefined" || !element) return false;
  if (document.visibilityState !== "visible" || !document.hasFocus()) return false;
  return element.getClientRects().length > 0;
}
