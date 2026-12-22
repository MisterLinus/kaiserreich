// Rechnet für Historikbäume (Schritt 6): Zeitachse, Einrasten und das
// Zurücknehmen eines Schritts. Ohne Oberfläche, damit es sich prüfen lässt.
import type { Historikbalken, Historikbaum, Historikzeile } from "./kern";
import { MONATSFARBEN } from "./kalenderansicht";
import { fuehreZusammen } from "./stammbaum";

/** Höhe einer Reihe in Bildpunkten. */
export const ZEILE_H = 64;
/** Einrasten reicht so viele Bildpunkte weit, gleich wie stark gezoomt ist. */
export const RASTER_PX = 8;
/** Zoom in Bildpunkten je Jahr: vom Jahrtausend bis zum einzelnen Jahr. */
export const KLEINST = 0.02;
export const GROESST = 120;

/** Die Farbe eines Balkens als CSS: die gewählte, sonst eine aus der Reihe. */
export function balkenfarbe(farbe: string | null | undefined, stelle: number): string {
  const name = farbe && MONATSFARBEN.some((f) => f.wert === farbe) ? farbe : MONATSFARBEN[3 + (stelle % 12)].wert;
  return `var(--monatsfarbe-${name})`;
}

/** Wie viele Jahre zwischen zwei beschrifteten Strichen liegen, damit sie sich nicht drängen. */
export function jahresschritt(pxJeJahr: number, mindestens = 80): number {
  for (const schritt of [1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 5000, 10000]) {
    if (schritt * pxJeJahr >= mindestens) return schritt;
  }
  return 10000;
}

export interface Rastziel {
  tag: number;
  /** Woran es einrastet, für die Hilfslinie. */
  art: "jahr" | "balken" | "ereignis" | "gegenwart";
}

/**
 * Lässt einen Zeitpunkt (in Tagen) einrasten: an Jahresanfängen, an Anfang
 * und Ende anderer Balken, an Ereignissen und an der Gegenwart, wenn eines
 * davon höchstens \`reichweite\` Tage entfernt ist. Balken und Ereignisse gehen
 * Jahren vor, weil sie genauer gemeint sind.
 */
export function rasteTagEin(tag: number, ziele: Rastziel[], reichweite: number): { tag: number; ziel: Rastziel | null } {
  let best: { d: number; rang: number; z: Rastziel } | null = null;
  for (const z of ziele) {
    const d = Math.abs(z.tag - tag);
    if (d > reichweite) continue;
    const rang = z.art === "jahr" ? 1 : 0;
    if (!best || rang < best.rang || (rang === best.rang && d < best.d)) best = { d, rang, z };
  }
  return best ? { tag: best.z.tag, ziel: best.z } : { tag, ziel: null };
}

/**
 * Verschiebt oder verlängert einen Balken um \`delta\` Tage. \`teil\` sagt, ob
 * der ganze Balken wandert oder nur Anfang oder Ende. Ein offenes Ende bleibt
 * offen; ein Balken wird nie kürzer als ein Tag.
 */
export function verschiebe(zeile: Pick<Historikzeile, "von" | "bis">, teil: "ganz" | "anfang" | "ende", delta: number): { von: number | null; bis: number | null } {
  const von = zeile.von ?? null;
  const bis = zeile.bis ?? null;
  if (von === null) return { von, bis };
  if (teil === "ganz") return { von: von + delta, bis: bis === null ? null : bis + delta };
  if (teil === "anfang") return { von: Math.min(von + delta, (bis ?? Infinity) - 1), bis };
  return { von, bis: bis === null ? null : Math.max(bis + delta, von + 1) };
}

type Lage = Pick<Historikbalken, "id" | "reihe" | "von" | "bis">;

/** Von wann bis wann ein Balken seine Reihe belegt. Ohne Zeit belegt er sie ganz. */
function belegt(z: Pick<Lage, "von" | "bis">, heute: number | null): [number, number] {
  if (z.von === null) return [-Infinity, Infinity];
  return [z.von, z.bis ?? (heute === null ? Infinity : Math.max(z.von + 1, heute))];
}

/**
 * Die nächste freie Reihe ab `ab`, damit sich Balken nie überdecken. Wo ein
 * Balken endet, darf der nächste beginnen.
 */
export function freieReihe(alle: Lage[], balken: Lage, heute: number | null): number {
  const [von, bis] = belegt(balken, heute);
  const voll = new Set<number>();
  for (const z of alle) {
    if (z.id === balken.id) continue;
    const [a, b] = belegt(z, heute);
    if (a < bis && b > von) voll.add(z.reihe);
  }
  let r = Math.max(0, balken.reihe);
  while (voll.has(r)) r++;
  return r;
}

/** Schreibt jedem Balken die Reihe fest, in der er gerade zu sehen ist. */
export function mitReihen(b: Historikbaum, balken: Lage[]): Historikbaum {
  const reihe = new Map(balken.map((z) => [z.id, z.reihe]));
  return { ...b, zeilen: (b.zeilen ?? []).map((z) => ({ ...z, reihe: reihe.get(z.id) ?? z.reihe })) };
}

/** Macht über einem Balken eine Reihe frei: Er und alles darunter rücken eine tiefer. */
export function reiheDarueber(b: Historikbaum, id: string): Historikbaum {
  const ab = b.zeilen?.find((z) => z.id === id)?.reihe ?? 0;
  return { ...b, zeilen: (b.zeilen ?? []).map((z) => ((z.reihe ?? 0) >= ab ? { ...z, reihe: (z.reihe ?? 0) + 1 } : z)) };
}

/**
 * Nimmt einen Schritt im Historikbaum zurück (oder wiederholt ihn), ohne
 * spätere Arbeit zu überschreiben, wie im Stammbaum: Nur was seit dem
 * Schritt unverändert ist (\`von\`), kehrt zum Stand \`nach\` zurück.
 */
export function nimmHistorikSchrittZurueck(aktuell: Historikbaum, von: Historikbaum, nach: Historikbaum): Historikbaum {
  const gleich = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);
  const aus: Historikbaum = { ...aktuell };
  for (const feld of ["lebensdaten_aus", "einrasten_aus", "kalender", "anfang", "ende"] as const) {
    if (gleich(aktuell[feld], von[feld])) (aus as Record<string, unknown>)[feld] = nach[feld];
  }
  aus.zeilen = fuehreZusammen(aktuell.zeilen ?? [], von.zeilen ?? [], nach.zeilen ?? [], (z) => z.id);
  // Die Reihenfolge des Ziels gilt, soweit es die Zeilen noch gibt.
  const ordnung = new Map((nach.zeilen ?? []).map((z, i) => [z.id, i]));
  if (!gleich((aktuell.zeilen ?? []).map((z) => z.id), (von.zeilen ?? []).map((z) => z.id))) return aus;
  aus.zeilen.sort((a, b) => (ordnung.get(a.id) ?? 1e9) - (ordnung.get(b.id) ?? 1e9));
  return aus;
}

/** Eine neue Kennung für eine Zeile ohne Artikel. */
export const neueZeilenId = () => `zeile-${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;
