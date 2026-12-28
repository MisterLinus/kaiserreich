import { describe, expect, it } from "vitest";
import type { Baumverbindung, Stammbaum } from "./kern";
import { ABSTAND_X, ABSTAND_Y, PERSON_H, freierPlatz, linienstil, linienweg, nimmSchrittZurueck, ordneNachGenerationen } from "./stammbaum";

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

describe("Rückgängig im Stammbaum (B-22)", () => {
  const baum = (personen: [string, number][], linien: [string, string, string][] = [], rahmen = "schlicht"): Stammbaum => ({
    rahmen,
    personen: personen.map(([id, x]) => ({ id, x, y: 0 })),
    linien: linien.map(([von, art, nach]) => ({ von, art, nach })),
  });

  it("nimmt nur den einen Schritt zurück, spätere Arbeit bleibt", () => {
    const vorher = baum([["anna", 0], ["bert", 200]]);
    // Schritt 1: Anna wird verschoben.
    const nachSchritt = baum([["anna", 50], ["bert", 200]]);
    // Danach: Bert wird verschoben, eine Linie und Clara kommen dazu, der Rahmen wechselt.
    const jetzt = baum([["anna", 50], ["bert", 300], ["clara", 400]], [["platz-1", "ehe", "bert"]], "gold");
    const zurueck = nimmSchrittZurueck(jetzt, nachSchritt, vorher);
    expect(zurueck.personen).toEqual([
      { id: "anna", x: 0, y: 0 },
      { id: "bert", x: 300, y: 0 },
      { id: "clara", x: 400, y: 0 },
    ]);
    expect(zurueck.linien).toEqual([{ von: "platz-1", art: "ehe", nach: "bert" }]);
    expect(zurueck.rahmen, "der später gewählte Rahmen bleibt").toBe("gold");
  });

  it("entfernt eine hinzugefügte Person wieder und holt eine entfernte zurück", () => {
    const vorher = baum([["anna", 0]]);
    const nach = baum([["bert", 200]]);
    expect(nimmSchrittZurueck(nach, nach, vorher).personen).toEqual([{ id: "anna", x: 0, y: 0 }]);
    expect(nimmSchrittZurueck(vorher, vorher, nach).personen, "und wieder vor").toEqual([{ id: "bert", x: 200, y: 0 }]);
  });
});

it("legt zehn neue Personen auf freie Plätze (0.6.17)", () => {
  for (const schrift of [1, 1.5]) {
    const da = [{ x: 10, y: -20 }, { x: 260, y: 100 }];
    for (let i = 0; i < 10; i++) da.push(freierPlatz(da, { x: 0, y: 0 }, schrift));
    for (const [i, a] of da.entries()) for (const b of da.slice(Math.max(i + 1, 2))) expect(Math.abs(a.x - b.x) >= 188 * schrift || Math.abs(a.y - b.y) >= 328 * schrift, JSON.stringify([a, b])).toBe(true);
  }
  expect(freierPlatz([], { x: 4.4, y: 7 }), "wo man hinsieht").toEqual({ x: 4, y: 7 });
});
