import { expect, it } from "vitest";
import { erlaubteStelle, rueckt, type Tabzug } from "./tabzug";

const zug = (bereich: number, stelle: number): Tabzug => ({ nr: 1, von: 0, alt: 1, bereich, stelle, titel: "", breite: 100, hoehe: 40, links: 0, oben: 0, gleitet: false });
const alle = (z: Tabzug, hier: number) => [0, 1, 2, 3].map((i) => rueckt(z, hier, i));

it("macht genau dort Platz, wo der Tab hinfiele", () => {
  expect(alle(zug(0, 4), 0)).toEqual([0, 0, -100, -100]);
  expect(alle(zug(0, 3), 0)).toEqual([0, 0, -100, 0]);
  for (const ruhig of [1, 2]) expect(alle(zug(0, ruhig), 0)).toEqual([0, 0, 0, 0]);
  expect(alle(zug(0, 0), 0)).toEqual([100, 0, 0, 0]);
  // In die andere Hälfte: hier schließt sich die Reihe, dort geht sie auf.
  expect(alle(zug(1, 2), 0)).toEqual([0, 0, -100, -100]);
  expect(alle(zug(1, 2), 1)).toEqual([0, 0, 100, 100]);
  expect(alle(zug(-1, 0), 1)).toEqual([0, 0, 0, 0]);
});

it("lässt angeheftete Tabs vorn", () => {
  expect([erlaubteStelle(0, false, 2), erlaubteStelle(3, true, 2), erlaubteStelle(1, true, 2)]).toEqual([2, 2, 1]);
});
