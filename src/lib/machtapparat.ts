// Machtapparat, Figuren und Gegner einer Kampagne (0.6.19). Jede Funktion
// liefert eine neue Fassung. Gerechnet wird im Kern, siehe `berechneLage`.
import { neueZeile } from "./bogen";
import { zeilen } from "./kampagne";
import type { Fraktion, Gegner, Gegneraktion, Gegnerstueck, Kampagne, Plan, Planschritt, Vertreter } from "./kern";

export const WISSENSSTUFEN = [
  { wert: "ahnt", anzeige: "Ahnt" },
  { wert: "weiss", anzeige: "Weiß" },
  { wert: "beweise", anzeige: "Hat Beweise" },
];
export const PLANSTAENDE = [
  { wert: "idee", anzeige: "Idee" },
  { wert: "laeuft", anzeige: "Läuft" },
  { wert: "ruht", anzeige: "Ruht" },
  { wert: "erledigt", anzeige: "Erledigt" },
  { wert: "gescheitert", anzeige: "Gescheitert" },
];
/** Die Gruppen der Fälligliste, in dieser Reihenfolge. */
export const FAELLIG = [
  { id: "heute", titel: "Heute oder überfällig" },
  { id: "bald", titel: "In den nächsten Tagen" },
  { id: "spaet", titel: "Kommt zu spät" },
  { id: "wartet", titel: "Wartet auf einen Auslöser" },
];
export const SLOTS = [
  { slot: 1, titel: "Slot 1" },
  { slot: 2, titel: "Slot 2" },
  { slot: 3, titel: "Slot 3" },
  { slot: 0, titel: "Einzigartige Aktionen" },
];

const tage = (n: number) => (n === 1 ? "1 Tag" : `${n} Tage`);
/** Wie weit ein Tag weg ist, in Worten. */
export const wannwort = (n: number) => (n === 0 ? "heute" : n === 1 ? "morgen" : n > 0 ? `in ${n} Tagen` : n === -1 ? "seit gestern" : `seit ${-n} Tagen`);
export const zuSpaet = (n: number) => `${tage(n)} zu spät`;
export const dauerwort = tage;

export const neuerPlan = (): Plan => ({ id: neueZeile(), titel: "Neuer Plan", stand: "idee" });
export const neuerSchritt = (): Planschritt => ({ id: neueZeile(), text: "", dauer: 1 });
export const neueFigur = (name = "Neue Figur"): Vertreter => ({ id: neueZeile(), name });
export const neuerGegner = (): Gegner => ({ id: neueZeile(), name: "Neuer Gegner", stuecke: [{ id: neueZeile() }] });

type Teil = "wissen" | "ressourcen" | "plaene" | "vertretung";
type Zeile<T extends Teil> = NonNullable<Fraktion[T]>[number];
/** Ändert eine Fraktion. Gibt es sie nicht mehr, bleibt alles, wie es ist. */
export const mitFraktion = (k: Kampagne, id: string, tu: (f: Fraktion) => Fraktion): Kampagne => ({ ...k, fraktionen: zeilen(k, "fraktionen").map((f) => (f.id === id ? tu(f) : f)) });
export const lege = <T extends Teil>(f: Fraktion, teil: T, z: Zeile<T>): Fraktion => ({ ...f, [teil]: [...((f[teil] ?? []) as Zeile<T>[]), z] });
export const setze = <T extends Teil>(f: Fraktion, teil: T, id: string, neu: Partial<Zeile<T>>): Fraktion => ({ ...f, [teil]: ((f[teil] ?? []) as Zeile<T>[]).map((z) => (z.id === id ? { ...z, ...neu } : z)) });
export const nimm = <T extends Teil>(f: Fraktion, teil: T, id: string): Fraktion => ({ ...f, [teil]: ((f[teil] ?? []) as Zeile<T>[]).filter((z) => z.id !== id) });
export const mitPlan = (f: Fraktion, id: string, tu: (p: Plan) => Plan): Fraktion => ({ ...f, plaene: (f.plaene ?? []).map((p) => (p.id === id ? tu(p) : p)) });
export const setzeSchritt = (p: Plan, id: string, neu: Partial<Planschritt>): Plan => ({ ...p, schritte: (p.schritte ?? []).map((s) => (s.id === id ? { ...s, ...neu } : s)) });

/** Der erste Vertreter, von dem alle etwas sehen, und nur das. Wie im Kern. */
export function ersterOffener(f: Fraktion): { name: string; bild: string } {
  for (const v of f.vertretung ?? []) {
    const offen = { name: v.name_sicht === "alle" ? (v.name ?? "") : "", bild: v.bild_sicht === "alle" ? (v.bild ?? "") : "" };
    if (offen.name || offen.bild) return offen;
  }
  return { name: "", bild: "" };
}

// ---------- Gegner ----------

/** So heißt in jeder Fraktion der eine Vertreter aus der Zeit vor 0.6.19, siehe `FRUEHERER` im Kern. */
const FRUEHERER = "vertreter";
/** Alle Figuren der Kampagne, mit denen sich ein Gegner verbinden lässt. Jede Kennung kommt nur einmal vor. */
export const alleFiguren = (k: Kampagne): { id: string; name: string; bild: string }[] =>
  [
    ...zeilen(k, "fraktionen").flatMap((f) => (f.vertretung ?? []).map((v) => ({ v, id: v.id === FRUEHERER ? `${f.id}:${FRUEHERER}` : v.id, bei: f.name || "Ohne Namen" }))),
    ...zeilen(k, "figuren").map((v) => ({ v, id: v.id, bei: "Ohne Fraktion" })),
  ].map(({ v, id, bei }) => ({ id, name: v.name || `Ohne Namen (${bei})`, bild: v.bild ?? "" }));
/** Die Figur, die dieser Gegner ist. Bis 0.6.23 stand dort bei früheren Vertretern keine Fraktion dabei. */
export const figurVon = (k: Kampagne, g: Gegner) => (g.vertreter ? alleFiguren(k).find((x) => x.id === g.vertreter || (g.vertreter === FRUEHERER && x.id.endsWith(`:${FRUEHERER}`))) : undefined);
/** Name und Bild kommen von der verbundenen Figur, solange der Gegner keine eigenen hat. */
export function gesicht(k: Kampagne, g: Gegner): { name: string; bild: string } {
  const v = figurVon(k, g);
  return { name: g.name || v?.name || "Ohne Namen", bild: g.bild || v?.bild || "" };
}
export const aktionen = (g: Gegner, slot: number): Gegneraktion[] => (g.aktionen ?? []).filter((a) => (a.slot ?? 0) === slot);
export const jetztLeben = (g: Gegner, s: Gegnerstueck) => s.leben ?? g.leben ?? 0;
export const stueckname = (g: Gegner, s: Gegnerstueck, name: string) => s.name || ((g.stuecke?.length ?? 0) > 1 ? `${name} ${g.stuecke!.findIndex((x) => x.id === s.id) + 1}` : name);
const mitStueck = (g: Gegner, id: string, tu: (s: Gegnerstueck) => Gegnerstueck): Gegner => ({ ...g, stuecke: (g.stuecke ?? []).map((s) => (s.id === id ? tu(s) : s)) });
/** Zieht Leben ab oder gibt es zurück, nie unter 0 und nie über das volle Leben. */
export const aendereLeben = (g: Gegner, id: string, um: number): Gegner =>
  mitStueck(g, id, (s) => {
    const { leben: _, ...rest } = s;
    const neu = Math.max(0, Math.min(g.leben ?? 0, jetztLeben(g, s) + um));
    return neu === (g.leben ?? 0) ? rest : { ...rest, leben: neu };
  });
export const nutze = (g: Gegner, id: string, aktion: string, an: boolean): Gegner => mitStueck(g, id, (s) => ({ ...s, genutzt: [...(s.genutzt ?? []).filter((x) => x.id !== aktion), ...(an ? [{ id: aktion }] : [])] }));
/** Volles Leben, und jede einzigartige Aktion ist wieder frei. Namen bleiben. */
export const neuerKampf = (g: Gegner): Gegner => ({ ...g, stuecke: (g.stuecke ?? []).map(({ leben: _, genutzt: __, ...s }) => s) });
/** Wer schon da ist, behält Leben und Häkchen. Weg fallen die letzten. */
export function setzeAnzahl(g: Gegner, anzahl: number): Gegner {
  const n = Math.max(1, Math.min(30, Math.round(anzahl) || 1));
  const da = (g.stuecke ?? []).slice(0, n);
  return { ...g, stuecke: [...da, ...Array.from({ length: n - da.length }, () => ({ id: neueZeile() }))] };
}
export const kopiere = (g: Gegner, name: string): Gegner => ({ ...neuerKampf(g), id: neueZeile(), name: `${name} (Kopie)` });
