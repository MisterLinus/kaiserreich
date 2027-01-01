// Das Siegel eines Spielers (0.6.26): eines von zwölf Zeichen in einer
// Wachsfarbe. Gespeichert wird „zeichen:farbe“, geprüft in `spielerwelt.rs`.
const bilder = import.meta.glob<string>("../assets/siegel/*.webp", { eager: true, import: "default", query: "?url" });

export const ZEICHEN: [string, string][] = [
  ["wolf", "Wolf"], ["rabe", "Rabe"], ["hirsch", "Hirsch"], ["drache", "Drache"],
  ["eule", "Eule"], ["schlange", "Schlange"], ["schwert", "Schwert"], ["kelch", "Kelch"],
  ["mond", "Mondsichel"], ["sonne", "Sonne"], ["flamme", "Flamme"], ["eiche", "Eiche"],
];
export const WACHS: [string, string][] = [
  ["rot", "Rot"], ["orange", "Orange"], ["gold", "Gold"], ["gruen", "Grün"],
  ["tuerkis", "Türkis"], ["blau", "Blau"], ["violett", "Violett"], ["grau", "Grau"],
];
export const wachs = (farbe: string) => `var(--wachs-${farbe})`;
export interface Siegelwahl {
  bild: string;
  farbe: string;
  name: string;
}
/** Nichts, wenn es dieses Siegel nicht gibt. */
export function siegelVon(wert: string | undefined): Siegelwahl | null {
  const [zeichen, farbe] = (wert ?? "").split(":");
  const z = ZEICHEN.find(([id]) => id === zeichen);
  const f = WACHS.find(([id]) => id === farbe);
  return z && f ? { bild: bilder[`../assets/siegel/${zeichen}.webp`], farbe: wachs(farbe), name: `${z[1]}, ${f[1]}` } : null;
}
