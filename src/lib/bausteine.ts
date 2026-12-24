// Die Bausteine der Lese-Ecke und der Startseite des Wikis (0.5.7): welche es
// gibt, wie sie heißen und wie man sie anordnet. Gespeichert wird die
// Anordnung in der Lese-Ecke; fehlt sie, gilt die übliche.
import type { Baustein, LeseEcke } from "./kern";
import { schritt } from "./leseordner";

export type Ort = "leseecke" | "start";
export type Bausteinart = "favoriten" | "ordner" | "ordnerinhalt" | "notizen" | "spitznamen" | "zuletzt" | "oft" | "neu" | "text";
export const HOECHSTENS = 12;
export const ANZAHLEN = [5, 10, 25, 0];

type Zeichenname = "stern" | "buch" | "ordner" | "stift" | "person" | "auge" | "balken" | "sprechblase" | "tafel";
export const ARTEN: Record<Bausteinart, { name: string; zeichen: Zeichenname; hilfe: string; kacheln?: true; anzahl?: true; mehrfach?: true }> = {
  favoriten: { name: "Favoriten", zeichen: "stern", hilfe: "Alles, was du dir gemerkt hast", kacheln: true, anzahl: true },
  ordner: { name: "Ordner", zeichen: "buch", hilfe: "Alle eigenen Ordner" },
  ordnerinhalt: { name: "Ein bestimmter Ordner", zeichen: "ordner", hilfe: "Zeigt nur diesen einen Ordner", kacheln: true, anzahl: true, mehrfach: true },
  notizen: { name: "Notizen", zeichen: "stift", hilfe: "Eigene Notizen mit Suche", anzahl: true },
  spitznamen: { name: "Spitznamen", zeichen: "person", hilfe: "Eigene Namen für Artikel", anzahl: true },
  zuletzt: { name: "Zuletzt gelesen", zeichen: "auge", hilfe: "Was du an diesem PC zuletzt gelesen hast", kacheln: true, anzahl: true },
  oft: { name: "Oft besucht", zeichen: "balken", hilfe: "Die Artikel, die du am häufigsten liest", kacheln: true, anzahl: true },
  neu: { name: "Neu für dich", zeichen: "sprechblase", hilfe: "Was seit dem letzten Mal neu ist oder geändert wurde" },
  text: { name: "Freier Text", zeichen: "tafel", hilfe: "Ein eigener Text, etwa Pläne für den nächsten Abend", mehrfach: true },
};
export const bekannt = (art: string): art is Bausteinart => Object.hasOwn(ARTEN, art);

const UEBLICH: Record<Ort, Bausteinart[]> = { leseecke: ["favoriten", "ordner", "notizen", "spitznamen"], start: [] };
const FELD = { leseecke: "baustein", start: "startbaustein" } as const;

/** Die eigene Anordnung oder, solange es keine gibt, die übliche. */
export const anordnung = (e: LeseEcke | undefined, ort: Ort): Baustein[] => e?.[FELD[ort]] ?? UEBLICH[ort].map((art) => ({ id: art, art }));
export const istEigene = (e: LeseEcke | undefined, ort: Ort) => !!e?.[FELD[ort]];

export const mitAnordnung = (e: LeseEcke, ort: Ort, aendern: (b: Baustein[]) => Baustein[]): LeseEcke => ({ ...e, [FELD[ort]]: aendern(anordnung(e, ort)) });

/** Ändert nur die Anordnung; Notizen, Ordner und Favoriten bleiben. */
export function aufStandard(e: LeseEcke, ort: Ort): LeseEcke {
  const neu = { ...e };
  delete neu[FELD[ort]];
  return neu;
}

export const setzeBaustein = (id: string, aenderung: Partial<Baustein>) => (b: Baustein[]) => b.map((x) => (x.id === id ? { ...x, ...aenderung } : x));
export const ohneBaustein = (id: string) => (b: Baustein[]) => b.filter((x) => x.id !== id);

/** Setzt einen Baustein vor einen anderen, ohne `vor` ans Ende. */
export const reiheBaustein = (id: string, vor: string | null) => (b: Baustein[]) => {
  const x = b.find((y) => y.id === id);
  if (!x || id === vor) return b;
  const ohne = b.filter((y) => y !== x);
  const i = vor === null ? -1 : ohne.findIndex((y) => y.id === vor);
  return i < 0 ? [...ohne, x] : [...ohne.slice(0, i), x, ...ohne.slice(i)];
};

/** Auf einen anderen gezogen: davor, oder dahinter, wenn er weiter vorn lag. */
export function ziehe(id: string, auf: string) {
  return (b: Baustein[]) => {
    const ids = b.map((x) => x.id);
    if (!ids.includes(id) || id === auf) return b;
    return reiheBaustein(id, ids.indexOf(id) < ids.indexOf(auf) ? (schritt(ids, auf, 1) === undefined ? null : ids[ids.indexOf(auf) + 1]) : auf)(b);
  };
}

export const neuerBaustein = (art: Bausteinart, ordner = ""): Baustein => ({ id: "", art, ...(ordner ? { ordner } : {}) });

/** Was sich noch hinzufügen lässt. „Neu für dich“ gibt es nur für Spieler. */
export function fehlende(b: Baustein[], spieler: boolean): Bausteinart[] {
  if (b.length >= HOECHSTENS) return [];
  return (Object.keys(ARTEN) as Bausteinart[]).filter((a) => (a !== "neu" || spieler) && (ARTEN[a].mehrfach || !b.some((x) => x.art === a)));
}

export const begrenzt = <T>(liste: T[], b: Baustein): T[] => (b.anzahl ? liste.slice(0, b.anzahl) : liste);

// ---------- Aussehen eigener Ordner ----------

export const ORDNERSYMBOLE = ["ordner", "stern", "buch", "haus", "person", "schloss", "karte", "tor", "kalender", "tafel", "baum", "wuerfel", "truhe", "bild", "auge", "mond"] as const;
export type Ordnersymbol = (typeof ORDNERSYMBOLE)[number];
export const ordnersymbol = (s: string | undefined): Ordnersymbol => ORDNERSYMBOLE.find((x) => x === s) ?? "ordner";
/** Farbton je Name; Helligkeit und Sättigung passen sich dem hellen und dunklen Design an. */
export const ORDNERFARBEN: Record<string, { name: string; ton: number }> = {
  rot: { name: "Rot", ton: 25 },
  orange: { name: "Orange", ton: 55 },
  gelb: { name: "Gelb", ton: 90 },
  gruen: { name: "Grün", ton: 145 },
  tuerkis: { name: "Türkis", ton: 195 },
  blau: { name: "Blau", ton: 255 },
  violett: { name: "Violett", ton: 300 },
  rosa: { name: "Rosa", ton: 350 },
};
/** Eine unbekannte Farbe aus einer neueren Version zeigt die gewöhnliche. */
export const ordnerfarbe = (f: string | undefined) => (f && Object.hasOwn(ORDNERFARBEN, f) ? `oklch(62% 0.15 ${ORDNERFARBEN[f].ton})` : undefined);
