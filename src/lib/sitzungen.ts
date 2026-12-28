// Sitzungen, Ereignisse, Quests und der Verlauf der Fraktionen (0.6.9).
// Reine Rechnung: Jede Funktion liefert Neues und lässt das Alte, wie es ist.
import { neueZeile } from "./bogen";
import { aendere, lege, nameAus, zeilen, ZIELSTAENDE, zahlwort } from "./kampagne";
import type { Ereignis, Kampagne, Quest, Spielabend } from "./kern";

export const SITZUNGSSTAENDE = [
  { wert: "geplant", anzeige: "Geplant" },
  { wert: "laeuft", anzeige: "Läuft" },
  { wert: "beendet", anzeige: "Beendet" },
];
export const QUESTSTAENDE = [
  { wert: "offen", anzeige: "Offen" },
  { wert: "laeuft", anzeige: "Läuft" },
  { wert: "erledigt", anzeige: "Erledigt" },
  { wert: "gescheitert", anzeige: "Gescheitert" },
];
export const QUESTARTEN = [
  { wert: "haupt", anzeige: "Hauptquest" },
  { wert: "neben", anzeige: "Nebenquest" },
];
export const DREISSIG_TAGE = 30 * 24 * 60 * 60 * 1000;

export const sitzungen = (k: Kampagne): Spielabend[] => [...zeilen(k, "sitzungen")].sort((a, b) => (b.nummer ?? 0) - (a.nummer ?? 0));
export const laufende = (k: Kampagne): Spielabend | null => sitzungen(k).find((s) => s.stand === "laeuft") ?? null;
export const sitzungsname = (s: Pick<Spielabend, "nummer" | "titel"> | null | undefined) => (s ? `Sitzung ${s.nummer ?? "?"}${s.titel ? `: ${s.titel}` : ""}` : "Zwischen den Sitzungen");

const heute = (d = new Date()) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
export const tag = (datum: string | undefined) => (datum && /^\d{4}-\d\d-\d\d$/.test(datum) ? `${datum.slice(8)}.${datum.slice(5, 7)}.${datum.slice(0, 4)}` : (datum ?? ""));

/** Die nächste Sitzung: eine Nummer weiter, dieselbe Runde, im selben Kapitel. */
export function neueSitzung(k: Kampagne): Spielabend {
  const letzte = sitzungen(k)[0];
  return {
    id: neueZeile(),
    nummer: (letzte?.nummer ?? 0) + 1,
    titel: "",
    datum: heute(),
    welt_von: letzte?.welt_bis || letzte?.welt_von || "",
    kapitel: letzte?.kapitel ?? "",
    stand: "geplant",
    charaktere: zeilen(k, "plaetze").flatMap((p) => (p.bogen ? [{ id: p.bogen }] : [])),
  };
}
/** Es läuft immer nur eine. */
export const beginne = (k: Kampagne, id: string): Kampagne => ({
  ...k,
  sitzungen: zeilen(k, "sitzungen").map((s) => (s.id === id ? { ...s, stand: "laeuft" } : s.stand === "laeuft" ? { ...s, stand: "beendet" } : s)),
});
/** Ereignisse bleiben. Sie gehören danach zu keiner Sitzung mehr. */
export const loescheSitzung = (k: Kampagne, id: string): Kampagne => ({
  ...k,
  sitzungen: zeilen(k, "sitzungen").filter((s) => s.id !== id),
  ereignisse: zeilen(k, "ereignisse").map((e) => (e.sitzung === id ? { ...e, sitzung: "" } : e)),
});

/** Ein Ereignis zur laufenden Sitzung. Das Weltdatum gilt weiter, bis es jemand ändert. */
export function neuesEreignis(k: Kampagne, text: string, am = Date.now(), sitzung = laufende(k)?.id ?? ""): Ereignis {
  const s = zeilen(k, "sitzungen").find((x) => x.id === sitzung);
  const letztes = zeilen(k, "ereignisse").filter((e) => e.sitzung === sitzung && sitzung && e.welt).at(-1);
  return { id: neueZeile(), am, text: text.trim(), sitzung, welt: letztes?.welt ?? s?.welt_von ?? "" };
}
export type Ereignisfilter = { sitzung: string; kapitel: string; art: "offen" | "wiki" | "geloescht" };
/** `sitzung` und `kapitel` leer heißt alle, `-` heißt ohne. Das Neueste steht oben. */
export function gefiltert(k: Kampagne, f: Ereignisfilter): Ereignis[] {
  const kapitel = new Map(zeilen(k, "sitzungen").map((s) => [s.id, s.kapitel ?? ""]));
  const passt = (soll: string, ist: string) => !soll || (soll === "-" ? !ist : soll === ist);
  return zeilen(k, "ereignisse")
    .filter((e) => (f.art === "geloescht" ? !!e.weg : !e.weg && (f.art === "wiki" ? !!e.wohin : !e.wohin)))
    .filter((e) => passt(f.sitzung, e.sitzung ?? "") && passt(f.kapitel, kapitel.get(e.sitzung ?? "") ?? ""))
    .sort((a, b) => (b.am ?? 0) - (a.am ?? 0));
}
export const setzeEreignis = (k: Kampagne, id: string, neu: Partial<Ereignis>): Kampagne => aendere(k, "ereignisse", id, neu);
export const legeEreignis = (k: Kampagne, e: Ereignis): Kampagne => lege(k, "ereignisse", e);
/** Was beim Einfügen ins Wiki dasteht. */
export const alsAbsatz = (e: Ereignis) => (e.welt ? `**${e.welt}:** ${e.text ?? ""}` : (e.text ?? ""));

export const neueQuest = (): Quest => ({ id: neueZeile(), titel: "Neue Quest", art: "haupt", stand: "offen" });
export const setzeQuest = (k: Kampagne, id: string, tu: (q: Quest) => Quest): Kampagne => ({ ...k, quests: zeilen(k, "quests").map((q) => (q.id === id ? tu(q) : q)) });
/** Laufende zuerst, dann offene, zuletzt die abgeschlossenen. In jeder Gruppe bleibt die eigene Reihenfolge. */
const RANG = ["laeuft", "offen", "erledigt", "gescheitert"];
export const nachStand = <Q extends { stand?: string }>(quests: Q[]): Q[] => [...quests].sort((a, b) => RANG.indexOf(a.stand || "offen") - RANG.indexOf(b.stand || "offen"));

export interface Verlaufszeile {
  id: string;
  am: number;
  text: string;
}
export interface Verlaufsgruppe {
  sitzung: string;
  titel: string;
  zeilen: Verlaufszeile[];
}
/** Was sich an einer Fraktion von Sitzung zu Sitzung änderte, das Neueste zuerst. */
export function fraktionsverlauf(k: Kampagne, id: string): Verlaufsgruppe[] {
  const f = zeilen(k, "fraktionen").find((x) => x.id === id);
  if (!f) return [];
  const name = (x: string) => zeilen(k, "fraktionen").find((y) => y.id === x)?.name || "Ohne Namen";
  const alle: (Verlaufszeile & { sitzung: string })[] = [];
  for (const s of f.sympathien ?? [])
    (s.spruenge ?? []).forEach((v, i, liste) => {
      const danach = liste[i + 1]?.wert ?? (i + 1 < liste.length ? 0 : (s.wert ?? 0));
      const grund = i + 1 < liste.length ? liste[i + 1].grund : s.grund;
      alle.push({ id: v.id, am: v.am ?? 0, sitzung: v.sitzung ?? "", text: `Sympathie zu ${name(s.id)}: ${zahlwort(v.wert ?? 0)} auf ${zahlwort(danach)}${grund ? `, ${grund}` : ""}` });
    });
  for (const z of f.ziele ?? [])
    (z.spruenge ?? []).forEach((v, i, liste) => {
      const danach = nameAus(ZIELSTAENDE, liste[i + 1]?.stand ?? z.stand);
      alle.push({ id: v.id, am: v.am ?? 0, sitzung: v.sitzung ?? "", text: `Ziel „${z.text || "Ohne Text"}“: ${nameAus(ZIELSTAENDE, v.stand)} auf ${danach}` });
    });
  const gruppen: Verlaufsgruppe[] = [];
  for (const { sitzung, ...zeile } of alle.sort((a, b) => b.am - a.am)) {
    let g = gruppen.find((x) => x.sitzung === sitzung);
    if (!g) gruppen.push((g = { sitzung, titel: sitzungsname(zeilen(k, "sitzungen").find((s) => s.id === sitzung)), zeilen: [] }));
    g.zeilen.push(zeile);
  }
  return gruppen;
}

export const groesse = (n: number | undefined) => ((n ?? 0) >= 1_000_000 ? `${((n ?? 0) / 1_000_000).toLocaleString("de-DE", { maximumFractionDigits: 1 })} MB` : `${Math.max(1, Math.round((n ?? 0) / 1000)).toLocaleString("de-DE")} KB`);
/** Nach Ordnern, die ohne Ordner zuerst. */
export function nachOrdnern<A extends { ordner?: string }>(dateien: A[]): { ordner: string; dateien: A[] }[] {
  const namen = [...new Set(dateien.map((d) => d.ordner ?? ""))].sort((a, b) => a.localeCompare(b, "de"));
  return namen.map((ordner) => ({ ordner, dateien: dateien.filter((d) => (d.ordner ?? "") === ordner) }));
}
