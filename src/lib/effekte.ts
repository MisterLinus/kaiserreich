// Bewegte Effekte über einem Hintergrundbild zeichnen: Nebel, Funken,
// Blitze und Ähnliches. Alles hier hängt nur von der Zeit ab und merkt sich
// nichts: Dieselbe Sekunde ergibt dasselbe Bild. Das hält den Baustein
// einfach und lässt ihn sich prüfen.
//
// Orte stehen in Prozent des Bildes. `bildflaeche` rechnet aus, wo das Bild
// auf der Zeichenfläche liegt, damit die Effekte bei jeder Fenstergröße an
// derselben Stelle des Bildes bleiben.

export const EFFEKTARTEN = [
  { wert: "nebel", anzeige: "Nebel (zieht nach rechts)" },
  { wert: "staub", anzeige: "Schwebstaub (treibt aufwärts)" },
  { wert: "puls", anzeige: "Licht (pulsiert)" },
  { wert: "glut", anzeige: "Glut mit Funken" },
  { wert: "rauch", anzeige: "Rauch (steigt auf)" },
  { wert: "magie", anzeige: "Magie (baut sich auf, vergeht)" },
  { wert: "schatten", anzeige: "Schatten (treiben im Feld)" },
  { wert: "schimmer", anzeige: "Schimmer (läuft eine Strecke entlang)" },
  { wert: "lichter", anzeige: "Lichter (blinzeln einzeln)" },
  { wert: "blitz", anzeige: "Blitz mit Nachglühen" },
  { wert: "baender", anzeige: "Bänder (fließen durchs Feld)" },
  { wert: "wellen", anzeige: "Wellen im Wasser" },
  { wert: "bahn", anzeige: "Bahn (etwas treibt durchs Bild)" },
  { wert: "glanz", anzeige: "Glanz (kurzes Aufblitzen)" },
] as const;
export type Effektart = (typeof EFFEKTARTEN)[number]["wert"];

export interface Effekt {
  name: string;
  art: Effektart;
  an: boolean;
  /** Linke obere Ecke und Größe des Feldes in Prozent des Bildes. */
  x: number;
  y: number;
  breite: number;
  hoehe: number;
  /** Bei Bahn und Schimmer: das Ende der Strecke. Sie beginnt bei x, y. */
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
  [weitere: string]: unknown;
}

/** Wahr bei Arten, die statt eines Feldes eine Strecke haben. */
export const istStrecke = (art: Effektart) => art === "bahn" || art === "schimmer";

/** Ein neuer Effekt mit brauchbaren Anfangswerten. */
export function neuerEffekt(art: Effektart = "nebel"): Effekt {
  const strecke = istStrecke(art);
  return { name: "", art, an: true, x: 40, y: 40, breite: strecke ? 2 : 20, hoehe: strecke ? 0 : 20, zu_x: strecke ? 60 : null, zu_y: strecke ? 60 : null, staerke: 0.5, dauer: 4, alle: 0, streuung: 0, anzahl: 0, farbe: "#ffffff" };
}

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
 * Abstand (`alle` = 0) läuft es dauernd im Kreis.
 */
export function ereignis(t: number, alle: number, streuung: number, dauer: number, kennung: number): { p: number; k: number } | null {
  const d = Math.max(0.05, dauer);
  if (!(alle > 0)) return { p: (((t / d) % 1) + 1) % 1, k: Math.floor(t / d) };
  const periode = Math.max(alle, d);
  // Jeder Effekt beginnt an anderer Stelle, damit nicht alles zugleich losgeht.
  const versatz = zufall(kennung * 3.7 + 1) * periode * 0.6;
  const jetzt = Math.floor((t - versatz) / periode);
  for (const k of [jetzt, jetzt - 1]) {
    const beginn = versatz + k * periode + zufall(k * 7.13 + kennung) * 2 * Math.min(streuung, periode / 2);
    const p = (t - beginn) / d;
    if (p >= 0 && p < 1) return { p, k };
  }
  return null;
}

function farbe(hex: string, deckkraft: number): string {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  const [r, g, b] = m ? [m[1], m[2], m[3]].map((t) => parseInt(t, 16)) : [255, 255, 255];
  return `rgba(${r},${g},${b},${Math.max(0, Math.min(1, deckkraft)).toFixed(3)})`;
}

type Stift = CanvasRenderingContext2D;
const TAU = Math.PI * 2;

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

const ZEICHNER: Record<Effektart, (c: Stift, e: Effekt, t: number, f: Feld, nr: number, bild: Flaeche) => void> = {
  nebel(c, e, t, f, nr) {
    const n = e.anzahl || 6;
    for (let i = 0; i < n; i++) {
      const z = nr * 17 + i;
      const r = f.h * (0.3 + 0.3 * zufall(z + 5));
      const weg = (zufall(z) + (t / e.dauer) * (0.6 + 0.8 * zufall(z + 9))) % 1;
      const x = f.x - r + weg * (f.b + 2 * r);
      const y = f.y + f.h * (0.3 + 0.55 * zufall(z + 3)) + Math.sin(t * 0.11 + i) * f.h * 0.04;
      fleck(c, x, y, r * 2.4, r, e.farbe, e.staerke * Math.sin(Math.PI * weg));
    }
  },
  staub(c, e, t, f, nr) {
    c.globalCompositeOperation = "lighter";
    const n = e.anzahl || 70;
    for (let i = 0; i < n; i++) {
      const z = nr * 31 + i;
      const p = (zufall(z + 1) + t / (e.dauer * 6 * (0.7 + 0.6 * zufall(z + 2)))) % 1;
      const x = f.x + zufall(z) * f.b + Math.sin(t * 0.3 + i) * f.s * 0.8;
      const y = f.y + f.h * (1 - p);
      const a = e.staerke * Math.sin(Math.PI * p) * (0.45 + 0.55 * Math.sin(t * 1.3 + i * 2.1));
      fleck(c, x, y, f.s * (0.18 + 0.22 * zufall(z + 4)), f.s * (0.18 + 0.22 * zufall(z + 4)), e.farbe, a);
    }
  },
  puls(c, e, t, f) {
    c.globalCompositeOperation = "lighter";
    const a = e.staerke * (0.3 + 0.7 * (0.5 + 0.5 * Math.sin((TAU * t) / e.dauer)));
    fleck(c, f.x + f.b / 2, f.y + f.h / 2, f.b / 2, f.h / 2, e.farbe, a);
  },
  glut(c, e, t, f, nr) {
    c.globalCompositeOperation = "lighter";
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
  rauch(c, e, t, f, nr) {
    const n = e.anzahl || 8;
    for (let i = 0; i < n; i++) {
      const p = (i / n + t / e.dauer) % 1;
      const x = f.x + f.b / 2 + Math.sin(p * 5 + i * 1.7 + t * 0.2) * f.b * 0.28 * p + (zufall(nr * 7 + i) - 0.5) * f.b * 0.2;
      const y = f.y + f.h * (1 - p);
      const r = f.b * (0.2 + 0.5 * p);
      fleck(c, x, y, r, r * 1.25, e.farbe, e.staerke * 0.7 * Math.sin(Math.PI * p) * (1 - p * 0.4));
    }
  },
  magie(c, e, t, f, nr) {
    const ev = ereignis(t, e.alle, e.streuung, e.dauer, nr);
    if (!ev) return;
    c.globalCompositeOperation = "lighter";
    const baut = ev.p < 0.75;
    const g = baut ? ev.p / 0.75 : 1 - (ev.p - 0.75) / 0.25;
    const r = (Math.min(f.b, f.h) / 2) * (baut ? g : 1 + (1 - g) * 0.8);
    const x = f.x + f.b / 2;
    const y = f.y + f.h / 2;
    fleck(c, x, y, r, r, e.farbe, e.staerke * g);
    fleck(c, x, y, r * 0.35, r * 0.35, "#ffffff", e.staerke * g * 0.8);
    for (let i = 0; i < 3; i++) {
      const w = t * 2.4 + (i * TAU) / 3;
      fleck(c, x + Math.cos(w) * r * 1.2, y + Math.sin(w) * r * 1.2, f.s * 0.25, f.s * 0.25, e.farbe, e.staerke * g * 0.9);
    }
  },
  schatten(c, e, t, f, nr) {
    for (let i = 0; i < 3; i++) {
      const w = (TAU * t) / e.dauer + i * 2.1 + nr;
      const x = f.x + f.b * (0.5 + 0.28 * Math.sin(w * (0.7 + 0.2 * i)));
      const y = f.y + f.h * (0.5 + 0.28 * Math.cos(w * (0.5 + 0.15 * i)));
      fleck(c, x, y, f.b * 0.3, f.h * 0.3, e.farbe, e.staerke * (0.55 + 0.3 * Math.sin(w * 1.3)));
    }
  },
  schimmer(c, e, t, f, nr, bild) {
    const ev = ereignis(t, e.alle, e.streuung, e.dauer, nr);
    if (!ev) return;
    c.globalCompositeOperation = "lighter";
    const zx = bild.x + ((e.zu_x ?? e.x) / 100) * bild.b;
    const zy = bild.y + ((e.zu_y ?? e.y) / 100) * bild.h;
    const x = f.x + (zx - f.x) * ev.p;
    const y = f.y + (zy - f.y) * ev.p;
    const laenge = Math.hypot(zx - f.x, zy - f.y);
    const dick = Math.max(f.s * 0.35, (e.breite / 100) * bild.b * 0.5);
    const a = e.staerke * Math.sin(Math.PI * ev.p);
    c.save();
    c.translate(x, y);
    c.rotate(Math.atan2(zy - f.y, zx - f.x));
    fleck(c, 0, 0, Math.max(dick, laenge * 0.16), dick, e.farbe, a);
    c.restore();
    stern(c, x, y, dick * 0.9, "#ffffff", a * 0.9);
  },
  lichter(c, e, t, f, nr) {
    c.globalCompositeOperation = "lighter";
    const alle = e.alle > 0 ? ereignis(t, e.alle, 0, 1.4, nr) : null;
    const gemeinsam = alle ? Math.sin(Math.PI * alle.p) : 0;
    const n = e.anzahl || 24;
    for (let i = 0; i < n; i++) {
      const z = nr * 41 + i;
      const eigen = ereignis(t, 2.5 + 7 * zufall(z + 2), 1, e.dauer, z);
      const blinzeln = eigen ? Math.sin(Math.PI * eigen.p) : 0;
      const a = e.staerke * Math.min(1, 0.25 + 0.9 * Math.max(blinzeln, gemeinsam));
      const r = f.s * (0.35 + 0.35 * zufall(z + 3));
      fleck(c, f.x + zufall(z) * f.b, f.y + zufall(z + 1) * f.h, r, r, e.farbe, a);
    }
  },
  blitz(c, e, t, f, nr) {
    const ev = ereignis(t, e.alle || 20, e.streuung, e.dauer, nr);
    if (!ev) return;
    c.globalCompositeOperation = "lighter";
    const zuckt = ev.p < 0.2;
    const kraft = zuckt ? (Math.floor(ev.p * 40) % 2 === 0 ? 1 : 0.55) : 0.5 * (1 - (ev.p - 0.2) / 0.8) ** 2;
    fleck(c, f.x + f.b / 2, f.y + f.h * 0.4, f.b * 0.9, f.h * 0.8, e.farbe, e.staerke * kraft * 0.75);
    if (!zuckt) return;
    // Der Blitz selbst: eine gezackte Linie, bei jedem Einschlag eine andere.
    const z = nr * 53 + ev.k * 11;
    let x = f.x + f.b * (0.3 + 0.4 * zufall(z));
    let y = f.y;
    c.strokeStyle = farbe("#ffffff", Math.min(1, e.staerke * 1.2));
    c.lineWidth = Math.max(1, f.s * 0.22);
    c.lineJoin = "round";
    c.shadowColor = e.farbe;
    c.shadowBlur = f.s * 1.5;
    c.beginPath();
    c.moveTo(x, y);
    for (let i = 1; i <= 7; i++) {
      x += (zufall(z + i) - 0.5) * f.b * 0.3;
      y = f.y + (f.h * i) / 7;
      c.lineTo(x, y);
    }
    c.stroke();
    c.shadowBlur = 0;
  },
  baender(c, e, t, f, nr) {
    c.globalCompositeOperation = "lighter";
    const n = e.anzahl || 3;
    c.lineCap = "round";
    c.lineJoin = "round";
    for (let i = 0; i < n; i++) {
      const z = nr * 19 + i;
      const mitte = f.y + f.h * (0.25 + 0.5 * zufall(z));
      const lauf = t / e.dauer;
      // Der Schein wandert von links nach rechts durch das Band.
      const hell = (zufall(z + 4) + lauf * (0.7 + 0.5 * zufall(z + 5))) % 1;
      const verlauf = c.createLinearGradient(f.x, 0, f.x + f.b, 0);
      const stufen: [number, number][] = [
        [0, 0],
        [Math.max(0.01, hell - 0.3), 0.12],
        [hell, 1],
        [Math.min(0.99, hell + 0.3), 0.12],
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
  wellen(c, e, t, f, nr) {
    c.globalCompositeOperation = "lighter";
    const n = e.anzahl || 18;
    for (let i = 0; i < n; i++) {
      const z = nr * 23 + i;
      const a = e.staerke * (0.5 + 0.5 * Math.sin((TAU * t) / e.dauer + i * 1.9)) ** 2;
      const lang = f.b * (0.02 + 0.05 * zufall(z + 2));
      const x = f.x + zufall(z) * f.b + Math.sin(t * 0.4 + i) * f.s * 0.6;
      const y = f.y + zufall(z + 1) * f.h;
      fleck(c, x, y, lang, Math.max(1, f.s * 0.22), e.farbe, a);
    }
    c.lineWidth = Math.max(1, f.s * 0.14);
    const ring = e.alle > 0 ? ereignis(t, e.alle, e.streuung, 4, nr) : null;
    if (ring) {
      const z = nr * 29 + ring.k;
      const r = f.s * (0.5 + 5 * ring.p);
      c.strokeStyle = farbe(e.farbe, e.staerke * (1 - ring.p));
      c.beginPath();
      c.ellipse(f.x + f.b * (0.2 + 0.6 * zufall(z)), f.y + f.h * (0.2 + 0.6 * zufall(z + 1)), r, r * 0.35, 0, 0, TAU);
      c.stroke();
    }
  },
  bahn(c, e, t, f, nr, bild) {
    const ev = ereignis(t, e.alle, e.streuung, e.dauer, nr);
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
  glanz(c, e, t, f, nr) {
    const ev = ereignis(t, e.alle || 10, e.streuung, e.dauer, nr);
    if (!ev) return;
    c.globalCompositeOperation = "lighter";
    const n = Math.max(1, e.anzahl);
    const z = nr * 61 + Math.floor(zufall(ev.k + nr) * n);
    // Ein einzelner Glanz sitzt genau in der Mitte seines Feldes.
    const x = n === 1 ? f.x + f.b / 2 : f.x + zufall(z) * f.b;
    const y = n === 1 ? f.y + f.h / 2 : f.y + zufall(z + 1) * f.h;
    stern(c, x, y, Math.max(f.s * 0.3, Math.min(f.b, f.h) * 0.3), e.farbe, e.staerke * Math.sin(Math.PI * ev.p));
  },
};

/** Zeichnet alle eingeschalteten Effekte für den Zeitpunkt `t` (in Sekunden). */
export function zeichne(c: Stift, effekte: readonly Effekt[], t: number, bild: Flaeche) {
  effekte.forEach((e, nr) => {
    const zeichner = ZEICHNER[e.art];
    if (!e.an || !zeichner || !(e.staerke > 0)) return;
    const feld: Feld = { x: bild.x + (e.x / 100) * bild.b, y: bild.y + (e.y / 100) * bild.h, b: (e.breite / 100) * bild.b, h: (e.hoehe / 100) * bild.h, s: bild.h / 100 };
    c.save();
    c.globalCompositeOperation = "source-over";
    zeichner(c, { ...e, dauer: Math.max(0.05, e.dauer) }, t, feld, nr + 1, bild);
    c.restore();
  });
}
