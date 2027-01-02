// Das Tagebuch eines Charakters (0.6.28): Bände, Seiten, Suche. Jeder Eintrag
// bleibt gewöhnlicher Text; Handschrift und Seiten sind nur die Anzeige.
import type { Bogen, Bucheintrag, Tagebuchabend, Tagebuchstand, Werkzeug } from "./kern";
import { feldwert, setzeFeld } from "./werkzeug";
import { ROEMISCH } from "./zeichen";

export const TAGEBUCH = "tagebuch";
export const EINTRAG = "Tagebuch";
export const BAND = "Tagebuchband";
/** Der erste Band, solange ihn niemand gestaltet hat. Fest, damit zwei PCs denselben anlegen. */
export const ERSTER = "tagebuchband1";
export const istTagebuch = (w: Werkzeug) => w.art === "buch" && w.aussehen === TAGEBUCH;
/** Die Register, damit auch eine App vor 0.6.28 alle Einträge zeigt. */
export const REGISTER = [
  { id: EINTRAG, felder: [{ id: "Datum" }, { id: "Bis" }, { id: "Text", art: "lang" }] },
  { id: BAND, felder: [{ id: "Einband" }] },
];

export const baende = (s: Tagebuchstand): Bucheintrag[] => (s.baende.length ? s.baende : [{ id: ERSTER, buch: "", register: BAND, name: "", felder: [] }]);
/** In welchem Band ein Eintrag steht. Nennt er keinen oder einen fehlenden, ist es der erste. */
export function bandVon(s: Tagebuchstand, e: Bucheintrag): string {
  const alle = baende(s);
  const b = feldwert(e, "Band");
  return alle.some((x) => x.id === b) ? b : alle[0].id;
}
export const imBand = (s: Tagebuchstand, band: string) => s.eintraege.filter((e) => bandVon(s, e) === band);
export const bandnummer = (i: number) => `Band ${ROEMISCH[i] ?? i + 1}`;
export function bandname(s: Tagebuchstand, id: string): string {
  const alle = baende(s);
  const i = Math.max(0, alle.findIndex((b) => b.id === id));
  return bandnummer(i) + (alle[i].name ? `, ${alle[i].name}` : "");
}

/** „3. bis 7. Xanuar 1237“: Was Anfang und Ende gemeinsam haben, steht nur einmal da. */
export function datumstext(e: Bucheintrag): string {
  const [von, bis] = [feldwert(e, "Datum").trim(), feldwert(e, "Bis").trim()];
  if (!bis || bis === von) return von;
  if (!von) return bis;
  const [a, b] = [von.split(/\s+/), bis.split(/\s+/)];
  while (a.length > 1 && b.length > 1 && a.at(-1) === b.at(-1)) (a.pop(), b.pop());
  return `${a.join(" ")} bis ${bis}`;
}

export const absaetze = (text: string): string[] => text.split(/\n+/).map((x) => x.trim()).filter(Boolean);

/** Zerlegt einen Text an jeder Fundstelle; `an` sagt, ob ein Stück gesucht war. */
export function stuecke(text: string, wort: string): { text: string; an: boolean }[] {
  const w = wort.trim();
  if (!w) return [{ text, an: false }];
  const r = new RegExp(`(${w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")})`, "giu");
  return text.split(r).map((t, i) => ({ text: t, an: i % 2 === 1 })).filter((t) => t.text);
}

export interface Treffer {
  eintrag: Bucheintrag;
  auszug: string;
}
/** Sucht in allen Bänden. `tage` ist die gesuchte Zeit, getroffen wird jeder Eintrag, der sie berührt. */
export function suche(s: Tagebuchstand, wort: string, tage: [number, number] | null): Treffer[] {
  const w = wort.trim().toLocaleLowerCase("de");
  if (!w && !tage) return [];
  return s.eintraege.flatMap((e) => {
    const t = s.tage[e.id];
    if (tage && !(t && t[0] <= tage[1] && tage[0] <= t[1])) return [];
    const text = feldwert(e, "Text").replace(/\s+/g, " ");
    const i = text.toLocaleLowerCase("de").indexOf(w.replace(/\s+/g, " "));
    if (w && i < 0 && !(e.name ?? "").toLocaleLowerCase("de").includes(w)) return [];
    const ab = Math.max(0, i - 60);
    const bis = Math.max(i, 0) + w.length + 90;
    return [{ eintrag: e, auszug: `${ab ? "… " : ""}${text.slice(ab, bis)}${bis < text.length ? " …" : ""}` }];
  });
}

/** Je Eintrag, wo er beginnt. Vorn stehen das Titelblatt und das Inhaltsverzeichnis. */
export interface Lage {
  id: string;
  ab: number;
  seiten: number;
}
export const JE_INHALT = 7;
export interface Seite {
  art: "titel" | "inhalt" | "text" | "leer";
  /** Bei Text der Eintrag, und die wievielte seiner Seiten. Beim Inhalt die wievielte Inhaltsseite. */
  id?: string;
  nr: number;
}
/** Ordnet die Seiten eines Bandes an. `zahl` sagt, wie viele Seiten ein Eintrag braucht. */
export function ordne(ids: readonly string[], zahl: (id: string) => number, doppelt: boolean): { seiten: Seite[]; lage: Lage[] } {
  const inhalt = Math.max(1, Math.ceil(ids.length / JE_INHALT));
  const seiten: Seite[] = [{ art: "titel", nr: 0 }, ...Array.from({ length: inhalt }, (_, nr) => ({ art: "inhalt" as const, nr }))];
  const lage = ids.map((id) => {
    const l = { id, ab: seiten.length, seiten: Math.max(1, zahl(id)) };
    for (let nr = 0; nr < l.seiten; nr++) seiten.push({ art: "text", id, nr });
    return l;
  });
  if (doppelt && seiten.length % 2) seiten.push({ art: "leer", nr: 0 });
  return { seiten, lage };
}

/** Füllt einen Eintrag aus einer Sitzung. Was schon dasteht, bleibt davor stehen. */
export function ausSitzung(e: Bucheintrag, a: Tagebuchabend): Bucheintrag {
  let neu: Bucheintrag = { ...e, name: e.name?.trim() ? e.name : a.titel || `Sitzung ${a.nummer}` };
  if (!feldwert(e, "Datum").trim()) neu = setzeFeld(setzeFeld(neu, "Datum", a.welt_von), "Bis", a.welt_bis === a.welt_von ? "" : a.welt_bis);
  const text = [feldwert(e, "Text").trim(), a.text.trim()].filter(Boolean).join("\n\n");
  return setzeFeld(setzeFeld(neu, "Sitzung", a.id), "Text", text);
}

// ---------- Was sich jeder PC je Person merkt ----------

export interface Tagebuchwahl {
  oeffnen: "neueste" | "erste";
  druckschrift: boolean;
}
const ABLAGE = "kaiserreich.tagebuch";
export function liesWahl(wer: string): Tagebuchwahl {
  const ab: Tagebuchwahl = { oeffnen: "neueste", druckschrift: false };
  try {
    const d = JSON.parse(localStorage.getItem(`${ABLAGE}.${wer}`) ?? "{}");
    return { oeffnen: d.oeffnen === "erste" ? "erste" : "neueste", druckschrift: d.druckschrift === true };
  } catch {
    return ab;
  }
}
export function merkeWahl(wer: string, w: Tagebuchwahl) {
  try {
    localStorage.setItem(`${ABLAGE}.${wer}`, JSON.stringify(w));
  } catch {
    // Dann gilt die Wahl, bis das Fenster zugeht.
  }
}

/** Ob ein Vermerk über zwei Fassungen ins Tagebuch gehört. Entschieden wird er dort, nicht am Bogen. */
export function istTagebuchstelle(b: Pick<Bogen, "bucheintraege">, ort: string): boolean {
  if (!ort.startsWith("bucheintraege/=")) return false;
  const id = ort.slice("bucheintraege/=".length).split("/")[0];
  return (b.bucheintraege ?? []).some((e) => e.id === id && (e.register === EINTRAG || e.register === BAND));
}
