// Zählt jeden Neubeginn des Fensters: Anmelden, Sperren, eine andere Ansicht
// oder ein anderer Datenordner. Was vorher angefragt wurde, gehört dann nicht
// mehr hierher und wird verworfen.
let runde = 0;

export const anmelderunde = () => runde;
export function neueAnmelderunde() {
  runde++;
}
