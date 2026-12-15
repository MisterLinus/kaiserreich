import { describe, expect, it } from "vitest";
import { bildflaeche, ebenenpfad, EFFEKTARTEN, einstellungenFuer, ereignis, farbmischung, huelle, istStrecke, neuerEffekt, schichten, wirkung, wirksameDauer, zeichne, zufall, type Effekt, type Zeichenwahl } from "./effekte";

/** Ein Stift, der alles mitmacht und zählt, wie oft gezeichnet wurde. */
function stift() {
  const zaehler = { striche: 0 };
  const verlauf = { addColorStop: () => {} };
  const c = new Proxy({} as Record<string, unknown>, {
    get(ziel, name: string) {
      if (name in ziel) return ziel[name];
      if (name.startsWith("create")) return () => verlauf;
      return () => {
        if (name === "fill" || name === "stroke" || name === "drawImage" || name === "fillRect") zaehler.striche++;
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
    const quelle = { bild: {} as CanvasImageSource, b: 3840, h: 2160 };
    const wahl: Zeichenwahl = { quelle, ebene: () => quelle, hilfe: () => ({ flaeche: {} as CanvasImageSource, c: stift().c }) };
    for (const { wert } of EFFEKTARTEN) {
      const { c, zaehler } = stift();
      const e: Effekt = { ...neuerEffekt(wert), alle: wert === "blitz" ? 5 : 0, dauer: 1, bild: wert === "ebene" ? "Kopf.png" : null };
      for (let t = 0; t < 12; t += 0.07) zeichne(c, [e], t, bild, wahl);
      // Auch die ruhige Zone zeichnet: Sie löscht einen Teil heraus.
      expect(zaehler.striche, wert).toBeGreaterThan(0);
      expect(istStrecke(wert)).toBe(["bahn", "schimmer", "flug", "kegel"].includes(wert));
    }
    // Ohne Bild bleiben Bildteile einfach weg, statt zu stolpern.
    for (const wert of ["beben", "wehen", "schweben", "drehen", "verzerrung", "lidschlag"] as const) {
      const { c, zaehler } = stift();
      for (let t = 0; t < 30; t += 0.5) zeichne(c, [{ ...neuerEffekt(wert), dauer: 1 }], t, bild);
      expect(zaehler.striche, wert).toBe(0);
    }
    const { c, zaehler } = stift();
    zeichne(c, [{ ...neuerEffekt("nebel"), an: false }, { ...neuerEffekt("puls"), staerke: 0 }], 3, bild);
    expect(zaehler.striche).toBe(0);
  });

  it("formt Ereignisse: weich, mit Auf-, Halte- und Abblendzeit, als Herzschlag oder mehrfach", () => {
    const e = neuerEffekt("puls");
    expect(huelle(e, 0.5)).toBeCloseTo(1);
    expect(huelle(e, 0)).toBeCloseTo(0);
    expect(huelle(e, 1)).toBe(0);
    const stufen = { ...e, auf: 1, halten: 2, ab: 1 };
    expect(wirksameDauer(stufen)).toBe(4);
    expect(huelle(stufen, 0.5)).toBe(1);
    expect(huelle(stufen, 0.1)).toBeGreaterThan(0);
    expect(huelle(stufen, 0.1)).toBeLessThan(1);
    expect(huelle(stufen, 0.99)).toBeLessThan(0.05);
    // Dreimal blinken: drei Spitzen.
    const blinken = { ...e, wiederholen: 3 };
    const spitzen = [1 / 6, 0.5, 5 / 6].map((p) => huelle(blinken, p));
    for (const s of spitzen) expect(s).toBeCloseTo(1);
    expect(huelle(blinken, 1 / 3)).toBeCloseTo(0);
    // Herzschlag: zwei Schläge, dazwischen Ruhe, der zweite schwächer.
    const herz = { ...e, form: "herzschlag" };
    expect(huelle(herz, 0.15)).toBeCloseTo(1);
    expect(huelle(herz, 0.35)).toBe(0);
    expect(huelle(herz, 0.55)).toBeCloseTo(0.7);
    expect(farbmischung("#000000", "#ffffff", 0.5)).toBe("#808080");
  });

  it("koppelt Effekte: Ausgelöstes kommt nach dem anderen, Folgendes leuchtet mit ihm", () => {
    const beben: Effekt = { ...neuerEffekt("beben"), name: "Beben", alle: 30, dauer: 1 };
    const staub: Effekt = { ...neuerEffekt("staub"), name: "Staub", ausloeser: "Beben", kopplung: "ausloesen", verzoegerung: 0.5, dauer: 3 };
    const liste = [beben, staub];
    // Der Staub rieselt genau dann, wenn das Beben eine halbe Sekunde zurückliegt.
    let bebenBeginn = -1;
    for (let t = 0; t < 60 && bebenBeginn < 0; t += 0.01) if (ereignis(t, 30, 0, 1, 1)?.p !== undefined) bebenBeginn = t;
    expect(bebenBeginn).toBeGreaterThanOrEqual(0);
    const bild = bildflaeche(1600, 900, 1600, 900);
    const zaehle = (t: number) => {
      const { c, zaehler } = stift();
      zeichne(c, liste, t, bild, { mischung: "" });
      return zaehler.striche;
    };
    expect(zaehle(bebenBeginn + 1.5)).toBeGreaterThan(0);
    expect(zaehle(bebenBeginn + 10)).toBe(0);
    // Folgen: so hell, wie der andere gerade ist.
    const flamme: Effekt = { ...neuerEffekt("glanz"), name: "Signal", alle: 10, dauer: 2 };
    expect(wirkung(flamme, 1, 0, [flamme])).toBeGreaterThanOrEqual(0);
    let hoechst = 0;
    for (let t = 0; t < 20; t += 0.1) hoechst = Math.max(hoechst, wirkung(flamme, 1, t, [flamme]));
    expect(hoechst).toBeGreaterThan(0.95);
    expect(wirkung(neuerEffekt("nebel"), 1, 3)).toBe(1);
  });

  it("verteilt Effekte auf Schichten je Mischart und dämpft in der ruhigen Zone", () => {
    const hell: Effekt = { ...neuerEffekt("puls"), mischung: "bildschirm" };
    const dunkel: Effekt = { ...neuerEffekt("puls"), mischung: "abdunkeln" };
    const deckend: Effekt = { ...neuerEffekt("puls"), mischung: "normal" };
    expect(schichten([hell, dunkel, deckend, neuerEffekt("ruhe")])).toEqual(["", "bildschirm", "abdunkeln"]);
    expect(schichten([hell])).toEqual(["bildschirm"]);
    const bild = bildflaeche(1600, 900, 1600, 900);
    const { c, zaehler } = stift();
    zeichne(c, [hell, dunkel], 1, bild, { mischung: "bildschirm" });
    const nurHell = zaehler.striche;
    expect(nurHell).toBeGreaterThan(0);
    // Die ruhige Zone löscht einen Teil wieder heraus: ein Bild mehr.
    const ruhe: Effekt = { ...neuerEffekt("ruhe"), staerke: 0.7 };
    const mit = stift();
    zeichne(mit.c, [hell, ruhe], 1, bild, { mischung: "bildschirm", hilfe: () => ({ flaeche: {} as CanvasImageSource, c: stift().c }) });
    expect(mit.zaehler.striche).toBe(nurHell + 1);
  });

  it("zeigt im Editor nur, was bei einer Art wirkt, und findet Ebenen-Bilder neben dem Bild", () => {
    const felder = (art: Parameters<typeof einstellungenFuer>[0]) => einstellungenFuer(art).map((s) => s.feld);
    expect(felder("nebel")).toContain("richtung");
    expect(felder("nebel")).toContain("pendeln");
    expect(felder("puls")).not.toContain("pendeln");
    expect(felder("wehen")).toContain("anker");
    expect(felder("lauflicht")).toContain("punkte");
    for (const art of EFFEKTARTEN) expect(felder(art.wert)).toContain("ausloeser");
    expect(ebenenpfad("C:\\Daten\\hauptmenue\\Phönix.png", "Kopf.png")).toBe("C:\\Daten\\hauptmenue\\Phönix.png.ebenen\\Kopf.png");
    expect(ebenenpfad("/daten/Phönix.png", "Kopf.png")).toBe("/daten/Phönix.png.ebenen/Kopf.png");
  });

  it("malt bewegte Bildteile vor Licht und Nebel, damit sie nichts zudecken", () => {
    const bild = bildflaeche(1600, 900, 1600, 900);
    const reihe: string[] = [];
    const c = new Proxy({} as Record<string, unknown>, {
      get(_z, name: string) {
        if (name === "drawImage") return () => reihe.push("bildteil");
        if (name === "fill") return () => reihe.push("licht");
        if (name.startsWith("create")) return () => ({ addColorStop() {} });
        return () => undefined;
      },
      set: () => true,
    }) as unknown as CanvasRenderingContext2D;
    const licht: Effekt = { ...neuerEffekt("puls"), dauer: 4 };
    const beben: Effekt = { ...neuerEffekt("schweben"), dauer: 4 };
    const quelle = { bild: {} as CanvasImageSource, b: 1600, h: 900 };
    zeichne(c, [licht, beben], 1, bild, { quelle, hilfe: () => ({ flaeche: {} as CanvasImageSource, c: stift().c }) });
    expect(reihe[0]).toBe("bildteil");
    expect(reihe).toContain("licht");
  });
});
