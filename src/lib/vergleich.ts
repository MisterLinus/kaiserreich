// Vergleichen fürs Balancing (0.6.16): aus mehreren Bögen eine Tabelle, aus
// Musterfiguren eine Kurve. Gerechnet wird im Kern.
import type { Musterzeile, Vergleichsbogen, Vergleichswert } from "./kern";

/** Wie `vergleich::HOECHSTENS` im Kern. */
export const HOECHSTENS = 4;

export interface Vergleichsteil {
  art: string;
  gruppe: string;
  zeilen: { id: string; name: string; werte: (Vergleichswert | null)[] }[];
}

/** Gleiche Werte in eine Zeile. Was einem Bogen fehlt, bleibt leer. */
export function vergleichszeilen(boegen: Vergleichsbogen[]): Vergleichsteil[] {
  const teile = new Map<string, Vergleichsteil>();
  const zeilen = new Map<string, Vergleichsteil["zeilen"][number]>();
  boegen.forEach((b, i) => {
    for (const w of b.werte) {
      let zeile = zeilen.get(w.id);
      if (!zeile) {
        const ort = `${w.art}/${w.gruppe}`;
        const teil = teile.get(ort) ?? { art: w.art, gruppe: w.gruppe, zeilen: [] };
        teile.set(ort, teil);
        zeile = { id: w.id, name: w.name, werte: boegen.map(() => null) };
        zeilen.set(w.id, zeile);
        teil.zeilen.push(zeile);
      }
      zeile.werte[i] = w;
    }
  });
  return [...teile.values()];
}

export const unterscheidetSich = (werte: (Vergleichswert | null)[]) => new Set(werte.map((w) => w?.text ?? null)).size > 1;

/** Runde Schritte für die Achse einer Kurve, von unten nach oben. */
export function achse(von: number, bis: number): number[] {
  if (von === bis) return [von - 1, von, von + 1];
  const roh = (bis - von) / 4;
  const zehner = 10 ** Math.floor(Math.log10(roh));
  const schritt = Math.max(1, ([1, 2, 5, 10].find((n) => n * zehner >= roh) ?? 10) * zehner);
  const aus: number[] = [];
  for (let n = Math.floor(von / schritt) * schritt; n < bis + schritt; n += schritt) aus.push(n);
  return aus;
}

/** Eine Zahl einer Musterfigur, wie man sie liest. */
export function musterzahl(z: Pick<Musterzeile, "art">, zahl: number | null | undefined, vorteil = 0): string {
  if (zahl === null || zahl === undefined) return "–";
  const text = z.art === "probe" ? `${String(zahl / 10).replace(".", ",")} %` : String(zahl);
  return vorteil ? `${text}, ${Math.abs(vorteil) > 1 ? "2x " : ""}${vorteil > 0 ? "Vorteil" : "Nachteil"}` : text;
}
