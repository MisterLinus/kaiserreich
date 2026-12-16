// Zeichnet einen Stammbaum als Bild (PNG), etwa zum Drucken oder zum
// Zeigen am Spieltisch. Rahmen, Bilder, Namen und Linien wie in der App.
import { dateiUrl, type Baumansicht } from "./kern";
import { rahmen as rahmenVon, rahmenbild } from "./rahmen";
import { RAHMEN_B, RAHMEN_H, linienstil, linienweg, umriss } from "./stammbaum";

function ladeBild(src: string): Promise<HTMLImageElement | null> {
  return new Promise((fertig) => {
    const bild = new Image();
    bild.crossOrigin = "anonymous";
    bild.onload = () => fertig(bild);
    bild.onerror = () => fertig(null);
    bild.src = src;
  });
}

/** Zeichnet ein Bild wie `object-fit: cover` mit gewählter Bildmitte. */
function decke(ctx: CanvasRenderingContext2D, bild: HTMLImageElement, x: number, y: number, b: number, h: number, mitte = { x: 50, y: 30 }) {
  const faktor = Math.max(b / bild.width, h / bild.height);
  const qb = b / faktor;
  const qh = h / faktor;
  const qx = (bild.width - qb) * (mitte.x / 100);
  const qy = (bild.height - qh) * (mitte.y / 100);
  ctx.drawImage(bild, qx, qy, qb, qh, x, y, b, h);
}

/** Das Bild als PNG in Base64. `farben` kommen aus dem Design (Hintergrund, Text, Linien). */
export async function baumAlsBild(baum: Baumansicht, farben: { grund: string; text: string; leise: string; akzent: string; warnung: string; schrift: string }, massstab = 2): Promise<string> {
  const ort = new Map(baum.personen.map((p) => [p.id, p]));
  const u = umriss(baum.personen);
  const rand = 40;
  const leinwand = document.createElement("canvas");
  leinwand.width = Math.ceil((u.b + rand * 2) * massstab);
  leinwand.height = Math.ceil((u.h + rand * 2 + 60) * massstab);
  const ctx = leinwand.getContext("2d");
  if (!ctx) throw new Error("Das Bild ließ sich nicht zeichnen.");
  ctx.scale(massstab, massstab);
  ctx.fillStyle = farben.grund;
  ctx.fillRect(0, 0, leinwand.width, leinwand.height);
  ctx.fillStyle = farben.text;
  ctx.font = `600 28px ${farben.schrift}`;
  ctx.textAlign = "center";
  ctx.fillText(baum.titel, (u.b + rand * 2) / 2, 40);
  ctx.translate(rand - u.x, rand + 60 - u.y);

  for (const l of baum.linien) {
    const von = ort.get(l.von);
    const nach = ort.get(l.nach);
    if (!von || !nach) continue;
    const stil = linienstil(l);
    const pfad = new Path2D(linienweg(l, von, nach));
    ctx.setLineDash(stil.muster ? stil.muster.split(" ").map(Number) : []);
    ctx.lineCap = stil.muster === "1 6" ? "round" : "butt";
    ctx.strokeStyle = l.nur_spielleitung ? farben.warnung : l.art === "ehe" ? farben.akzent : farben.leise;
    ctx.lineWidth = stil.doppelt ? stil.breite * 3 : stil.breite;
    ctx.stroke(pfad);
    if (stil.doppelt) {
      ctx.strokeStyle = farben.grund;
      ctx.lineWidth = stil.breite;
      ctx.stroke(pfad);
    }
  }
  ctx.setLineDash([]);

  const bilder = await Promise.all(
    baum.personen.map(async (p) => ({
      portrait: p.artikel?.bild ? await ladeBild(dateiUrl(p.artikel.bild)) : null,
      rahmen: await ladeBild(rahmenbild(p.rahmen)),
    })),
  );
  baum.personen.forEach((p, i) => {
    const o = rahmenVon(p.rahmen).oeffnung;
    const x = p.x - RAHMEN_B / 2;
    const fx = x + (o.x / 100) * RAHMEN_B;
    const fy = p.y + (o.y / 100) * RAHMEN_H;
    const fb = (o.b / 100) * RAHMEN_B;
    const fh = (o.h / 100) * RAHMEN_H;
    const { portrait, rahmen } = bilder[i];
    if (portrait) {
      try {
        decke(ctx, portrait, fx - 1, fy - 1, fb + 2, fh + 2, p.artikel?.bildmitte ?? undefined);
      } catch {
        /* ein Bild, das nicht gezeichnet werden darf, bleibt weg */
      }
    } else {
      ctx.fillStyle = farben.leise;
      ctx.globalAlpha = 0.25;
      ctx.fillRect(fx, fy, fb, fh);
      ctx.globalAlpha = 1;
      ctx.fillStyle = farben.text;
      ctx.font = `600 36px ${farben.schrift}`;
      ctx.fillText(p.platzhalter ? "?" : p.titel.slice(0, 1).toUpperCase(), p.x, fy + fh / 2 + 12);
    }
    if (rahmen) ctx.drawImage(rahmen, x, p.y, RAHMEN_B, RAHMEN_H);
    ctx.fillStyle = farben.text;
    ctx.font = `600 15px ${farben.schrift}`;
    ctx.fillText(p.titel, p.x, p.y + RAHMEN_H + 22, RAHMEN_B + 60);
    if (p.symbole.length) {
      ctx.fillStyle = farben.leise;
      ctx.font = `12px ${farben.schrift}`;
      ctx.fillText(p.symbole.map((s) => s.titel).join(" · "), p.x, p.y + RAHMEN_H + 42, RAHMEN_B + 60);
    }
  });
  const blob = await new Promise<Blob | null>((fertig) => leinwand.toBlob(fertig, "image/png"));
  if (!blob) throw new Error("Das Bild ließ sich nicht erzeugen.");
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let roh = "";
  for (let i = 0; i < bytes.length; i += 0x8000) roh += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(roh);
}
