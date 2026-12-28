// Werkzeuge einer Kampagne als Bausteine am Bogen (0.6.13). Am Bogen steht nur,
// welches Werkzeug wo steht. Was darin ist, kommt aus der Kampagne, in genau
// der Fassung, die man auch auf ihrer Seite sieht.
import type { Bogen, Kampagnenstand, Werkzeug } from "./kern";

export const WERKZEUG = "werkzeug:";
export const ARTEN: Record<string, string> = { faecher: "Fächer", siegel: "Siegel", buch: "Buch", tabelle: "Nachschlagetabelle", sternkarte: "Sternkarte" };
export interface Werkzeugkachel {
  id: string;
  kampagne: string;
  werkzeug: Werkzeug;
}
export const istWerkzeug = (id: string) => id.startsWith(WERKZEUG);
export const buchVon = (id: string) => id.slice(WERKZEUG.length);

/**
 * Was dieser Bogen über seinen Platz in einer Kampagne zeigen kann. Ohne Platz
 * nichts. Eine Sternkarte (0.6.17) zeigt klein genau die Sterne der großen. Am Bogen selbst steht nur die Bitte um einen
 * Platz; ob er ihn hat, weiß die Kampagne.
 */
export function werkzeugeVon(b: Bogen, stand: Kampagnenstand | null): Werkzeugkachel[] {
  const ganze = (stand?.kampagnen ?? []).filter((k) => k.plaetze?.some((p) => p.bogen === b.id));
  const sichten = (stand?.sichten ?? []).filter((k) => k.plaetze.some((p) => p.mein && p.person?.bogen === b.id));
  return [...ganze, ...sichten].flatMap((k) => {
    const id = k.id;
    // Was für einen anderen Charakter gedacht ist, gehört nicht an diesen Bogen.
    const werkzeuge = (k.werkzeuge ?? []).filter((w) => !w.bogen || w.bogen === b.id);
    return werkzeuge.filter((w) => (w.art ?? "") in ARTEN).map((w) => ({ id: `${WERKZEUG}${id}/${w.id}`, kampagne: id, werkzeug: w }));
  });
}
