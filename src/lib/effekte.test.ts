import { describe, expect, it } from "vitest";
import { bildflaeche, EFFEKTARTEN, ereignis, istStrecke, neuerEffekt, zeichne, zufall } from "./effekte";

/** Ein Stift, der alles mitmacht und zählt, wie oft gezeichnet wurde. */
function stift() {
  const zaehler = { striche: 0 };
  const verlauf = { addColorStop: () => {} };
  const c = new Proxy({} as Record<string, unknown>, {
    get(ziel, name: string) {
      if (name in ziel) return ziel[name];
      if (name.startsWith("create")) return () => verlauf;
      return () => {
        if (name === "fill" || name === "stroke") zaehler.striche++;
      };
    },
    set(ziel, name: string, wert) {
      ziel[name] = wert;
      return true;
    },
  });
  return { c: c as unknown as CanvasRenderingContext2D, zaehler };
}

describe("Effekte", () => {
  it("rechnet aus, wo das Bild auf der Fläche liegt", () => {
    // Breites Fenster, Bild füllt: oben und unten steht etwas über.
    expect(bildflaeche(2000, 500, 1600, 900)).toEqual({ x: 0, y: -312.5, b: 2000, h: 1125 });
    // Hohes Fenster: links und rechts steht etwas über.
    expect(bildflaeche(900, 900, 1600, 900)).toEqual({ x: -350, y: 0, b: 1600, h: 900 });
    // Ganz hineinpassen lässt Ränder frei.
    expect(bildflaeche(900, 900, 1600, 900, "contain")).toEqual({ x: 0, y: 196.875, b: 900, h: 506.25 });
    expect(bildflaeche(800, 600, 0, 0)).toEqual({ x: 0, y: 0, b: 800, h: 600 });
  });

  it("liefert zu derselben Zahl dieselbe Zufallszahl", () => {
    expect(zufall(7)).toBe(zufall(7));
    for (let i = 0; i < 200; i++) expect(zufall(i)).toBeGreaterThanOrEqual(0), expect(zufall(i)).toBeLessThan(1);
  });

  it("lässt Ereignisse dauernd laufen oder in Abständen kommen", () => {
    // Ohne Abstand läuft es im Kreis.
    expect(ereignis(1, 0, 0, 4, 1)).toEqual({ p: 0.25, k: 0 });
    expect(ereignis(9, 0, 0, 4, 1)).toEqual({ p: 0.25, k: 2 });
    // Mit Abstand: ein Ereignis von 2 Sekunden alle 20 Sekunden.
    let an = 0;
    let beginne = 0;
    let vorher = false;
    for (let t = 0; t < 200; t += 0.1) {
      const e = ereignis(t, 20, 0, 2, 3);
      if (e) expect(e.p).toBeGreaterThanOrEqual(0), expect(e.p).toBeLessThan(1), an++;
      if (e && !vorher) beginne++;
      vorher = !!e;
    }
    expect(beginne).toBe(10);
    expect(Math.round(an / 10)).toBe(20);
    // Mit Streuung kommen die Ereignisse unregelmäßig, aber gleich oft.
    let streu = 0;
    vorher = false;
    for (let t = 0; t < 2000; t += 0.1) {
      const e = ereignis(t, 20, 8, 1, 5);
      if (e && !vorher) streu++;
      vorher = !!e;
    }
    expect(streu).toBeGreaterThanOrEqual(98);
    expect(streu).toBeLessThanOrEqual(101);
  });

  it("zeichnet jede Art, ohne zu stolpern, und lässt Ausgeschaltetes weg", () => {
    const bild = bildflaeche(1600, 900, 3840, 2160);
    for (const { wert } of EFFEKTARTEN) {
      const { c, zaehler } = stift();
      const e = { ...neuerEffekt(wert), alle: wert === "blitz" ? 5 : 0, dauer: 1 };
      for (let t = 0; t < 12; t += 0.07) zeichne(c, [e], t, bild);
      expect(zaehler.striche, wert).toBeGreaterThan(0);
      expect(istStrecke(wert)).toBe(wert === "bahn" || wert === "schimmer");
    }
    const { c, zaehler } = stift();
    zeichne(c, [{ ...neuerEffekt("nebel"), an: false }, { ...neuerEffekt("puls"), staerke: 0 }], 3, bild);
    expect(zaehler.striche).toBe(0);
  });
});
