import { describe, expect, it } from "vitest";
import { schlafe } from "./faehigkeit";
import type { Bogen } from "./kern";
import { heuteGewuerfelt, setzeTageswurf, tageseintrag } from "./tageswurf";

const t = { von: "skill-x", name: "Wechselhaft", wert: 3, ziele: ["a", "b", "c", "d", "e", "f"] };
const leer = { id: "x", name: "Probe", abweichungen: [{ id: "alt", ziel: "a", art: "plus", wert: 1 }] } as unknown as Bogen;

describe("Der tägliche Wurf (0.6.26)", () => {
  it("trifft jeden der sechs, und es gilt immer nur ein Wurf", () => {
    let b = leer;
    for (let n = 1; n <= 6; n++) {
      b = setzeTageswurf(b, t, n, 1000 + n);
      expect(b.abweichungen).toHaveLength(2);
      expect(tageseintrag(b)).toMatchObject({ ziel: t.ziele[n - 1], wert: 3, art: "plus", zeitweilig: true, obendrauf: true, grund: "Wechselhaft", am: 1000 + n });
    }
    expect(b.wurfbuch!.map((w) => w.zahl), "die Spielleitung sieht jeden Wurf").toEqual([1, 2, 3, 4, 5, 6]);
    expect(setzeTageswurf(b, t, 7), "eine Zahl, die der Würfel nicht hat").toBe(b);
  });
  it("gilt über den Schlaf hinaus bis zum nächsten Wurf, der dann angeboten wird", () => {
    expect(heuteGewuerfelt(leer)).toBe(false);
    const b = setzeTageswurf(leer, t, 2);
    expect(heuteGewuerfelt(b)).toBe(true);
    const danach = schlafe(b, []);
    expect(heuteGewuerfelt(danach)).toBe(false);
    expect(tageseintrag(danach)?.ziel).toBe("b");
  });
});
