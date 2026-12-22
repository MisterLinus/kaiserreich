// Misst, wie breit ein Text in einer Schrift wird, ohne ihn ins Dokument zu
// setzen. Ohne Zeichenfläche (in den Tests) gilt eine Schätzung.
let flaeche: CanvasRenderingContext2D | null | undefined;
const gemerkt = new Map<string, number>();

/** `schrift` wie in CSS, etwa „600 16px Alegreya“. */
export function textbreite(text: string, schrift: string): number {
  if (flaeche === undefined) {
    try {
      flaeche = document.createElement("canvas").getContext("2d");
    } catch {
      flaeche = null;
    }
  }
  if (!flaeche || !schrift) return text.length * 8.5;
  const schluessel = `${schrift}|${text}`;
  let b = gemerkt.get(schluessel);
  if (b === undefined) {
    flaeche.font = schrift;
    b = flaeche.measureText(text).width;
    if (gemerkt.size > 5000) gemerkt.clear();
    gemerkt.set(schluessel, b);
  }
  return b;
}

/** Eine nachgeladene Schrift misst anders. */
export const vergissTextbreiten = () => gemerkt.clear();
