import { describe, expect, it } from "vitest";
import { anfangslage, gesichtZu, loeschfrage, spruchZu, urteilslage, wartelage } from "./gespraech";

const f = { bilder: { grundbild: "g.png", fertig: "f.png" } as Record<string, string>, sprueche: { begruessung: ["Na?", "Schon wieder?"] } as Record<string, string[]> };

describe("Das Gespräch mit der Figur (0.6.22)", () => {
  it("zeigt je Lage das Bild, sonst das Grundbild", () => {
    expect([gesichtZu(f, "fertig"), gesichtZu(f, "gescheitert"), gesichtZu({ bilder: {} }, "fertig")]).toEqual(["f.png", "g.png", null]);
  });
  it("hat beim Blick ins Wiki ein eigenes Gesicht, wenn es eines gibt", () => {
    expect([wartelage(f, true), wartelage({ ...f, bilder: { schaut_ins_wiki: "k.png" } }, true), wartelage({ ...f, bilder: { schaut_ins_wiki: "k.png" } }, false)]).toEqual(["gestartet", "schaut_ins_wiki", "gestartet"]);
  });
  it("ist erst beim dritten schlechten Urteil hintereinander beleidigt", () => {
    const u = (...x: string[]) => x.map((urteil) => ({ urteil }));
    expect(urteilslage(u("schlecht", "schlecht"), "schlecht")).toBe("abgelehnt");
    expect(urteilslage(u("schlecht", "", "schlecht", "schlecht"), "schlecht")).toBe("dritte_ablehnung");
    expect(urteilslage(u("schlecht", "schlecht", "gut", "schlecht"), "schlecht")).toBe("abgelehnt");
    expect([urteilslage([], "gut"), urteilslage([], "falsch_verstanden")]).toEqual(["angenommen", "falsch_verstanden"]);
  });
  it("grüßt nachts anders, wenn die Figur das kann", () => {
    const nachts = new Date(2026, 0, 1, 2);
    expect([anfangslage(f, nachts), anfangslage({ ...f, sprueche: { nach_mitternacht: ["Gähn."] } }, nachts), anfangslage(f, new Date(2026, 0, 1, 12))]).toEqual(["begruessung", "nach_mitternacht", "begruessung"]);
  });
  it("nennt vor dem Löschen jede betroffene Kampagne", () => {
    expect(loeschfrage({ name: "Kira", kampagnen: ["Hafenfest", "Leuchtturm"] })).toContain("Betroffen: Hafenfest, Leuchtturm.");
    expect(loeschfrage({ name: "Kira", kampagnen: [] })).toContain("in keiner Kampagne");
  });
  it("wiederholt keinen Spruch sofort", () => {
    expect(spruchZu(f, "begruessung", "Na?", () => 0)).toBe("Schon wieder?");
    expect([spruchZu({ sprueche: { fertig: ["Da."] } }, "fertig", "Da."), spruchZu(f, "fertig")]).toEqual(["Da.", ""]);
  });
});
