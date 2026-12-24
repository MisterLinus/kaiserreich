// Verweise in Notizen und freien Texten (0.5.7) stehen als
// `[[Titel|kennung]]`, wie `verweise` in kern/src/leseecke.rs sie liest.
export type Textteil = { text: string; kennung?: string };

const VERWEIS = /\[\[((?:(?!\[\[|\]\]).)+)\|([a-z0-9]{4,64})\]\]/gs;

export function teile(text: string): Textteil[] {
  const aus: Textteil[] = [];
  let ab = 0;
  for (const m of text.matchAll(VERWEIS)) {
    if (m.index > ab) aus.push({ text: text.slice(ab, m.index) });
    aus.push({ text: m[1], kennung: m[2] });
    ab = m.index + m[0].length;
  }
  if (ab < text.length) aus.push({ text: text.slice(ab) });
  return aus;
}

export const lesbar = (text: string) => teile(text).map((t) => t.text).join("");
/** Klammern im Titel stünden dem Ende des Verweises im Weg. */
export const alsVerweis = (titel: string, kennung: string) => `[[${titel.replaceAll("[[", "[").replaceAll("]]", "]").replaceAll("|", "/")}|${kennung}]]`;

/** Fügt etwas an der Stelle des Zeigers ein, mit Leerzeichen, wo sie fehlen. */
export function fuegeEin(text: string, stelle: number, was: string): { text: string; stelle: number } {
  const vor = text.slice(0, stelle);
  const nach = text.slice(stelle);
  const ein = (vor && !/\s$/.test(vor) ? " " : "") + was + (/^[\s.,;:!?)]/.test(nach) ? "" : " ");
  return { text: vor + ein + nach, stelle: vor.length + ein.length };
}
