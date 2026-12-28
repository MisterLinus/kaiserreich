// Das Regelwerk im Fenster (0.6.1): einmal geladen, von allen Seiten des
// Bereichs „Pen & Paper“ benutzt. Der Entwurf wird mit jeder Änderung
// gespeichert, übernommen wird nur auf der Seite „Regeln ändern“.
import { dieseAnmeldung } from "./anmelderunde";
import { erledigeVerdraengte, fehlertext, holeRegelfassung, hoere, ladeRegelwerk, liesRegeldatei, setzeOeffentlich, speichereRegelentwurf, uebernimmRegeln, verbindeArtikel, type Regeleintrag, type Regelentwurf, type Regelstand } from "./kern";
import { LEISTENLISTEN, mitEntwurf } from "./regelwerk";

type Ort = { liste: string; gewaehlt: string | null; suche: string };
const LEER: Regelentwurf = { eintraege: [], entfernt: [], notiz: "" };

export class Regelbuch {
  stand = $state.raw<Regelstand | null>(null);
  entwurf = $state.raw<Regelentwurf>(LEER);
  fehler = $state<string | null>(null);
  /** Was im Bereich gerade gewählt ist. */
  /** Leer ist die erste Seite des Regelbuchs (0.6.5). */
  liste = $state("");
  gewaehlt = $state<string | null>(null);
  suche = $state("");
  /** Wo man vorher war, das Letzte hinten (0.6.6). */
  #weg = $state.raw<Ort[]>([]);
  #hier: Ort = { liste: "", gewaehlt: null, suche: "" };
  kannZurueck = $derived(this.#weg.length > 0);

  /** Hält fest, dass man an einem anderen Ort ist. Nur ein neues Suchwort ist keiner. */
  merkeOrt() {
    const ort = { liste: this.liste, gewaehlt: this.gewaehlt, suche: this.suche };
    if (ort.liste !== this.#hier.liste || ort.gewaehlt !== this.#hier.gewaehlt) this.#weg = [...this.#weg.slice(-49), this.#hier];
    this.#hier = ort;
  }
  zurueck() {
    const ort = this.#weg.at(-1);
    if (!ort) return;
    this.#weg = this.#weg.slice(0, -1);
    this.#hier = ort;
    ({ liste: this.liste, gewaehlt: this.gewaehlt, suche: this.suche } = ort);
  }

  /** Die geltenden Regeln mit dem Entwurf darüber. */
  eintraege = $derived(mitEntwurf(this.stand?.eintraege ?? [], this.entwurf));
  #nach = $derived(new Map(this.eintraege.map((e) => [e.id, e])));
  #geltend = $derived(new Map((this.stand?.eintraege ?? []).map((e) => [e.id, e])));
  #imEntwurf = $derived(new Set(this.entwurf.eintraege.map((e) => e.id)));
  offen = $derived(this.entwurf.eintraege.length + this.entwurf.entfernt.length);

  finde = (id: string): Regeleintrag | undefined => this.#nach.get(id) ?? this.#geltend.get(id);
  geltend = (id: string): Regeleintrag | undefined => this.#geltend.get(id);
  geaendert = (id: string): boolean => this.#imEntwurf.has(id);
  listentitel = (liste: string): string => LEISTENLISTEN.find(([l]) => l === liste)?.[1] ?? this.stand?.listen.find((l) => l.id === liste)?.titel ?? liste;

  #nimm(s: Regelstand | null | undefined) {
    if (!s) return;
    this.stand = s;
    this.entwurf = s.entwurf;
    this.fehler = null;
  }

  async lade() {
    // Was erst nach dem Abmelden ankommt, gehört nicht mehr hierher (0.6.11).
    const gilt = dieseAnmeldung();
    try {
      const neu = await ladeRegelwerk();
      if (gilt()) this.#nimm(neu);
    } catch (e) {
      if (gilt()) this.fehler = fehlertext(e);
    }
  }

  /** Lädt und hört zu, solange eine Seite offen ist. */
  oeffne(): () => void {
    void this.lade();
    let vorbei = false;
    let ab: (() => void) | undefined;
    void Promise.resolve(hoere("regelwerk", () => void this.lade()))
      .then((f) => (vorbei ? f?.() : (ab = f)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  }

  /** Zeigt einen Eintrag, wo er steht. */
  zeige(id: string): boolean {
    const ziel = this.finde(id);
    if (!ziel) return false;
    this.suche = "";
    this.liste = ziel.liste === "unterklasse" ? "klasse" : ziel.liste;
    this.gewaehlt = id;
    return true;
  }
  async setzeOeffentlich(ids: string[], an: boolean) {
    this.#nimm(await setzeOeffentlich(ids, an));
  }
  async verbinde(paare: Record<string, string>) {
    this.#nimm(await verbindeArtikel(paare));
  }

  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    this.stand = null;
    this.entwurf = LEER;
    this.liste = "";
    this.gewaehlt = null;
    this.suche = "";
    this.#weg = [];
    this.#hier = { liste: "", gewaehlt: null, suche: "" };
    this.fehler = null;
  }

  /** Speichert erst und zeigt es dann: Was man sieht, liegt auch auf der Platte. */
  async #setze(entwurf: Regelentwurf) {
    await speichereRegelentwurf(entwurf);
    this.entwurf = entwurf;
  }

  aendere(e: Regeleintrag) {
    const d = this.entwurf;
    return this.#setze({ ...d, eintraege: [...d.eintraege.filter((x) => x.id !== e.id), e], entfernt: d.entfernt.filter((id) => id !== e.id) });
  }

  /** Löschen; ein Eintrag, der nur im Entwurf steht, ist damit ganz weg. */
  entferne(id: string) {
    const d = this.entwurf;
    const da = this.#geltend.has(id) && !d.entfernt.includes(id);
    return this.#setze({ ...d, eintraege: d.eintraege.filter((x) => x.id !== id), entfernt: da ? [...d.entfernt, id] : d.entfernt });
  }

  /** Nimmt eine Änderung aus dem Entwurf heraus. */
  verwirf(id: string) {
    const d = this.entwurf;
    return this.#setze({ ...d, eintraege: d.eintraege.filter((x) => x.id !== id), entfernt: d.entfernt.filter((x) => x !== id) });
  }

  setzeNotiz(notiz: string) {
    return this.#setze({ ...this.entwurf, notiz });
  }

  leere() {
    return this.#setze(LEER);
  }

  async uebernimm(geprueft: string) {
    this.#nimm(await uebernimmRegeln(this.entwurf, geprueft));
  }
  /** Wahr, wenn eine Datei gewählt wurde. */
  async ausDatei(): Promise<boolean> {
    const s = await liesRegeldatei();
    this.#nimm(s);
    return !!s;
  }
  async ausFassung(id: string) {
    this.#nimm(await holeRegelfassung(id));
  }
  async erledige(id: string) {
    this.#nimm(await erledigeVerdraengte(id));
  }
}

export const regelbuch = new Regelbuch();
