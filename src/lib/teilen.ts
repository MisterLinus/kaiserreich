// Ordner der Lese-Ecke mit Spielern teilen (0.6.5). Teilen gibt nie etwas
// Geheimes frei: Der Kern gibt jedem nur, was er ohnehin sieht. Hier steht,
// was der Spielleitung dazu gesagt wird.
import { ausFreigabe, type Empfaenger } from "./freigaben.svelte";
import type { Geteilt, Kurz, Sichtroh, Teilen } from "./kern";

export const istGeteilt = (t: Teilen | null | undefined): t is Teilen => !!t && (!!t.alle || !!t.spieler?.length || !!t.gruppen?.length);

const genannt = (kennungen: string[] = [], gruppen: string[] = [], s: Empfaenger) => kennungen.includes(s.kennung) || (s.gruppen ?? []).some((g) => gruppen.includes(g));

/** Die Spieler, bei denen der Ordner ankommt. */
export const bekommen = (t: Teilen | null | undefined, spieler: Empfaenger[]) => (istGeteilt(t) ? spieler.filter((s) => !s.leitung && (t.alle || genannt(t.spieler, t.gruppen, s))) : []);

const sieht = (a: Kurz, s: Empfaenger) => !a.nur_spielleitung || genannt(a.freigabe?.spieler, a.freigabe?.gruppen, s);

/** Je Spieler die Artikel, die für ihn noch geheim sind; Spieler ohne fehlen. */
export const nochGeheim = (t: Teilen | null | undefined, artikel: Kurz[], spieler: Empfaenger[]) =>
  bekommen(t, spieler)
    .map((s) => ({ name: s.name, artikel: artikel.filter((a) => !sieht(a, s)) }))
    .filter((x) => x.artikel.length > 0);

/** Die Sichtbarkeit eines Artikels, wenn ihn auch alle sehen, mit denen der Ordner geteilt ist. */
export function dazu(a: Kurz, t: Teilen): Sichtroh {
  if (t.alle || !a.nur_spielleitung) return "alle";
  const beide = (x: string[] = [], y: string[] = []) => [...new Set([...x, ...y])];
  return ausFreigabe({ spieler: beide(a.freigabe?.spieler, t.spieler), gruppen: beide(a.freigabe?.gruppen, t.gruppen) });
}

// ---------- Beim Spieler ----------

const VORNE = ":geteilt:";
/** So heißt ein geteilter Ordner in einer Seitenadresse. */
export const geteilteSeite = (name: string) => VORNE + name;
export const ausSeite = (ordner: string | undefined) => (ordner?.startsWith(VORNE) ? ordner.slice(VORNE.length) : null);

const SPEICHER = "kaiserreich.geteiltgesehen";
function lies(): Record<string, string[]> {
  try {
    const x: unknown = JSON.parse(localStorage.getItem(SPEICHER) ?? "{}");
    return x && typeof x === "object" && !Array.isArray(x) ? (x as Record<string, string[]>) : {};
  } catch {
    return {};
  }
}
/** Liegt etwas darin, das man auf dieser Seite noch nicht hatte? */
export function hatNeues(bereich: string, g: Geteilt): boolean {
  const schon = lies()[`${bereich}:${g.name}`];
  return !Array.isArray(schon) || g.artikel.some((k) => !schon.includes(k));
}
export function merkeGeteilt(bereich: string, g: Geteilt) {
  try {
    localStorage.setItem(SPEICHER, JSON.stringify({ ...lies(), [`${bereich}:${g.name}`]: g.artikel }));
  } catch {
    // Dann bleibt der Punkt stehen.
  }
}
