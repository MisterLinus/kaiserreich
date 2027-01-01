import { describe, expect, it } from "vitest";
import { bildteil } from "./bildlage";
import { nachSets } from "./profilfreigaben";
import { alsAngabe, geschoben, gezoomt, lageVon, rahmenlage, UEBLICH } from "./profilbild";

const FORMATE = [{ width: 800, height: 1200 }, { width: 1200, height: 800 }, { width: 900, height: 900 }];

describe("Ausschnitt des Profilbilds", () => {
  it("steht ohne Wahl wie bisher", () => expect(lageVon(undefined)).toBe("object-position: 50% 20%;"));
  it("lässt bei keinem Format einen leeren Rand (P4)", () => {
    for (const bild of FORMATE)
      for (const zoom of [1, 1.7, 4]) {
        let m = gezoomt(bild, UEBLICH, zoom);
        for (const [dx, dy] of [[3, 3], [-9, 0.2], [0.1, -9], [5, 5]]) {
          m = geschoben(bild, m, dx, dy);
          const t = bildteil(bild, 1, 1, m);
          expect(t.x).toBeGreaterThanOrEqual(-0.5);
          expect(t.y).toBeGreaterThanOrEqual(-0.5);
          expect(t.x + t.b).toBeLessThanOrEqual(bild.width + 0.5);
          expect(t.y + t.h).toBeLessThanOrEqual(bild.height + 0.5);
          expect(m.x >= 0 && m.x <= 100 && m.y >= 0 && m.y <= 100).toBe(true);
        }
      }
  });
  it("folgt dem Finger und hält beim Zoomen die Mitte", () => {
    const bild = FORMATE[0];
    const m = gezoomt(bild, { x: 50, y: 50 }, 2);
    const a = bildteil(bild, 1, 1, m);
    const b = bildteil(bild, 1, 1, geschoben(bild, m, 0.1, -0.2));
    expect(b.x - a.x).toBeCloseTo(-0.1 * a.b, 0);
    expect(b.y - a.y).toBeCloseTo(0.2 * a.h, 0);
    const c = bildteil(bild, 1, 1, gezoomt(bild, m, 3));
    expect(c.x + c.b / 2).toBeCloseTo(a.x + a.b / 2, 0);
    expect(c.y + c.h / 2).toBeCloseTo(a.y + a.h / 2, 0);
  });
  it("schreibt eine Angabe, die der Kern liest", () => expect(alsAngabe("bild-a.jpg", { x: 30, y: 62.5, zoom: 2 })).toBe("bild-a.jpg 30 62.5 2"));
});

it("setzt die Öffnung des Rahmens auf die Mitte des Bildes (R2)", () => {
  const [breite, links, oben] = rahmenlage({ x: 497, y: 534, weite: 636 }).match(/-?[\d.]+(?=%)/g)!.map(Number);
  expect(links + breite * 0.497).toBeCloseTo(50, 0);
  expect(oben + breite * 0.534).toBeCloseTo(50, 0);
  expect(breite * 0.636).toBeLessThan(88);
  expect(breite * 0.636).toBeGreaterThan(84);
});

it("ordnet Rahmen nach Sets (R7)", () => {
  expect(nachSets([{ id: 1 }, { id: 2, set: "Fest" }, { id: 3, set: "Standard" }, { id: 4, set: " Fest " }]).map(([n, l]) => [n, l.map((x) => x.id)])).toEqual([["Fest", [2, 4]], ["Standard", [3]], ["Ohne Set", [1]]]);
});
