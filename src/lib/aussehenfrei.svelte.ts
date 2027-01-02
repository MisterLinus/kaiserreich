// Welche Designs und Bogenstile der Betrachter wählen darf (0.6.27). Was immer
// für jeden da ist, steht hier auch: So bleibt nie jemand ohne Auswahl.
import { FARBWELTEN, type Designwahl } from "../design/aussehen";
import { BOGENSTILE } from "./bogenstil";
import { ladeAussehenFrei, type AussehenFrei } from "./kern";

export const DESIGNS: { wert: Designwahl; anzeige: string; erklaerung: string }[] = [
  { wert: "system", anzeige: "Wie Windows", erklaerung: "Hell oder dunkel, je nach Windows" },
  { wert: "dunkel", anzeige: "Dunkel", erklaerung: "Dunkles Holz" },
  { wert: "hell", anzeige: "Hell", erklaerung: "Pergament" },
  ...FARBWELTEN,
];
const IMMER = { design: ["system", "dunkel", "hell"], bogenstil: ["akte", "schlicht"] };

// Bis der Kern geantwortet hat, steht nur zur Wahl, was jeder hat.
let stand = $state.raw<AussehenFrei>({ design: [], bogenstil: [] });
const darf = (art: keyof typeof IMMER, name: string) => IMMER[art].includes(name) || !stand[art] || stand[art].includes(name);
export const aussehenfrei = {
  get designs() {
    return DESIGNS.filter((d) => darf("design", d.wert));
  },
  get stile() {
    return BOGENSTILE.filter(([k]) => darf("bogenstil", k));
  },
  async lade() {
    try {
      stand = (await ladeAussehenFrei()) ?? {};
    } catch {
      // Dann bleibt es beim letzten bekannten Stand.
    }
  },
};
