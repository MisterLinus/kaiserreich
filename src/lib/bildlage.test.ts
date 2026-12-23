import { describe, expect, it } from "vitest";
import { bildbreite, bildlage, bildteil, istQuadratisch, ursprung } from "./bildlage";

describe("Form des Rahmens", () => {
  it("ist quadratisch bis 5 % Unterschied, sonst 4 zu 5", () => {
    for (const mass of [[1000, 1000], [1000, 1040], [1040, 1000], [950, 1000], [1000, 950]] as const) expect(istQuadratisch(mass), String(mass)).toBe(true);
    for (const mass of [[1000, 1100], [1100, 1000], [949, 1000], [800, 1000], [0, 0], [0, 10]] as const) expect(istQuadratisch(mass), String(mass)).toBe(false);
    expect(istQuadratisch(null)).toBe(false);
    expect(istQuadratisch(undefined), "Pakete ohne Maß").toBe(false);
  });
});

describe("Bildausschnitt", () => {
  it("sieht ohne Zoom aus wie bisher", () => {
    expect(bildlage(null)).toBe("object-position: 50% 30%;");
    expect(bildlage({ x: 40, y: 20 })).toBe("object-position: 40% 20%;");
    expect(bildlage({ x: 40, y: 20, zoom: 1 })).toBe("object-position: 40% 20%;");
    expect(bildteil({ width: 200, height: 100 }, 50, 50, { x: 40, y: 20 })).toEqual({ x: 40, y: 0, b: 100, h: 100 });
    expect(bildbreite(480, null)).toBe(480);
    expect(bildbreite(480, { x: 1, y: 1, zoom: 2 })).toBe(960);
    expect(bildbreite(480, { x: 1, y: 1, zoom: 3 })).toBeUndefined();
  });
  it("rückt den Punkt mit dem Zoom in die Mitte, ohne leeren Rand", () => {
    // Ort des gewählten Punkts im Rahmen nach dem Vergrößern
    const ort = (p: number, z: number) => ursprung(p, z) + z * (p - ursprung(p, z));
    expect(ort(60, 2)).toBeCloseTo(50);
    expect(ort(60, 1.01)).toBeCloseTo(59.6);
    for (const p of [0, 10, 50, 97, 100]) for (const z of [1.1, 2, 4]) {
      expect(ursprung(p, z)).toBeGreaterThanOrEqual(0);
      expect(ursprung(p, z)).toBeLessThanOrEqual(100);
    }
    expect(bildlage({ x: 60, y: 0, zoom: 2 })).toBe("object-position: 60% 0%; transform: scale(2); transform-origin: 70% 0%;");
  });
  it("zeichnet denselben Teil auf die Leinwand", () => {
    const t = bildteil({ width: 100, height: 100 }, 50, 50, { x: 60, y: 0, zoom: 2 });
    expect(t).toEqual({ x: 35, y: 0, b: 50, h: 50 });
    expect(bildteil({ width: 100, height: 100 }, 50, 50, { x: 100, y: 100, zoom: 4 })).toEqual({ x: 75, y: 75, b: 25, h: 25 });
  });
});
