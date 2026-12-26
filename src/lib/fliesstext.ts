// Fließtext (0.6.5): ein durchgehendes Schreibfeld, in dem Enter nur eine neue
// Zeile macht. In der Datei bleibt alles ein einziger Absatz: Eine Zeile endet
// dort mit `\`, eine leere besteht nur daraus. So trennt nichts den Block.

const BESONDERS = /^\s*(#{1,6}\s|[-*+]\s|\d+[.)]\s|>|\||(-{3,}|\*{3,}|_{3,})\s*$)/;

/** Was man tippt, als ein Absatz für die Datei und die Anzeige. */
export function alsBlock(text: string): string {
  if (!text.trim()) return "";
  const zeilen = text.replace(/\r\n?/g, "\n").replace(/^\n+|\s+$/g, "").split("\n");
  let zaun = "";
  return zeilen
    .map((z, i) => {
      const auf = /^ {0,3}(`{3,}|~{3,})/.exec(z)?.[1] ?? "";
      if (zaun) {
        if (auf.startsWith(zaun)) zaun = "";
        return z;
      }
      if (auf) return (zaun = auf), z;
      if (!z.trim()) return "\\";
      if (BESONDERS.test(z) || i === zeilen.length - 1) return z;
      return `${z.trimEnd()}\\`;
    })
    .join("\n");
}

/** Und zurück, zum Weiterschreiben. */
export function ausBlock(text: string): string {
  let zaun = "";
  return text
    .split("\n")
    .map((z) => {
      const auf = /^ {0,3}(`{3,}|~{3,})/.exec(z)?.[1] ?? "";
      if (zaun) {
        if (auf.startsWith(zaun)) zaun = "";
        return z;
      }
      if (auf) return (zaun = auf), z;
      return z.replace(/\\$/, "");
    })
    .join("\n");
}

/** Macht aus den Absätzen eines Artikels einen Fließtext zum Weiterschreiben.
    Zeilen, die beim Lesen ohnehin zusammenlaufen, stehen danach in einer. */
export function ausAbsaetzen(absaetze: string[]): string {
  const teile = absaetze.filter((a) => a.trim()).map((a) => {
    const aus: string[] = [];
    let zaun = "";
    let weich = false;
    for (const z of a.split("\n")) {
      const auf = /^ {0,3}(`{3,}|~{3,})/.exec(z)?.[1] ?? "";
      if (zaun || auf) {
        if (!zaun) zaun = auf;
        else if (auf.startsWith(zaun)) zaun = "";
        aus.push(z);
        weich = false;
        continue;
      }
      const mittig = /^\s*->\s.*\s<-\s*$/.test(z);
      const besonders = BESONDERS.test(z) || mittig;
      if (weich && !besonders) aus[aus.length - 1] += ` ${z.trim().replace(/\\$/, "")}`;
      else aus.push(besonders ? z : z.replace(/( {2,}|\\)$/, ""));
      weich = !besonders && !/( {2}|\\)$/.test(z);
    }
    return aus.join("\n");
  });
  // Eine Überschrift braucht keine Leerzeile um sich.
  return teile.reduce((alles, t, i) => (i === 0 ? t : alles + (/^\s*#{1,6}\s/.test(t) || /(^|\n)\s*#{1,6}\s[^\n]*$/.test(alles) ? "\n" : "\n\n") + t), "");
}

/** Zerhackte Zeilen aus einer Tabelle zu einem Satz verbinden. Leerzeilen,
    Überschriften und Aufzählungen bleiben stehen. */
export function verbindeZeilen(text: string): string {
  const aus: string[] = [];
  for (const z of text.split("\n")) {
    const vorher = aus.at(-1);
    if (vorher?.trim() && z.trim() && !BESONDERS.test(z) && !BESONDERS.test(vorher)) aus[aus.length - 1] = `${vorher.trimEnd()} ${z.trim()}`;
    else aus.push(z);
  }
  return aus.join("\n");
}
