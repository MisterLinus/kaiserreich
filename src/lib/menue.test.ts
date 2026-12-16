import { describe, expect, it } from "vitest";
import { menuepunkte, mische } from "./menue";

const namen = (liste: { name: string }[]) => liste.map((p) => p.name);

describe("Hauptmenü nach Rolle", () => {
  it("zeigt der Spielleitung, was es schon gibt", () => {
    expect(namen(menuepunkte("spielleitung"))).toEqual(["Weiter", "Wiki", "Große Lese-Ecke", "Einstellungen", "App schließen"]);
  });

  it("hält das Spieler-Menü bereit: Weiter, Wiki, Einstellungen, später Charakter, Chat und Novel", () => {
    expect(namen(menuepunkte("spieler"))).toEqual(["Weiter", "Wiki", "Große Lese-Ecke", "Einstellungen", "App schließen"]);
    expect(namen(menuepunkte("spieler", true))).toEqual([
      "Weiter",
      "Wiki",
      "Große Lese-Ecke",
      "Novel",
      "Eigener Charakter",
      "Chat",
      "Einstellungen",
      "App schließen",
    ]);
    expect(namen(menuepunkte("spielleitung", true)), "Charakter und Chat sind nur für Spieler").not.toContain("Chat");
  });
});

describe("Zufällige Reihenfolge", () => {
  const bilder = ["a.png", "b.png", "c.png", "d.png", "e.png", "f.png"].map((pfad) => ({ pfad }));
  it("mischt nach einem festen Wurf: derselbe Wurf, dieselbe Reihenfolge", () => {
    const einmal = mische(bilder, 0.42).map((b) => b.pfad);
    expect(mische(bilder, 0.42).map((b) => b.pfad)).toEqual(einmal);
    expect([...einmal].sort()).toEqual(bilder.map((b) => b.pfad));
    // Verschiedene Würfe ergeben verschiedene Reihenfolgen.
    const viele = new Set([0.1, 0.2, 0.3, 0.4, 0.5, 0.6].map((w) => mische(bilder, w).map((b) => b.pfad).join()));
    expect(viele.size).toBeGreaterThan(2);
  });
  it("lässt die anderen in ihrer Reihenfolge, wenn einer dazukommt", () => {
    const vorher = mische(bilder, 0.7).map((b) => b.pfad);
    const nachher = mische([...bilder, { pfad: "neu.png" }], 0.7).map((b) => b.pfad).filter((p) => p !== "neu.png");
    expect(nachher).toEqual(vorher);
  });
});
