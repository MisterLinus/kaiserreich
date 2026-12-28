import { describe, expect, it } from "vitest";
import { GROESSEN, kompaktgrad, naechsteGroesse } from "./aussehen";

describe("Kompakte Ansicht (0.6.11)", () => {
  it("geht in Stufen und bleibt am Rand stehen", () => {
    expect(naechsteGroesse(100, -1)).toBe(87);
    expect(naechsteGroesse(100, 1)).toBe(112);
    expect(naechsteGroesse(80, -1), "auch von einem Zwischenwert").toBe(75);
    expect(naechsteGroesse(GROESSEN[0], -1)).toBe(50);
    expect(naechsteGroesse(200, 1)).toBe(200);
  });
  it("ist ohne eigene Angabe 75 % und nimmt nur bekannte Stufen", () => {
    expect(kompaktgrad({})).toBe(75);
    expect(kompaktgrad({ kompakt_grad: 62 })).toBe(62);
    expect(kompaktgrad({ kompakt_grad: 3 })).toBe(75);
    expect(kompaktgrad({ kompakt_grad: "62" })).toBe(75);
  });
});
