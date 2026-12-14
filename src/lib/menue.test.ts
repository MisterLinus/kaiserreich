import { describe, expect, it } from "vitest";
import { menuepunkte } from "./menue";

const namen = (liste: { name: string }[]) => liste.map((p) => p.name);

describe("Hauptmenü nach Rolle", () => {
  it("zeigt der Spielleitung, was es schon gibt", () => {
    expect(namen(menuepunkte("spielleitung"))).toEqual(["Weiter", "Wiki", "Einstellungen", "App schließen"]);
  });

  it("hält das Spieler-Menü bereit: Weiter, Wiki, Einstellungen, später Charakter, Chat und Novel", () => {
    expect(namen(menuepunkte("spieler"))).toEqual(["Weiter", "Wiki", "Einstellungen", "App schließen"]);
    expect(namen(menuepunkte("spieler", true))).toEqual([
      "Weiter",
      "Wiki",
      "Novel",
      "Eigener Charakter",
      "Chat",
      "Einstellungen",
      "App schließen",
    ]);
    expect(namen(menuepunkte("spielleitung", true)), "Charakter und Chat sind nur für Spieler").not.toContain("Chat");
  });
});
