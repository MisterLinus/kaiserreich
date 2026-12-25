// Mittige Zeilen und Gedichte im Editor (0.5.8). Eine mittige Zeile steht als
// „-> Text <-“ in der Datei; der Kern zeigt sie mittig und als eigene Zeile.

const MITTIG = /^\s*->\s+(\S.*?)\s+<-\s*$/;
/** Überschriften, Listen, Zitate, Tabellen, Linien und Code bleiben, wie sie sind. */
const EIGENE_FORM = /^\s*(#{1,6}\s|[-*+]\s|\d+[.)]\s|>|\||`{3,}|~{3,}|-{3,}\s*$|\*{3,}\s*$|_{3,}\s*$)/;

/** Beginn und Ende der ganzen Zeilen einer Auswahl; ohne Auswahl der Absatz um die Marke. */
export function zeilenbereich(text: string, von: number, bis: number): [number, number] {
  if (von !== bis) {
    // Endet die Auswahl am Anfang einer Zeile, gehört diese nicht dazu.
    const ende = text[bis - 1] === "\n" ? bis - 1 : bis;
    const n = text.indexOf("\n", ende);
    return [text.lastIndexOf("\n", von - 1) + 1, n < 0 ? text.length : n];
  }
  const davor = von === 0 ? -1 : text.lastIndexOf("\n\n", von - 1);
  const danach = text.indexOf("\n\n", von);
  return [davor < 0 ? 0 : davor + 2, danach < 0 ? text.length : danach];
}

/**
 * „gedicht“ setzt jede Zeile für sich in die Mitte, „mittig“ den Absatz: Lose
 * Umbrüche darin werden zu Leerzeichen, gewollte (mit „\\“) bleiben. Ist schon
 * alles mittig, nehmen beide es zurück, und die Zeilen bleiben getrennt.
 */
export function setzeMittig(text: string, art: "gedicht" | "mittig"): string {
  return text
    .split(/(\n\s*\n)/)
    .map((block, i) => (i % 2 ? block : blockMittig(block, art, alleMittig(text))))
    .join("");
}

const alleMittig = (text: string) => {
  const zeilen = text.split("\n").filter((z) => z.trim() && !EIGENE_FORM.test(z));
  return zeilen.length > 0 && zeilen.every((z) => MITTIG.test(z));
};

function blockMittig(block: string, art: "gedicht" | "mittig", zurueck: boolean): string {
  const zeilen = block.split("\n");
  if (zurueck) return zeilen.map((z, i) => (MITTIG.test(z) ? z.replace(MITTIG, "$1") + (i + 1 < zeilen.length && MITTIG.test(zeilen[i + 1]) ? "\\" : "") : z)).join("\n");
  const aus: string[] = [];
  let offen = "";
  const schliesse = () => {
    if (offen) aus.push(`-> ${offen} <-`);
    offen = "";
  };
  for (const z of zeilen) {
    if (EIGENE_FORM.test(z) || !z.trim()) {
      schliesse();
      aus.push(z);
      continue;
    }
    const schon = MITTIG.exec(z);
    if (schon) schliesse();
    const umbruch = !!schon || art === "gedicht" || /(\\|  )$/.test(z);
    const inhalt = (schon ? schon[1] : z.trim()).replace(/\\$/, "").trim();
    offen = [offen, inhalt].filter(Boolean).join(" ");
    if (umbruch) schliesse();
  }
  schliesse();
  return aus.join("\n");
}
