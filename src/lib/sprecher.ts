// Die Sprecheransicht läuft in einem eigenen Fenster. Sie spricht mit der
// Präsentationsseite über einen BroadcastChannel desselben Ursprungs.

export type Sprechernachricht =
  | { art: "hallo" }
  | { art: "gehe"; folie: number }
  | {
      art: "stand";
      name: string;
      folie: number;
      anzahl: number;
      titel: string;
      notizen: string;
      naechsterTitel: string | null;
      /** Die Folie und die nächste als PNG (Base64), leer, wenn es keine gibt. */
      bild: string;
      naechstesBild: string;
      vorfuehrung: boolean;
    };

export const sprecherkanal = (bereich: string, praesentation: string) => new BroadcastChannel(`kaiserreich-sprecher:${bereich}:${praesentation}`);
