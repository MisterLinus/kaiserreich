// Der Stein eines besonderen Grabs (0.6.17) kommt als JPEG: oben seine Farben,
// darunter seine Deckung in Grau. Hier wird daraus ein Bild mit Durchsicht.
export interface Stein {
  src: string;
  /** Helligkeit von 0 bis 1 in einem Raster, Zeile für Zeile; Leeres zählt nicht (NaN). */
  hell: number[];
}
const SPALTEN = 12;
const ZEILEN = 18;
const fertig = new Map<string, Promise<Stein | null>>();
const rahmen = new Map<string, Promise<Stein | null>>();

/** Rechnet die untere Hälfte als Deckung in die obere. */
export function verrechne(oben: Uint8ClampedArray, unten: Uint8ClampedArray): void {
  // JPEG lässt auch im leeren Grund ein leises Rauschen stehen.
  for (let i = 0; i < oben.length; i += 4) oben[i + 3] = unten[i] < 12 ? 0 : unten[i] > 243 ? 255 : unten[i];
}

export function helligkeit(d: Uint8ClampedArray, b: number, h: number): number[] {
  const summe = new Array<number>(SPALTEN * ZEILEN).fill(0);
  const anzahl = [...summe];
  for (let y = 0; y < h; y += 3)
    for (let x = 0; x < b; x += 3) {
      const i = (y * b + x) * 4;
      if (d[i + 3] < 200) continue;
      const feld = Math.floor((y / h) * ZEILEN) * SPALTEN + Math.floor((x / b) * SPALTEN);
      summe[feld] += (0.299 * d[i] + 0.587 * d[i + 1] + 0.114 * d[i + 2]) / 255;
      anzahl[feld]++;
    }
  return summe.map((s, i) => s / anzahl[i]);
}

/** Ob auf dieser Stelle helle Schrift stehen muss. Angaben in Tausendsteln. */
export function brauchtHell(hell: number[], mitte: number, oben: number, breite: number): boolean {
  const werte = hell.filter((w, i) => {
    const [x, y] = [((i % SPALTEN) + 0.5) / SPALTEN, (Math.floor(i / SPALTEN) + 0.5) / ZEILEN];
    // Die Schrift beginnt erst unter dem Bildnis.
    return w === w && Math.abs(x - mitte / 1000) < breite / 2600 && y > oben / 1000 + 0.26 && y < oben / 1000 + 0.55;
  });
  return werte.length > 0 && werte.reduce((a, b) => a + b, 0) / werte.length < 0.42;
}

async function rechne(quelle: string): Promise<Stein | null> {
  const bild = new Image();
  bild.src = quelle;
  await bild.decode();
  const [b, h] = [bild.naturalWidth, Math.floor(bild.naturalHeight / 2)];
  const flaeche = document.createElement("canvas");
  [flaeche.width, flaeche.height] = [b, h * 2];
  const stift = flaeche.getContext("2d", { willReadFrequently: true });
  if (!stift || !b || !h) return null;
  stift.drawImage(bild, 0, 0);
  const oben = stift.getImageData(0, 0, b, h);
  verrechne(oben.data, stift.getImageData(0, h, b, h).data);
  flaeche.height = h;
  stift.putImageData(oben, 0, 0);
  return { src: flaeche.toDataURL("image/png"), hell: helligkeit(oben.data, b, h) };
}

/** Rahmen um Profilbilder (0.6.27) sind klein. In einer Rangliste stehen viele zugleich. */
export const freierRahmen = (quelle: string) => hole(rahmen, 40, quelle);
/** Höchstens ein paar Steine gleichzeitig im Speicher. */
export const freigestellt = (quelle: string) => hole(fertig, 12, quelle);

function hole(fertig: Map<string, Promise<Stein | null>>, hoechstens: number, quelle: string): Promise<Stein | null> {
  let da = fertig.get(quelle);
  if (!da) {
    if (fertig.size > hoechstens) fertig.delete(fertig.keys().next().value!);
    fertig.set(quelle, (da = rechne(quelle).catch(() => null)));
  }
  return da;
}
