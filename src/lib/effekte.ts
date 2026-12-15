// Bewegte Effekte über einem Hintergrundbild zeichnen: Nebel, Funken,
// Blitze und Ähnliches. Alles hier hängt nur von der Zeit ab und merkt sich
// nichts: Dieselbe Sekunde ergibt dasselbe Bild. Das hält den Baustein
// einfach und lässt ihn sich prüfen.
//
// Orte stehen in Prozent des Bildes. `bildflaeche` rechnet aus, wo das Bild
// auf der Zeichenfläche liegt, damit die Effekte bei jeder Fenstergröße an
// derselben Stelle des Bildes bleiben.
//
// Manche Arten bewegen einen Teil des Bildes selbst (Beben, Wehen, Schweben
// und Ähnliches). Sie bekommen das Bild als Quelle und malen den Teil
// verschoben darüber, mit weichem Rand. Eigene Ebenen-Bilder liegen in einem
// Ordner neben dem Bild (`<Bild>.ebenen`).

export const EFFEKTARTEN = [
  { wert: "nebel", anzeige: "Nebel (zieht oder pendelt)" },
  { wert: "staub", anzeige: "Schwebstaub (treibt, steigt oder fällt)" },
  { wert: "puls", anzeige: "Licht (pulsiert)" },
  { wert: "glut", anzeige: "Glut mit Funken" },
  { wert: "flamme", anzeige: "Flamme (züngelt)" },
  { wert: "rauch", anzeige: "Rauch (steigt auf)" },
  { wert: "magie", anzeige: "Magie (baut sich auf, vergeht)" },
  { wert: "schatten", anzeige: "Schatten (treiben im Feld)" },
  { wert: "ranken", anzeige: "Schattenranken (winden sich)" },
  { wert: "schimmer", anzeige: "Schimmer (läuft eine Strecke entlang)" },
  { wert: "lichter", anzeige: "Lichter (blinzeln einzeln)" },
  { wert: "lauflicht", anzeige: "Lauflicht (der Reihe nach)" },
  { wert: "blitz", anzeige: "Blitz mit Nachglühen" },
  { wert: "baender", anzeige: "Bänder (fließen durchs Feld)" },
  { wert: "wellen", anzeige: "Wellen im Wasser" },
  { wert: "ring", anzeige: "Ring (Druckwelle breitet sich aus)" },
  { wert: "bahn", anzeige: "Bahn (etwas treibt durchs Bild)" },
  { wert: "flug", anzeige: "Flug (Figur fliegt eine Strecke)" },
  { wert: "kreisflug", anzeige: "Kreisflug (Figur kreist im Feld)" },
  { wert: "glanz", anzeige: "Glanz (kurzes Aufblitzen)" },
  { wert: "sternschnuppen", anzeige: "Sternschnuppen (einzeln oder als Schauer)" },
  { wert: "kegel", anzeige: "Lichtkegel (schwenkt)" },
  { wert: "daemmerung", anzeige: "Dämmerung (dunkelt langsam nach)" },
  { wert: "windstoss", anzeige: "Windstoß (andere können sich koppeln)" },
  { wert: "beben", anzeige: "Beben (Bildteil ruckelt)" },
  { wert: "verzerrung", anzeige: "Verzerrung (Bildteil wabert oder atmet)" },
  { wert: "wehen", anzeige: "Wehen (Stoff, Haar, Pflanzen im Wind)" },
  { wert: "schweben", anzeige: "Schweben (Bildteil hebt und senkt sich)" },
  { wert: "drehen", anzeige: "Drehen (Bildteil dreht sich kurz)" },
  { wert: "lidschlag", anzeige: "Lidschlag (Auge schließt sich kurz)" },
  { wert: "silhouette", anzeige: "Silhouette (formt sich und zerfällt)" },
  { wert: "ebene", anzeige: "Ebenen-Bild (eigenes Bild darüber)" },
  { wert: "ruhe", anzeige: "Ruhige Zone (dämpft Effekte)" },
] as const;
export type Effektart = (typeof EFFEKTARTEN)[number]["wert"];

export const MISCHUNGEN = [
  { wert: "", anzeige: "Wie die Art es vorsieht" },
  { wert: "aufhellen", anzeige: "Aufhellen (addiert Licht)" },
  { wert: "bildschirm", anzeige: "Bildschirm (hellt weich auf)" },
  { wert: "abdunkeln", anzeige: "Abdunkeln (färbt dunkel ein)" },
  { wert: "normal", anzeige: "Normal (deckt ab)" },
] as const;
export type Mischung = Exclude<(typeof MISCHUNGEN)[number]["wert"], "">;

export const KOPPLUNGEN = [
  { wert: "folgen", anzeige: "Folgt: so hell wie der andere" },
  { wert: "ausloesen", anzeige: "Wird ausgelöst: läuft, wenn der andere etwas tut" },
  { wert: "verstaerken", anzeige: "Wird verstärkt, solange der andere etwas tut" },
] as const;
export type Kopplung = (typeof KOPPLUNGEN)[number]["wert"];
export type Anker = "links" | "rechts" | "oben" | "unten";

export interface Effekt {
  name: string;
  art: Effektart;
  an: boolean;
  /** Linke obere Ecke und Größe des Feldes in Prozent des Bildes. */
  x: number;
  y: number;
  breite: number;
  hoehe: number;
  /** Bei Strecken (Bahn, Schimmer, Flug, Kegel): das Ende. Sie beginnt bei x, y. */
  zu_x?: number | null;
  zu_y?: number | null;
  /** 0 bis 1 */
  staerke: number;
  /** Sekunden für einen Durchlauf. */
  dauer: number;
  /** Sekunden zwischen zwei Ereignissen. 0: läuft dauernd. */
  alle: number;
  /** So viele Sekunden früher oder später kann ein Ereignis kommen. */
  streuung: number;
  /** Teilchen, Funken oder Lichter. 0: die App wählt. */
  anzahl: number;
  farbe: string;
  // ----- Feineres, alles freiwillig -----
  farbe2?: string | null;
  /** Grad: 0 rechts, 90 abwärts, 180 links, 270 aufwärts. */
  richtung?: number | null;
  pendeln?: boolean | null;
  ausduennen?: number | null;
  duenn_richtung?: number | null;
  form?: string | null;
  auf?: number | null;
  halten?: number | null;
  ab?: number | null;
  wiederholen?: number | null;
  mischung?: Mischung | null;
  ausloeser?: string | null;
  kopplung?: Kopplung | null;
  verzoegerung?: number | null;
  verstaerkung?: number | null;
  ruhezone?: boolean | null;
  winkel?: number | null;
  oeffnung?: number | null;
  weite?: number | null;
  punkte?: [number, number][] | null;
  bild?: string | null;
  anker?: Anker | null;
  [weitere: string]: unknown;
}

/** Wahr bei Arten, die statt eines Feldes eine Strecke haben. */
export const istStrecke = (art: Effektart) => art === "bahn" || art === "schimmer" || art === "flug" || art === "kegel";

/** Arten, die einen Teil des Bildes selbst bewegen. */
const BILDTEILE = new Set<Effektart>(["beben", "verzerrung", "wehen", "schweben", "drehen", "lidschlag"]);
/** Wahr, wenn ein Effekt das Bild oder ein Ebenen-Bild braucht. */
export const brauchtBild = (e: Effekt) => BILDTEILE.has(e.art) || !!e.bild;

/** Arten, die immer in Ereignissen laufen, auch ohne Abstand. */
const EREIGNISARTEN = new Set<Effektart>(["magie", "schimmer", "blitz", "bahn", "glanz", "ring", "flug", "sternschnuppen", "windstoss", "beben", "lidschlag", "silhouette"]);
/** Abstand, den eine Art ohne eigene Angabe nimmt. */
const STANDARD_ALLE: Partial<Record<Effektart, number>> = { blitz: 20, glanz: 10, lidschlag: 6, windstoss: 20, beben: 15, ring: 10 };

/** Ein neuer Effekt mit brauchbaren Anfangswerten. */
export function neuerEffekt(art: Effektart = "nebel"): Effekt {
  const strecke = istStrecke(art);
  return { name: "", art, an: true, x: 40, y: 40, breite: strecke ? 2 : 20, hoehe: strecke ? 0 : 20, zu_x: strecke ? 60 : null, zu_y: strecke ? 60 : null, staerke: 0.5, dauer: 4, alle: 0, streuung: 0, anzahl: 0, farbe: "#ffffff" };
}

/** Wo ein Ebenen-Bild zu einem Hintergrund liegt. */
export function ebenenpfad(bildpfad: string, name: string): string {
  const trenner = bildpfad.includes("\\") ? "\\" : "/";
  return `${bildpfad}.ebenen${trenner}${name}`;
}

// ---------- Feinere Einstellungen für den Editor ----------

export interface Einstellung {
  feld: "farbe2" | "richtung" | "pendeln" | "ausduennen" | "duenn_richtung" | "form" | "auf" | "halten" | "ab" | "wiederholen" | "mischung" | "ausloeser" | "kopplung" | "verzoegerung" | "verstaerkung" | "ruhezone" | "winkel" | "oeffnung" | "weite" | "punkte" | "bild" | "anker";
  anzeige: string;
  typ: "zahl" | "wahl" | "farbe" | "haken" | "punkte" | "text" | "effekt";
  werte?: readonly { wert: string; anzeige: string }[];
  /** Arten, bei denen es etwas bewirkt. Ohne: bei allen. */
  arten?: readonly Effektart[];
  schritt?: number;
  /** Was ohne Angabe gilt, als Hinweis im leeren Feld. */
  leer?: string;
}

const TEILCHEN: Effektart[] = ["nebel", "staub", "rauch", "lichter", "wellen"];
const BEWEGT: Effektart[] = ["beben", "verzerrung", "wehen", "schweben", "drehen", "kreisflug", "ebene", "silhouette", "flug"];

export const EINSTELLUNGEN: readonly Einstellung[] = [
  { feld: "richtung", anzeige: "Richtung (Grad: 0 rechts, 90 ab, 180 links, 270 auf)", typ: "zahl", schritt: 5, arten: ["nebel", "staub", "rauch", "sternschnuppen", "lauflicht", "windstoss"] },
  { feld: "pendeln", anzeige: "Pendelt hin und her statt durchzuziehen", typ: "haken", arten: ["nebel"] },
  { feld: "ausduennen", anzeige: "Dünnt aus (0 bis 1)", typ: "zahl", schritt: 0.1, arten: TEILCHEN },
  { feld: "duenn_richtung", anzeige: "… zur Seite (Grad)", typ: "zahl", schritt: 5, arten: TEILCHEN, leer: "0" },
  {
    feld: "form",
    anzeige: "Form",
    typ: "wahl",
    werte: [
      { wert: "herzschlag", anzeige: "Herzschlag (doppelt)" },
      { wert: "wabern", anzeige: "Wabern" },
      { wert: "atmen", anzeige: "Atmen" },
      { wert: "fledermaus", anzeige: "Fledermaus" },
      { wert: "vogel", anzeige: "Vogel" },
      { wert: "welle", anzeige: "Welle (läuft durch)" },
      { wert: "bleibt", anzeige: "Bleibt bis zum Ende" },
    ],
    arten: ["puls", "glanz", "verzerrung", "flug", "kreisflug", "lauflicht"],
  },
  { feld: "farbe2", anzeige: "Zweite Farbe (wechselt dahin)", typ: "farbe", arten: ["puls", "glanz", "magie", "lauflicht", "ring", "flamme", "lichter"] },
  { feld: "auf", anzeige: "Aufblenden (Sekunden)", typ: "zahl", schritt: 0.1 },
  { feld: "halten", anzeige: "Halten (Sekunden)", typ: "zahl", schritt: 0.1 },
  { feld: "ab", anzeige: "Abblenden (Sekunden)", typ: "zahl", schritt: 0.1 },
  { feld: "wiederholen", anzeige: "Blinkt je Ereignis … mal", typ: "zahl", schritt: 1, leer: "1" },
  { feld: "weite", anzeige: "Weite oder Größe (% der Bildhöhe)", typ: "zahl", schritt: 0.1, arten: [...BEWEGT, "lauflicht"] },
  { feld: "winkel", anzeige: "Winkel (Grad)", typ: "zahl", schritt: 1, arten: ["drehen", "kegel"] },
  { feld: "oeffnung", anzeige: "Öffnung des Kegels (Grad)", typ: "zahl", schritt: 1, arten: ["kegel"] },
  {
    feld: "anker",
    anzeige: "Hängt fest an",
    typ: "wahl",
    werte: [
      { wert: "links", anzeige: "Links" },
      { wert: "rechts", anzeige: "Rechts" },
      { wert: "oben", anzeige: "Oben" },
      { wert: "unten", anzeige: "Unten" },
    ],
    arten: ["wehen", "drehen"],
  },
  { feld: "punkte", anzeige: "Feste Punkte (x, y; x, y …)", typ: "punkte", arten: ["lauflicht", "lichter"] },
  { feld: "bild", anzeige: "Ebenen-Bild (Dateiname im Ordner „.ebenen“)", typ: "text", arten: ["ebene", "silhouette", "flug", "kreisflug", "beben", "verzerrung", "wehen", "schweben", "drehen"] },
  { feld: "mischung", anzeige: "Mischart", typ: "wahl", werte: MISCHUNGEN.filter((m) => m.wert !== "") },
  { feld: "ausloeser", anzeige: "Hängt an Effekt", typ: "effekt" },
  { feld: "kopplung", anzeige: "Art der Kopplung", typ: "wahl", werte: KOPPLUNGEN },
  { feld: "verzoegerung", anzeige: "Verzögerung (Sekunden)", typ: "zahl", schritt: 0.1 },
  { feld: "verstaerkung", anzeige: "Verstärkung (0 bis 5)", typ: "zahl", schritt: 0.1, leer: "1" },
  { feld: "ruhezone", anzeige: "In der ruhigen Zone dämpfen", typ: "haken" },
];

/** Die feineren Einstellungen, die bei einer Art etwas bewirken. */
export const einstellungenFuer = (art: Effektart) => EINSTELLUNGEN.filter((s) => !s.arten || s.arten.includes(art));

// ---------- Rechnen ----------

/** Wo das Bild auf der Zeichenfläche liegt, in Bildpunkten. */
export interface Flaeche {
  x: number;
  y: number;
  b: number;
  h: number;
}

/** Rechnet aus, wo ein Bild liegt, das seine Fläche füllt („cover“) oder ganz hineinpasst („contain“). */
export function bildflaeche(flaechenbreite: number, flaechenhoehe: number, bildbreite: number, bildhoehe: number, passung: "cover" | "contain" = "cover"): Flaeche {
  if (!(bildbreite > 0) || !(bildhoehe > 0)) return { x: 0, y: 0, b: flaechenbreite, h: flaechenhoehe };
  const fx = flaechenbreite / bildbreite;
  const fy = flaechenhoehe / bildhoehe;
  const f = passung === "cover" ? Math.max(fx, fy) : Math.min(fx, fy);
  const b = bildbreite * f;
  const h = bildhoehe * f;
  return { x: (flaechenbreite - b) / 2, y: (flaechenhoehe - h) / 2, b, h };
}

/** Eine feste Zufallszahl zwischen 0 und 1 zu einer Zahl. */
export function zufall(n: number): number {
  const s = Math.sin(n * 127.1 + 311.7) * 43758.5453123;
  return s - Math.floor(s);
}

/**
 * Wo ein wiederkehrendes Ereignis gerade steht. Liefert den Fortschritt von
 * 0 bis 1 und die laufende Nummer, oder nichts, wenn gerade Pause ist. Ohne
 * Abstand (`alle` = 0) läuft es dauernd im Kreis. `laenge` ist, wie lange
 * ein Ereignis dauert, wenn das nicht `dauer` ist (bei gekoppelten Effekten:
 * Der Takt kommt vom anderen, die Länge vom eigenen).
 */
export function ereignis(t: number, alle: number, streuung: number, dauer: number, kennung: number, laenge = dauer): { p: number; k: number } | null {
  const d = Math.max(0.05, dauer);
  const l = Math.max(0.05, laenge);
  if (!(alle > 0)) {
    const k = Math.floor(t / d);
    const p = (t - k * d) / l;
    return p >= 0 && p < 1 ? { p, k } : null;
  }
  const periode = Math.max(alle, d);
  // Jeder Effekt beginnt an anderer Stelle, damit nicht alles zugleich losgeht.
  const versatz = zufall(kennung * 3.7 + 1) * periode * 0.6;
  const jetzt = Math.floor((t - versatz) / periode);
  const rueck = Math.min(6, 1 + Math.ceil(l / periode));
  for (let k = jetzt; k >= jetzt - rueck; k--) {
    const beginn = versatz + k * periode + zufall(k * 7.13 + kennung) * 2 * Math.min(streuung, periode / 2);
    const p = (t - beginn) / l;
    if (p >= 0 && p < 1) return { p, k };
  }
  return null;
}

/** Wie lange ein Ereignis dauert: mit Auf-, Halte- und Abblendzeit deren Summe. */
export function wirksameDauer(e: Effekt): number {
  const teil = (e.auf ?? 0) + (e.halten ?? 0) + (e.ab ?? 0);
  return teil > 0 ? teil * Math.max(1, e.wiederholen ?? 1) : Math.max(0.05, e.dauer);
}

const glatt = (q: number) => {
  const x = Math.min(1, Math.max(0, q));
  return x * x * (3 - 2 * x);
};

/**
 * Wie hell ein Ereignis bei Fortschritt `p` ist, von 0 bis 1: weich auf und
 * ab, mit Auf-, Halte- und Abblendzeit, als Herzschlag oder mehrfach.
 */
export function huelle(e: Effekt, p: number): number {
  if (!(p >= 0 && p < 1)) return 0;
  const n = Math.max(1, Math.round(e.wiederholen ?? 1));
  const q = (p * n) % 1;
  const teil = (e.auf ?? 0) + (e.halten ?? 0) + (e.ab ?? 0);
  if (teil > 0) {
    const s = q * teil;
    const auf = e.auf ?? 0;
    const halten = e.halten ?? 0;
    if (s < auf) return glatt(s / auf);
    if (s < auf + halten) return 1;
    return 1 - glatt((s - auf - halten) / Math.max(0.0001, e.ab ?? 0));
  }
  if (e.form === "herzschlag") {
    if (q < 0.3) return Math.sin((Math.PI * q) / 0.3);
    if (q >= 0.4 && q < 0.7) return 0.7 * Math.sin((Math.PI * (q - 0.4)) / 0.3);
    return 0;
  }
  return Math.sin(Math.PI * q);
}

function rgb(hex: string): [number, number, number] {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : [255, 255, 255];
}

function farbe(hex: string, deckkraft: number): string {
  const [r, g, b] = rgb(hex);
  return `rgba(${r},${g},${b},${Math.max(0, Math.min(1, deckkraft)).toFixed(3)})`;
}

/** Mischt zwei Farben: 0 ist die erste, 1 die zweite. */
export function farbmischung(a: string, b: string, q: number): string {
  const x = rgb(a);
  const y = rgb(b);
  const t = Math.min(1, Math.max(0, q));
  return "#" + x.map((v, i) => Math.round(v + (y[i] - v) * t).toString(16).padStart(2, "0")).join("");
}

/** Die Farbe eines Effekts bei Fortschritt `q`: mit zweiter Farbe ein Übergang. */
const farbeBei = (e: Effekt, q: number) => (e.farbe2 ? farbmischung(e.farbe, e.farbe2, q) : e.farbe);

type Stift = CanvasRenderingContext2D;
const TAU = Math.PI * 2;
const GRAD = Math.PI / 180;

/** Ein Richtungspfeil der Länge 1 aus Grad. */
function pfeil(grad: number): [number, number] {
  return [Math.cos(grad * GRAD), Math.sin(grad * GRAD)];
}

/** Ein weicher Lichtfleck, in der Mitte am kräftigsten. */
function fleck(c: Stift, x: number, y: number, rx: number, ry: number, hex: string, deckkraft: number) {
  if (deckkraft <= 0.003 || rx <= 0 || ry <= 0) return;
  c.save();
  c.translate(x, y);
  c.scale(1, ry / rx);
  const g = c.createRadialGradient(0, 0, 0, 0, 0, rx);
  g.addColorStop(0, farbe(hex, deckkraft));
  g.addColorStop(0.5, farbe(hex, deckkraft * 0.45));
  g.addColorStop(1, farbe(hex, 0));
  c.fillStyle = g;
  c.beginPath();
  c.arc(0, 0, rx, 0, TAU);
  c.fill();
  c.restore();
}

/** Ein kleiner Stern aus zwei gekreuzten Strahlen. */
function stern(c: Stift, x: number, y: number, r: number, hex: string, deckkraft: number) {
  fleck(c, x, y, r, r, hex, deckkraft);
  fleck(c, x, y, r * 2.6, r * 0.22, hex, deckkraft * 0.8);
  fleck(c, x, y, r * 0.22, r * 2.6, hex, deckkraft * 0.8);
}

interface Feld {
  x: number;
  y: number;
  b: number;
  h: number;
  /** Ein Prozent der Bildhöhe in Bildpunkten: das Maß für Größen. */
  s: number;
}

/** Das Hintergrundbild als Quelle für Arten, die einen Bildteil bewegen. */
export interface Bildquelle {
  bild: CanvasImageSource;
  b: number;
  h: number;
}

/** Eine Hilfsfläche zum Zeichnen. */
export interface Hilfsflaeche {
  flaeche: CanvasImageSource;
  c: Stift;
}

export interface Zeichenwahl {
  /** Nur Effekte dieser Mischart zeichnen. "" sind die übrigen. Ohne: alle. */
  mischung?: Mischung | "";
  /** Das Hintergrundbild, für Arten, die einen Bildteil bewegen. */
  quelle?: Bildquelle | null;
  /** Holt ein geladenes Ebenen-Bild; noch nicht geladen: nichts. */
  ebene?: (name: string) => Bildquelle | null;
  /** Gibt eine Hilfsfläche in der Größe zurück, für weiche Ränder. */
  hilfe?: (schluessel: string, b: number, h: number) => Hilfsflaeche | null;
}

/** Was ein Zeichner über seinen Augenblick weiß. */
interface Lage {
  t: number;
  f: Feld;
  nr: number;
  bild: Flaeche;
  /** Das aktuelle Ereignis, wenn der Effekt gekoppelt ist, nach dem Takt des anderen. */
  ev: (laenge?: number, standardAlle?: number, zeitdauer?: number) => { p: number; k: number } | null;
  /** 1 oder mehr, solange ein verstärkender Auslöser etwas tut. */
  schub: number;
  wahl: Zeichenwahl;
}

/** Setzt „aufhellen“, außer der Effekt soll normal decken. */
function hell(c: Stift, e: Effekt) {
  c.globalCompositeOperation = e.mischung === "normal" ? "source-over" : "lighter";
}

/** Wie dünn Teilchen an einer Stelle sind, von 0 bis 1. */
function dichte(e: Effekt, f: Feld, x: number, y: number): number {
  const stark = e.ausduennen ?? 0;
  if (!(stark > 0)) return 1;
  const [dx, dy] = pfeil(e.duenn_richtung ?? 0);
  const u = ((x - f.x - f.b / 2) / Math.max(1, f.b / 2)) * dx + ((y - f.y - f.h / 2) / Math.max(1, f.h / 2)) * dy;
  return 1 - stark * Math.min(1, Math.max(0, (u + 1) / 2));
}

type Male = (qx: number, qy: number, qb: number, qh: number, zx: number, zy: number, zb: number, zh: number) => void;

/**
 * Malt einen Teil des Bildes (oder ein Ebenen-Bild) bewegt über das Bild.
 * `malen` bekommt einen Stift, dessen Ursprung die linke obere Ecke des
 * Feldes ist, und `male`: Quelle in Anteilen des Feldes (0 bis 1), Ziel in
 * Bildpunkten. Ein Bildteil bekommt einen weichen Rand, damit man keine
 * Kante sieht.
 */
function bildstueck(c: Stift, e: Effekt, z: Lage, malen: (s: Stift, male: Male) => void, rand = 0.18): boolean {
  const { f, wahl } = z;
  const ebene = e.bild ? (wahl.ebene?.(e.bild) ?? null) : null;
  if (e.bild && !ebene) return false;
  const q = ebene ?? wahl.quelle;
  if (!q || !(q.b > 0) || !(q.h > 0)) return false;
  const sx = ebene ? 0 : (e.x / 100) * q.b;
  const sy = ebene ? 0 : (e.y / 100) * q.h;
  const sb = ebene ? q.b : (e.breite / 100) * q.b;
  const sh = ebene ? q.h : (e.hoehe / 100) * q.h;
  const mit = (s: Stift): Male => (qx, qy, qb, qh, zx, zy, zb, zh) => {
    if (qb <= 0 || qh <= 0 || zb <= 0 || zh <= 0) return;
    s.drawImage(q.bild, sx + qx * sb, sy + qy * sh, qb * sb, qh * sh, zx, zy, zb, zh);
  };
  if (ebene) {
    // Ein Ebenen-Bild bringt seinen Rand selbst mit.
    c.save();
    c.translate(f.x, f.y);
    malen(c, mit(c));
    c.restore();
    return true;
  }
  const b = Math.max(1, Math.min(4096, Math.round(f.b)));
  const h = Math.max(1, Math.min(4096, Math.round(f.h)));
  const hilfe = wahl.hilfe?.(`teil${z.nr}`, b, h);
  if (!hilfe) return false;
  const o = hilfe.c;
  o.save();
  o.globalCompositeOperation = "source-over";
  o.globalAlpha = 1;
  o.clearRect(0, 0, b, h);
  o.scale(b / Math.max(1, f.b), h / Math.max(1, f.h));
  malen(o, mit(o));
  o.restore();
  weicherRand(o, b, h, rand);
  c.drawImage(hilfe.flaeche, f.x, f.y, f.b, f.h);
  return true;
}

/** Lässt den Inhalt einer Hilfsfläche zum Rand hin weich auslaufen. */
function weicherRand(o: Stift, b: number, h: number, rand: number) {
  const rb = Math.min(0.49, Math.max(0.001, (rand * Math.min(b, h)) / b));
  const rh = Math.min(0.49, Math.max(0.001, (rand * Math.min(b, h)) / h));
  o.save();
  o.globalCompositeOperation = "destination-in";
  const quer = o.createLinearGradient(0, 0, b, 0);
  quer.addColorStop(0, "rgba(0,0,0,0)");
  quer.addColorStop(rb, "rgba(0,0,0,1)");
  quer.addColorStop(1 - rb, "rgba(0,0,0,1)");
  quer.addColorStop(1, "rgba(0,0,0,0)");
  o.fillStyle = quer;
  o.fillRect(0, 0, b, h);
  const laengs = o.createLinearGradient(0, 0, 0, h);
  laengs.addColorStop(0, "rgba(0,0,0,0)");
  laengs.addColorStop(rh, "rgba(0,0,0,1)");
  laengs.addColorStop(1 - rh, "rgba(0,0,0,1)");
  laengs.addColorStop(1, "rgba(0,0,0,0)");
  o.fillStyle = laengs;
  o.fillRect(0, 0, b, h);
  o.restore();
}

/** Eine kleine Figur mit Flügeln, die schlagen: Fledermaus oder Vogel. */
function figur(c: Stift, e: Effekt, z: Lage, x: number, y: number, winkel: number, groesse: number, schlag: number, deckkraft: number) {
  const ebene = e.bild ? (z.wahl.ebene?.(e.bild) ?? null) : null;
  c.save();
  c.translate(x, y);
  // Nach links fliegend wird gespiegelt, damit die Figur nicht kopfüber fliegt.
  const links = Math.cos(winkel) < 0;
  c.rotate(links ? winkel + Math.PI : winkel);
  if (links) c.scale(-1, 1);
  c.globalAlpha = Math.max(0, Math.min(1, deckkraft));
  if (ebene) {
    const h = (groesse * 2 * ebene.h) / ebene.b;
    c.drawImage(ebene.bild, -groesse, -h / 2 + Math.sin(schlag) * groesse * 0.05, groesse * 2, h);
    c.restore();
    return;
  }
  c.fillStyle = farbe(e.farbe, 1);
  const auf = Math.sin(schlag);
  const g = groesse;
  c.beginPath();
  c.ellipse(0, 0, g * 0.32, g * 0.14, 0, 0, TAU);
  c.fill();
  for (const seite of [-1, 1]) {
    c.beginPath();
    c.moveTo(-g * 0.1, 0);
    if (e.form === "vogel") {
      // Vogel: weich geschwungene Flügel.
      const spitze = seite * g * (0.3 + 0.7 * (0.5 + 0.5 * auf));
      c.quadraticCurveTo(-g * 0.3, spitze * 0.7, -g * 0.2, spitze);
      c.quadraticCurveTo(g * 0.05, spitze * 0.6, g * 0.15, 0);
    } else {
      // Fledermaus: gezackte Flügel.
      const spitze = seite * g * (0.25 + 0.75 * auf);
      c.lineTo(-g * 0.35, spitze);
      c.lineTo(-g * 0.15, spitze * 0.6);
      c.lineTo(0, spitze * 0.85);
      c.lineTo(g * 0.12, spitze * 0.55);
      c.lineTo(g * 0.15, 0);
    }
    c.closePath();
    c.fill();
  }
  c.restore();
}

type Zeichner = (c: Stift, e: Effekt, z: Lage) => void;

const ZEICHNER: Record<Effektart, Zeichner> = {
  nebel(c, e, { t, f, nr }) {
    const n = e.anzahl || 6;
    const [dx, dy] = pfeil(e.richtung ?? 0);
    const laengs = Math.abs(dx) * f.b + Math.abs(dy) * f.h;
    const quer = Math.abs(dy) * f.b + Math.abs(dx) * f.h;
    for (let i = 0; i < n; i++) {
      const z = nr * 17 + i;
      const r = Math.min(f.h, quer) * (0.3 + 0.3 * zufall(z + 5));
      const weg = e.pendeln ? 0.5 + 0.3 * Math.sin((TAU * t) / e.dauer + zufall(z) * TAU) : (zufall(z) + (t / e.dauer) * (0.6 + 0.8 * zufall(z + 9))) % 1;
      const entlang = -r + weg * (laengs + 2 * r) - laengs / 2;
      const seit = quer * (0.3 + 0.55 * zufall(z + 3) - 0.5) + Math.sin(t * 0.11 + i) * quer * 0.04;
      const x = f.x + f.b / 2 + dx * entlang - dy * seit;
      const y = f.y + f.h / 2 + dy * entlang + dx * seit;
      fleck(c, x, y, r * 2.4, r, e.farbe, e.staerke * Math.sin(Math.PI * weg) * dichte(e, f, x, y));
    }
  },
  staub(c, e, { t, f, nr }) {
    hell(c, e);
    const n = e.anzahl || 70;
    const [dx, dy] = pfeil(e.richtung ?? 270);
    const laengs = Math.abs(dx) * f.b + Math.abs(dy) * f.h;
    const quer = Math.abs(dy) * f.b + Math.abs(dx) * f.h;
    for (let i = 0; i < n; i++) {
      const z = nr * 31 + i;
      const p = (zufall(z + 1) + t / (e.dauer * 6 * (0.7 + 0.6 * zufall(z + 2)))) % 1;
      const entlang = (p - 0.5) * laengs;
      const seit = (zufall(z) - 0.5) * quer + Math.sin(t * 0.3 + i) * f.s * 0.8;
      const x = f.x + f.b / 2 + dx * entlang - dy * seit;
      const y = f.y + f.h / 2 + dy * entlang + dx * seit;
      const a = e.staerke * Math.sin(Math.PI * p) * (0.45 + 0.55 * Math.sin(t * 1.3 + i * 2.1)) * dichte(e, f, x, y);
      fleck(c, x, y, f.s * (0.18 + 0.22 * zufall(z + 4)), f.s * (0.18 + 0.22 * zufall(z + 4)), e.farbe, a);
    }
  },
  puls(c, e, z) {
    const { t, f } = z;
    hell(c, e);
    let w: number;
    if (e.alle > 0 || e.ausloeser) {
      const ev = z.ev(wirksameDauer(e));
      if (!ev) return;
      w = huelle(e, ev.p);
    } else if (e.form === "herzschlag") {
      w = huelle(e, (t / e.dauer) % 1);
    } else {
      w = 0.5 + 0.5 * Math.sin((TAU * t) / e.dauer);
    }
    const a = e.staerke * (e.alle > 0 || e.ausloeser ? w : 0.3 + 0.7 * w);
    fleck(c, f.x + f.b / 2, f.y + f.h / 2, f.b / 2, f.h / 2, farbeBei(e, w), a);
  },
  glut(c, e, { t, f, nr }) {
    hell(c, e);
    const glimmen = 0.5 + 0.25 * Math.sin((TAU * t) / e.dauer) + 0.14 * Math.sin(t * 7.3) + 0.09 * Math.sin(t * 13.1);
    fleck(c, f.x + f.b / 2, f.y + f.h * 0.68, f.b / 2, f.h * 0.34, e.farbe, e.staerke * glimmen);
    const periode = e.alle > 0 ? e.alle : 6;
    const leben = e.dauer * 1.5;
    const n = e.anzahl || 3;
    const jetzt = Math.floor(t / periode);
    for (const k of [jetzt, jetzt - 1]) {
      for (let j = 0; j < n; j++) {
        const z = nr * 13 + k * 31 + j;
        const p = (t - (k * periode + zufall(z) * periode * 0.5)) / leben;
        if (p < 0 || p >= 1) continue;
        const x = f.x + f.b / 2 + (zufall(z + 1) - 0.5) * f.b * 0.6 + Math.sin(p * 6 + j) * f.s * 0.9;
        const y = f.y + f.h * 0.7 - p * f.h * 1.3;
        fleck(c, x, y, f.s * 0.32, f.s * 0.32, e.farbe, (1 - p) * Math.min(1, e.staerke * 2));
      }
    }
  },
  flamme(c, e, { t, f, nr }) {
    hell(c, e);
    const n = e.anzahl || 5;
    const kern = e.farbe2 || "#fff2b0";
    const fuss = f.y + f.h;
    fleck(c, f.x + f.b / 2, fuss - f.h * 0.25, f.b * 0.8, f.h * 0.5, e.farbe, e.staerke * (0.35 + 0.1 * Math.sin(t * 9.1 + nr)));
    for (let i = 0; i < n; i++) {
      const z = nr * 71 + i;
      const flackern = 0.75 + 0.25 * Math.sin(t * (5 + 4 * zufall(z)) + i) * Math.sin(t * (2.3 + zufall(z + 1)) + i * 2);
      const hoehe = f.h * (0.55 + 0.45 * zufall(z + 2)) * flackern;
      const mitte = f.x + f.b * (0.5 + (zufall(z + 3) - 0.5) * 0.5);
      const breit = f.b * (0.18 + 0.18 * zufall(z + 4));
      const wiegen = Math.sin(t * (3 + 2 * zufall(z + 5)) + i) * f.b * 0.12;
      const verlauf = c.createLinearGradient(0, fuss, 0, fuss - hoehe);
      verlauf.addColorStop(0, farbe(kern, e.staerke * 0.9));
      verlauf.addColorStop(0.45, farbe(e.farbe, e.staerke * 0.75));
      verlauf.addColorStop(1, farbe(e.farbe, 0));
      c.fillStyle = verlauf;
      c.beginPath();
      c.moveTo(mitte - breit, fuss);
      c.quadraticCurveTo(mitte - breit * 0.9 + wiegen * 0.3, fuss - hoehe * 0.55, mitte + wiegen, fuss - hoehe);
      c.quadraticCurveTo(mitte + breit * 0.9 + wiegen * 0.3, fuss - hoehe * 0.55, mitte + breit, fuss);
      c.closePath();
      c.fill();
    }
  },
  rauch(c, e, { t, f, nr }) {
    const n = e.anzahl || 8;
    const [dx, dy] = pfeil(e.richtung ?? 270);
    const laengs = Math.abs(dx) * f.b + Math.abs(dy) * f.h;
    const quer = Math.abs(dy) * f.b + Math.abs(dx) * f.h;
    const sx = f.x + f.b / 2 - (dx * laengs) / 2;
    const sy = f.y + f.h / 2 - (dy * laengs) / 2;
    for (let i = 0; i < n; i++) {
      const p = (i / n + t / e.dauer) % 1;
      const seit = Math.sin(p * 5 + i * 1.7 + t * 0.2) * quer * 0.28 * p + (zufall(nr * 7 + i) - 0.5) * quer * 0.2;
      const x = sx + dx * p * laengs - dy * seit;
      const y = sy + dy * p * laengs + dx * seit;
      const r = quer * (0.2 + 0.5 * p);
      fleck(c, x, y, r, r * 1.25, e.farbe, e.staerke * 0.7 * Math.sin(Math.PI * p) * (1 - p * 0.4) * dichte(e, f, x, y));
    }
  },
  magie(c, e, z) {
    const { t, f } = z;
    const ev = z.ev();
    if (!ev) return;
    hell(c, e);
    const baut = ev.p < 0.75;
    const g = baut ? ev.p / 0.75 : 1 - (ev.p - 0.75) / 0.25;
    const r = (Math.min(f.b, f.h) / 2) * (baut ? g : 1 + (1 - g) * 0.8);
    const x = f.x + f.b / 2;
    const y = f.y + f.h / 2;
    const ton = farbeBei(e, ev.p);
    fleck(c, x, y, r, r, ton, e.staerke * g);
    fleck(c, x, y, r * 0.35, r * 0.35, "#ffffff", e.staerke * g * 0.8);
    for (let i = 0; i < 3; i++) {
      const w = t * 2.4 + (i * TAU) / 3;
      fleck(c, x + Math.cos(w) * r * 1.2, y + Math.sin(w) * r * 1.2, f.s * 0.25, f.s * 0.25, ton, e.staerke * g * 0.9);
    }
  },
  schatten(c, e, { t, f, nr }) {
    for (let i = 0; i < 3; i++) {
      const w = (TAU * t) / e.dauer + i * 2.1 + nr;
      const x = f.x + f.b * (0.5 + 0.28 * Math.sin(w * (0.7 + 0.2 * i)));
      const y = f.y + f.h * (0.5 + 0.28 * Math.cos(w * (0.5 + 0.15 * i)));
      fleck(c, x, y, f.b * 0.3, f.h * 0.3, e.farbe, e.staerke * (0.55 + 0.3 * Math.sin(w * 1.3)));
    }
  },
  ranken(c, e, { t, f, nr }) {
    const n = e.anzahl || 5;
    c.lineCap = "round";
    c.strokeStyle = farbe(e.farbe, Math.min(1, e.staerke));
    for (let i = 0; i < n; i++) {
      const z = nr * 43 + i;
      const fuss = f.x + f.b * (0.2 + 0.6 * zufall(z));
      const lang = f.h * (0.55 + 0.4 * zufall(z + 1)) * (0.8 + 0.2 * Math.sin((TAU * t) / e.dauer + i));
      const dick = Math.max(1, f.s * (0.5 + 0.5 * zufall(z + 2)));
      const schritte = 18;
      let px = fuss;
      let py = f.y + f.h;
      for (let s = 1; s <= schritte; s++) {
        const u = s / schritte;
        const x = fuss + Math.sin(u * Math.PI * 2.5 + (TAU * t) / (e.dauer * 1.7) + i * 1.9) * f.b * 0.16 * u;
        const y = f.y + f.h - u * lang;
        c.lineWidth = dick * (1 - u * 0.9);
        c.beginPath();
        c.moveTo(px, py);
        c.lineTo(x, y);
        c.stroke();
        px = x;
        py = y;
      }
    }
  },
  schimmer(c, e, z) {
    const { f, bild } = z;
    const ev = z.ev();
    if (!ev) return;
    hell(c, e);
    const zx = bild.x + ((e.zu_x ?? e.x) / 100) * bild.b;
    const zy = bild.y + ((e.zu_y ?? e.y) / 100) * bild.h;
    const x = f.x + (zx - f.x) * ev.p;
    const y = f.y + (zy - f.y) * ev.p;
    const laenge = Math.hypot(zx - f.x, zy - f.y);
    const dick = Math.max(f.s * 0.35, (e.breite / 100) * bild.b * 0.5);
    const a = e.staerke * huelle(e, ev.p);
    c.save();
    c.translate(x, y);
    c.rotate(Math.atan2(zy - f.y, zx - f.x));
    fleck(c, 0, 0, Math.max(dick, laenge * 0.16), dick, e.farbe, a);
    c.restore();
    stern(c, x, y, dick * 0.9, "#ffffff", a * 0.9);
  },
  lichter(c, e, z) {
    const { t, f, nr } = z;
    hell(c, e);
    const alle = e.alle > 0 ? ereignis(t, e.alle, 0, 1.4, nr) : null;
    const gemeinsam = alle ? Math.sin(Math.PI * alle.p) : 0;
    const feste = e.punkte ?? null;
    const n = feste ? feste.length : e.anzahl || 24;
    for (let i = 0; i < n; i++) {
      const k = nr * 41 + i;
      const eigen = ereignis(t, 2.5 + 7 * zufall(k + 2), 1, e.dauer, k);
      const blinzeln = eigen ? Math.sin(Math.PI * eigen.p) : 0;
      const r = f.s * (0.35 + 0.35 * zufall(k + 3));
      const x = feste ? z.bild.x + (feste[i][0] / 100) * z.bild.b : f.x + zufall(k) * f.b;
      const y = feste ? z.bild.y + (feste[i][1] / 100) * z.bild.h : f.y + zufall(k + 1) * f.h;
      const a = e.staerke * Math.min(1, 0.25 + 0.9 * Math.max(blinzeln, gemeinsam)) * dichte(e, f, x, y);
      fleck(c, x, y, r, r, farbeBei(e, blinzeln), a);
    }
  },
  lauflicht(c, e, z) {
    const { f, nr, bild } = z;
    const ev = z.ev(wirksameDauer(e));
    if (!ev) return;
    hell(c, e);
    const feste = e.punkte ?? null;
    let orte: [number, number][];
    if (feste) {
      orte = feste.map(([x, y]) => [bild.x + (x / 100) * bild.b, bild.y + (y / 100) * bild.h]);
    } else {
      // Ohne feste Punkte: zufällige Stellen, der Richtung nach geordnet.
      const [dx, dy] = pfeil(e.richtung ?? 0);
      orte = Array.from({ length: e.anzahl || 12 }, (_, i): [number, number] => [f.x + zufall(nr * 47 + i) * f.b, f.y + zufall(nr * 47 + i + 0.5) * f.h]);
      orte.sort((a, b) => a[0] * dx + a[1] * dy - (b[0] * dx + b[1] * dy));
    }
    const n = orte.length;
    const r = f.s * (e.weite ?? 0.6);
    const bleibt = e.form === "bleibt";
    const breite = Math.max(1.5 / n, 0.12);
    orte.forEach(([x, y], i) => {
      const dran = (i + 0.5) / n;
      let a: number;
      if (bleibt) {
        // Jedes bleibt an, sobald es dran war, bis das Ereignis ausklingt.
        const an = ev.p >= dran * 0.8 ? glatt((ev.p - dran * 0.8) / 0.06) : 0;
        a = an * (ev.p > 0.85 ? 1 - glatt((ev.p - 0.85) / 0.15) : 1);
      } else {
        const abstand = Math.abs(ev.p - dran) / breite;
        a = abstand < 1 ? Math.cos((abstand * Math.PI) / 2) : 0;
      }
      fleck(c, x, y, r, r, farbeBei(e, i / Math.max(1, n - 1)), e.staerke * a);
    });
  },
  blitz(c, e, z) {
    const { f, nr } = z;
    const ev = z.ev(e.dauer, 20);
    if (!ev) return;
    hell(c, e);
    const zuckt = ev.p < 0.2;
    const kraft = zuckt ? (Math.floor(ev.p * 40) % 2 === 0 ? 1 : 0.55) : 0.5 * (1 - (ev.p - 0.2) / 0.8) ** 2;
    fleck(c, f.x + f.b / 2, f.y + f.h * 0.4, f.b * 0.9, f.h * 0.8, e.farbe, e.staerke * kraft * 0.75);
    if (!zuckt) return;
    // Der Blitz selbst: eine gezackte Linie, bei jedem Einschlag eine andere.
    const k = nr * 53 + ev.k * 11;
    let x = f.x + f.b * (0.3 + 0.4 * zufall(k));
    let y = f.y;
    c.strokeStyle = farbe("#ffffff", Math.min(1, e.staerke * 1.2));
    c.lineWidth = Math.max(1, f.s * 0.22);
    c.lineJoin = "round";
    c.shadowColor = e.farbe;
    c.shadowBlur = f.s * 1.5;
    c.beginPath();
    c.moveTo(x, y);
    for (let i = 1; i <= 7; i++) {
      x += (zufall(k + i) - 0.5) * f.b * 0.3;
      y = f.y + (f.h * i) / 7;
      c.lineTo(x, y);
    }
    c.stroke();
    c.shadowBlur = 0;
  },
  baender(c, e, { t, f, nr }) {
    hell(c, e);
    const n = e.anzahl || 3;
    c.lineCap = "round";
    c.lineJoin = "round";
    for (let i = 0; i < n; i++) {
      const z = nr * 19 + i;
      const mitte = f.y + f.h * (0.25 + 0.5 * zufall(z));
      const lauf = t / e.dauer;
      // Der Schein wandert von links nach rechts durch das Band.
      const helligkeit = (zufall(z + 4) + lauf * (0.7 + 0.5 * zufall(z + 5))) % 1;
      const verlauf = c.createLinearGradient(f.x, 0, f.x + f.b, 0);
      const stufen: [number, number][] = [
        [0, 0],
        [Math.max(0.01, helligkeit - 0.3), 0.12],
        [helligkeit, 1],
        [Math.min(0.99, helligkeit + 0.3), 0.12],
        [1, 0],
      ];
      stufen.sort((a, b) => a[0] - b[0]);
      for (const [ort, kraft] of stufen) verlauf.addColorStop(ort, farbe(e.farbe, e.staerke * kraft * Math.sin(Math.PI * Math.min(1, Math.max(0, ort))) ** 0.5));
      c.beginPath();
      for (let u = 0; u <= 40; u++) {
        const a = u / 40;
        const x = f.x + a * f.b;
        const y = mitte + (Math.sin(a * TAU * (0.7 + 0.6 * zufall(z + 1)) - TAU * lauf * 0.5 + i * 2) * 0.65 + Math.sin(a * TAU * 2.1 + lauf * 2 + i) * 0.35) * f.h * 0.22;
        if (u === 0) c.moveTo(x, y);
        else c.lineTo(x, y);
      }
      c.strokeStyle = verlauf;
      const dick = Math.max(1, f.s * (0.25 + 0.35 * zufall(z + 2)));
      // Erst breit und zart, dann schmal und heller: das ergibt einen weichen Rand.
      c.globalAlpha = 0.3;
      c.lineWidth = dick * 4;
      c.stroke();
      c.globalAlpha = 1;
      c.lineWidth = dick;
      c.stroke();
    }
  },
  wellen(c, e, z) {
    const { t, f, nr } = z;
    hell(c, e);
    const n = e.anzahl || 18;
    for (let i = 0; i < n; i++) {
      const k = nr * 23 + i;
      const lang = f.b * (0.02 + 0.05 * zufall(k + 2));
      const x = f.x + zufall(k) * f.b + Math.sin(t * 0.4 + i) * f.s * 0.6;
      const y = f.y + zufall(k + 1) * f.h;
      const a = e.staerke * (0.5 + 0.5 * Math.sin((TAU * t) / e.dauer + i * 1.9)) ** 2 * dichte(e, f, x, y);
      fleck(c, x, y, lang, Math.max(1, f.s * 0.22), e.farbe, a);
    }
    c.lineWidth = Math.max(1, f.s * 0.14);
    const ring = e.alle > 0 || e.ausloeser ? z.ev(4, 0, 4) : null;
    if (ring) {
      const k = nr * 29 + ring.k;
      const r = f.s * (0.5 + 5 * ring.p);
      c.strokeStyle = farbe(e.farbe, e.staerke * (1 - ring.p));
      c.beginPath();
      c.ellipse(f.x + f.b * (0.2 + 0.6 * zufall(k)), f.y + f.h * (0.2 + 0.6 * zufall(k + 1)), r, r * 0.35, 0, 0, TAU);
      c.stroke();
    }
  },
  ring(c, e, z) {
    const { f } = z;
    const ev = z.ev(wirksameDauer(e), 10);
    if (!ev) return;
    hell(c, e);
    const weit = 1 - (1 - ev.p) ** 2;
    const x = f.x + f.b / 2;
    const y = f.y + f.h / 2;
    const ton = farbeBei(e, ev.p);
    const a = e.staerke * (1 - ev.p) ** 1.2;
    if (ev.p < 0.25) fleck(c, x, y, (f.b / 2) * weit * 0.8 + 1, (f.h / 2) * weit * 0.8 + 1, ton, e.staerke * 0.6 * (1 - ev.p / 0.25));
    const rx = Math.max(1, (f.b / 2) * weit);
    const ry = Math.max(1, (f.h / 2) * weit);
    c.strokeStyle = farbe(ton, a * 0.35);
    c.lineWidth = Math.max(1, f.s * 1.6 * (1 - ev.p * 0.6));
    c.beginPath();
    c.ellipse(x, y, rx, ry, 0, 0, TAU);
    c.stroke();
    c.strokeStyle = farbe(ton, a);
    c.lineWidth = Math.max(1, f.s * 0.45 * (1 - ev.p * 0.6));
    c.beginPath();
    c.ellipse(x, y, rx, ry, 0, 0, TAU);
    c.stroke();
  },
  bahn(c, e, z) {
    const { f, bild } = z;
    const ev = z.ev();
    if (!ev) return;
    const zx = bild.x + ((e.zu_x ?? 50) / 100) * bild.b;
    const zy = bild.y + ((e.zu_y ?? 50) / 100) * bild.h;
    const winkel = Math.atan2(zy - f.y, zx - f.x);
    // Das Ding schaukelt quer zu seiner Bahn, wie eine fallende Feder.
    const quer = Math.sin(ev.p * TAU * 3) * f.s * 2.2;
    const x = f.x + (zx - f.x) * ev.p - Math.sin(winkel) * quer;
    const y = f.y + (zy - f.y) * ev.p + Math.cos(winkel) * quer;
    const lang = Math.max(f.s * 1.1, ((e.breite || 1.6) / 100) * bild.b * 0.5);
    const a = Math.max(0.15, e.staerke) * Math.min(1, ev.p * 10, (1 - ev.p) * 10);
    c.save();
    c.translate(x, y);
    c.rotate(winkel + Math.cos(ev.p * TAU * 3) * 0.6);
    c.fillStyle = farbe(e.farbe, a * 0.85);
    c.beginPath();
    c.moveTo(-lang, 0);
    c.quadraticCurveTo(-lang * 0.1, -lang * 0.5, lang, 0);
    c.quadraticCurveTo(-lang * 0.1, lang * 0.34, -lang, 0);
    c.fill();
    c.strokeStyle = farbe(e.farbe, a);
    c.lineWidth = Math.max(1, lang * 0.07);
    c.lineCap = "round";
    c.beginPath();
    c.moveTo(-lang * 1.35, 0);
    c.lineTo(lang * 0.9, 0);
    c.stroke();
    c.restore();
  },
  flug(c, e, z) {
    const { t, f, bild, nr } = z;
    const ev = z.ev();
    if (!ev) return;
    const zx = bild.x + ((e.zu_x ?? 50) / 100) * bild.b;
    const zy = bild.y + ((e.zu_y ?? 50) / 100) * bild.h;
    const winkel = Math.atan2(zy - f.y, zx - f.x);
    // Leichtes Auf und Ab, wie beim Flügelschlag.
    const quer = Math.sin(ev.p * TAU * 2 + nr) * f.s * 1.2;
    const x = f.x + (zx - f.x) * ev.p - Math.sin(winkel) * quer;
    const y = f.y + (zy - f.y) * ev.p + Math.cos(winkel) * quer;
    const groesse = Math.max(f.s * 0.6, ((e.breite || 1.5) / 100) * bild.b * 0.5);
    const a = e.staerke * Math.min(1, ev.p * 12, (1 - ev.p) * 12);
    figur(c, e, z, x, y, winkel, groesse, t * (e.form === "vogel" ? 9 : 16), a);
  },
  kreisflug(c, e, z) {
    const { t, f, nr, bild } = z;
    const w = (TAU * t) / e.dauer + nr;
    const x = f.x + f.b / 2 + Math.cos(w) * f.b * 0.5;
    const y = f.y + f.h / 2 + Math.sin(w) * f.h * 0.5;
    const richtung = Math.atan2(Math.cos(w) * f.h, -Math.sin(w) * f.b);
    const groesse = Math.max(f.s * 0.6, ((e.weite ?? 1.5) / 100) * bild.h);
    figur(c, e, z, x, y, richtung, groesse, t * (e.form === "vogel" ? 7 : 16), e.staerke);
  },
  glanz(c, e, z) {
    const { f, nr } = z;
    const ev = z.ev(wirksameDauer(e), 10);
    if (!ev) return;
    hell(c, e);
    const n = Math.max(1, e.anzahl);
    const k = nr * 61 + Math.floor(zufall(ev.k + nr) * n);
    // Ein einzelner Glanz sitzt genau in der Mitte seines Feldes.
    const x = n === 1 ? f.x + f.b / 2 : f.x + zufall(k) * f.b;
    const y = n === 1 ? f.y + f.h / 2 : f.y + zufall(k + 1) * f.h;
    stern(c, x, y, Math.max(f.s * 0.3, Math.min(f.b, f.h) * 0.3), farbeBei(e, ev.p), e.staerke * huelle(e, ev.p));
  },
  sternschnuppen(c, e, z) {
    const { f, nr } = z;
    const ev = z.ev();
    if (!ev) return;
    hell(c, e);
    const n = e.anzahl || 8;
    const [dx, dy] = pfeil(e.richtung ?? 155);
    const leben = Math.min(0.9, 1.1 / Math.max(0.05, e.dauer)) * (n > 1 ? 1 : 1 / 0.9);
    const strecke = Math.max(f.b, f.h) * 0.35;
    for (let i = 0; i < n; i++) {
      const k = nr * 59 + ev.k * 13 + i;
      const beginn = n > 1 ? zufall(k) * (1 - leben) : 0;
      const p = (ev.p - beginn) / leben;
      if (p < 0 || p >= 1) continue;
      const sx = f.x + zufall(k + 1) * f.b;
      const sy = f.y + zufall(k + 2) * f.h * 0.6;
      const x = sx + dx * strecke * p;
      const y = sy + dy * strecke * p;
      const schweif = strecke * 0.35;
      const a = e.staerke * Math.sin(Math.PI * p);
      const verlauf = c.createLinearGradient(x - dx * schweif, y - dy * schweif, x, y);
      verlauf.addColorStop(0, farbe(e.farbe, 0));
      verlauf.addColorStop(1, farbe(e.farbe, a));
      c.strokeStyle = verlauf;
      c.lineCap = "round";
      c.lineWidth = Math.max(1, f.s * 0.18);
      c.beginPath();
      c.moveTo(x - dx * schweif, y - dy * schweif);
      c.lineTo(x, y);
      c.stroke();
      fleck(c, x, y, f.s * 0.35, f.s * 0.35, "#ffffff", a);
    }
  },
  kegel(c, e, { t, f, bild }) {
    hell(c, e);
    const zx = bild.x + ((e.zu_x ?? 50) / 100) * bild.b;
    const zy = bild.y + ((e.zu_y ?? 50) / 100) * bild.h;
    const laenge = Math.max(1, Math.hypot(zx - f.x, zy - f.y));
    const mitte = Math.atan2(zy - f.y, zx - f.x) + (e.winkel ?? 25) * GRAD * Math.sin((TAU * t) / e.dauer);
    const halb = ((e.oeffnung ?? 14) * GRAD) / 2;
    const verlauf = c.createRadialGradient(f.x, f.y, 0, f.x, f.y, laenge);
    verlauf.addColorStop(0, farbe(e.farbe, e.staerke));
    verlauf.addColorStop(0.35, farbe(e.farbe, e.staerke * 0.45));
    verlauf.addColorStop(1, farbe(e.farbe, 0));
    c.fillStyle = verlauf;
    c.beginPath();
    c.moveTo(f.x, f.y);
    c.arc(f.x, f.y, laenge, mitte - halb, mitte + halb);
    c.closePath();
    c.fill();
    fleck(c, f.x, f.y, f.s * 1.2, f.s * 1.2, e.farbe, e.staerke);
  },
  daemmerung(c, e, z) {
    const { t, f, nr } = z;
    let g: number;
    if (e.alle > 0 || e.ausloeser) {
      const ev = z.ev(wirksameDauer(e));
      if (!ev) return;
      g = huelle(e, ev.p);
    } else {
      // Ohne Abstand dunkelt es einmal nach und bleibt dann so.
      g = glatt(t / e.dauer);
    }
    if (g <= 0.003) return;
    const b = Math.max(1, Math.min(2048, Math.round(f.b / 2)));
    const h = Math.max(1, Math.min(2048, Math.round(f.h / 2)));
    const hilfe = z.wahl.hilfe?.(`dunkel${nr}`, b, h);
    c.globalCompositeOperation = "source-over";
    if (!hilfe) {
      fleck(c, f.x + f.b / 2, f.y + f.h / 2, f.b * 0.7, f.h * 0.7, e.farbe, e.staerke * g);
      return;
    }
    hilfe.c.save();
    hilfe.c.globalCompositeOperation = "source-over";
    hilfe.c.clearRect(0, 0, b, h);
    hilfe.c.fillStyle = farbe(e.farbe, 1);
    hilfe.c.fillRect(0, 0, b, h);
    hilfe.c.restore();
    weicherRand(hilfe.c, b, h, 0.3);
    c.globalAlpha = Math.min(1, e.staerke * g);
    c.drawImage(hilfe.flaeche, f.x, f.y, f.b, f.h);
    c.globalAlpha = 1;
  },
  windstoss(c, e, z) {
    const { f, nr } = z;
    const ev = z.ev(e.dauer, 20);
    if (!ev) return;
    hell(c, e);
    const n = e.anzahl || 6;
    const [dx, dy] = pfeil(e.richtung ?? 0);
    const kraft = e.staerke * huelle(e, ev.p);
    c.lineCap = "round";
    for (let i = 0; i < n; i++) {
      const k = nr * 67 + ev.k * 7 + i;
      const p = (ev.p * (1.4 + zufall(k)) + zufall(k + 1)) % 1;
      const x = f.x + f.b * (0.1 + 0.8 * zufall(k + 2)) + dx * f.b * (p - 0.5);
      const y = f.y + f.h * (0.1 + 0.8 * zufall(k + 3)) + dy * f.h * (p - 0.5);
      const lang = Math.max(f.b, f.h) * (0.08 + 0.1 * zufall(k + 4));
      const verlauf = c.createLinearGradient(x - dx * lang, y - dy * lang, x, y);
      verlauf.addColorStop(0, farbe(e.farbe, 0));
      verlauf.addColorStop(1, farbe(e.farbe, kraft * Math.sin(Math.PI * p)));
      c.strokeStyle = verlauf;
      c.lineWidth = Math.max(1, f.s * 0.12);
      c.beginPath();
      c.moveTo(x - dx * lang, y - dy * lang);
      c.lineTo(x, y);
      c.stroke();
    }
  },
  beben(c, e, z) {
    const { t, f, nr } = z;
    const ev = z.ev(e.dauer, 15);
    if (!ev) return;
    const weite = (e.weite ?? 0.6) * f.s * (1 - ev.p) * z.schub;
    const k = Math.floor(t * 24) + nr * 101;
    const dx = (zufall(k) - 0.5) * 2 * weite;
    const dy = (zufall(k + 0.5) - 0.5) * 2 * weite * 0.6;
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * 2));
    bildstueck(c, e, z, (_, male) => male(0, 0, 1, 1, dx, dy, f.b, f.h), 0.12);
  },
  verzerrung(c, e, z) {
    const { t, f, nr } = z;
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * 2));
    const takt = (TAU * t) / e.dauer;
    if (e.form === "atmen") {
      const k = ((e.weite ?? 1) / 100) * Math.sin(takt) * z.schub;
      bildstueck(c, e, z, (_, male) => male(0, 0, 1, 1, (-f.b * k) / 2, (-f.h * k) / 2, f.b * (1 + k), f.h * (1 + k)));
      return;
    }
    const weite = (e.weite ?? 0.4) * f.s * z.schub;
    const streifen = 24;
    bildstueck(c, e, z, (_, male) => {
      for (let i = 0; i < streifen; i++) {
        const q = i / streifen;
        const versatz = Math.sin(q * TAU * 2 + takt + nr) * weite;
        male(0, q, 1, 1 / streifen, versatz, q * f.h, f.b, f.h / streifen + 1);
      }
    });
  },
  wehen(c, e, z) {
    const { t, f } = z;
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * 2));
    const anker = e.anker ?? "links";
    const weite = (e.weite ?? 1) * f.s * z.schub;
    const takt = (TAU * t) / e.dauer;
    const streifen = 32;
    bildstueck(c, e, z, (_, male) => {
      for (let i = 0; i < streifen; i++) {
        const q = i / streifen;
        // Abstand vom Anker: Dort bewegt sich nichts, am freien Ende am meisten.
        const u = anker === "links" || anker === "oben" ? q + 0.5 / streifen : 1 - q - 0.5 / streifen;
        const aus = u ** 1.3 * weite * Math.sin(u * TAU * 1.2 - takt) + u * weite * 0.3 * Math.sin(takt * 0.37);
        if (anker === "links" || anker === "rechts") male(q, 0, 1 / streifen, 1, q * f.b, aus, f.b / streifen + 1, f.h);
        else male(0, q, 1, 1 / streifen, aus, q * f.h, f.b, f.h / streifen + 1);
      }
    });
  },
  schweben(c, e, z) {
    const { t, f, nr } = z;
    let dy: number;
    if (e.alle > 0 || e.ausloeser) {
      // Mit Abstand: einmal kurz hoch und zurück, etwa eine Augenbraue.
      const ev = z.ev(wirksameDauer(e));
      if (!ev) return;
      dy = -(e.weite ?? 0.3) * f.s * huelle(e, ev.p) * z.schub;
    } else {
      dy = Math.sin((TAU * t) / e.dauer + nr) * (e.weite ?? 0.8) * f.s * z.schub;
    }
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * 2));
    bildstueck(c, e, z, (_, male) => male(0, 0, 1, 1, 0, dy, f.b, f.h));
  },
  drehen(c, e, z) {
    const { t, f } = z;
    let w: number;
    if (e.alle > 0 || e.ausloeser) {
      const ev = z.ev(wirksameDauer(e));
      if (!ev) return;
      w = (e.winkel ?? 8) * huelle(e, ev.p);
    } else {
      w = (e.winkel ?? 3) * Math.sin((TAU * t) / e.dauer);
    }
    w *= GRAD * z.schub;
    const anker = e.anker ?? "unten";
    const px = anker === "links" ? 0 : anker === "rechts" ? f.b : f.b / 2;
    const py = anker === "oben" ? 0 : anker === "unten" ? f.h : f.h / 2;
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * 2));
    bildstueck(c, e, z, (s, male) => {
      s.translate(px, py);
      s.rotate(w);
      male(0, 0, 1, 1, -px, -py, f.b, f.h);
    });
  },
  lidschlag(c, e, z) {
    const { f } = z;
    const ev = z.ev(wirksameDauer(e), 6);
    if (!ev) return;
    const g = huelle(e, ev.p);
    if (g <= 0.01) return;
    // Die Haut aus dem oberen Viertel des Feldes senkt sich über das Auge.
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * 2));
    bildstueck(c, e, z, (_, male) => male(0, 0, 1, 0.25, 0, 0, f.b, Math.max(1, f.h * (0.25 + 0.75 * g))), 0.25);
  },
  silhouette(c, e, z) {
    const { t, f, nr } = z;
    const ev = z.ev();
    if (!ev) return;
    const g = huelle(e, ev.p);
    if (e.bild) {
      const ebene = z.wahl.ebene?.(e.bild) ?? null;
      if (!ebene) return;
      c.globalAlpha = Math.min(1, e.staerke * g);
      c.filter = `blur(${((1 - g) * f.s * 1.5).toFixed(1)}px)`;
      c.drawImage(ebene.bild, f.x, f.y, f.b, f.h);
      c.filter = "none";
      c.globalAlpha = 1;
      return;
    }
    // Ohne eigenes Bild: Schwaden ziehen sich zusammen und treiben wieder auseinander.
    const n = e.anzahl || 14;
    for (let i = 0; i < n; i++) {
      const k = nr * 37 + i;
      const zx = f.x + f.b * (0.3 + 0.4 * zufall(k));
      const zy = f.y + f.h * (0.3 + 0.4 * zufall(k + 1));
      const ax = f.x + zufall(k + 2) * f.b;
      const ay = f.y + zufall(k + 3) * f.h;
      const x = ax + (zx - ax) * g + Math.sin(t * 0.5 + i) * f.s * 0.5;
      const y = ay + (zy - ay) * g;
      fleck(c, x, y, f.b * 0.16, f.h * 0.16, e.farbe, e.staerke * (0.3 + 0.7 * g));
    }
  },
  ebene(c, e, z) {
    const { f } = z;
    if (!e.bild) return;
    const ebene = z.wahl.ebene?.(e.bild) ?? null;
    if (!ebene) return;
    let g = 1;
    if (e.alle > 0 || e.ausloeser) {
      const ev = z.ev(wirksameDauer(e));
      if (!ev) return;
      g = huelle(e, ev.p);
    }
    c.globalAlpha = Math.min(1, Math.max(0, e.staerke * g));
    c.drawImage(ebene.bild, f.x, f.y, f.b, f.h);
    c.globalAlpha = 1;
  },
  ruhe() {
    // Zeichnet nichts: Die ruhige Zone wirkt auf die anderen Effekte.
  },
};

// ---------- Kopplung ----------

interface Takt {
  alle: number;
  streuung: number;
  dauer: number;
  nr: number;
  versatz: number;
  standardAlle: number;
  gekoppelt: boolean;
}

/** Sucht den Effekt, an dem `e` hängt. */
function ausloeserVon(e: Effekt, liste: readonly Effekt[]): { a: Effekt; nr: number } | null {
  const name = e.ausloeser?.trim();
  if (!name) return null;
  const i = liste.findIndex((x) => x !== e && x.name.trim() === name);
  return i >= 0 ? { a: liste[i], nr: i + 1 } : null;
}

/** Der Takt, nach dem ein Effekt seine Ereignisse bekommt: der eigene oder der seines Auslösers. */
function taktVon(e: Effekt, nr: number, liste: readonly Effekt[], tiefe = 0): Takt {
  const eigen: Takt = { alle: e.alle, streuung: e.streuung, dauer: wirksameDauer(e), nr, versatz: 0, standardAlle: STANDARD_ALLE[e.art] ?? 0, gekoppelt: false };
  if (e.kopplung !== "ausloesen" || tiefe > 3) return eigen;
  const quelle = ausloeserVon(e, liste);
  if (!quelle) return eigen;
  const takt = taktVon(quelle.a, quelle.nr, liste, tiefe + 1);
  return { ...takt, versatz: takt.versatz + (e.verzoegerung ?? 0), gekoppelt: true };
}

function ereignisNach(takt: Takt, t: number, laenge: number, standardAlle: number) {
  const alle = takt.alle > 0 ? takt.alle : takt.gekoppelt ? takt.standardAlle : standardAlle;
  return ereignis(t - takt.versatz, alle, takt.streuung, takt.dauer, takt.nr, laenge);
}

/** Wie stark ein Effekt gerade wirkt, von 0 bis 1: für Effekte, die ihm folgen. */
export function wirkung(e: Effekt, nr: number, t: number, liste: readonly Effekt[] = [e]): number {
  const takt = taktVon(e, nr, liste);
  if (e.alle > 0 || EREIGNISARTEN.has(e.art) || takt.gekoppelt) {
    const ev = ereignisNach(takt, t, wirksameDauer(e), STANDARD_ALLE[e.art] ?? 0);
    return ev ? huelle(e, ev.p) : 0;
  }
  const d = Math.max(0.05, e.dauer);
  if (e.art === "puls") return e.form === "herzschlag" ? huelle(e, (t / d) % 1) : 0.5 + 0.5 * Math.sin((TAU * t) / d);
  if (e.art === "glut" || e.art === "flamme") return Math.min(1, Math.max(0, 0.5 + 0.25 * Math.sin((TAU * t) / d) + 0.14 * Math.sin(t * 7.3) + 0.09 * Math.sin(t * 13.1)));
  if (e.art === "daemmerung") return glatt(t / d);
  return 1;
}

// ---------- Zeichnen ----------

/** Zu welcher Schicht ein Effekt gehört: seine Mischart, „normal“ zählt zu den übrigen. */
export const schichtVon = (e: Effekt): Mischung | "" => (e.mischung && e.mischung !== "normal" ? e.mischung : "");

/** Die Schichten, die eine Liste braucht. */
export function schichten(effekte: readonly Effekt[]): (Mischung | "")[] {
  const da = new Set(effekte.filter((e) => e.an && e.art !== "ruhe").map(schichtVon));
  return (["", "aufhellen", "bildschirm", "abdunkeln"] as const).filter((s) => da.has(s));
}

/** Zeichnet alle eingeschalteten Effekte für den Zeitpunkt `t` (in Sekunden). */
export function zeichne(c: Stift, effekte: readonly Effekt[], t: number, bild: Flaeche, wahl: Zeichenwahl = {}) {
  const feldVon = (e: Effekt): Feld => ({ x: bild.x + (e.x / 100) * bild.b, y: bild.y + (e.y / 100) * bild.h, b: (e.breite / 100) * bild.b, h: (e.hoehe / 100) * bild.h, s: bild.h / 100 });
  const male = (e: Effekt, i: number) => {
    const zeichner = ZEICHNER[e.art];
    if (!e.an || !zeichner || !(e.staerke > 0) || e.art === "ruhe") return;
    if (wahl.mischung !== undefined && schichtVon(e) !== wahl.mischung) return;
    const nr = i + 1;
    const fertig: Effekt = { ...e, dauer: Math.max(0.05, e.dauer) };
    let schub = 1;
    const quelle = ausloeserVon(e, effekte);
    const takt = taktVon(fertig, nr, effekte);
    if (quelle && e.kopplung === "folgen") {
      fertig.staerke *= wirkung(quelle.a, quelle.nr, t - (e.verzoegerung ?? 0), effekte);
    } else if (quelle && e.kopplung === "verstaerken") {
      schub = 1 + (e.verstaerkung ?? 1) * wirkung(quelle.a, quelle.nr, t - (e.verzoegerung ?? 0), effekte);
      fertig.staerke *= schub;
    } else if (takt.gekoppelt && !(EREIGNISARTEN.has(e.art) || ["puls", "lauflicht", "daemmerung", "schweben", "drehen", "ebene", "wellen"].includes(e.art))) {
      // Ein dauernder Effekt, der ausgelöst wird, läuft nur, solange sein Ereignis dauert.
      const ev = ereignisNach(takt, t, wirksameDauer(fertig), 0);
      if (!ev) return;
      fertig.staerke *= huelle(fertig, ev.p);
    }
    if (!(fertig.staerke > 0.002)) return;
    const lage: Lage = {
      t,
      f: feldVon(fertig),
      nr,
      bild,
      schub,
      wahl,
      ev: (laenge = wirksameDauer(fertig), standardAlle = 0, zeitdauer) =>
        ereignisNach(zeitdauer !== undefined && !takt.gekoppelt ? { ...takt, dauer: zeitdauer } : takt, t, laenge, standardAlle),
    };
    c.save();
    c.globalCompositeOperation = "source-over";
    c.globalAlpha = 1;
    zeichner(c, fertig, lage);
    c.restore();
  };
  const ruhen = effekte.filter((e) => e.an && e.art === "ruhe" && e.staerke > 0);
  // Bewegte Bildteile kommen zuerst: Sie decken das Bild ab, Licht und Nebel
  // gehören darüber, sonst verschwänden sie unter der Kopie.
  const reihe = [...effekte.keys()].sort((a, b) => Number(BILDTEILE.has(effekte[b].art) && !effekte[b].bild) - Number(BILDTEILE.has(effekte[a].art) && !effekte[a].bild));
  reihe.forEach((i) => (ruhen.length === 0 || effekte[i].ruhezone !== false) && male(effekte[i], i));
  if (ruhen.length === 0) return;
  // Die ruhige Zone nimmt den Effekten darin einen Teil ihrer Kraft.
  for (const [i, r] of ruhen.entries()) {
    const f = feldVon(r);
    const b = Math.max(1, Math.min(1024, Math.round(f.b / 4)));
    const h = Math.max(1, Math.min(1024, Math.round(f.h / 4)));
    const hilfe = wahl.hilfe?.(`ruhe${i}`, b, h);
    if (!hilfe) continue;
    hilfe.c.save();
    hilfe.c.globalCompositeOperation = "source-over";
    hilfe.c.clearRect(0, 0, b, h);
    hilfe.c.fillStyle = "rgba(0,0,0,1)";
    hilfe.c.fillRect(0, 0, b, h);
    hilfe.c.restore();
    weicherRand(hilfe.c, b, h, 0.35);
    c.save();
    c.globalCompositeOperation = "destination-out";
    c.globalAlpha = Math.min(1, r.staerke);
    c.drawImage(hilfe.flaeche, f.x, f.y, f.b, f.h);
    c.restore();
  }
  reihe.forEach((i) => effekte[i].ruhezone === false && male(effekte[i], i));
}
