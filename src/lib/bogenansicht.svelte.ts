// Wie der Bogen auf diesem PC aussieht (0.6.3). Der Stil steht am Bogen
// selbst, Ansicht und Größe gelten für alle Bögen an diesem Bildschirm.
import { ANSICHTEN as AKTIONSANSICHTEN, type Aktionsansicht } from "./aktionen";

/** `frueher`: eine lange Seite, angeordnet wie die alten Bögen (0.6.6). */
export type Ansicht = "reiter" | "alles" | "frueher";
export type Groesse = "klein" | "mittel" | "gross";
const SPEICHER = "kaiserreich.bogenansicht";
const ANSICHTEN: Ansicht[] = ["reiter", "alles", "frueher"];
/** `aktionen`: wie der Kampf sortiert ist, `aktionsreiter`: welcher Reiter je Aktionsart offen ist (0.6.22). */
/** `zu`: der Ordner „Charaktere“ in der Leiste. `versteckt`: Charaktere, die dort fehlen sollen (0.6.4), nur noch bei Spielern. `kampagnenauf`: aufgeklappte Kampagnen der Spielleitung (0.6.26). */
type Stand = { ansicht: Ansicht; groesse: Groesse; zu: boolean; versteckt: string[]; kampagnenauf: string[]; aktionen: Aktionsansicht; aktionsreiter: Record<string, string> };
const GROESSEN: Groesse[] = ["klein", "mittel", "gross"];

function lies(): Stand {
  let v: Partial<Stand> = {};
  try {
    v = JSON.parse(localStorage.getItem(SPEICHER) ?? "{}") ?? {};
  } catch {
    // Dann gilt, was ab Werk gilt.
  }
  return { ansicht: ANSICHTEN.includes(v.ansicht!) ? v.ansicht! : "reiter", groesse: GROESSEN.includes(v.groesse!) ? v.groesse! : "klein", zu: v.zu === true, versteckt: Array.isArray(v.versteckt) ? v.versteckt.filter((x) => typeof x === "string") : [],
    kampagnenauf: Array.isArray(v.kampagnenauf) ? v.kampagnenauf.filter((x) => typeof x === "string") : [],
    aktionen: AKTIONSANSICHTEN.some((a) => a.wert === v.aktionen) ? v.aktionen! : "alles",
    aktionsreiter: v.aktionsreiter && typeof v.aktionsreiter === "object" ? Object.fromEntries(Object.entries(v.aktionsreiter).filter(([, w]) => typeof w === "string")) : {} };
}
export const bogenansicht = $state(lies());
export function setzeBogenansicht(neu: Partial<typeof bogenansicht>) {
  Object.assign(bogenansicht, neu);
  try {
    localStorage.setItem(SPEICHER, JSON.stringify(bogenansicht));
  } catch {
    // Ohne Speicher gilt es bis zum Schließen.
  }
}
export const liesBogenansicht = lies;
