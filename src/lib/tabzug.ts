// Ein Tab, der gerade gezogen wird (0.6.28): wo er hinfiele und wie weit die
// anderen dafür rücken.
export interface Tabzug {
  nr: number;
  /** Woher er kommt: Hälfte und Stelle. */
  von: number;
  alt: number;
  /** Wohin er fiele. Hälfte -1 heißt: aus dem Fenster heraus. */
  bereich: number;
  stelle: number;
  titel: string;
  breite: number;
  hoehe: number;
  /** Wo er unter Maus oder Finger hängt, in Punkten des Fensters. */
  links: number;
  oben: number;
  /** Losgelassen: Er gleitet an seinen Platz. */
  gleitet: boolean;
}

/** Um wie viele Punkte der Tab an dieser Stelle dieser Hälfte zur Seite rückt. */
export function rueckt(z: Tabzug | null, hier: number, i: number): number {
  if (!z || (hier === z.von && i === z.alt)) return 0;
  if (hier === z.von) {
    if (z.bereich !== hier) return i > z.alt ? -z.breite : 0;
    if (i > z.alt && i < z.stelle) return -z.breite;
    return i < z.alt && i >= z.stelle ? z.breite : 0;
  }
  return z.bereich === hier && i >= z.stelle ? z.breite : 0;
}

/** Angeheftete Tabs stehen immer vorn, auch beim Ziehen. */
export const erlaubteStelle = (stelle: number, angeheftet: boolean, angeheftete: number) => (angeheftet ? Math.min(stelle, angeheftete) : Math.max(stelle, angeheftete));
