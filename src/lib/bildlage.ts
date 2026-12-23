// Wie ein Bild in seinem Rahmen liegt: die Bildmitte in Prozent und, seit
// 0.4.8, wie nah der Ausschnitt ist. Ohne Zoom sieht alles aus wie zuvor.
import type { Bildmitte } from "./kern";

export const VORGABE: Bildmitte = { x: 50, y: 30 };
export const HOECHSTER_ZOOM = 4;

/**
 * Ob der Bilderrahmen quadratisch ist (0.4.9): bei Bildern, deren Breite und
 * Höhe sich um höchstens 5 % der längeren Seite unterscheiden. Alle anderen
 * und Bilder ohne bekanntes Maß stehen im Verhältnis 4 zu 5.
 */
export const istQuadratisch = (mass?: readonly [number, number] | null) =>
  !!mass && mass[0] > 0 && mass[1] > 0 && Math.abs(mass[0] - mass[1]) * 20 <= Math.max(mass[0], mass[1]);

/** Der Zoom, immer zwischen 1 und 4. */
export const zoomVon = (m?: Bildmitte | null) => Math.min(HOECHSTER_ZOOM, Math.max(1, m?.zoom ?? 1));

/**
 * Um welchen Punkt vergrößert wird, in Prozent des Rahmens. Der gewählte
 * Punkt rückt mit dem Zoom in die Mitte, ohne dass am Rand etwas leer bleibt.
 */
export function ursprung(stelle: number, zoom: number): number {
  if (zoom <= 1) return stelle;
  return Math.min(100, Math.max(0, (zoom * stelle - 50) / (zoom - 1)));
}

/** Als `style` für ein Bild mit `object-fit: cover` in einem Rahmen, der abschneidet. */
export function bildlage(mitte?: Bildmitte | null): string {
  const m = mitte ?? VORGABE;
  const zoom = zoomVon(m);
  const lage = `object-position: ${m.x}% ${m.y}%;`;
  if (zoom <= 1) return lage;
  const rund = (w: number) => Math.round(w * 100) / 100;
  return `${lage} transform: scale(${zoom}); transform-origin: ${rund(ursprung(m.x, zoom))}% ${rund(ursprung(m.y, zoom))}%;`;
}

/**
 * Herangezoomte Bilder kommen in größerer Auflösung, damit sie scharf bleiben.
 * Verkleinert gibt es sie nur bis 960 Punkte, darüber kommt das ganze Bild.
 */
export function bildbreite(breite: number, mitte?: Bildmitte | null): number | undefined {
  const noetig = Math.ceil(breite * zoomVon(mitte));
  return noetig > 960 ? undefined : noetig;
}

/** Der Teil des Bildes, der im Rahmen steht: für das Zeichnen auf eine Leinwand. */
export function bildteil(bild: { width: number; height: number }, b: number, h: number, mitte?: Bildmitte | null) {
  const m = mitte ?? VORGABE;
  const zoom = zoomVon(m);
  const faktor = Math.max(b / bild.width, h / bild.height);
  const qb = b / faktor;
  const qh = h / faktor;
  const innen = 1 - 1 / zoom;
  return {
    x: (bild.width - qb) * (m.x / 100) + qb * (ursprung(m.x, zoom) / 100) * innen,
    y: (bild.height - qh) * (m.y / 100) + qh * (ursprung(m.y, zoom) / 100) * innen,
    b: qb / zoom,
    h: qh / zoom,
  };
}
