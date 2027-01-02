// Wie ein Charakterbogen aussieht. Der Stil steht am Bogen und gilt überall.
export const BOGENSTILE: [kennung: string, name: string, satz: string][] = [
  ["akte", "Kaiserliche Akte", "Leder, Messing und Siegel"],
  ["glut", "Valcon", "schwarzer Fels, in dem die Werte glühen"],
  ["muschel", "Mylrie", "Licht im Wasser, Werte auf Muscheln"],
  ["kristall", "Weißer Obsidian", "helles Glas, Werte auf geschliffenem Stein"],
  ["wald", "Tiefenwald", "dunkles Grün unter alten Bäumen, immer dunkel"],
  ["stern", "Sternenregen", "Dunkelblau mit Sternschnuppen, immer dunkel"],
  ["purpursee", "Purpurne See", "Sturmnacht mit violetten Blitzen, immer dunkel"],
  ["bibliothek", "Bibliothek des Historikers", "schwarzes Holz und Kerzenschein, immer dunkel"],
  ["flammen", "Kaens Flammen", "tiefes Rot zwischen hellroten Flammen, immer dunkel"],
  ["schlicht", "Schlicht", "nur Farben, ohne Bilder"],
];
/** Einen Stil, den diese App nicht kennt, zeigt sie wie ab Werk. */
export const stilVon = (stil: string | undefined) => BOGENSTILE.find(([k]) => k === stil)?.[0] ?? "akte";
/** `eigenerstil`: Wer die Akte selbst gewählt hat, behält sie auch in einer Farbwelt (0.6.23). */
export const stilklasse = (stil: string | undefined) => ({ akte: stil === "akte" ? "eigenerstil" : "", schlicht: "schlicht" })[stilVon(stil)] ?? `stil-${stilVon(stil)}`;
