import { describe, expect, it } from "vitest";
import type { Baumverbindung } from "./kern";
import { ABSTAND_X, ABSTAND_Y, PERSON_H, linienstil, linienweg, ordneNachGenerationen } from "./stammbaum";

const linie = (von: string, art: string, nach: string, extra: Partial<Baumverbindung> = {}): Baumverbindung => ({
  von,
  art,
  nach,
  artname: art,
  name: null,
  eltern: art.endsWith("eltern"),
  nur_spielleitung: false,
  im_baum: false,
  ...extra,
});
const p = (id: string) => ({ id, x: 0, y: 0 });

describe("Stammbaum ordnen", () => {
  it("stellt Eltern über die Kinder und Eheleute nebeneinander", () => {
    const personen = ["kind1", "vater", "kind2", "mutter", "schwiegersohn", "enkel", "allein"].map(p);
    const linien = [
      linie("kind1", "eltern", "vater"),
      linie("kind1", "eltern", "mutter"),
      linie("kind2", "eltern", "vater"),
      linie("kind2", "eltern", "mutter"),
      linie("vater", "ehe", "mutter"),
      linie("kind1", "ehe", "schwiegersohn"),
      linie("enkel", "eltern", "kind1"),
    ];
    const neu = new Map(ordneNachGenerationen(personen, linien).map((q) => [q.id, q]));
    const reihe = (id: string) => neu.get(id)!.y / ABSTAND_Y;
    expect([reihe("vater"), reihe("mutter"), reihe("kind1"), reihe("kind2"), reihe("schwiegersohn"), reihe("enkel")]).toEqual([0, 0, 1, 1, 1, 2]);
    expect(reihe("allein"), "ohne Linien ganz unten").toBe(3);
    // Die Kinder stehen unter der Mitte der Eltern, nicht übereinander.
    const mitte = (neu.get("vater")!.x + neu.get("mutter")!.x) / 2;
    expect(Math.abs((neu.get("kind1")!.x + neu.get("kind2")!.x) / 2 - mitte)).toBeLessThanOrEqual(ABSTAND_X);
    const reihe1 = ["kind1", "kind2", "schwiegersohn"].map((id) => neu.get(id)!.x).sort((a, b) => a - b);
    expect(reihe1[1] - reihe1[0]).toBeGreaterThanOrEqual(ABSTAND_X);
    expect(reihe1[2] - reihe1[1]).toBeGreaterThanOrEqual(ABSTAND_X);
    expect(Math.abs(neu.get("schwiegersohn")!.x - neu.get("kind1")!.x)).toBe(ABSTAND_X);
    expect(Math.min(...[...neu.values()].map((q) => q.x))).toBe(0);
  });

  it("hängt nicht bei Kreisen", () => {
    const neu = ordneNachGenerationen(["a", "b"].map(p), [linie("a", "eltern", "b"), linie("b", "eltern", "a")]);
    expect(neu).toHaveLength(2);
  });

  it("zeichnet Eltern-Linien mit Knick und Arten unterscheidbar", () => {
    const weg = linienweg({ eltern: true }, { x: 300, y: 400 }, { x: 0, y: 0 });
    expect(weg).toBe(`M 0 ${PERSON_H - 20} V ${Math.round((PERSON_H - 20 + 400) / 2)} H 300 V 400`);
    expect(linienstil(linie("a", "adoptiveltern", "b")).muster).toBe("12 4 2 4");
    expect(linienstil(linie("a", "uneheliche-eltern", "b")).muster).toBe("1 6");
    expect(linienstil(linie("a", "ehe", "b")).doppelt).toBe(true);
    expect(linienstil(linie("a", "eltern", "b", { nur_spielleitung: true })).muster).toBe("8 5");
  });
});
