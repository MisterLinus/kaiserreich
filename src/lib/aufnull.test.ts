import { describe, expect, it } from "vitest";
import { ausgeschaltete, schalteEin, verwirf } from "./aufnull";
import type { Bogen } from "./kern";

const finde = () => undefined;
const b = {
  formatversion: 1,
  id: "b",
  name: "Alva",
  wahl: [{ id: "volk-v2", art: "volk", vorlage: "v2" }],
  abweichungen: [
    { id: "a1", ziel: "g1", art: "plus", wert: "3", grund: "Segen", ruht: true, genullt: true },
    { id: "a2", ziel: "g1", art: "plus", wert: "1", grund: "Alter Fluch", ruht: true },
  ],
  formeln: [{ id: "f1", ziel: "g1", grund: "Leichte Klinge", ruht: true, genullt: true }],
  seiten: [{ id: "s", art: "pfad", titel: "Weg", stufen: [{ id: "st1", titel: "Erste", genullt: true }, { id: "st2", titel: "Zweite" }] }],
  ausgeschaltet: [
    { id: "w", wahl: { id: "volk-v1", art: "volk", vorlage: "v1", name: "Moosling", von_hand: true } },
    { id: "f", faehigkeit: { id: "e1", art: "eigen", name: "Glück" } },
    { id: "r", schutz: { id: "r1", art: "resistenz", name: "Frost" } },
  ],
} as unknown as Bogen;

describe("Auf Null", () => {
  it("zeigt nur, was dabei ausgeschaltet wurde", () => {
    expect(ausgeschaltete(b, null, finde).map((x) => x.name)).toEqual(["Segen", "Leichte Klinge", "Erste", "Moosling", "Glück", "Frost"]);
  });

  it("„Alle wieder einschalten“ lässt vorher Ausgeschaltetes aus", () => {
    const neu = schalteEin(b, ausgeschaltete(b, null, finde).map((x) => x.id));
    expect(neu.abweichungen!.map((a) => !!a.ruht)).toEqual([false, true]);
    expect(neu.formeln![0].ruht).toBe(false);
    expect(neu.seiten![0].stufen!.map((s) => !!s.geschafft)).toEqual([true, false]);
    // Ein Volk gibt es nur einmal: Das von Hand gegebene ersetzt das neue.
    expect(neu.wahl!.map((w) => w.vorlage)).toEqual(["v1"]);
    expect([neu.faehigkeiten!.length, neu.schutz!.length, neu.ausgeschaltet!.length]).toEqual([1, 1, 0]);
    expect(ausgeschaltete(neu, null, finde)).toEqual([]);
  });

  it("schaltet einzeln ein und verwirft einzeln", () => {
    const eins = schalteEin(b, ["zeile:r"]);
    expect(eins.schutz!.map((s) => s.name)).toEqual(["Frost"]);
    expect(ausgeschaltete(eins, null, finde)).toHaveLength(5);
    const weg = ["abweichung:a1", "stufe:st1", "zeile:w"].reduce(verwirf, b);
    expect(ausgeschaltete(weg, null, finde).map((x) => x.name)).toEqual(["Leichte Klinge", "Glück", "Frost"]);
    expect(weg.abweichungen!.map((a) => a.id)).toEqual(["a2"]);
    expect(weg.seiten![0].stufen).toHaveLength(2);
  });
});
