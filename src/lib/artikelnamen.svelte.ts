// Titel zu Verweisen wie `<Arbeitsbereich>/<Kennung>` (0.6.9), einmal geholt
// und dann gemerkt.
import { ladeArtikelansicht } from "./kern";

class Artikelnamen {
  #namen = $state.raw<Record<string, string>>({});
  #laedt = new Set<string>();
  hole(ziele: (string | undefined)[]) {
    for (const ziel of ziele) {
      if (!ziel || ziel in this.#namen || this.#laedt.has(ziel)) continue;
      this.#laedt.add(ziel);
      const [bereich, kennung] = ziel.split("/");
      ladeArtikelansicht(bereich, kennung)
        .then((a) => (this.#namen = { ...this.#namen, [ziel]: a.titel }), () => {})
        .finally(() => this.#laedt.delete(ziel));
    }
  }
  name = (ziel: string | undefined): string => (ziel && this.#namen[ziel]) || "Artikel";
  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    this.#namen = {};
  }
}
export const artikelnamen = new Artikelnamen();
