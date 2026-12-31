import { beforeEach, describe, expect, it } from "vitest";
import { gruppeVon, gruppiere, offenerReiter } from "./aktionen";
import { liesBogenansicht, setzeBogenansicht } from "./bogenansicht.svelte";
import type { Kampfaktion } from "./kern";

const a = (id: string, art: string, mehr: Partial<Kampfaktion> = {}) => ({ id, art, name: id, angriff: null, ...mehr }) as Kampfaktion;

describe("Aktionen sortieren (0.6.22)", () => {
  beforeEach(() => localStorage.clear());
  const alle = [a("w", "waffe", { angriff: 12 }), a("t", "technik"), a("k", "kampfkunst"), a("u", "waffenlos", { angriff: 9 }), a("z", "zauber"), a("b", "buff"), a("g", "gegenstand"), a("e", "eigen"), a("s", "standard"), a("faust", "standard", { angriff: 9 }), a("mond", "eigen", { gruppe: "magie" })];

  it("steckt jede Aktion genau einmal in eine Gruppe", () => {
    const g = gruppiere(alle);
    expect(g.map((x) => [x.wert, x.aktionen.map((y) => y.id)])).toEqual([["kampf", ["w", "t", "k", "u", "faust"]], ["magie", ["z", "mond"]], ["anderes", ["b", "g", "e", "s"]]]);
    expect(g.flatMap((x) => x.aktionen).length).toBe(alle.length);
    expect(gruppeVon(a("x", "zauber", { gruppe: "gibtsnicht" }))).toBe("magie");
  });
  it("lässt leere Gruppen weg und bleibt nie auf einem Reiter, den es nicht gibt", () => {
    const g = gruppiere(alle.filter((x) => gruppeVon(x) !== "magie"));
    expect(g.map((x) => x.wert)).toEqual(["kampf", "anderes"]);
    expect([offenerReiter(g, "anderes")?.wert, offenerReiter(g, "magie")?.wert, offenerReiter([], "kampf")]).toEqual(["anderes", "kampf", undefined]);
  });
  it("merkt sich Ansicht und Reiter je Aktionsart auf diesem PC", () => {
    expect([liesBogenansicht().aktionen, liesBogenansicht().aktionsreiter]).toEqual(["alles", {}]);
    setzeBogenansicht({ aktionen: "reiter", aktionsreiter: { haupt: "magie", neben: "kampf" } });
    expect(liesBogenansicht()).toMatchObject({ aktionen: "reiter", aktionsreiter: { haupt: "magie", neben: "kampf" } });
    localStorage.setItem("kaiserreich.bogenansicht", JSON.stringify({ aktionen: "quer", aktionsreiter: 3 }));
    expect(liesBogenansicht()).toMatchObject({ aktionen: "alles", aktionsreiter: {} });
    setzeBogenansicht({ aktionen: "alles", aktionsreiter: {} });
  });
});
