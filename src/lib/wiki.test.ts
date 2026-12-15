import { describe, expect, it } from "vitest";
import { artikelseite, bereichDerSeite, initiale, kategorieseite, kurzform, leseWikiseite, platzhalterbild, standart, symbol } from "./wiki.svelte";

describe("Wiki-Hilfen", () => {
  it("bildet Kurzformen wie die Dateinamen der Symbole", () => {
    expect(kurzform("Spieler Charakter")).toBe("spieler-charakter");
    expect(kurzform("Völker")).toBe("voelker");
    expect(kurzform("Welt-Lore")).toBe("welt-lore");
    expect(kurzform("Kriminalität")).toBe("kriminalitaet");
  });

  it("findet Symbole für Unter-Kategorien und fällt sonst zurück", () => {
    expect(symbol("Lebewesen", "NPC")).toBeTruthy();
    expect(symbol("Lebewesen", "NPC")).not.toBe(symbol("Lebewesen"));
    expect(symbol("Lebewesen", "Gibt es nicht")).toBe(symbol("Lebewesen"));
    expect(symbol("Ganz Neu")).toBe(symbol("Sonstiges"));
    expect(symbol("Ganz Neu")).not.toBe(symbol("Lebewesen"));
    expect(platzhalterbild("Welt-Zeit")).toContain("welt-zeit");
    expect(platzhalterbild("Ganz Neu")).toBeNull();
  });

  it("liest die Namen der Wiki-Seiten zurück", () => {
    const k = kategorieseite("abc", "lebewesen", "Adel: Hoch");
    expect(leseWikiseite(k)).toEqual({ art: "kategorie", bereich: "abc", kategorie: "lebewesen", unter: "Adel: Hoch" });
    expect(leseWikiseite(kategorieseite("abc", "lebewesen"))).toEqual({ art: "kategorie", bereich: "abc", kategorie: "lebewesen", unter: null });
    expect(leseWikiseite(artikelseite("abc", "anna00001"))).toEqual({ art: "artikel", bereich: "abc", kennung: "anna00001" });
    expect(leseWikiseite("einstellungen")).toBeNull();
    expect(bereichDerSeite("bereich:abc")).toBe("abc");
    expect(bereichDerSeite("wikieinstellungen:abc")).toBe("abc");
    expect(bereichDerSeite("start")).toBeNull();
  });

  it("hat Zierbuchstaben nur für Buchstaben", () => {
    expect(initiale("Anna")?.buchstabe).toBe("A");
    expect(initiale("über alles")?.url).toContain("initiale-UE");
    expect(initiale("1252 begann")).toBeNull();
    expect(initiale("ßeltsam")).toBeNull();
  });

  it("ordnet Stände einer Farbe zu", () => {
    expect(standart("Altstand")).toBe("alt");
    expect(standart("Neu")).toBe("neu");
    expect(standart("In Arbeit")).toBe("sonst");
    expect(standart(null)).toBe("sonst");
  });
});
