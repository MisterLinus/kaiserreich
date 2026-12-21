import { describe, expect, it } from "vitest";
import { Lesezaehler } from "./lesezaehler";

function zaehler() {
  const gemeldet: [number, boolean][] = [];
  return { z: new Lesezaehler((s, n) => gemeldet.push([s, n])), gemeldet };
}

describe("Lesezähler", () => {
  it("zählt erst ab 10 aktiven Sekunden als gelesen", () => {
    const { z, gemeldet } = zaehler();
    for (let i = 0; i < 9; i++) z.sekunde(true);
    z.ende();
    expect(gemeldet).toEqual([]);
    expect(z.gelesen).toBe(false);
  });

  it("Sekunden ohne Fenster vorne zählen nicht", () => {
    const { z, gemeldet } = zaehler();
    for (let i = 0; i < 60; i++) z.sekunde(i % 2 === 0);
    expect(gemeldet[0]).toEqual([10, true]);
    expect(z.gelesen).toBe(true);
  });

  it("reicht die weitere Lesezeit nach und beim Verlassen den Rest", () => {
    const { z, gemeldet } = zaehler();
    for (let i = 0; i < 75; i++) z.sekunde(true);
    z.ende();
    expect(gemeldet).toEqual([
      [10, true],
      [30, false],
      [30, false],
      [5, false],
    ]);
    expect(gemeldet.reduce((s, [n]) => s + n, 0)).toBe(75);
  });
});
