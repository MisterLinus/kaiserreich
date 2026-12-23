// Rettungsentwürfe eines Artikels. Je Artikel gibt es eine Datei. Steht noch
// die Frage nach einem früheren Entwurf offen, liegen die weiteren mit darin:
// Der älteste steht vorn wie sonst ein einzelner, die übrigen unter `weitere`.
// So verdrängt neue Arbeit keinen Entwurf, über den noch nicht entschieden ist.
import type { Entwurf } from "./kern";

const istEntwurf = (x: unknown): boolean => !!x && typeof x === "object" && typeof (x as Entwurf).titel === "string" && Array.isArray((x as Entwurf).absaetze);

/**
 * Alle Entwürfe einer Rettungsdatei als JSON, der älteste zuerst. Steht in der
 * Datei etwas anderes als Entwürfe, wirft das: Sie ist dann beschädigt und
 * nicht etwa leer.
 */
export function zerlegeEntwuerfe(text: string | null): string[] {
  if (!text) return [];
  const { weitere = [], ...erster } = (JSON.parse(text) ?? {}) as { weitere?: unknown };
  const alle = Array.isArray(weitere) ? [erster, ...weitere] : [];
  if (!alle.length || !alle.every(istEntwurf)) throw new Error("Die Rettungsdatei ist beschädigt.");
  return alle.map((x) => JSON.stringify(x));
}

/** Packt Entwürfe in eine Rettungsdatei. Doppelte stehen nur einmal darin. */
export function packeEntwuerfe(entwuerfe: string[]): string | null {
  const [erster, ...weitere] = [...new Set(entwuerfe)];
  if (erster === undefined) return null;
  return weitere.length ? JSON.stringify({ ...JSON.parse(erster), weitere: weitere.map((x) => JSON.parse(x)) }) : erster;
}
