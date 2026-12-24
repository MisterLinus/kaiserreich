// Zeichnet, was über dem Film auftaucht: Gesichter auf der Maske und Wetter
// (0.5.4). Alle Orte gelten im Rahmen von 1672 mal 941 und wandern mit der Kamera.
import { blende, klemme, RAHMEN, weich, type Gesicht, type Szene, type Wetterart } from "./ablauf";

type Stift = CanvasRenderingContext2D;
const { sin, cos, PI, exp } = Math;
const streu = (x: number) => {
  const n = sin(211.4 * x + 32) * 42897;
  return n - Math.floor(n);
};

function gesichtsbild(bogen: HTMLImageElement, i: number, augen: number): HTMLCanvasElement {
  const el = document.createElement("canvas");
  el.width = 660;
  el.height = 480;
  const d = el.getContext("2d");
  if (!d) throw new Error("Keine Zeichenfläche");
  const b = bogen.naturalWidth / 4;
  const h = bogen.naturalHeight / 2;
  d.scale(3, 3);
  d.translate(-1060, -380);
  d.filter = "saturate(57%) brightness(83%)";
  d.drawImage(bogen, (i % 4) * b, Math.floor(i / 4) * h, b, h, 1061, 452 - augen * 146, 201, 146);
  // Nur die Maske zeigt das Gesicht; Finger und Riss bleiben frei.
  d.filter = "blur(12px)";
  d.globalCompositeOperation = "destination-in";
  d.fill(new Path2D("M1086 449 Q1094 426 1112 429 L1138 433 Q1186 408 1214 423 Q1239 445 1233 482 Q1230 517 1209 533 L1116 530 Q1081 516 1086 449Z"));
  d.globalCompositeOperation = "destination-out";
  d.filter = "blur(4px)";
  d.fill(new Path2D("M1108 459 Q1112 469 1109 477 Q1109 485 1115 482 Q1117 479 1113 459Z"));
  d.filter = "blur(6px)";
  d.globalAlpha = 0.6;
  d.fill(new Path2D("M1160 415L1169 484L1170 535L1176 535L1174 478L1165 415Z"));
  return el;
}

export class Nachtbild {
  private readonly gesichter: (HTMLCanvasElement | null)[];
  private leer = true;

  constructor(
    private readonly szene: Szene,
    bogen: HTMLImageElement | null,
  ) {
    this.gesichter = (szene.gesichter?.liste ?? []).map((g, i) => (bogen && g.augen !== undefined ? gesichtsbild(bogen, i, g.augen) : null));
  }

  /** Malt den Augenblick `t` des Films. `gesicht` und `wetter` sind Stelle und Lauf. */
  male(ziel: HTMLCanvasElement, t: number, dunkel: number, gesicht: [number, number] | null, wetter: [number, number] | null) {
    if (this.leer && !gesicht && !wetter) return;
    const c = ziel.getContext("2d");
    if (!c) return;
    c.clearRect(0, 0, ziel.width, ziel.height);
    this.leer = !gesicht && !wetter;
    c.save();
    c.scale(ziel.width / RAHMEN.breite, ziel.height / RAHMEN.hoehe);
    if (wetter) this.wetter(c, t, this.szene.wetter![wetter[0]].art, wetter[1], dunkel);
    if (gesicht) this.gesicht(c, t, this.gesichter[gesicht[0]], this.szene.gesichter!.liste[gesicht[0]], gesicht[1], dunkel);
    c.restore();
  }

  /** Setzt den Stift so, dass Dinge in der Tiefe `z` mit der Kamera wandern. */
  private kamera(c: Stift, t: number, z: number) {
    const co = cos((t * 2 * PI) / this.szene.dauer);
    const massstab = 1.021 / (1 - (0.031 * (1 - co)) / z);
    c.translate(836, 447);
    c.translate(((1410 * 0.045 * co) / z) * massstab - 2.7 * co * 1.021, 0);
    c.scale(massstab, massstab);
    c.translate(-836, -447);
  }

  private licht(c: Stift, x: number, y: number, r: number, farbe: string, kraft: number) {
    const g = c.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, farbe);
    g.addColorStop(1, `${farbe}00`);
    c.save();
    c.globalAlpha *= klemme(kraft);
    c.fillStyle = g;
    c.fillRect(x - r, y - r, r * 2, r * 2);
    c.restore();
  }

  private strich(c: Stift, weg: string, farbe: string | CanvasGradient, breite: number) {
    c.lineWidth = breite;
    c.strokeStyle = farbe;
    c.stroke(new Path2D(weg));
  }

  private gesicht(c: Stift, t: number, bild: HTMLCanvasElement | null, g: Gesicht, u: number, dunkel: number) {
    const kraft = blende(u, 0.29, 0.26) * (1 - 0.62 * dunkel);
    c.save();
    this.kamera(c, t, 3.8);
    if (bild) {
      c.globalAlpha = kraft * (0.77 + 0.065 * sin(7 * u)) * 0.74;
      c.drawImage(bild, 1060, 380, 220, 160);
    }
    c.globalAlpha = kraft * (bild ? 0.26 : 1) * (1 - blende((u - 0.59) / 0.059, 0.44, 0.55));
    for (const [x, y, dreh] of [[1117, 452, -0.125], [1209, 452, 0.076]]) {
      c.save();
      c.translate(x, y);
      c.rotate(dreh);
      c.clip(new Path2D("M-16 0 Q0 -10 16 0 Q1 9 -16 0Z"));
      c.translate(-6 * (1 - weich((u - 0.24) * 9)), 0);
      this.licht(c, 0, 0, 9, g.farbe, 0.95);
      c.fillStyle = "#100b12";
      c.beginPath();
      c.ellipse(0, 0, 1.9, 3.8, 0, 0, PI * 2);
      c.fill();
      this.licht(c, -1.65, -1.7, 1.45, "#fff8dd", 1);
      c.restore();
    }
    c.globalAlpha = kraft;
    this.licht(c, 1112, 479, 4, g.farbe, 0.72 * exp(-((u - 0.52) ** 2) * 140));
    for (let j = 0; j < 5; j++) this.licht(c, 1162 + j * 2.35, 435 + j * 18, 3.5, g.farbe, 0.51 * exp(-((u - 0.23 - j * 0.094) ** 2) * 400));
    c.restore();
  }

  private wetter(c: Stift, t: number, art: Wetterart, u: number, dunkel: number) {
    const p = blende(u) * (1 - 0.8 * dunkel);
    c.save();
    c.globalAlpha = p;
    if (art === "nebel") {
      this.kamera(c, t, 38);
      c.beginPath();
      c.rect(-40, 335, 706, 170);
      c.clip();
      for (let j = 0; j < 33; j++) {
        const x = -232 + 832 * streu(j) + u * 220;
        c.save();
        c.translate(x, 387 + 56 * streu(j + 31) + 6 * sin(j + 5 * u));
        c.scale(1, 0.17);
        this.licht(c, 0, 0, 76 + 78 * streu(j + 65), "#abbdd5", 0.15 * weich((651 - x) / 180));
        c.restore();
      }
    } else if (art === "wind") {
      this.kamera(c, t, 3.8);
      const b = sin(7 * u) * 14;
      for (let j = 0; j < 9; j++) {
        const f = j / 8;
        this.strich(
          c,
          `M${854 + f * 10} ${184 + f * 31} Q${804 + b * weich(u * 4)} ${224 + j * 5} ${801 - f * 43} ${281 + f * 14} T${708 - 28 * f + b} ${325 + 22 * f + 9 * sin(11 * u + f)}`,
          "#dfd6ff4b",
          0.37 + 0.48 * streu(j),
        );
      }
      for (let j = 0; j < 26; j++) this.licht(c, 1140 - 670 * u + 170 * streu(j + 3), 180 + 302 * streu(j) + 17 * sin(u * 7 + j), 1.6, "#eddbbd", 0.76);
      for (let j = 0; j < 5; j++) this.strich(c, `M1280 ${433 + j * 2} Q1354 ${455 + 12 * sin(7 * u + j * 0.3)} 1458 ${496 + j}`, "#ec8f9626", 0.81);
    } else if (art === "funken") {
      this.kamera(c, t, 6.4);
      for (let j = 0; j < 37; j++) {
        const v = klemme(2 * u - streu(j));
        const x = 1555 + 23 * streu(j + 5) - v * (32 + streu(j + 7) * 111) + 5 * sin(j + 9 * v);
        const y = 76 - v * 111 + v * v * 64 + 13 * streu(j + 8);
        c.globalAlpha = p * blende(v);
        this.licht(c, x, y, 5, "#ff912a", 0.51);
        this.licht(c, x, y, 1.9, "#ffec9f", 1);
      }
    } else if (art === "schnuppe") {
      const x = 781 - u * 415;
      const y = 14 + u * 100;
      const g = c.createLinearGradient(x, y, x + 148, y - 36);
      g.addColorStop(0, "#fffcf0");
      g.addColorStop(1, "#9bcdff00");
      this.strich(c, `M${x} ${y}l148 -36`, g, 1.06);
      this.licht(c, x, y, 8, "#dbefff", 0.87);
    } else if (art === "leuchten") {
      const blitz = 0.42 * exp(-(((u - 0.41) * 14) ** 2)) + 0.18 * exp(-(((u - 0.6) * 11) ** 2));
      c.save();
      c.translate(584, 126);
      c.scale(1, 0.61);
      this.licht(c, 0, 0, 199, "#b3cfff", blitz);
      c.restore();
      c.globalAlpha = blitz * p;
      this.strich(c, "M662 63l-18 25 6 2 -19 13 3 6 -23 20M644 88l-17 1 -11 9", "#e4efff", 1.22);
    } else if (art === "glanz") {
      this.kamera(c, t, 38);
      const a = sin(PI * u) ** 4;
      this.licht(c, 311, 81, 62, "#59eaff", 0.52 * a);
      this.licht(c, 311, 81, 10, "#edffff", a);
      for (let j = 0; j < 12; j++) {
        c.save();
        c.translate(311, 81);
        c.rotate((j * PI) / 6 + 0.13 * u);
        c.globalAlpha = p * a * 0.5;
        this.strich(c, `M0 0L${j % 3 === 0 ? 78 : 19} 0`, "#bdfcff", 1.2);
        c.restore();
      }
    } else if (art === "schwarm") {
      for (let j = 0; j < 31; j++) {
        const k = 3 + 6 * streu(j + 12);
        const b = k * sin(57 * u + j);
        c.save();
        c.translate(-234 + 1165 * u - 185 * streu(j), 82 + 93 * streu(j + 64) + 32 * sin(6 * u + j * 0.17));
        c.fillStyle = "#0a111c";
        c.fill(new Path2D(`M0 1 Q${-k * 0.52} ${-b} ${-k} ${1 - b} Q-3 ${-b * 0.45} 0 3 Q3 ${-b * 0.45} ${k} ${1 - b} Q${k * 0.52} ${-b} 0 1`));
        c.restore();
      }
    }
    c.restore();
  }
}
