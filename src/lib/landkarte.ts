// Die Landkarte einer Kampagne (0.6.20): Blick, Flächen und was sich an ihr
// ändern lässt. Orte stehen in Hundertsteln eines Prozents, also 0 bis 10000.
import { neueZeile } from "./bogen";
import type { Kampagne, Kartenbesitzer, Kartenort, Kartenpin, Kartenprovinz, Landkarte, Landkartensicht, Reiseart, Weg, Zuschlag } from "./kern";

export const GANZ = 10000;
export const NAEHE_MAX = 8;
export const ORTSARTEN = [
  { wert: "hauptstadt", anzeige: "Hauptstadt" },
  { wert: "stadt", anzeige: "Stadt" },
  { wert: "hafen", anzeige: "Hafen" },
  { wert: "festung", anzeige: "Festung" },
  { wert: "dorf", anzeige: "Dorf" },
  { wert: "sonstiges", anzeige: "Sonstiges" },
];

// ---------- Der Blick ----------

/** Mitte des Blicks und Vergrößerung. Bei 1 passt die ganze Karte ins Fenster. */
export type Blick = { x: number; y: number; zoom: number };
export type Fenster = { breite: number; hoehe: number; /** Breite durch Höhe des Bildes. */ form: number };
export const ANFANG: Blick = { x: GANZ / 2, y: GANZ / 2, zoom: 1 };

const zwischen = (n: number, von: number, bis: number) => Math.min(bis, Math.max(von, n));

/** Wo das Bild im Fenster liegt, in Pixeln. */
export function lage(b: Blick, f: Fenster): { links: number; oben: number; breite: number; hoehe: number } {
  const breite = Math.min(f.breite, f.hoehe * f.form) * b.zoom;
  const hoehe = breite / f.form;
  return { breite, hoehe, links: f.breite / 2 - (b.x / GANZ) * breite, oben: f.hoehe / 2 - (b.y / GANZ) * hoehe };
}

/** Hält die Karte im Fenster: Ist sie größer, bleibt es gefüllt, sonst liegt sie in der Mitte. */
export function halte(b: Blick, f: Fenster): Blick {
  const zoom = zwischen(b.zoom, 1, NAEHE_MAX);
  const l = lage({ ...b, zoom }, f);
  const achse = (n: number, fenster: number, bild: number) => {
    const halb = (fenster / 2 / (bild || 1)) * GANZ;
    return halb >= GANZ / 2 ? GANZ / 2 : zwischen(n, halb, GANZ - halb);
  };
  return { x: achse(b.x, f.breite, l.breite), y: achse(b.y, f.hoehe, l.hoehe), zoom };
}

/** Vergrößert so, dass der Punkt unter dem Zeiger liegen bleibt. */
export function naeher(b: Blick, f: Fenster, faktor: number, px = f.breite / 2, py = f.hoehe / 2): Blick {
  const zoom = zwischen(b.zoom * faktor, 1, NAEHE_MAX);
  const [vor, nach] = [lage(b, f), lage({ ...b, zoom }, f)];
  const [ux, uy] = [(px - vor.links) / vor.breite, (py - vor.oben) / vor.hoehe];
  return halte({ x: (ux + (f.breite / 2 - px) / nach.breite) * GANZ, y: (uy + (f.hoehe / 2 - py) / nach.hoehe) * GANZ, zoom }, f);
}

export function schiebe(b: Blick, f: Fenster, dx: number, dy: number): Blick {
  const l = lage(b, f);
  return halte({ ...b, x: b.x - (dx / l.breite) * GANZ, y: b.y - (dy / l.hoehe) * GANZ }, f);
}

/** Welche Stelle der Karte unter diesem Punkt des Fensters liegt, immer auf dem Bild. */
export function stelle(b: Blick, f: Fenster, px: number, py: number): { x: number; y: number } {
  const l = lage(b, f);
  return { x: Math.round(zwischen(((px - l.links) / l.breite) * GANZ, 0, GANZ)), y: Math.round(zwischen(((py - l.oben) / l.hoehe) * GANZ, 0, GANZ)) };
}

// ---------- Flächen ----------

type Punkt = [number, number];
const punkte = (ring: string): Punkt[] => ring.split(" ").map((p) => p.split(",").map(Number) as Punkt).filter((p) => p.length === 2 && p.every(Number.isFinite));
const inhalt = (r: Punkt[]) => Math.abs(r.reduce((s, [x, y], i) => { const [a, b] = r[(i + 1) % r.length]; return s + x * b - a * y; }, 0)) / 2;

function rand([px, py]: Punkt, r: Punkt[]): number {
  let [innen, nah] = [false, Infinity];
  for (let i = 0, j = r.length - 1; i < r.length; j = i++) {
    const [[ax, ay], [bx, by]] = [r[i], r[j]];
    if (ay > py !== by > py && px < ((bx - ax) * (py - ay)) / (by - ay) + ax) innen = !innen;
    const [dx, dy] = [bx - ax, by - ay];
    const t = dx || dy ? zwischen(((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy), 0, 1) : 0;
    nah = Math.min(nah, Math.hypot(px - ax - t * dx, py - ay - t * dy));
  }
  return innen ? nah : -nah;
}

/** Wo Name und Wappen stehen: so weit wie möglich weg von jeder Grenze der größten Fläche. */
export function mitte(umriss: string[] | undefined): { x: number; y: number; platz: number } | null {
  const r = (umriss ?? []).map(punkte).filter((p) => p.length > 2).sort((a, b) => inhalt(b) - inhalt(a))[0];
  if (!r) return null;
  const [xs, ys] = [r.map((p) => p[0]), r.map((p) => p[1])];
  let [x, y] = [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2];
  let platz = rand([x, y], r);
  let [bx, by] = [(Math.max(...xs) - Math.min(...xs)) / 2, (Math.max(...ys) - Math.min(...ys)) / 2];
  // Erst grob über die ganze Fläche, dann immer feiner um die beste Stelle.
  for (let runde = 0; runde < 5; runde++) {
    const [cx, cy] = [x, y];
    for (let i = -6; i <= 6; i++)
      for (let j = -6; j <= 6; j++) {
        const p: Punkt = [cx + (bx * i) / 6, cy + (by * j) / 6];
        const d = rand(p, r);
        if (d > platz) [x, y, platz] = [p[0], p[1], d];
      }
    [bx, by] = [bx / 4, by / 4];
  }
  return { x: Math.round(x), y: Math.round(y), platz: Math.max(0, Math.round(platz)) };
}

/** So groß stehen Zeichen und Schrift auf einer Karte dieser Breite: auf einer schmalen kleiner. */
export const massstab = (breite: number) => zwischen(breite / 1000, 0.62, 1);

type Kasten = [number, number, number, number];
/** Wo die Namen der Provinzen stehen: nahe der Mitte, aber möglichst nicht unter
    einem Ort, einer Figur oder einem anderen Namen. Gerechnet wird in Pixeln der ganzen Karte. */
export function namensplaetze(provinzen: { id: string; name: string; umriss: string[] }[], dinge: { x: number; y: number; name: string }[], breite: number, hoehe: number): Map<string, { x: number; y: number }> {
  const s = massstab(breite);
  const [px, py] = [breite / GANZ, hoehe / GANZ];
  // Je Zeichen sein Bild und darunter der Name.
  const kaesten = dinge.map((o): Kasten => { const h = Math.max(21, o.name.length * 3.8) * s; return [o.x * px - h, o.y * py - 23 * s, o.x * px + h, o.y * py + 38 * s]; });
  const aus = new Map<string, { x: number; y: number }>();
  for (const p of provinzen) {
    const n = namensplatz(p.umriss, p.name.length * 5.5 * s, 12 * s, kaesten, breite, hoehe);
    if (!n) continue;
    aus.set(p.id, n);
    kaesten.push([n.x * px - p.name.length * 5.5 * s, n.y * py - 12 * s, n.x * px + p.name.length * 5.5 * s, n.y * py + 12 * s]);
  }
  return aus;
}
function namensplatz(umriss: string[], halb: number, hoch: number, kaesten: Kasten[], breite: number, hoehe: number): { x: number; y: number } | null {
  const m = mitte(umriss);
  if (!m) return null;
  const ringe = umriss.map(punkte).filter((r) => r.length > 2);
  const [px, py] = [breite / GANZ, hoehe / GANZ];
  let [beste, note] = [m as { x: number; y: number }, Infinity];
  for (let i = -4; i <= 4; i++)
    for (let j = -8; j <= 8; j++) {
      const p = { x: m.x + (i * 15) / px, y: m.y + (j * 12) / py };
      if (!ringe.some((r) => rand([p.x, p.y], r) > 0)) continue;
      const [mx, my] = [p.x * px, p.y * py];
      const verdeckt = kaesten.reduce((s, [a, b, c, d]) => s + Math.max(0, Math.min(mx + halb, c) - Math.max(mx - halb, a)) * Math.max(0, Math.min(my + hoch, d) - Math.max(my - hoch, b)), 0);
      // Über den Rand der Karte hinaus wäre er abgeschnitten.
      const draussen = Math.max(0, halb - mx) + Math.max(0, mx + halb - breite);
      const n = verdeckt + draussen * 20 + Math.hypot(i * 15, j * 12);
      if (n < note) [beste, note] = [p, n];
    }
  return { x: Math.round(beste.x), y: Math.round(beste.y) };
}

export const pfad = (umriss: string[] | undefined) => (umriss ?? []).map((r) => `M${r}Z`).join("");

export const einwohner = (n: number | undefined) => (n ? `${n.toLocaleString("de-DE")} Einwohner` : "Einwohnerzahl unbekannt");
export const stichpunkte = (text: string | undefined) => (text ?? "").split("\n").map((s) => s.trim()).filter(Boolean);

// ---------- Ändern ----------

export const karteVon = (k: Kampagne): Landkarte | undefined => k.karten?.[0];
export const neueKarte = (bild: string): Landkarte => ({ id: neueZeile(), name: "Karte", bild });
export const mitKarte = (k: Kampagne, tu: (x: Landkarte) => Landkarte): Kampagne => ({ ...k, karten: (k.karten ?? []).map((x, i) => (i ? x : tu(x))) });

type Teile = { kartenbesitzer: Kartenbesitzer; provinzen: Kartenprovinz; orte: Kartenort; pins: Kartenpin; wege: Weg; reisearten: Reiseart; zuschlaege: Zuschlag };
export const lege = <T extends keyof Teile>(x: Landkarte, teil: T, z: Teile[T]): Landkarte => ({ ...x, [teil]: [...(x[teil] ?? []), z] });
export const setze = <T extends keyof Teile>(x: Landkarte, teil: T, id: string, neu: Partial<Teile[T]>): Landkarte => ({ ...x, [teil]: (x[teil] ?? []).map((z) => (z.id === id ? { ...z, ...neu } : z)) });
export const nimm = <T extends keyof Teile>(x: Landkarte, teil: T, id: string): Landkarte => ({ ...x, [teil]: ((x[teil] ?? []) as Teile[T][]).filter((z) => z.id !== id) });

/** Eine Provinz bekommt einen anderen Besitzer. Der Wechsel wird mit dem Tag der Handlung notiert. */
export function wechsle(k: Kampagne, provinz: string, nach: string, jetzt = Date.now()): Kampagne {
  return mitKarte(k, (x) => {
    const p = x.provinzen?.find((z) => z.id === provinz);
    if (!p || (p.besitzer ?? "") === nach) return x;
    return { ...setze(x, "provinzen", provinz, { besitzer: nach }), wechsel: [...(x.wechsel ?? []), { id: neueZeile(), am: jetzt, tag: k.heute ?? "", provinz, von: p.besitzer ?? "", nach }] };
  });
}
/** Ein gelöschter Besitzer hält nichts mehr. */
export const ohneBesitzer = (x: Landkarte, id: string): Landkarte => ({ ...nimm(x, "kartenbesitzer", id), provinzen: (x.provinzen ?? []).map((p) => (p.besitzer === id ? { ...p, besitzer: "" } : p)) });

export const WEGARTEN = [
  { wert: "strasse", anzeige: "Straße" },
  { wert: "pfad", anzeige: "Pfad" },
  { wert: "gebirge", anzeige: "Gebirge" },
  { wert: "wasserweg", anzeige: "Wasserweg" },
  { wert: "see", anzeige: "See" },
  { wert: "luft", anzeige: "Luft" },
] as const;
/** Ein Weg nennt einen Ort mit `id` oder mit der Kennung aus der Lieferung. */
export const findeOrt = (x: Landkarte, wer: string | undefined) => (wer ? x.orte?.find((o) => o.id === wer || o.kennung === wer) : undefined);
/** Mit einem Ort gehen auch die Wege dorthin. */
export function ohneOrt(x: Landkarte, id: string): Landkarte {
  return { ...nimm(x, "orte", id), wege: (x.wege ?? []).filter((w) => findeOrt(x, w.von)?.id !== id && findeOrt(x, w.nach)?.id !== id) };
}

/** Was die Spielleitung sieht: alles, Verdecktes ist gekennzeichnet. Was
    Spieler bekommen, baut nur der Kern. */
export const alles = (x: Landkarte): Landkartensicht => ({
  id: x.id,
  name: x.name ?? "",
  bild: x.bild ?? "",
  ortszeichen: (x.ortszeichen ?? []).map((z) => ({ id: z.id, bild: z.bild ?? "" })),
  kartenbesitzer: (x.kartenbesitzer ?? []).map((b) => ({ id: b.id, name: b.name ?? "", farbe: b.farbe ?? "", wappen: b.wappen ?? "" })),
  provinzen: (x.provinzen ?? []).map((p) => ({ id: p.id, name: p.name ?? "", besitzer: p.besitzer ?? "", umriss: p.umriss ?? [], verborgen: !p.offen })),
  orte: (x.orte ?? []).map((o) => ({ id: o.id, name: o.name ?? "", art: o.art ?? "", einwohner: o.einwohner, stichpunkte: o.stichpunkte, artikel: o.artikel, x: o.x ?? 0, y: o.y ?? 0, verborgen: !o.offen })),
  pins: (x.pins ?? []).map((p) => ({ id: p.id, name: p.name ?? "", bild: p.bild ?? "", x: p.x ?? 0, y: p.y ?? 0, verborgen: !p.offen })),
});
export const bilderVon = (s: Landkartensicht) => [s.bild, ...s.ortszeichen.map((z) => z.bild), ...s.kartenbesitzer.map((b) => b.wappen), ...s.pins.map((p) => p.bild)];
