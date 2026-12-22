import { describe, expect, it } from "vitest";
import { artikelseite, bereichDerSeite, initiale, kategorieseite, kurzform, leseWikiseite, platzhalterbild, standart, symbol, istUeberblick } from "./wiki.svelte";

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

  it("erkennt den Überblick vor dem ersten richtigen Absatz (0.4.8)", () => {
    for (const t of ["Lebenserwartung — ~120 Jahre", "Körpergröße — 1,50 m bis 1,90 m", "Nachkommen pro Familie: 2-3.", "Körpergröße: 1,50 m bis 1,90 m.", "Volk: Kreggler\nHeimat: Moosbart", "Nur Spielleitung", ""]) expect(istUeberblick(t), t).toBe(true);
    for (const t of ["Er war ein guter Mann: treu, tapfer und klug.", "Anna ist tot – ermordet, im eigenen Haus.", "Ein altes Haus.", "„Komm mit!“", "Die Kreggler sind das Volk, das auf dem Rücken des Titanen Moosbart entstanden ist.", "Ein langer Satz ohne Punkt, der trotzdem weit über eine kurze Zeile hinausgeht und deshalb Text ist und bleibt"]) expect(istUeberblick(t), t).toBe(false);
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
