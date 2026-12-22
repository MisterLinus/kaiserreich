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

/** So viel Platz hat jede Reihe über ihrem Balken; dort stehen Zeichen und Namen. */
export const UEBER_BALKEN = 28;
/** Breiter wird ein Name über einem Balken nicht. */
export const NAME_BREIT = 280;

/** Wie Namen über kurzen Balken stehen: mittig gestaffelt oder als Fähnchen an einer Linie. */
export type Namensfassung = "versetzt" | "linie";
/** Ein Balken, dessen Name nicht darauf passt. `x` ist seine Mitte, `breit` die Breite des Namens. */
export interface Kurzbalken {
  id: string;
  reihe: number;
  x: number;
  breit: number;
}
/** Etwas, das schon über dem Balken steht, bis `hoch` Bildpunkte darüber. */
export interface Hindernis {
  reihe: number;
  von: number;
  bis: number;
  hoch: number;
}
/** Wo ein Name steht: linker Rand und Stufe über dem Balken (0 = direkt darüber). */
export interface Namensort {
  x: number;
  stufe: number;
}

/**
 * Verteilt die Namen kurzer Balken auf Stufen, damit keiner einen anderen
 * oder ein Zeichen überdeckt. Bei „linie“ steht jeder Name rechts an seiner
 * Linie; wessen Linie unter einem Namen läge, der steht tiefer. So kreuzt
 * keine Linie einen Namen. `grenzen` hält „versetzt“ im Zeitraum des Baums.
 */
export function ordneNamen(balken: Kurzbalken[], hindernisse: Hindernis[], stufenhoehe: number, grenzen: [number, number], fassung: Namensfassung): Map<string, Namensort> {
  const LUFT = 8;
  const aus = new Map<string, Namensort>();
  const reihen = new Map<number, Kurzbalken[]>();
  for (const b of balken) reihen.set(b.reihe, [...(reihen.get(b.reihe) ?? []), b]);
  for (const [reihe, alle] of reihen) {
    const im_weg = hindernisse.filter((h) => h.reihe === reihe);
    /** Die unterste Stufe über den Zeichen, die von a bis b im Weg stehen. */
    const ueberZeichen = (a: number, b: number) => Math.max(0, ...im_weg.filter((h) => h.von < b && h.bis > a).map((h) => Math.ceil(h.hoch / stufenhoehe)));
    if (fassung === "linie") {
      const da: { x: number; stufe: number }[] = [];
      for (const b of [...alle].sort((p, q) => q.x - p.x)) {
        const darunter = da.filter((d) => d.x < b.x + b.breit + LUFT).map((d) => d.stufe + 1);
        const stufe = Math.max(ueberZeichen(b.x, b.x + b.breit), ...darunter);
        da.push({ x: b.x, stufe });
        aus.set(b.id, { x: b.x, stufe });
      }
      continue;
    }
    const da: { von: number; bis: number; stufe: number }[] = [];
    for (const b of [...alle].sort((p, q) => p.x - q.x)) {
      const x = Math.max(grenzen[0], Math.min(b.x - b.breit / 2, grenzen[1] - b.breit));
      const belegt = new Set(da.filter((d) => d.von < x + b.breit + LUFT && d.bis + LUFT > x).map((d) => d.stufe));
      let stufe = ueberZeichen(x, x + b.breit);
      while (belegt.has(stufe)) stufe++;
      da.push({ von: x, bis: x + b.breit, stufe });
      aus.set(b.id, { x, stufe });
    }
  }
  return aus;
}

/** Wo die Reihen liegen, wenn manche für ihre Namen höher sind. */
export interface Reihenlage {
  /** Oberkante der 64 Bildpunkte einer Reihe, unter dem zusätzlichen Platz. */
  oben(reihe: number): number;
  /** Höhe der ersten `anzahl` Reihen. */
  hoehe(anzahl: number): number;
  /** Stelle in Reihen, mit Nachkommateil, und zurück. */
  stelle(y: number): number;
  y(stelle: number): number;
  /** Die Reihe, deren Oberkante `y` am nächsten liegt. */
  naechste(y: number): number;
}

export function reihenlage(zusatz: Map<number, number>): Reihenlage {
  const hoehere = [...zusatz].filter(([, z]) => z > 0).sort((a, b) => a[0] - b[0]);
  const beginn = (r: number) => r * ZEILE_H + hoehere.reduce((s, [q, z]) => s + (q < r ? z : 0), 0);
  const oben = (r: number) => beginn(r) + Math.max(0, zusatz.get(r) ?? 0);
  const stelle = (y: number) => {
    let r = 0;
    while (beginn(r + 1) <= y) r++;
    return r + Math.max(0, y - beginn(r)) / (beginn(r + 1) - beginn(r));
  };
  return {
    oben,
    hoehe: beginn,
    stelle,
    y: (s) => beginn(Math.floor(s)) + (s - Math.floor(s)) * (beginn(Math.floor(s) + 1) - beginn(Math.floor(s))),
    naechste: (y) => {
      const r = Math.floor(stelle(Math.max(0, y)));
      return [r - 1, r, r + 1].filter((k) => k >= 0).reduce((a, b) => (Math.abs(oben(b) - y) < Math.abs(oben(a) - y) ? b : a));
    },
  };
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
  for (const feld of ["lebensdaten_aus", "einrasten_aus", "kalender", "anfang", "ende", "start"] as const) {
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
