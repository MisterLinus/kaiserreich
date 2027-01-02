// Friedhöfe und Profile aller Spieler (0.6.13), wie der Betrachter sie sehen
// darf. Gefiltert hat schon der Kern; hier wird nur gezeigt und geholt.
import { bildlage } from "./bildlage";
import { dieseAnmeldung } from "./anmelderunde";
import { spielernamen } from "./bogennamen.svelte";
import { weltjahr } from "./wiki.svelte";
import { dateiUrl, fehlertext, hoere, ladeArtikelansicht, ladeWelt, ladeWeltbild, type Spielersicht, type Weltsicht } from "./kern";

export const STEINE_JE_SEITE = 10;
/** Unter diesem Konto stehen Profil und Ergebnisse der Spielleitung. */
export const LEITUNG = "spielleitung";
/** Wofür ein Charakter besonders sein kann, in der Reihenfolge der Auswahl. */
export const BESONDERS: [string, string][] = [
  ["erster_charakter", "Erster Charakter"],
  ["erster_tod", "Erster Tod"],
  ["liebling", "Lieblingscharakter"],
  ["schmerzhaftester_tod", "Schmerzhaftester Tod"],
  ["letzter_charakter", "Letzter Charakter"],
  ["erste_kampagne", "Erste beendete Kampagne"],
  ["hoechstes_level", "Höchstes erreichtes Level"],
  ["am_laengsten", "Am längsten gespielt"],
  ["schoenster_moment", "Schönster Moment"],
  ["eigen", "Eigene Kategorie"],
];
/** Länger ist der Name einer eigenen Kategorie nicht (0.6.27), siehe `LAENGSTE_KATEGORIE` im Kern. */
export const LAENGSTE_KATEGORIE = 30;
export const besondersName = (art: string, eigener = "") => (art === "eigen" && eigener) || (BESONDERS.find(([a]) => a === art)?.[1] ?? "");

/** Die Blöcke eines Profils. Erfolge kommen erst später dazu und stehen bis dahin nirgends. */
export const BLOECKE: [string, string][] = [
  ["aktuell", "Aktueller Charakter"],
  ["besondere", "Besondere Charaktere"],
  ["angepinnt", "Angepinnte Artikel"],
  ["notiz", "Notizblock"],
  ["charaktere", "Charaktere und Friedhof"],
  ["kampagnen", "Kampagnen"],
  ["typ", "Spielertyp"],
  ["siegel", "Siegel"],
];
/** Alle Blöcke in der gewählten Reihenfolge. Was neu dazukam, steht hinten. */
export function bloeckeVon(wahl: string[]): { id: string; name: string; aus: boolean }[] {
  const da = wahl.map((x) => ({ id: x.replace(/^-/, ""), aus: x.startsWith("-") })).filter((x) => BLOECKE.some(([id]) => id === x.id));
  const einmal = da.filter((x, i) => da.findIndex((y) => y.id === x.id) === i);
  const rest = BLOECKE.filter(([id]) => !einmal.some((x) => x.id === id)).map(([id]) => ({ id, aus: false }));
  return [...einmal, ...rest].map((x) => ({ ...x, name: BLOECKE.find(([id]) => id === x.id)![1] }));
}
export const alsBloecke = (b: { id: string; aus: boolean }[]) => b.map((x) => (x.aus ? `-${x.id}` : x.id)).join(",");

/** So viele Seiten hat ein Friedhof, mindestens eine. */
export const seitenzahl = (s: Pick<Spielersicht, "graeber">) => Math.max(1, Math.ceil(Math.max(0, ...s.graeber.map((g) => g.nr)) / STEINE_JE_SEITE));
export const aufSeite = (s: Pick<Spielersicht, "graeber">, seite: number) => s.graeber.filter((g) => Math.ceil(g.nr / STEINE_JE_SEITE) === seite);
/** Wo die zehn Steine einer Seite stehen, in Prozent, locker verteilt. Die hinteren sind kleiner. */
export const PLAETZE: { x: number; y: number; gross: number }[] = [
  { x: 27, y: 51.5, gross: 0.7 },
  { x: 46, y: 50.5, gross: 0.68 },
  { x: 65, y: 51.5, gross: 0.7 },
  { x: 82, y: 50.5, gross: 0.68 },
  { x: 33.5, y: 77, gross: 0.8 },
  { x: 55.5, y: 76, gross: 0.8 },
  { x: 77.5, y: 77, gross: 0.8 },
  { x: 24, y: 97.5, gross: 0.95 },
  { x: 45, y: 98, gross: 0.95 },
  { x: 67, y: 97.5, gross: 0.95 },
];
export const platzVon = (nr: number) => PLAETZE[(nr - 1) % STEINE_JE_SEITE];

class Spielerwelt {
  stand = $state.raw<Weltsicht | null>(null);
  fehler = $state<string | null>(null);
  bilder = $state.raw<Record<string, string | null>>({});
  artikel = $state.raw<Record<string, { titel: string; bild: string | null; lage?: string } | null>>({});
  #laedt = new Set<string>();
  /** Bei welchem Stand des Wikis ein Artikel zuletzt geholt wurde. */
  #geholt = new Map<string, number>();
  #offen = 0;
  #ab: (() => void)[] = [];

  async lade() {
    const gilt = dieseAnmeldung();
    try {
      const neu = await ladeWelt();
      if (!gilt()) return;
      this.stand = neu ?? { spieler: [] };
      this.fehler = null;
      // Was beim letzten Mal fehlte, war vielleicht noch unterwegs: neu fragen (0.6.27).
      if (Object.values(this.bilder).includes(null)) this.bilder = Object.fromEntries(Object.entries(this.bilder).filter(([, b]) => b !== null));
      for (const s of [...(this.stand.spieler ?? []), ...(this.stand.leitung ? [this.stand.leitung] : [])]) spielernamen[s.konto] = s.name;
    } catch (e) {
      if (gilt()) this.fehler = fehlertext(e);
    }
  }
  oeffne(): () => void {
    void this.lade();
    if (this.#offen++ === 0)
      void Promise.resolve(hoere("boegen", () => void this.lade()))
        .then((f) => (this.#offen ? f && this.#ab.push(f) : f?.()))
        .catch(() => {});
    return () => {
      if (--this.#offen) return;
      this.#ab.forEach((f) => f());
      this.#ab = [];
    };
  }
  von = (konto: string): Spielersicht | null => (konto === LEITUNG ? this.stand?.leitung : this.stand?.spieler?.find((s) => s.konto === konto)) ?? null;
  meins = (): Spielersicht | null => this.stand?.spieler?.find((s) => s.mein) ?? (this.stand?.leitung?.mein ? this.stand.leitung : null);

  /** Holt ein Bild. `wer` ist der Bogen oder die Akte, zu der es gehört. */
  holeBild(wer: string, name: string) {
    const s = `${wer}/${name}`;
    if (!name || s in this.bilder || this.#laedt.has(s)) return;
    this.#laedt.add(s);
    const gilt = dieseAnmeldung();
    ladeWeltbild(wer, name)
      .then(
        (b) => gilt() && (this.bilder = { ...this.bilder, [s]: b ?? null }),
        () => gilt() && (this.bilder = { ...this.bilder, [s]: null }),
      )
      .finally(() => this.#laedt.delete(s));
  }
  bild = (wer: string, name: string): string | null => (name ? (this.bilder[`${wer}/${name}`] ?? null) : null);
  /** Gefragt ist, aber auf diesem PC liegt es (noch) nicht. */
  bildFehlt = (wer: string, name: string): boolean => !!name && this.bilder[`${wer}/${name}`] === null;
  /** Holt Titel und Bild eines Artikels. Einer, den er nicht sieht, kommt nie bis hierher. */
  holeArtikel(ziel: string) {
    // Nach jeder Änderung im Wiki wird neu nachgesehen (0.6.16): Ein später
    // ergänztes Bild soll sofort dastehen. Bis dahin bleibt das alte.
    const stand = weltjahr.stand;
    if (!ziel || this.#geholt.get(ziel) === stand) return;
    this.#geholt.set(ziel, stand);
    const gilt = dieseAnmeldung();
    const [bereich, kennung] = ziel.split("/");
    ladeArtikelansicht(bereich, kennung)
      .then((a) => gilt() && (this.artikel = { ...this.artikel, [ziel]: { titel: a.titel, bild: a.bild ? dateiUrl(a.bild) : null, lage: a.bildmitte ? bildlage(a.bildmitte) : "" } }), () => gilt() && (this.artikel = { ...this.artikel, [ziel]: null }));
  }
  /** Nachrufe, die dieses Gerät noch nicht gezeigt hat. Danach gelten sie als gezeigt. */
  neueNachrufe() {
    const alle = this.stand?.nachrufe ?? [];
    let da: string[] = [];
    try {
      da = JSON.parse(localStorage.getItem("kaiserreich.nachrufe") ?? "[]");
      if (alle.length) localStorage.setItem("kaiserreich.nachrufe", JSON.stringify([...new Set([...da, ...alle.map((n) => n.id)])].slice(-300)));
    } catch {
      // Ohne Speicher steht der Nachruf trotzdem auf der Seite „Spieler“.
    }
    return alle.filter((n) => !da.includes(n.id));
  }
  /** Zu wem ein Charakter gehört, soweit man es sehen darf. */
  kontoVon = (bogen: string): string | null => this.stand?.spieler?.find((s) => s.lebende.some((l) => l.person.bogen === bogen) || s.graeber.some((g) => g.bogen === bogen))?.konto ?? null;
  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    this.stand = null;
    this.bilder = {};
    this.artikel = {};
    this.#geholt.clear();
    this.fehler = null;
  }
}
export const spielerwelt = new Spielerwelt();
