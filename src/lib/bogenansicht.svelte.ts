// Wie der Bogen auf diesem PC aussieht (0.6.3). Der Stil steht am Bogen
// selbst, Ansicht und Größe gelten für alle Bögen an diesem Bildschirm.
/** `frueher`: eine lange Seite, angeordnet wie die alten Bögen (0.6.6). */
export type Ansicht = "reiter" | "alles" | "frueher";
export type Groesse = "klein" | "mittel" | "gross";
const SPEICHER = "kaiserreich.bogenansicht";
const ANSICHTEN: Ansicht[] = ["reiter", "alles", "frueher"];
/** `zu`: der Ordner „Charaktere“ in der Leiste. `versteckt`: Charaktere, die dort fehlen sollen (0.6.4). */
type Stand = { ansicht: Ansicht; groesse: Groesse; zu: boolean; versteckt: string[] };
const GROESSEN: Groesse[] = ["klein", "mittel", "gross"];

function lies(): Stand {
  let v: Partial<Stand> = {};
  try {
    v = JSON.parse(localStorage.getItem(SPEICHER) ?? "{}") ?? {};
  } catch {
    // Dann gilt, was ab Werk gilt.
  }
  return { ansicht: ANSICHTEN.includes(v.ansicht!) ? v.ansicht! : "reiter", groesse: GROESSEN.includes(v.groesse!) ? v.groesse! : "klein", zu: v.zu === true, versteckt: Array.isArray(v.versteckt) ? v.versteckt.filter((x) => typeof x === "string") : [] };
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
