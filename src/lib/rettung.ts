// Rettungsentwürfe eines Artikels. Je Artikel gibt es eine Datei. Steht noch
// die Frage nach einem früheren Entwurf offen, liegen die weiteren mit darin:
// Der älteste steht vorn wie sonst ein einzelner, die übrigen unter `weitere`.
// So verdrängt neue Arbeit keinen Entwurf, über den noch nicht entschieden ist.

/** Alle Entwürfe einer Rettungsdatei als JSON, der älteste zuerst. */
export function zerlegeEntwuerfe(text: string | null): string[] {
  if (!text) return [];
  try {
    const { weitere, ...erster } = JSON.parse(text) as { weitere?: unknown };
    return [erster, ...(Array.isArray(weitere) ? weitere : [])].map((x) => JSON.stringify(x));
  } catch {
    return [];
  }
}

/** Packt Entwürfe in eine Rettungsdatei. Doppelte stehen nur einmal darin. */
export function packeEntwuerfe(entwuerfe: string[]): string | null {
  const [erster, ...weitere] = [...new Set(entwuerfe)];
  if (erster === undefined) return null;
  return weitere.length ? JSON.stringify({ ...JSON.parse(erster), weitere: weitere.map((x) => JSON.parse(x)) }) : erster;
}
