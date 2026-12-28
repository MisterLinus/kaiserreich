// Alle Charaktere, die man sehen darf (0.6.4): einmal geladen, für die Seite
// „Charaktere“ und die Leiste daneben. Dazu, wem sie gehören und wie es um
// den Abgleich mit dem Server steht.
import { dieseAnmeldung } from "./anmelderunde";
import { bogennamen } from "./bogennamen.svelte";
import { fehlertext, hoere, ladeBoegen, ladeBogenreise, ladeKonten, type Bogenreise, type Karteikarte } from "./kern";

export const SPIELLEITUNG = "spielleitung";

export class Bogenliste {
  karten = $state.raw<Karteikarte[] | null>(null);
  fehler = $state<string | null>(null);
  reise = $state.raw<Bogenreise | null>(null);
  konten = $state.raw<{ id: string; name: string }[]>([]);
  #offen = 0;
  #ab: (() => void)[] = [];

  async lade() {
    // Was erst nach dem Abmelden ankommt, gehört nicht mehr hierher (0.6.11).
    const gilt = dieseAnmeldung();
    try {
      const neu = (await ladeBoegen()) ?? [];
      if (!gilt()) return;
      this.karten = neu;
      this.fehler = null;
      for (const k of this.karten) bogennamen[k.id] = k.name;
    } catch (e) {
      if (gilt()) this.fehler = fehlertext(e);
    }
  }
  async #ladeReise() {
    const gilt = dieseAnmeldung();
    try {
      const neu = (await ladeBogenreise()) ?? null;
      if (gilt()) this.reise = neu;
    } catch {
      if (gilt()) this.reise = null;
    }
  }
  /** Nur die Spielleitung darf die Konten sehen. */
  async #ladeKonten() {
    const gilt = dieseAnmeldung();
    try {
      const s = await ladeKonten();
      if (!gilt()) return;
      this.konten = (s?.konten ?? []).filter((k) => !k.geloescht).map((k) => ({ id: k.kennung, name: k.anzeigename || k.name }));
    } catch {
      if (gilt()) this.konten = [];
    }
  }

  /** Lädt und hört zu, solange es jemand zeigt. */
  oeffne(mitKonten: boolean): () => void {
    void this.lade();
    void this.#ladeReise();
    if (mitKonten) void this.#ladeKonten();
    if (this.#offen++ === 0) {
      const horche = (ereignis: "boegen" | "bogenreise" | "konten", tu: () => void) =>
        void Promise.resolve(hoere(ereignis, tu))
          .then((f) => (this.#offen ? f && this.#ab.push(f) : f?.()))
          .catch(() => {});
      horche("boegen", () => void this.lade());
      horche("bogenreise", () => void this.#ladeReise());
      if (mitKonten) horche("konten", () => void this.#ladeKonten());
    }
    return () => {
      if (--this.#offen) return;
      this.#ab.forEach((f) => f());
      this.#ab = [];
    };
  }

  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    this.karten = null;
    this.reise = null;
    this.konten = [];
    this.fehler = null;
  }

  besitzername = (id: string) => (id === SPIELLEITUNG || !id ? "Spielleitung" : (this.konten.find((k) => k.id === id)?.name ?? "Gelöschtes Konto"));
}
export const bogenliste = new Bogenliste();
