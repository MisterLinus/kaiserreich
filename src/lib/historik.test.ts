import { describe, expect, it } from "vitest";
import { nimmHistorikSchrittZurueck, ordneNamen, reihenlage, ZEILE_H, type Hindernis, type Kurzbalken, type Namensfassung } from "./historik";
import { nimmSchrittZurueck } from "./stammbaum";

const HOCH = 20;
/** Prüft, was D1 verlangt: Kein Name liegt auf einem anderen oder auf einem Zeichen. */
function pruefe(balken: Kurzbalken[], zeichen: Hindernis[], fassung: Namensfassung, grenzen: [number, number] = [0, 2000]) {
  const orte = ordneNamen(balken, zeichen, HOCH, grenzen, fassung);
  expect(orte.size).toBe(balken.length);
  const felder = balken.map((b) => ({ ...b, ...orte.get(b.id)!, mitte: b.x }));
  for (const a of felder) {
    for (const b of felder) {
      if (a.id === b.id || a.reihe !== b.reihe) continue;
      const nebeneinander = a.x + a.breit <= b.x || b.x + b.breit <= a.x;
      expect(nebeneinander || a.stufe !== b.stufe, `${a.id} auf ${b.id}`).toBe(true);
      // Die Linie von b läuft von seiner Stufe hinab. Sie darf keinen tieferen Namen kreuzen.
      if (fassung === "linie" && a.stufe < b.stufe) expect(b.mitte <= a.x || b.mitte >= a.x + a.breit, `Linie von ${b.id} durch ${a.id}`).toBe(true);
    }
    for (const h of zeichen.filter((h) => h.reihe === a.reihe)) {
      expect(a.x >= h.bis || a.x + a.breit <= h.von || a.stufe * HOCH >= h.hoch, `${a.id} auf einem Zeichen`).toBe(true);
    }
  }
  return orte;
}

describe("Namen kurzer Balken (0.4.5)", () => {
  // Ein fester Zufall, damit ein Fehler wiederkommt.
  let keim = 7;
  const zufall = () => (keim = (keim * 16807) % 2147483647) / 2147483647;

  it.each(["versetzt", "linie"] as const)("hält 20 dichte Balken auseinander: %s", (fassung) => {
    for (let lauf = 0; lauf < 200; lauf++) {
      let x = zufall() * 100;
      const balken = Array.from({ length: 20 }, (_, i) => ({ id: `b${i}`, reihe: i % 5 === 4 ? 1 : 0, x: (x += zufall() * 30), breit: 30 + zufall() * 250 }));
      const zeichen = [40, 180, 300].map((von) => ({ reihe: 0, von, bis: von + 30, hoch: 26 })).concat({ reihe: 1, von: 0, bis: 200, hoch: 6 });
      pruefe(balken, zeichen, fassung);
    }
    pruefe([{ id: "a", reihe: 0, x: 50, breit: 80 }, { id: "b", reihe: 0, x: 50, breit: 80 }], [], fassung);
  });

  it("stellt einen einzelnen Namen mittig direkt über den Balken und hält ihn im Zeitraum", () => {
    expect(pruefe([{ id: "a", reihe: 0, x: 500, breit: 100 }], [], "versetzt").get("a")).toEqual({ x: 450, stufe: 0 });
    expect(pruefe([{ id: "a", reihe: 0, x: 5, breit: 100 }], [], "versetzt").get("a")!.x).toBe(0);
    expect(pruefe([{ id: "a", reihe: 0, x: 1995, breit: 100 }], [], "versetzt").get("a")!.x).toBe(1900);
  });
});

describe("Reihen mit zusätzlichem Platz", () => {
  it("rechnet ohne Zusatz wie bisher", () => {
    const l = reihenlage(new Map([[1, -4]]));
    for (const r of [0, 1, 5]) expect(l.oben(r)).toBe(r * ZEILE_H);
  });
  it("findet Reihe und Stelle in beide Richtungen", () => {
    const l = reihenlage(new Map([[1, 40]]));
    expect([l.oben(0), l.oben(1), l.oben(2), l.hoehe(3)]).toEqual([0, 104, 168, 232]);
    for (const y of [0, 30, 64, 100, 167, 168, 500]) expect(l.y(l.stelle(y))).toBeCloseTo(y);
    expect([10, 100, 140, 190].map(l.naechste)).toEqual([0, 1, 2, 2]);
    expect(l.naechste(-50)).toBe(0);
  });
});

describe("Standard-Ansicht zurücknehmen", () => {
  const start = { x: 1, y: 2, zoom: 3 };
  it("in beiden Bäumen, ohne spätere Arbeit anzufassen", () => {
    expect(nimmHistorikSchrittZurueck({ start, einrasten_aus: true }, { start }, {})).toMatchObject({ start: undefined, einrasten_aus: true });
    expect(nimmHistorikSchrittZurueck({}, {}, { start }).start).toEqual(start);
    const b = { rahmen: "r" };
    expect(nimmSchrittZurueck({ ...b, start, namen_aus: true }, { ...b, start }, b)).toMatchObject({ start: undefined, namen_aus: true });
  });
});
