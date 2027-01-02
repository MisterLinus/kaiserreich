import { describe, expect, it } from "vitest";
import { menuepunkte, mische, ohneVideos } from "./menue";

const namen = (liste: { name: string }[]) => liste.map((p) => p.name);

describe("Hauptmenü nach Rolle", () => {
  it("zeigt der Spielleitung, was es schon gibt", () => {
    expect(namen(menuepunkte("spielleitung"))).toEqual(["Weiter", "Wiki", "Pen & Paper", "Große Lese-Ecke", "Spiele", "Einstellungen", "Patch-Notes", "App schließen"]);
  });

  it("hält das Spieler-Menü bereit: Weiter, Wiki, Pen & Paper, Einstellungen, später Charakter, Chat und Novel", () => {
    expect(namen(menuepunkte("spieler"))).toEqual(["Weiter", "Wiki", "Pen & Paper", "Große Lese-Ecke", "Spiele", "Einstellungen", "Patch-Notes", "App schließen"]);
    expect(namen(menuepunkte("spieler", true))).toEqual([
      "Weiter",
      "Wiki",
      "Pen & Paper",
      "Große Lese-Ecke",
      "Spiele",
      "Novel",
      "Eigener Charakter",
      "Chat",
      "Einstellungen",
      "Patch-Notes",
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

describe("Sparmodus", () => {
  it("zeigt statt eines Videos sein Standbild und lässt Videos ohne Standbild weg", () => {
    const liste = [
      { pfad: "a.mp4", art: "video" as const, standbild: null },
      { pfad: "b.webm", art: "video" as const, standbild: "standbilder/b.webm.png" },
      { pfad: "c.png", art: "bild" as const },
    ];
    expect(ohneVideos(liste).map((h) => [h.pfad, h.art])).toEqual([
      ["standbilder/b.webm.png", "bild"],
      ["c.png", "bild"],
    ]);
  });
});
