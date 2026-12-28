// Der Text in einem Feld, das von selbst speichert (0.6.15, vorher in jedem
// Feld einzeln). Als gespeichert gilt er erst, wenn das Speichern gelang.
// Misslingt es, bleibt der Text im Feld; verschwindet das Feld vorher, liegt
// er bereit, bis jemand ihn übernimmt oder verwirft.
import { dieseAnmeldung } from "./anmelderunde";
import { fehlertext } from "./kern";
import { ungespeichert } from "./ungespeichert.svelte";

export interface Liegengeblieben {
  /** Seite, Beschriftung des Felds und was vorher darin stand. Daran erkennt es ihn wieder. */
  ort: string;
  feld: string;
  vorher: string;
  text: string;
}
class Liegen {
  liste = $state.raw<Liegengeblieben[]>([]);
  lege(x: Liegengeblieben) {
    this.liste = [...this.liste.filter((y) => y.ort !== x.ort || y.feld !== x.feld || y.vorher !== x.vorher || y.text !== x.text), x].slice(-20);
  }
  nimm(x: Liegengeblieben) {
    this.liste = this.liste.filter((y) => y !== x);
  }
  fuer = (ort: string, feld: string, vorher: string): Liegengeblieben | null => this.liste.filter((x) => x.ort === ort && x.feld === feld && x.vorher === vorher).at(-1) ?? null;
  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    this.liste = [];
  }
}
export const liegengeblieben = new Liegen();

export class Schreibstand {
  wert = $state("");
  /** Warum das letzte Speichern misslang. */
  fehler = $state<string | null>(null);
  #stand: string;
  #zuletzt: string;
  #warten: ReturnType<typeof setTimeout> | undefined;
  #laeuft: Promise<boolean> = Promise.resolve(true);
  #offen = 0;
  /** Zählt die Läufe: Scheitert ein älterer, gilt trotzdem der neuere Text. */
  #lauf = 0;
  #weg = false;
  #abmelden: (() => void) | null = null;
  constructor(
    text: string,
    private readonly feld: () => string,
    private readonly fertig: () => (t: string) => unknown,
    readonly ort = "",
  ) {
    this.wert = this.#stand = this.#zuletzt = text;
  }
  /** Vor dem Abmelden, Sperren oder Schließen speichert die App das Feld und fragt, wenn es nicht geht. */
  readonly waechter = {
    name: () => this.feld(),
    offen: () => this.wert !== this.#zuletzt || this.fehler !== null || this.#offen > 0,
    sichere: () => this.sichere(),
    still: true,
  };
  wache(tab: number) {
    this.#abmelden = ungespeichert.melde(tab, this.waechter);
  }
  /** Kommt etwas von außen, bleibt stehen, was gerade getippt wird. */
  nimm(neu: string) {
    if (this.wert === this.#zuletzt) this.wert = neu;
    this.#stand = this.#zuletzt = neu;
  }
  tippt() {
    clearTimeout(this.#warten);
    this.#warten = setTimeout(() => void this.sichere(), 1500);
  }
  /** Speichert, wenn es etwas zu speichern gibt. Wahr, wenn der Text sicher liegt. */
  sichere(): Promise<boolean> {
    clearTimeout(this.#warten);
    if (this.wert === this.#zuletzt) {
      if (this.#offen) return this.#laeuft;
      // Nichts mehr zu speichern, auch wenn vorher etwas misslang.
      this.fehler = null;
      return Promise.resolve(true);
    }
    const [text, feld, vorher, fertig] = [this.wert, this.feld(), this.#stand, this.fertig()];
    this.#zuletzt = text;
    const lauf = ++this.#lauf;
    const gilt = dieseAnmeldung();
    // Nacheinander: Sonst könnte ein älterer Text nach dem neueren ankommen.
    const davor = this.#offen++ ? this.#laeuft : null;
    this.#laeuft = (async () => {
      if (davor) await davor;
      let grund = "Die App konnte ihn nicht schreiben.";
      try {
        if ((await fertig(text)) !== false) {
          if (lauf === this.#lauf) this.fehler = null;
          return true;
        }
      } catch (e) {
        grund = fehlertext(e);
      } finally {
        this.#offen--;
      }
      // Inzwischen steht Neueres im Feld und wird gerade gespeichert.
      if (lauf !== this.#lauf) return false;
      // Kam inzwischen etwas von außen, steht wieder da, was getippt war.
      if (this.wert === this.#zuletzt) this.wert = text;
      if (this.#zuletzt === text) this.#zuletzt = this.#stand;
      this.fehler = grund;
      if (this.#weg && gilt()) liegengeblieben.lege({ ort: this.ort, feld, vorher, text });
      return false;
    })();
    return this.#laeuft;
  }
  /** Das Feld verschwindet: ein letzter Versuch. */
  ende() {
    this.#weg = true;
    clearTimeout(this.#warten);
    // Auf die Nachfrage hin verworfen: Dann ist es auch kein Rest mehr.
    const verworfen = this.#abmelden && this.waechter.offen() && !ungespeichert.offen().includes(this.waechter);
    this.#abmelden?.();
    if (!verworfen) void this.sichere();
  }
}
