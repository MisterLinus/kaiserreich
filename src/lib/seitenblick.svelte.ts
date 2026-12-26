// Ein Wikiartikel neben „Pen & Paper“ (0.6.5): Er steht rechts, während links
// der Bogen oder das Regelbuch offen bleibt. Je Fenster einer.
class Seitenblick {
  /** `Arbeitsbereich/Kennung`, oder nichts. */
  ziel = $state<string | null>(null);
  #vorher: string[] = $state([]);
  kannZurueck = $derived(this.#vorher.length > 0);
  zeige(ziel: string) {
    if (this.ziel && this.ziel !== ziel) this.#vorher = [...this.#vorher.slice(-30), this.ziel];
    this.ziel = ziel;
  }
  zurueck() {
    this.ziel = this.#vorher.at(-1) ?? this.ziel;
    this.#vorher = this.#vorher.slice(0, -1);
  }
  schliesse() {
    this.ziel = null;
    this.#vorher = [];
  }
}
export const seitenblick = new Seitenblick();
export const zerlegeZiel = (ziel: string): [string, string] => [ziel.slice(0, ziel.indexOf("/")), ziel.slice(ziel.indexOf("/") + 1)];
