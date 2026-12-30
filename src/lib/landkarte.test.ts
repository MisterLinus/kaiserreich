import { describe, expect, it } from "vitest";
import type { Kampagne } from "./kern";
import { alles, ANFANG, einwohner, GANZ, halte, karteVon, lage, mitte, NAEHE_MAX, naeher, namensplaetze, ohneBesitzer, schiebe, stelle, wechsle } from "./landkarte";

const f = { breite: 1200, hoehe: 600, form: 1.5 };
const k = { formatversion: 1, id: "k", name: "Teich", stand: "laeuft", heute: "3. Mai", karten: [{ id: "a", kartenbesitzer: [{ id: "frosch" }, { id: "reiher" }], provinzen: [{ id: "ufer", besitzer: "frosch" }] }] } as Kampagne;

describe("Der Blick auf die Karte", () => {
  it("geht nie aus dem Fenster verloren", () => {
    for (const zoom of [0.1, 1, 3, 99])
      for (const [dx, dy] of [[1e6, 1e6], [-1e6, -1e6], [0, 0]]) {
        const b = schiebe(halte({ ...ANFANG, zoom }, f), f, dx, dy);
        const l = lage(b, f);
        expect(b.zoom).toBeGreaterThanOrEqual(1);
        expect(b.zoom).toBeLessThanOrEqual(NAEHE_MAX);
        // Entweder ist das Fenster gefüllt, oder das Bild liegt ganz darin.
        for (const [von, lang, fenster] of [[l.links, l.breite, f.breite], [l.oben, l.hoehe, f.hoehe]]) {
          if (lang >= fenster) expect(von <= 0.01 && von + lang >= fenster - 0.01).toBe(true);
          else expect(von >= 0 && von + lang <= fenster).toBe(true);
        }
      }
  });
  it("hält beim Vergrößern fest, was unter dem Zeiger liegt", () => {
    const vor = stelle(ANFANG, f, 700, 250);
    const nach = stelle(naeher(ANFANG, f, 3, 700, 250), f, 700, 250);
    expect(Math.abs(vor.x - nach.x)).toBeLessThan(3);
    expect(Math.abs(vor.y - nach.y)).toBeLessThan(3);
  });
  it("nennt nur Stellen auf dem Bild", () => expect(stelle(ANFANG, f, -500, 5000)).toEqual({ x: 0, y: GANZ }));
});

describe("Die Karte", () => {
  it("setzt den Namen in die Fläche, auch wenn sie um die Ecke geht", () => {
    const m = mitte(["0,0 3000,0 3000,7000 10000,7000 10000,10000 0,10000", "1,1 2,1 2,2"])!;
    expect(m.x < 3000 || m.y > 7000).toBe(true);
    expect(m.platz).toBeGreaterThan(1200);
    expect(mitte([])).toBeNull();
  });
  it("rückt den Namen einer Provinz von Orten und anderen Namen weg, aber nicht aus ihr hinaus", () => {
    const p = (id: string) => ({ id, name: "Ufer", umriss: ["2000,2000 8000,2000 8000,8000 2000,8000"] });
    const frei = namensplaetze([p("a"), p("b")], [], 1200, 800);
    expect(frei.get("a")).toMatchObject({ x: 5000, y: 5000 });
    expect(Math.abs(frei.get("a")!.y - frei.get("b")!.y) * 0.08 + Math.abs(frei.get("a")!.x - frei.get("b")!.x) * 0.12).toBeGreaterThan(20);
    const n = namensplaetze([p("a")], [{ x: 5000, y: 5000, name: "Steg" }], 1200, 800).get("a")!;
    expect(Math.hypot((n.x - 5000) * 0.12, (n.y - 5000) * 0.08)).toBeGreaterThan(30);
    expect(n.x > 2000 && n.x < 8000 && n.y > 2000 && n.y < 8000).toBe(true);
    expect(namensplaetze([{ ...p("a"), umriss: [] }], [], 1200, 800).size).toBe(0);
  });
  it("notiert jeden Wechsel mit dem Tag der Handlung, und nur echte", () => {
    const x = karteVon(wechsle(k, "ufer", "reiher", 5))!;
    expect(x.provinzen![0].besitzer).toBe("reiher");
    expect(x.wechsel).toMatchObject([{ am: 5, tag: "3. Mai", provinz: "ufer", von: "frosch", nach: "reiher" }]);
    expect(karteVon(wechsle(k, "ufer", "frosch"))!.wechsel).toBeUndefined();
  });
  it("nimmt einem gelöschten Besitzer seine Provinzen", () => expect(ohneBesitzer(karteVon(k)!, "frosch").provinzen![0].besitzer).toBe(""));
  it("kennzeichnet bei der Spielleitung, was verdeckt ist", () => expect(alles(karteVon(k)!).provinzen[0].verborgen).toBe(true));
  it("nennt eine unbekannte Einwohnerzahl nicht null", () => {
    expect(einwohner(0)).toBe("Einwohnerzahl unbekannt");
    expect(einwohner(12500)).toBe("12.500 Einwohner");
  });
});
