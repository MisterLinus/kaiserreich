// Wie ein Charakterbogen aussieht. Der Stil steht am Bogen und gilt überall.
export const BOGENSTILE: [kennung: string, name: string, satz: string][] = [
  ["akte", "Kaiserliche Akte", "Leder, Messing und Siegel"],
  ["glut", "Valcon", "schwarzer Fels, in dem die Werte glühen"],
  ["muschel", "Mylrie", "Licht im Wasser, Werte auf Muscheln"],
  ["kristall", "Weißer Obsidian", "helles Glas, Werte auf geschliffenem Stein"],
  ["schlicht", "Schlicht", "nur Farben, ohne Bilder"],
];
/** Einen Stil, den diese App nicht kennt, zeigt sie wie ab Werk. */
export const stilVon = (stil: string | undefined) => BOGENSTILE.find(([k]) => k === stil)?.[0] ?? "akte";
export const stilklasse = (stil: string | undefined) => ({ akte: "", schlicht: "schlicht" })[stilVon(stil)] ?? `stil-${stilVon(stil)}`;
