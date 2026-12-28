// Unterschriften in einer Kampagne (0.6.14). Jede Funktion liefert eine neue
// Fassung. Was zählt und wer was sieht, entscheidet der Kern
// (`kern/src/unterschriften.rs`). Ein Ergebnis schlägt die App nirgends vor.
import { neueZeile } from "./bogen";
import type { Blattsicht, Eigenabgabe, Fraktion, Kampagne, Stimme, Unterschriftenblatt, Vorlage } from "./kern";

export const STIMMEN = [
  { wert: "", anzeige: "Offen" },
  { wert: "unterschrieben", anzeige: "Unterschrieben" },
  { wert: "bedingung", anzeige: "Unter Bedingung" },
  { wert: "abgelehnt", anzeige: "Zeile bleibt leer" },
  { wert: "gestrichen", anzeige: "Gestrichen" },
];
export const stimmwort = (stand: string | undefined) => STIMMEN.find((s) => s.wert === stand)?.anzeige ?? "Offen";

/** Womit die Spielleitung rechnet. Freier Text geht auch. */
export const VORMERKUNGEN = [
  { wert: "", anzeige: "Keine" },
  { wert: "sofort", anzeige: "Sofort dafür" },
  { wert: "zu_gewinnen", anzeige: "Zu gewinnen" },
  { wert: "kaum", anzeige: "Kaum" },
];
export const vormerkwort = (v: string | undefined) => VORMERKUNGEN.find((x) => x.wert === (v ?? ""))?.anzeige ?? v ?? "";

export const stimmende = (k: Kampagne): Fraktion[] => (k.fraktionen ?? []).filter((f) => f.stimmt);
export const stimme = (b: Unterschriftenblatt, fraktion: string): Stimme => b.stimmen?.find((s) => s.id === fraktion) ?? { id: fraktion };
export const entschieden = (k: Kampagne, b: Unterschriftenblatt) => stimmende(k).filter((f) => stimme(b, f.id).stand).length;
/** Meldet nur, dass alle entschieden haben. Was daraus folgt, sagt die Spielleitung. */
export const alleFertig = (k: Kampagne, b: Unterschriftenblatt) => stimmende(k).length > 0 && entschieden(k, b) === stimmende(k).length;

const mitBlatt = (k: Kampagne, id: string, wie: (b: Unterschriftenblatt) => Unterschriftenblatt): Kampagne => ({ ...k, blaetter: (k.blaetter ?? []).map((b) => (b.id === id ? wie(b) : b)) });
/** Liegt es danach bei den Spielern, kennen sie diese Fassung. */
const gesehen = (b: Unterschriftenblatt): Unterschriftenblatt => (b.stand ? { ...b, gezeigt: b.fassung ?? 1 } : b);
export const aendereBlatt = (k: Kampagne, id: string, neu: Partial<Unterschriftenblatt>) => mitBlatt(k, id, (b) => gesehen({ ...b, ...neu }));

export function neuesBlatt(k: Kampagne, neu: Partial<Unterschriftenblatt> = {}): [Kampagne, string] {
  const id = neueZeile();
  const blatt = gesehen({ id, name: "Neues Blatt", fassung: 1, ...neu });
  const da = k.blaetter ?? [];
  // Ein Nachtrag steht gleich hinter seinem Blatt.
  const nach = neu.zu ? da.reduce((n, b, i) => (b.id === neu.zu || b.zu === neu.zu ? i + 1 : n), 0) : da.length;
  return [{ ...k, blaetter: [...da.slice(0, nach || da.length), blatt, ...da.slice(nach || da.length)] }, id];
}

export const nimmBlatt = (k: Kampagne, id: string): Kampagne => ({ ...k, blaetter: (k.blaetter ?? []).filter((b) => b.id !== id).map((b) => (b.zu === id ? { ...b, zu: "" } : b)) });

/** Ein neuer Wortlaut. Kannten ihn die Spieler schon, bleibt der alte nachlesbar,
    und jede Stimme zeigt, dass sie dem alten galt. */
export const setzeWortlaut = (k: Kampagne, id: string, text: string, am = Date.now()) =>
  mitBlatt(k, id, (b) => {
    if ((b.text ?? "") === text) return b;
    const nummer = b.fassung ?? 1;
    // Einen Entwurf, den nie jemand sah, hebt niemand auf.
    if ((b.gezeigt ?? 0) < nummer) return { ...b, text };
    return gesehen({ ...b, text, fassung: nummer + 1, fassungen: [...(b.fassungen ?? []), { id: neueZeile(), nummer, text: b.text ?? "", am }] });
  });

/** Trägt für eine oder mehrere Fraktionen dasselbe ein, im Namen der Spielleitung. */
export const setzeStimmen = (k: Kampagne, id: string, fraktionen: string[], neu: Partial<Stimme>, am = Date.now()) =>
  mitBlatt(k, id, (b) => {
    const wie = (s: Stimme): Stimme => ({ ...s, ...neu, ...("stand" in neu || "text" in neu ? { fassung: b.fassung ?? 1, am, bogen: "" } : {}) });
    const da = new Set((b.stimmen ?? []).map((s) => s.id));
    return { ...b, stimmen: [...(b.stimmen ?? []).map((s) => (fraktionen.includes(s.id) ? wie(s) : s)), ...fraktionen.filter((f) => !da.has(f)).map((f) => wie({ id: f }))] };
  });

/** Ob diese Stimme einem früheren Wortlaut galt. */
export const galtAlt = (b: Unterschriftenblatt, s: Stimme) => !!s.stand && (s.fassung ?? 0) < (b.fassung ?? 1);

/** Legt die Vorlage eines Spielers aus und sagt es ihm. */
export function legeVorlageAus(k: Kampagne, v: Vorlage): [Kampagne, string] {
  const [neu, id] = neuesBlatt(k, { name: v.name, text: v.text, antrag: v.id, von: v.fraktion, tag: k.start?.heute ?? "", stand: "ausgelegt" });
  return [{ ...neu, antworten: [...(neu.antworten ?? []).filter((a) => a.id !== v.id), { id: v.id, stand: "ausgelegt", am: v.am }] }, id];
}
export const gibVorlageZurueck = (k: Kampagne, { id, am }: Vorlage, text: string): Kampagne => ({ ...k, antworten: [...(k.antworten ?? []).filter((a) => a.id !== id), { id, stand: "zurueck", text, am }] });

/** Was beim Spieler gilt: seine eigene Abgabe, solange sie noch unterwegs ist,
    sonst, was bei der Spielleitung steht. */
export function eigenerStand(b: Blattsicht, abgaben: Eigenabgabe[]): { stand: string; text: string; alt: boolean; unterwegs: boolean; fremd: boolean } {
  const a = abgaben.find((x) => x.id === b.id && (x.fraktion ?? "") === b.mein?.fraktion);
  if (a && (a.am ?? 0) > (b.mein?.gezaehlt ?? 0)) return { stand: a.stand ?? "", text: a.text ?? "", alt: (a.fassung ?? 0) < b.fassung, unterwegs: true, fremd: false };
  return { stand: b.mein?.stand ?? "", text: b.mein?.text ?? "", alt: !!b.mein?.alt, unterwegs: false, fremd: !!b.mein?.fremd };
}
/** Wie viele Blätter noch auf ihn warten. */
export const wartende = (blaetter: Blattsicht[], abgaben: Eigenabgabe[]) => blaetter.filter((b) => wartet(b, abgaben)).length;
/** Ob dieses Blatt noch auf ihn wartet. */
export function wartet(b: Blattsicht, abgaben: Eigenabgabe[]): boolean {
  if (b.aufgedeckt || !b.mein) return false;
  const m = eigenerStand(b, abgaben);
  return !m.stand && !m.fremd;
}

/** Der Buchstabe, wo ein Porträt fehlt: vom letzten Wort, denn „Republik“ oder „Bund“ stehen davor. */
export const anfang = (name: string) => (name.trim().split(/\s+/).at(-1)!.charAt(0) || "?").toLocaleUpperCase("de");
