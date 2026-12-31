// Aktionen im Kampf sortieren (0.6.22): Kampf, Magie, Anderes. Sortiert wird nur,
// was man sieht. Keine Aktion fehlt, und keine steht doppelt.
import type { Kampfaktion } from "./kern";

export type Aktionsgruppe = "kampf" | "magie" | "anderes";
export type Aktionsansicht = "alles" | "reiter" | "absaetze";
export const GRUPPEN: { wert: Aktionsgruppe; anzeige: string }[] = [
  { wert: "kampf", anzeige: "Kampf" },
  { wert: "magie", anzeige: "Magie" },
  { wert: "anderes", anzeige: "Anderes" },
];
export const ANSICHTEN: { wert: Aktionsansicht; anzeige: string }[] = [
  { wert: "alles", anzeige: "Alles zusammen" },
  { wert: "reiter", anzeige: "Reiter" },
  { wert: "absaetze", anzeige: "Mit Absätzen" },
];

/** Was jemand festgelegt hat, gilt. Sonst ist alles mit einer Attacke Kampf, jeder Zauber Magie. */
export function gruppeVon(a: Pick<Kampfaktion, "art" | "angriff" | "gruppe">): Aktionsgruppe {
  if (GRUPPEN.some((g) => g.wert === a.gruppe)) return a.gruppe as Aktionsgruppe;
  if (a.art === "zauber") return "magie";
  return ["waffe", "technik", "kampfkunst", "waffenlos"].includes(a.art) || a.angriff !== null ? "kampf" : "anderes";
}
/** Die Gruppen, in denen etwas steht, in fester Folge. */
export const gruppiere = (aktionen: Kampfaktion[]) => GRUPPEN.map((g) => ({ ...g, aktionen: aktionen.filter((a) => gruppeVon(a) === g.wert) })).filter((g) => g.aktionen.length);
/** Der gemerkte Reiter, oder der erste, wenn es ihn gerade nicht gibt. */
export const offenerReiter = <T extends { wert: string }>(gruppen: T[], gemerkt: string | undefined): T | undefined => gruppen.find((g) => g.wert === gemerkt) ?? gruppen[0];
