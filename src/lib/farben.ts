// Lesbarkeit frei gewählter Farben (0.4.5): Die App weist nur darauf hin
// und nennt den nächsten lesbaren Ton, sie ändert die Wahl nie selbst.
export type Rgb = [number, number, number];
/** So viel Kontrast braucht Text (WCAG AA). */
export const LESBAR = 4.5;

export const rgbVonHex = (hex: string): Rgb => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as Rgb;
export const hexVonRgb = (rgb: Rgb) => `#${rgb.map((k) => Math.round(k).toString(16).padStart(2, "0")).join("")}`;

function helligkeit(rgb: Rgb) {
  const [r, g, b] = rgb.map((k) => (k / 255 <= 0.04045 ? k / 255 / 12.92 : ((k / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function kontrast(a: Rgb, b: Rgb) {
  const [hell, dunkel] = [helligkeit(a), helligkeit(b)].sort((x, y) => y - x);
  return (hell + 0.05) / (dunkel + 0.05);
}

const schwaechster = (farbe: Rgb, gruende: Rgb[]) => Math.min(...gruende.map((g) => kontrast(farbe, g)));

/** Null, wenn die Farbe auf allen Gründen lesbar ist, sonst der nächste lesbare Ton. */
export function lesbarerTon(hex: string, gruende: Rgb[]): string | null {
  const farbe = rgbVonHex(hex);
  if (!gruende.length || schwaechster(farbe, gruende) >= LESBAR) return null;
  for (let t = 1; t <= 50; t++) {
    for (const ziel of [0, 255]) {
      const ton = farbe.map((k) => Math.round(k + (ziel - k) * (t / 50))) as Rgb;
      if (schwaechster(ton, gruende) >= LESBAR) return hexVonRgb(ton);
    }
  }
  return null;
}

/** Rechnet eine CSS-Farbe samt Variablen so aus, wie sie an dieser Stelle gilt. */
export function farbeAnStelle(stelle: HTMLElement, css: string): Rgb | null {
  const probe = document.createElement("span");
  probe.style.color = css;
  stelle.append(probe);
  const farbe = getComputedStyle(probe).color;
  probe.remove();
  const flaeche = document.createElement("canvas");
  flaeche.width = flaeche.height = 1;
  const c = flaeche.getContext("2d");
  if (!c) return null;
  c.fillStyle = farbe;
  c.fillRect(0, 0, 1, 1);
  const [r, g, b] = c.getImageData(0, 0, 1, 1).data;
  return [r, g, b];
}
