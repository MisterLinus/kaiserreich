// Zeichnet die offene Mappe: links die Beschreibung, rechts das Bild, dazu
// das Umblättern und ein leiser Effekt auf dem Bild (0.5.4).
import { UMBLAETTERN, type Blatt, type Mappenlauf } from "./ablauf";

const B = 576;
const H = 850;
/** Das Bild der ganzen Mappe. */
export const MAPPE = { breite: 1584, hoehe: 960 };

type Stift = CanvasRenderingContext2D;

function leinwand(breite: number, hoehe: number): [HTMLCanvasElement, Stift] {
  const el = document.createElement("canvas");
  el.width = breite;
  el.height = hoehe;
  const c = el.getContext("2d");
  if (!c) throw new Error("Keine Zeichenfläche");
  return [el, c];
}

function schatten(c: Stift, links: boolean) {
  const g = c.createLinearGradient(0, 0, B, 0);
  g.addColorStop(0, links ? "#3b1a072c" : "#100807bb");
  g.addColorStop(0.14, "#29180d12");
  g.addColorStop(0.85, "#2d17060b");
  g.addColorStop(1, links ? "#160a06b0" : "#32190444");
  c.fillStyle = g;
  c.fillRect(0, 0, B, H);
}

function bildseite(b: Blatt, boegen: HTMLImageElement[]) {
  const [el, c] = leinwand(B, H);
  const bogen = boegen[Math.floor(b.bild / 3)];
  const breite = bogen.naturalWidth / 3;
  c.drawImage(bogen, breite * (b.bild % 3) + 2, 2, breite - 4, bogen.naturalHeight - 4, 0, 0, B, H);
  schatten(c, false);
  return el;
}

function textseite(b: Blatt) {
  const [el, c] = leinwand(B, H);
  c.fillStyle = "#cbb190";
  c.fillRect(0, 0, B, H);
  let saat = 412;
  const zufall = () => (saat = (saat * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < 20000; i++) {
    c.fillStyle = i % 2 ? "#451a0710" : "#fff4c414";
    c.fillRect(zufall() * B, zufall() * H, 1 + zufall() * 3, 1 + zufall() * 3);
  }
  c.strokeStyle = "#5e382a";
  c.fillStyle = "#422b20";
  c.lineWidth = 2;
  for (const a of [23, 29]) c.strokeRect(a, a, B - 2 * a, H - 2 * a);
  c.textAlign = "center";
  c.font = "italic 31px Georgia";
  c.fillText(b.ort, 288, 89, 456);
  // Die Windrose.
  c.save();
  c.translate(288, 255);
  c.globalAlpha = 0.76;
  for (const r of [38, 83, 105, 110, 128]) {
    c.beginPath();
    c.arc(0, 0, r, 0, 7);
    c.stroke();
  }
  for (let k = 0; k < 96; k++) {
    c.rotate(Math.PI / 48);
    c.fillRect(0, 111, 1.6, k % 4 ? 5 : 14);
  }
  for (let k = 0; k < 8; k++) {
    const spitze = k % 2 ? -72 : -125;
    c.rotate(Math.PI / 4);
    c.beginPath();
    c.moveTo(-15, 0);
    c.lineTo(0, spitze);
    c.lineTo(15, 0);
    c.lineTo(0, -29);
    c.closePath();
    c.stroke();
    c.beginPath();
    c.moveTo(-15, 0);
    c.lineTo(0, spitze);
    c.lineTo(0, -29);
    c.fill();
  }
  c.restore();
  c.font = "bold 39px Georgia";
  c.fillText(b.name, 288, 451, 460);
  c.font = "italic 28px Georgia";
  c.fillText(b.titel, 288, 495, 460);
  c.font = "27px Georgia";
  let y = 562;
  for (const text of b.zeilen) {
    let reihe = "";
    for (const wort of text.split(" ")) {
      if (c.measureText(reihe + wort).width > 442) {
        c.fillText(reihe.trim(), 288, y);
        y += 36;
        reihe = "";
      }
      reihe += wort + " ";
    }
    c.fillText(reihe.trim(), 288, y);
    y += 44;
  }
  // Das Siegel mit dem Anfangsbuchstaben.
  c.translate(288, 760);
  const siegel = c.createRadialGradient(-18, -18, 0, 0, 0, 51);
  siegel.addColorStop(0, "#a13d26");
  siegel.addColorStop(0.8, "#5e130e");
  siegel.addColorStop(1, "#93281e");
  c.fillStyle = siegel;
  c.beginPath();
  for (let j = 0; j < 90; j++) {
    const a = j * 0.07;
    const r = 50 + 2 * Math.cos(a * 11);
    c.lineTo(r * Math.cos(a), r * Math.sin(a));
  }
  c.fill();
  c.strokeStyle = "#e49d59";
  c.beginPath();
  c.arc(0, 0, 37, 0, 7);
  c.stroke();
  c.fillStyle = "#efbd78";
  c.font = "italic bold 40px Georgia";
  c.fillText(b.name.charAt(0), 0, 13);
  c.setTransform(1, 0, 0, 1, 0, 0);
  schatten(c, true);
  return el;
}

function effekt(c: Stift, b: Blatt, t: number) {
  const schein = (x: number, y: number, r: number, kraft: number) => {
    const g = c.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, "#fff");
    g.addColorStop(0.16, b.farbe);
    g.addColorStop(1, `${b.farbe}00`);
    c.globalAlpha = Math.max(0, Math.min(1, kraft));
    c.fillStyle = g;
    c.fillRect(x - r, y - r, 2 * r, 2 * r);
  };
  c.save();
  c.globalCompositeOperation = "lighter";
  const kraft = Math.min(1, t * 0.7) * (0.48 + 0.32 * Math.sin(2.35 * t));
  b.lichter.forEach(([x, y], j) => schein(x * B, y * H, 39 + 12 * Math.sin(3 * t + j), kraft));
  if (b.effekt === "wirbel" || b.effekt === "blitz") {
    const wirbel = b.effekt === "wirbel";
    c.strokeStyle = b.farbe;
    c.lineWidth = 3;
    for (const [x, y] of b.lichter.slice(0, 2)) {
      c.globalAlpha = kraft;
      c.beginPath();
      for (let n = 0; n < 100; n++) {
        const dx = wirbel ? Math.sin(n * 0.13 - t * 3) * n * 0.47 : n * 1.35 + 9 * Math.sin(n * 0.8 + Math.floor(t * 9));
        c.lineTo(x * B + dx, y * H - n * (wirbel ? 2.45 : 0.61));
      }
      c.stroke();
    }
  } else if (b.effekt === "wurf") {
    const f = (t * 0.5) % 1;
    schein(24 + 81 * f * f, 358 + 240 * f, 42, 0.65 * Math.sin(Math.PI * f));
  } else if (b.effekt) {
    const regen = b.effekt === "regen";
    for (let k = 0; k < 44; k++) {
      const x = 22 + ((k * 137) % 523) + 12 * Math.sin(t + k);
      const y = 30 + ((k * 193 + t * (regen ? 375 : 65)) % 787);
      if (regen) {
        c.globalAlpha = 0.4;
        c.fillStyle = "#bbdafe";
        c.fillRect(x, y, 1.3, 18);
      } else if (b.effekt !== "glut" || k % 3 === 0) {
        schein(x, b.effekt === "schnee" ? y : H - y, b.effekt === "feuer" ? 10 : 5, 0.3 + 0.27 * Math.sin(t * 3 + k));
      }
    }
  }
  c.restore();
}

export class Mappenbild {
  private readonly seiten: [HTMLCanvasElement, HTMLCanvasElement][];
  private readonly puffer: HTMLCanvasElement;
  private readonly c: Stift;
  private readonly ruecken: HTMLCanvasElement;
  private rueckenStand = "";

  constructor(
    private readonly blaetter: Blatt[],
    boegen: HTMLImageElement[],
  ) {
    this.seiten = blaetter.map((b) => [textseite(b), bildseite(b, boegen)]);
    [this.puffer, this.c] = leinwand(MAPPE.breite, MAPPE.hoehe);
    this.ruecken = document.createElement("canvas");
  }

  /** Einband, Schatten und die beiden liegenden Seiten; neu nur beim Umblättern. */
  private einband(links: number, rechts: number) {
    const stand = `${links}/${rechts}/${this.puffer.width}`;
    if (stand === this.rueckenStand) return this.ruecken;
    this.rueckenStand = stand;
    this.ruecken.width = this.puffer.width;
    this.ruecken.height = this.puffer.height;
    const c = this.ruecken.getContext("2d")!;
    const f = this.puffer.width / MAPPE.breite;
    c.imageSmoothingQuality = "high";
    c.scale(f, this.puffer.height / MAPPE.hoehe);
    c.translate(802, 476);
    c.transform(1, 0.044, -0.145, 0.946, 0, 0);
    c.shadowBlur = 23 * f;
    c.shadowOffsetY = 16 * f;
    c.shadowColor = "#080509ee";
    c.fillStyle = "#311c17";
    c.fillRect(-612, -449, 1224, 910);
    c.shadowColor = "transparent";
    c.strokeStyle = "#a57544";
    c.lineWidth = 5;
    c.strokeRect(-605, -441, 1210, 892);
    c.lineWidth = 2;
    c.strokeRect(-595, -432, 1190, 876);
    c.fillStyle = "#795235";
    c.fillRect(-585, -418, 1170, 860);
    c.drawImage(this.seiten[links][0], -578, -425);
    c.drawImage(this.seiten[rechts][1], 2, -425);
    return this.ruecken;
  }

  /** Malt die Mappe in `ziel`. `kuehl` (0 bis 1) taucht sie in das Licht des Films, `null` lässt sie, wie sie ist. */
  male(ziel: HTMLCanvasElement, lauf: Mappenlauf, kuehl: number | null) {
    const aus = ziel.getContext("2d");
    if (!aus || ziel.width === 0) return;
    const breite = Math.min(MAPPE.breite, ziel.width * 2);
    if (this.puffer.width !== breite) {
      this.puffer.width = breite;
      this.puffer.height = Math.round((breite * MAPPE.hoehe) / MAPPE.breite);
      this.c.imageSmoothingQuality = "high";
    }
    const { stelle: i, naechste: j, vergangen: t, dauer } = lauf;
    const c = this.c;
    c.setTransform(this.puffer.width / MAPPE.breite, 0, 0, this.puffer.height / MAPPE.hoehe, 0, 0);
    c.clearRect(0, 0, MAPPE.breite, MAPPE.hoehe);
    c.drawImage(this.einband(i, j ?? i), 0, 0, MAPPE.breite, MAPPE.hoehe);
    c.save();
    c.translate(802, 476);
    c.transform(1, 0.044, -0.145, 0.946, 0, 0);
    if (j === null) {
      c.save();
      c.translate(2, -425);
      effekt(c, this.blaetter[i], t);
      c.restore();
    } else {
      let f = Math.max(0, Math.min(1, (t - dauer) / UMBLAETTERN));
      f = f * f * (3 - 2 * f);
      const seite = Math.cos(f * Math.PI);
      const hub = Math.sin(f * Math.PI);
      c.fillStyle = `rgba(15,7,3,${0.34 * hub})`;
      c.fillRect(-B, -425, 2 * B, H);
      // Das Blatt hängt am Bund, sein freier Rand hebt sich zum Betrachter.
      const blatt = seite >= 0 ? this.seiten[i][1] : this.seiten[j][0];
      for (let x = 0; x < B; x += 3) {
        const u = x / B;
        const dy = hub * u * 37;
        const weit = seite * (1 + 0.08 * hub * u);
        const pos = x * weit;
        c.drawImage(blatt, seite > 0 ? x : B - x - 3, 0, 3, H, seite >= 0 ? pos : pos + 3 * weit, -425 - dy, Math.abs(weit) * 3.3 + 0.6, H + dy * 0.56);
      }
    }
    c.strokeStyle = "#362219";
    c.lineWidth = 6;
    c.beginPath();
    c.moveTo(0, -426);
    c.lineTo(0, 437);
    c.stroke();
    c.fillStyle = "#a37445";
    for (let y = -398; y < 423; y += 40) c.fillRect(-9, y, 18, 4);
    c.restore();

    aus.imageSmoothingQuality = "high";
    aus.clearRect(0, 0, ziel.width, ziel.height);
    aus.drawImage(this.puffer, 0, 0, ziel.width, ziel.height);
    if (kuehl === null) return;
    aus.save();
    aus.globalCompositeOperation = "source-atop";
    const licht = aus.createLinearGradient(0, 0, ziel.width, ziel.height);
    licht.addColorStop(0, `rgba(24,36,64,${0.055 + 0.27 * kuehl})`);
    licht.addColorStop(0.71, `rgba(31,21,49,${0.08 + 0.19 * kuehl})`);
    licht.addColorStop(1, `rgba(167,112,62,${0.04 + 0.09 * kuehl})`);
    aus.fillStyle = licht;
    aus.fillRect(0, 0, ziel.width, ziel.height);
    aus.restore();
  }
}
