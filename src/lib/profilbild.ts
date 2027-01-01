// Profilbilder (0.6.27): welcher Teil im Kreis steht, wie man ihn verschiebt
// und wo ein Rahmen sitzt.
import { bildlage, bildteil, HOECHSTER_ZOOM, zoomVon } from "./bildlage";
import type { Bildmitte, Oeffnung, Profilsicht } from "./kern";

/** So stand jedes Profilbild bisher: weit oben, da sitzt das Gesicht. */
export const UEBLICH: Bildmitte = { x: 50, y: 20 };
/** So viel der Fläche füllt das Bild, wenn ein Rahmen darum liegt. */
const MIT_RAHMEN = 0.88;
/** Das Bild reicht ein wenig unter den Rahmen, damit keine Lücke bleibt. */
const UNTERSTAND = 0.97;
/** Kleiner ist ein Rahmen nur noch ein Fleck. */
export const KLEINSTER_RAHMEN = 48;

export const lageVon = (a?: Bildmitte | null) => bildlage(a ?? UEBLICH);

/** Breite und Ecke des Rahmens in Prozent der Fläche. */
export function rahmenlage(o: Oeffnung): string {
  const breite = (MIT_RAHMEN * UNTERSTAND * 1000) / o.weite;
  const rund = (w: number) => Math.round(w * 1000) / 10;
  return `width: ${rund(breite)}%; left: ${rund(0.5 - (breite * o.x) / 1000)}%; top: ${rund(0.5 - (breite * o.y) / 1000)}%;`;
}

/** Wozu ein Ausschnitt gehört: die Datei des Bildes, sonst sein Artikel. */
export const bildkennung = (p: Pick<Profilsicht, "bild" | "bilddatei">) => p.bilddatei || p.bild;
export const alsAngabe = (kennung: string, m: Bildmitte) => `${kennung} ${m.x} ${m.y} ${zoomVon(m)}`;

type Mass = { width: number; height: number };
const rund = (w: number) => Math.round(w * 100) / 100;

/** Sucht die Stelle, bei der der Ausschnitt an `ziel` beginnt. Sie wächst mit
    ihm, deshalb genügt Halbieren. */
function stelleFuer(beginn: (stelle: number) => number, ziel: number, jetzt: number): number {
  // Passt das Bild in dieser Richtung genau, gibt es nichts zu schieben.
  if (beginn(100) - beginn(0) < 0.01) return jetzt;
  let [a, b] = [0, 100];
  for (let i = 0; i < 24; i++) {
    const m = (a + b) / 2;
    if (beginn(m) < ziel) a = m;
    else b = m;
  }
  return rund((a + b) / 2);
}
function lege(bild: Mass, m: Bildmitte, zoom: number, x: number, y: number): Bildmitte {
  const teil = (s: Partial<Bildmitte>) => bildteil(bild, 1, 1, { ...m, zoom, ...s });
  return { x: stelleFuer((s) => teil({ x: s }).x, x, m.x), y: stelleFuer((s) => teil({ y: s }).y, y, m.y), zoom };
}
/** Schiebt das Bild um diesen Teil der Kreisbreite, nach rechts und unten. */
export function geschoben(bild: Mass, m: Bildmitte, dx: number, dy: number): Bildmitte {
  const t = bildteil(bild, 1, 1, m);
  return lege(bild, m, zoomVon(m), t.x - dx * t.b, t.y - dy * t.h);
}
/** Ändert den Zoom. Was in der Mitte steht, bleibt dort, soweit das Bild reicht. */
export function gezoomt(bild: Mass, m: Bildmitte, zoom: number): Bildmitte {
  const z = rund(Math.min(HOECHSTER_ZOOM, Math.max(1, zoom)));
  const [t, n] = [bildteil(bild, 1, 1, m), bildteil(bild, 1, 1, { ...m, zoom: z })];
  return lege(bild, m, z, t.x + (t.b - n.b) / 2, t.y + (t.h - n.h) / 2);
}
