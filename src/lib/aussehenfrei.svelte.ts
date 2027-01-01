// Welche Designs und Bogenstile der Betrachter wählen darf (0.6.27). Was immer
// für jeden da ist, steht hier auch: So bleibt nie jemand ohne Auswahl.
import { TIEFENWALD, type Designwahl } from "../design/aussehen";
import { BOGENSTILE } from "./bogenstil";
import { ladeAussehenFrei, type AussehenFrei } from "./kern";

export const DESIGNS: { wert: Designwahl; anzeige: string; erklaerung: string }[] = [
  { wert: "system", anzeige: "Wie Windows", erklaerung: "Hell oder dunkel, je nach Windows" },
  { wert: "dunkel", anzeige: "Dunkel", erklaerung: "Dunkles Holz" },
  { wert: "hell", anzeige: "Hell", erklaerung: "Pergament" },
  { wert: TIEFENWALD, anzeige: "Tiefenwald", erklaerung: "Dunkles Grün unter alten Bäumen" },
];
const IMMER = ["system", "dunkel", "hell", "akte", "schlicht"];

// Bis der Kern geantwortet hat, steht nur zur Wahl, was jeder hat.
let stand = $state.raw<AussehenFrei>({ design: [], bogenstil: [] });
const darf = (liste: string[] | undefined, name: string) => IMMER.includes(name) || !liste || liste.includes(name);
export const aussehenfrei = {
  get designs() {
    return DESIGNS.filter((d) => darf(stand.design, d.wert));
  },
  get stile() {
    return BOGENSTILE.filter(([k]) => darf(stand.bogenstil, k));
  },
  async lade() {
    try {
      stand = (await ladeAussehenFrei()) ?? {};
    } catch {
      // Dann bleibt es beim letzten bekannten Stand.
    }
  },
};
