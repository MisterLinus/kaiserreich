// Zählt jeden Neubeginn des Fensters: Anmelden, Sperren, eine andere Ansicht
// oder ein anderer Datenordner. Was vorher angefragt wurde, gehört dann nicht
// mehr hierher und wird verworfen.
let runde = 0;

export const anmelderunde = () => runde;
export function neueAnmelderunde() {
  runde++;
}

/**
 * Merkt sich die jetzige Anmeldung. Die Antwort sagt später, ob sie noch gilt.
 * Alles, was erst nach einer Anfrage in den gemeinsamen Stand des Fensters
 * schreibt (Titel, Listen, Meldungen, Verlauf), fragt vorher hier nach.
 */
export function dieseAnmeldung(): () => boolean {
  const jetzt = runde;
  return () => jetzt === runde;
}
