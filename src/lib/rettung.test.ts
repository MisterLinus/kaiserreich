import { describe, expect, it } from "vitest";
import { packeEntwuerfe, zerlegeEntwuerfe } from "./rettung";

describe("Rettungsdatei", () => {
  const [a, b, c] = ["A", "B", "C"].map((titel) => JSON.stringify({ basis: "b0", titel }));

  it("ein einzelner Entwurf steht darin wie bisher", () => {
    expect(packeEntwuerfe([a])).toBe(a);
    expect(zerlegeEntwuerfe(a)).toEqual([a]);
  });
  it("mehrere bleiben in ihrer Reihenfolge, jeder einmal", () => {
    const paket = packeEntwuerfe([a, b, a, c])!;
    expect(JSON.parse(paket).titel, "der älteste steht vorn").toBe("A");
    expect(zerlegeEntwuerfe(paket)).toEqual([a, b, c]);
  });
  it("ohne Entwurf gibt es keine Datei, und Kaputtes stört nicht", () => {
    expect(packeEntwuerfe([])).toBeNull();
    for (const x of [null, "", "{kaputt", "null"]) expect(zerlegeEntwuerfe(x)).toEqual([]);
  });
});
