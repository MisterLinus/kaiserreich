// Eine Kampagne ändern (0.6.8). Alles erfunden.
import { describe, expect, it } from "vitest";
import type { Fraktion, Kampagne, Regeleintrag } from "./kern";
import { alsCode, ausCode, kontrast, loescheFraktion, nurUeberKampagne, regelnFuer, setzeSympathie, wunsch } from "./kampagne";

const e = (id: string, liste: string, mehr: Partial<Regeleintrag> = {}): Regeleintrag => ({ id, liste, name: id, ...mehr });

describe("Kampagne", () => {
  it("zeigt nur erlaubte Völker und gibt frei, was es sonst nicht gibt", () => {
    const alle = [e("rueben", "volk"), e("bohnen", "volk"), e("segen", "kampfkunst", { nicht_waehlbar: true, felder: { Volk: "Sonne", Ort: "Beet" } }), e("fluch", "kampfkunst", { nicht_waehlbar: true })];
    expect(regelnFuer(alle, null)).toBe(alle);
    const [r, b, s, f] = regelnFuer(alle, { nurVoelker: true, voelker: ["rueben"], freigaben: ["segen"] });
    expect([!!r.nicht_waehlbar, !!b.nicht_waehlbar, !!s.nicht_waehlbar, !!f.nicht_waehlbar]).toEqual([false, true, false, true]);
    expect(s.felder).toEqual({ Ort: "Beet" });
    expect(alle[2].felder?.Volk, "die Regeln selbst bleiben").toBe("Sonne");
    expect(nurUeberKampagne(alle).map((x) => x.id)).toEqual(["segen", "fluch"]);
    // Kein Volk erlaubt heißt keines, nicht alle.
    expect(regelnFuer(alle, { nurVoelker: true, voelker: [], freigaben: [] })[0].nicht_waehlbar).toBe(true);
  });

  it("merkt sich bei Sympathien, was vorher galt", () => {
    let f: Fraktion = { id: "a" };
    f = setzeSympathie(f, "b", { wert: 1 }, 5);
    f = setzeSympathie(f, "b", { grund: "Honig geteilt" }, 6);
    f = setzeSympathie(f, "b", { wert: 2 }, 7);
    expect(f.sympathien).toHaveLength(1);
    expect(f.sympathien![0]).toMatchObject({ id: "b", wert: 2, grund: "Honig geteilt" });
    expect(f.sympathien![0].spruenge!.map((s) => [s.am, s.wert, s.grund])).toEqual([[5, 0, ""], [7, 1, "Honig geteilt"]]);
  });

  it("löscht eine Fraktion samt dem, was andere über sie sagen", () => {
    const k = { formatversion: 1, id: "k", name: "", stand: "laeuft", fraktionen: [{ id: "a", sympathien: [{ id: "b", wert: 1 }, { id: "c" }] }, { id: "b" }, { id: "c" }] } as Kampagne;
    expect(loescheFraktion(k, "b").fraktionen).toEqual([{ id: "a", sympathien: [{ id: "c" }] }, { id: "c" }]);
  });

  it("findet den Code auch in einer ganzen Nachricht", () => {
    expect(ausCode(`Komm dazu: ${alsCode("waben01")}!`)).toBe("waben01");
    expect(ausCode("kampagne-WABEN01")).toBe("waben01");
    expect(ausCode("waben01")).toBeNull();
    expect(wunsch(["waben01/p1"])).toEqual({ kampagne: "waben01", platz: "p1" });
    expect(wunsch([])).toBeNull();
  });

  it("erkennt schlecht lesbare Farben", () => {
    expect(kontrast("#000000", "#ffffff")).toBeCloseTo(21, 0);
    expect(kontrast("#777777", "#777777")).toBe(1);
  });
});

import { festeWirkungen, wirkungenAlsText, wirkungenAusText } from "./kampagne";
describe("Was eine Zeile der Leveltabelle rechnet (0.6.12)", () => {
  const zeile = { id: "hb-3", liste: "stufe", name: "Level 3", wirkungen: [{ ab_level: 3, ziel: "saft", art: "plus", wert: 2 }, { ab_level: 3, ziel: "g1", art: "formel", glieder: [{ faktor: 1 }] }] } as never;
  it("zeigt feste Zuschläge als Text und lässt Verwickeltes stehen", () => {
    expect(wirkungenAlsText(zeile)).toBe("saft +2");
    expect(festeWirkungen(zeile)).toBe(1);
  });
  it("liest den Text zurück, mit dem Level der Zeile", () => {
    const { wirkungen, fehler } = wirkungenAusText(zeile, "saft +3\n\npunkte:draussen -1\nwachstum 1/2", 3);
    expect(fehler).toEqual([]);
    expect(wirkungen).toEqual([
      { ab_level: 3, ziel: "g1", art: "formel", glieder: [{ faktor: 1 }] },
      { ab_level: 3, ziel: "saft", art: "plus", wert: 3 },
      { ab_level: 3, ziel: "punkte:draussen", art: "plus", wert: -1 },
      { ab_level: 3, ziel: "wachstum", art: "plus", wert: "1/2" },
    ]);
  });
  it("sagt, welche Zeile es nicht versteht", () => {
    const { wirkungen, fehler } = wirkungenAusText(zeile, "saft viel", 3);
    expect(fehler).toHaveLength(1);
    expect(fehler[0]).toContain("„saft viel“");
    expect(wirkungen).toHaveLength(1);
  });
});
