// Verzeichnis der Seiten, die in einem Tab stehen können. Eine Seite hat
// einen kurzen Namen wie "start" oder "bereich:<Kennung>". Mit dem Wiki
// kommen später Namen wie "artikel:<Kennung>" dazu.
import type { Arbeitsbereich } from "./kern";

export const START = "start";
export const EINSTELLUNGEN = "einstellungen";
export const GESICHERTES = "gesichertes";
export const PAPIERKORB = "papierkorb";

export const bereichsseite = (bereich: Arbeitsbereich): string | null => (bereich.id ? `bereich:${bereich.id}` : null);

/** Findet den Arbeitsbereich, den eine Seite zeigt. */
export function bereichVon(seite: string, bereiche: Arbeitsbereich[]): Arbeitsbereich | null {
  if (!seite.startsWith("bereich:")) return null;
  return bereiche.find((b) => b.id === seite.slice("bereich:".length)) ?? null;
}

/** Überschrift einer Seite, wie sie im Tab und in der Fensterleiste steht. */
export function seitentitel(seite: string, bereiche: Arbeitsbereich[]): string {
  if (seite === START) return "Übersicht";
  if (seite === EINSTELLUNGEN) return "Einstellungen";
  if (seite === GESICHERTES) return "Gesichertes";
  if (seite === PAPIERKORB) return "Papierkorb";
  if (seite.startsWith("bereich:")) return bereichVon(seite, bereiche)?.name ?? "Unbekannter Arbeitsbereich";
  return "Unbekannte Seite";
}

/** Alle Seiten, die man derzeit direkt ansteuern kann. */
export function alleSeiten(bereiche: Arbeitsbereich[]): { seite: string; titel: string }[] {
  return [
    { seite: START, titel: "Übersicht" },
    { seite: EINSTELLUNGEN, titel: "Einstellungen" },
    { seite: GESICHERTES, titel: "Gesichertes" },
    { seite: PAPIERKORB, titel: "Papierkorb" },
    ...bereiche.flatMap((b) => {
      const seite = bereichsseite(b);
      return seite ? [{ seite, titel: b.name }] : [];
    }),
  ];
}
