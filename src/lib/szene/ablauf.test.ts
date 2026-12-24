import { describe, expect, it } from "vitest";
import { ausschnitt, dunkel, Ereignislauf, mappenlage, Mappenlauf, ruht, szeneBrauchbar, waehle, type Blatt, type Szene } from "./ablauf";

const blatt = (gewicht: number): Blatt => ({ name: "Probe", gewicht, bild: 0, ort: "", titel: "", zeilen: [], farbe: "#ffffff", lichter: [] });
const szene: Szene = { format: 1, dauer: 100, licht: { an: [40, 44], aus: [50, 54], ruhe: [42, 50] } };

describe("lange Fassung eines Hintergrunds", () => {
  it("nimmt nur Szenen, die sie versteht", () => {
    expect(szeneBrauchbar(szene)).toBe(true);
    expect(szeneBrauchbar({ ...szene, mappe: { bilder: ["a.png"], blaetter: [blatt(1)] } })).toBe(true);
    for (const falsch of [null, "x", {}, { ...szene, format: 2 }, { ...szene, dauer: 0 }, { ...szene, mappe: { bilder: [], blaetter: [blatt(1)] } }, { ...szene, wetter: [] }, { ...szene, gesichter: { bild: "a", liste: [{ gewicht: 0, farbe: "#fff" }] } }])
      expect(szeneBrauchbar(falsch), JSON.stringify(falsch)).toBe(false);
  });

  it("zieht nach Gewicht", () => {
    const liste = [{ gewicht: 25 }, { gewicht: 74 }, { gewicht: 1 }];
    expect([0, 0.249, 0.25, 0.98, 0.99, 0.9999].map((z) => waehle(liste, () => z))).toEqual([0, 0, 1, 1, 2, 2]);
  });

  it("wird zum Höhepunkt dunkel und beginnt dann nichts Neues", () => {
    expect([0, 42, 47, 60].map((t) => dunkel(szene, t))).toEqual([0, 0.5, 1, 0]);
    expect([41, 45, 51].map((t) => ruht(szene, t))).toEqual([false, true, false]);
    const e = new Ereignislauf([{ gewicht: 1 }], () => 2, () => 3, 1, () => 0);
    expect(e.rueckeVor(1.5, true)).toBeNull();
    expect(e.rueckeVor(0, false)).toBe(0);
    e.rueckeVor(1, false);
    expect(e.lauf).toBe(0.5);
    e.rueckeVor(1.5, false);
    expect(e.lauf).toBeNull();
    expect(e.rueckeVor(3, false)).toBe(0);
  });

  it("blättert nach 6 bis 15 Sekunden um und wartet, solange jemand liest", () => {
    const m = new Mappenlauf([blatt(1), blatt(1)], () => 0);
    expect(m.dauer).toBe(6);
    m.halte(true);
    expect(m.rueckeVor(20)).toBe(false);
    m.halte(false);
    expect(m.rueckeVor(5)).toBe(false);
    expect(m.rueckeVor(1)).toBe(true);
    expect([m.stelle, m.naechste, m.vergangen]).toEqual([0, 0, m.dauer]);
    m.rueckeVor(1.3);
    expect([m.naechste, m.vergangen]).toEqual([null, 0]);
  });

  it("legt Film und Mappe bei jeder Fensterform in denselben Rahmen", () => {
    expect(ausschnitt(1600, 900)).toEqual({ breite: 1600, hoehe: 900, links: 0, oben: 0 });
    const breit = ausschnitt(3440, 1080);
    expect([breit.breite, breit.links, breit.oben]).toEqual([3440, 0, (1080 - 1935) / 2]);
    const schmal = ausschnitt(900, 900);
    expect([schmal.breite, schmal.hoehe, schmal.links]).toEqual([1600, 900, -350]);
  });

  it("schließt die Kamerafahrt an der Schleife ohne Sprung", () => {
    const [a, b] = [mappenlage(0, 108), mappenlage(108, 108)];
    expect(b.x).toBeCloseTo(a.x);
    expect(b.massstab).toBeCloseTo(a.massstab);
  });
});
