// Die Bausteine des Charakterbogens (0.6.7): was wo steht, was ausgeblendet
// ist und welche Kacheln es gibt. Alles hier ändert nur die Anordnung oder
// legt eine Kachel an, nie einen Wert. Die Anordnung steht am Bogen, deshalb
// sieht er auf jedem PC gleich aus.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenbaustein, Bogenseite } from "./kern";
import { KACHELSEITEN, reihe } from "./mappen";
import { istWerkzeug } from "./werkzeugkacheln";

export const ORTE = [
  { wert: "links", anzeige: "Links" },
  { wert: "reiter", anzeige: "In den Reitern" },
  { wert: "mitte", anzeige: "Unter den Reitern" },
  { wert: "rechts", anzeige: "Rechts" },
] as const;
export const KOPF = { wert: "kopf", anzeige: "Ganz oben" } as const;
export type Ort = (typeof ORTE)[number]["wert"] | "kopf";

/** Was jeder Bogen hat, an seinem gewohnten Platz. */
export const FESTE: { id: string; titel: string; ort: Ort; leitung?: boolean }[] = [
  { id: "vorrat", titel: "Schildpunkte, Leben und Mana", ort: "kopf" },
  { id: "grundwerte", titel: "Grundwerte", ort: "links" },
  { id: "kampfwerte", titel: "Kampfwerte", ort: "links" },
  { id: "zusatz", titel: "Zusatzwerte", ort: "links" },
  { id: "schutz", titel: "Schutz und Schwächen", ort: "links" },
  { id: "proben", titel: "Proben", ort: "reiter" },
  { id: "kampf", titel: "Kampf", ort: "reiter" },
  { id: "zauber", titel: "Zauber und eigene Kampfkünste", ort: "reiter" },
  { id: "inventar", titel: "Inventar", ort: "reiter" },
  { id: "ordner", titel: "Ordner und Notizen", ort: "reiter" },
  { id: "eigenschaften", titel: "Eigenschaften und Skills", ort: "reiter" },
  { id: "besonderheiten", titel: "Besonderheiten", ort: "reiter" },
  { id: "lebenslauf", titel: "Lebenslauf", ort: "reiter" },
  { id: "verlauf", titel: "Verlauf", ort: "reiter", leitung: true },
];
/** Kacheln, die zeigen, was ohnehin am Bogen steht. */
export const SICHTEN = [
  { id: "begleiter", titel: "Begleiter", satz: "Tiere, Naturgeister und andere, die mitziehen" },
  { id: "verbrauch", titel: "Verbrauchsgüter", satz: "Tränke und anderes aus dem Inventar, das weniger wird" },
  { id: "waffen", titel: "Waffen", satz: "deine Waffen mit Attacke, Schaden und Kampftechniken" },
  { id: "ausruestung", titel: "Ausrüstung", satz: "Rüstung, Schilde und Gegenstände zum An- und Ablegen" },
] as const;
/** Kacheln mit eigenem Inhalt. Er liegt als Seite am Bogen. */
export const EIGENE = [
  { art: "effekte", titel: "Dauerhafte Effekte", satz: "Segen, Flüche und Verletzungen zum An- und Ausschalten" },
  { art: "zaehler", titel: "Zähler", satz: "alles, was man mitzählt, mit oder ohne Höchstwert" },
  { art: "pfad", titel: "Pfad", satz: "Stufen mit Anforderungen und dem, was sie bringen" },
  { art: "form", titel: "Zweite Form", satz: "Werte und Fähigkeiten, die nur nach einer Verwandlung gelten" },
  { art: "liste", titel: "Freie Liste", satz: "eine Tabelle mit eigenen Spalten, etwa Sprachen oder Rezepte" },
] as const;

const SEITE = "seite:";
export const seitenbaustein = (id: string) => SEITE + id;
export const seiteVon = (b: Bogen, id: string): Bogenseite | undefined => (id.startsWith(SEITE) ? b.seiten?.find((s) => s.id === id.slice(SEITE.length)) : undefined);
const istFest = (id: string) => FESTE.some((f) => f.id === id);
const istSicht = (id: string) => SICHTEN.some((s) => s.id === id);
const istKachelseite = (s: Bogenseite | undefined) => !!s && KACHELSEITEN.includes(s.art ?? "");

export interface Platz {
  id: string;
  ort: Ort;
  aus: boolean;
  hochkant: boolean;
}
const ORTSNAMEN: string[] = ["kopf", ...ORTE.map((o) => o.wert)];

/** Jeder Baustein dieses Bogens an seinem Platz, in der Folge, in der sie stehen. */
export function plaetze(b: Bogen, leitung = true): Platz[] {
  const zeilen = b.bausteine ?? [];
  const da = (id: string) => istFest(id) || istSicht(id) || istWerkzeug(id) || !!seiteVon(b, id);
  const aus: Platz[] = zeilen
    .filter((z) => da(z.id))
    .map((z) => {
      const fest = FESTE.find((f) => f.id === z.id);
      // Nur der Vorratsblock passt nach ganz oben.
      const gut = ORTSNAMEN.includes(z.ort ?? "") && (z.ort !== "kopf" || z.id === "vorrat");
      return { id: z.id, ort: gut ? (z.ort as Ort) : (fest?.ort ?? "mitte"), aus: !!z.aus, hochkant: !!z.hochkant };
    });
  const nach = (p: Platz, vorgaenger: string[]) => {
    const i = Math.max(-1, ...vorgaenger.map((v) => aus.findIndex((x) => x.id === v)));
    if (vorgaenger.length && i < 0) aus.unshift(p);
    else aus.splice(i < 0 ? aus.length : i + 1, 0, p);
  };
  // Was noch nie verschoben wurde, steht hinter dem, was gewohnt davor steht.
  FESTE.forEach((f, i) => {
    if (!aus.some((x) => x.id === f.id)) nach({ id: f.id, ort: f.ort, aus: false, hochkant: false }, i ? [FESTE[i - 1].id] : []);
  });
  for (const s of b.seiten ?? []) if (istKachelseite(s) && !aus.some((x) => x.id === seitenbaustein(s.id))) aus.push({ id: seitenbaustein(s.id), ort: "mitte", aus: false, hochkant: false });
  if (b.begleiter?.length && !aus.some((x) => x.id === "begleiter")) aus.push({ id: "begleiter", ort: "mitte", aus: false, hochkant: false });
  return aus.filter((p) => leitung || !FESTE.find((f) => f.id === p.id)?.leitung);
}
export const eigeneAnordnung = (b: Bogen) => b.anordnung === "eigen";
/** Was in der gewohnten Aufteilung unter „Kacheln“ steht. */
export const kacheln = (b: Bogen): Platz[] => plaetze(b).filter((p) => !istFest(p.id) && !p.aus);

/** Schreibt alle Plätze an den Bogen. Fremde Zeilen, etwa von einer neueren App, bleiben. */
function schreibe(b: Bogen, alle: Platz[]): Bogen {
  const alt = new Map((b.bausteine ?? []).map((z) => [z.id, z]));
  const neu: Bogenbaustein[] = alle.map((p) => ({ ...alt.get(p.id), id: p.id, ort: p.ort, aus: p.aus, hochkant: p.hochkant }));
  return { ...b, anordnung: "eigen", bausteine: [...neu, ...(b.bausteine ?? []).filter((z) => !alle.some((p) => p.id === z.id))] };
}
/** Stellt einen Baustein an einen Ort, vor einen anderen oder ans Ende. */
export function stelle(b: Bogen, id: string, ort: Ort, vor: string | null = null): Bogen {
  const alle = plaetze(b).map((p) => (p.id === id ? { ...p, ort, aus: false } : p));
  return schreibe(b, reihe(alle, id, vor));
}
/** Stellt die genannten Bausteine in dieser Folge auf (0.6.11). Was nicht genannt ist, bleibt und steht dahinter. */
export function ordne(b: Bogen, liste: Bogenbaustein[]): Bogen {
  const vorher = plaetze(b);
  const neu = liste.filter((z) => !z.id.startsWith("vorrat:") && vorher.some((p) => p.id === z.id));
  const mit = schreibe(b, [...neu.map((z) => ({ id: z.id, ort: (z.ort ?? "mitte") as Ort, aus: !!z.aus, hochkant: !!z.hochkant })), ...vorher.filter((p) => !neu.some((z) => z.id === p.id))]);
  const zaehler = liste.filter((z) => z.id.startsWith("vorrat:")).map((z) => ({ id: z.id, aus: !!z.aus }));
  return { ...mit, bausteine: [...mit.bausteine!.filter((z) => !zaehler.some((v) => v.id === z.id)), ...zaehler] };
}
export const setzePlatz = (b: Bogen, id: string, neu: Partial<Platz>): Bogen => schreibe(b, plaetze(b).map((p) => (p.id === id ? { ...p, ...neu } : p)));

/** Alles wieder am gewohnten Platz. Kacheln und ihr Inhalt bleiben, die Anordnung ist weg. */
export function setzeZurueck(b: Bogen): Bogen {
  const bleibt = (b.bausteine ?? []).filter((z) => !istFest(z.id) && !z.id.startsWith("vorrat:"));
  return { ...b, anordnung: "", bausteine: bleibt.map((z) => ({ ...z, ort: "mitte", aus: false, hochkant: false })) };
}
/** Zeigt eine Kachel, ohne die gewohnte Aufteilung zu verlassen. */
export function zeigeKachel(b: Bogen, id: string, ort: Ort = "mitte"): Bogen {
  const rest = (b.bausteine ?? []).filter((z) => z.id !== id);
  return { ...b, bausteine: [...rest, { id, ort }] };
}
/** Nimmt eine Kachel weg. Eine mit eigenem Inhalt ist danach gelöscht, was nur zeigt, bleibt am Bogen. */
export function nimmKachel(b: Bogen, id: string): Bogen {
  const seite = seiteVon(b, id);
  const ohne = (b.bausteine ?? []).filter((z) => z.id !== id);
  // Begleiter zeigt die App von selbst, sobald es einen gibt.
  const bausteine = id === "begleiter" && b.begleiter?.length ? [...ohne, { id, ort: "mitte", aus: true }] : ohne;
  return { ...b, bausteine, ...(istKachelseite(seite) ? { seiten: b.seiten!.filter((s) => s !== seite) } : {}) };
}
export function neueKachel(b: Bogen, art: string, titel: string, id = neueZeile()): Bogen {
  const s: Bogenseite = { id, art, titel, ...(art === "liste" ? { spalten: ["Name", "Notiz"], zeilen: [] } : {}) };
  return zeigeKachel({ ...b, seiten: [...(b.seiten ?? []), s] }, seitenbaustein(id));
}

// ---------- Der Vorratsblock ----------

const VORRAT = "vorrat:";
/** Schildpunkte, Leben, Mana und was es sonst gibt, in ihrer Folge. */
export function vorraete(b: Bogen, ids: string[]): { id: string; aus: boolean }[] {
  const zeilen = eigeneAnordnung(b) ? (b.bausteine ?? []).filter((z) => z.id.startsWith(VORRAT)) : [];
  const da = zeilen.map((z) => ({ id: z.id.slice(VORRAT.length), aus: !!z.aus })).filter((z) => ids.includes(z.id));
  return [...da, ...ids.filter((i) => !da.some((z) => z.id === i)).map((id) => ({ id, aus: false }))];
}
export function setzeVorraete(b: Bogen, neu: { id: string; aus: boolean }[]): Bogen {
  const mit = schreibe(b, plaetze(b));
  return { ...mit, bausteine: [...mit.bausteine!.filter((z) => !(z.id.startsWith(VORRAT) && neu.some((n) => VORRAT + n.id === z.id))), ...neu.map((n) => ({ id: VORRAT + n.id, aus: n.aus }))] };
}

// ---------- Fertige Anordnungen ----------

type Vorgabe = { id: string; titel: string; satz: string; orte: [string, Ort][] };
/** So sortieren die meisten ihre Bögen. Was nicht genannt ist, bleibt, wo es ist. */
export const VORGABEN: Vorgabe[] = [
  { id: "spalten", titel: "Spalten rechts", satz: "Inventar, Verbrauchsgüter und Waffen neben den Reitern", orte: [["verbrauch", "rechts"], ["waffen", "rechts"], ["inventar", "rechts"], ["ausruestung", "rechts"]] },
  { id: "darunter", titel: "Blöcke darunter", satz: "Waffen, Ausrüstung und Verbrauchsgüter unter den Reitern", orte: [["waffen", "mitte"], ["ausruestung", "mitte"], ["verbrauch", "mitte"]] },
  { id: "tagebuch", titel: "Effekte und Tagebuch", satz: "Ausrüstung und Kacheln rechts, Notizen gleich darunter", orte: [["ausruestung", "rechts"], ["ordner", "mitte"]] },
];
export function wendeVorgabeAn(b: Bogen, id: string): Bogen {
  const v = VORGABEN.find((x) => x.id === id);
  if (!v) return b;
  let aus = setzeZurueck(b);
  const vorgesehen = v.orte.map(([k]) => k);
  if (id === "tagebuch") for (const p of kacheln(aus)) if (!vorgesehen.includes(p.id)) aus = stelle(aus, p.id, "rechts");
  for (const [k, ort] of v.orte) {
    if (istSicht(k) && !aus.bausteine?.some((z) => z.id === k)) aus = zeigeKachel(aus, k);
    aus = stelle(aus, k, ort);
  }
  return aus;
}
