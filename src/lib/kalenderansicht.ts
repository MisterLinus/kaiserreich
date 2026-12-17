// Hilfen für die Kalenderansicht: Monatsfarben, Monatsraster und die
// Einstellungen, die der Leser umschaltet.

/** Die Monatsfarben, die ein Kalender wählen kann, mit ihrem Namen. */
export const MONATSFARBEN: { wert: string; name: string }[] = [
  { wert: "dunkelgrau", name: "Dunkelgrau" },
  { wert: "hellgrau", name: "Hellgrau" },
  { wert: "weiss", name: "Weiß" },
  { wert: "rot", name: "Rot" },
  { wert: "gelb", name: "Gelb" },
  { wert: "gruen", name: "Grün" },
  { wert: "blassblau", name: "Blassblau" },
  { wert: "lila", name: "Lila" },
  { wert: "meeresblau", name: "Meeresblau" },
  { wert: "braun", name: "Braun" },
  { wert: "rose", name: "Rosé" },
  { wert: "blassgruen", name: "Blassgrün" },
  { wert: "sandgelb", name: "Sandgelb" },
  { wert: "graublau", name: "Graublau" },
  { wert: "gold", name: "Gold" },
];

/** Die CSS-Farbe eines Monats: seine eigene, sonst die zehn ersten der Reihe nach. */
export function monatsfarbe(farbe: string | null | undefined, nummer: number): string {
  const name = farbe && MONATSFARBEN.some((f) => f.wert === farbe) ? farbe : MONATSFARBEN[(nummer - 1) % 10].wert;
  return `var(--monatsfarbe-${name})`;
}

/** Ein Monat als Raster: Zeilen zu je \`spalten\` Feldern, leere Felder vor dem 1. Tag. */
export function monatsraster(tage: number, wochentag: number, spalten: number): (number | null)[][] {
  const n = Math.max(1, spalten);
  const felder: (number | null)[] = [...Array<null>(wochentag % n).fill(null), ...Array.from({ length: tage }, (_, i) => i + 1)];
  while (felder.length % n) felder.push(null);
  const zeilen: (number | null)[][] = [];
  for (let i = 0; i < felder.length; i += n) zeilen.push(felder.slice(i, i + n));
  return zeilen;
}

const SCHLUESSEL = "kaiserreich.kalenderansicht";
/** Was der Leser in der Kalenderansicht umschaltet; bleibt über Neustarts. */
export function leseVorlieben(): { termine: boolean; artikel: boolean } {
  try {
    const v = JSON.parse(localStorage.getItem(SCHLUESSEL) ?? "{}");
    return { termine: v.termine !== false, artikel: v.artikel !== false };
  } catch {
    return { termine: true, artikel: true };
  }
}
export function merkeVorlieben(v: { termine: boolean; artikel: boolean }) {
  try {
    localStorage.setItem(SCHLUESSEL, JSON.stringify(v));
  } catch {
    // Ohne Speicher gilt es nur bis zum Schließen.
  }
}
