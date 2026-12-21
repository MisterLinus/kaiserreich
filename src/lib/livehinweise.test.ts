import { describe, expect, it } from "vitest";
import { anzahltext, BREMSE_MS, dauertext, Hinweisbremse, SAMMEL_AB, sammle } from "./livehinweise";
import type { Neuigkeit } from "./kern";

const n = (kennung: string, titel = kennung): Neuigkeit => ({
  bereich: "welt0001",
  kennung,
  titel,
  art: "geaendert",
});

describe("Live-Hinweise (Schritt 12d)", () => {
  it("fünf Änderungen am selben Artikel in zehn Minuten ergeben genau einen Hinweis", () => {
    const b = new Hinweisbremse();
    let hinweise = 0;
    for (let i = 0; i < 5; i++) hinweise += b.verteile([n("graf")], i * 2 * 60 * 1000).einzeln.length;
    expect(hinweise).toBe(1);
    // Nach zehn Minuten darf wieder einer kommen.
    expect(b.verteile([n("graf")], BREMSE_MS).einzeln).toHaveLength(1);
  });

  it("andere Artikel bremst das nicht", () => {
    const b = new Hinweisbremse();
    expect(b.verteile([n("graf")], 0).einzeln).toHaveLength(1);
    expect(b.verteile([n("hafen")], 1000).einzeln).toHaveLength(1);
  });

  it("viele auf einmal werden ein Sammelhinweis", () => {
    const b = new Hinweisbremse();
    const viele = Array.from({ length: SAMMEL_AB + 2 }, (_, i) => n(`a${i}`));
    expect(b.verteile(viele, 0)).toEqual({
      einzeln: [],
      sammel: SAMMEL_AB + 2,
    });
    // Gezählt sind sie trotzdem: Gleich danach kommt für sie kein Einzelhinweis.
    expect(b.verteile([viele[0]], 1000).einzeln).toHaveLength(0);
  });

  it("was der Spieler gerade gesehen hat, bekommt so bald keinen Hinweis", () => {
    const b = new Hinweisbremse();
    b.merke([n("graf")], 0);
    expect(b.verteile([n("graf")], 60_000).einzeln).toHaveLength(0);
  });

  it("die Leiste zählt jeden Artikel nur einmal", () => {
    expect(sammle([n("graf")], [n("graf"), n("hafen")]).map((x) => x.kennung)).toEqual(["graf", "hafen"]);
    expect(anzahltext(1)).toBe("1 Artikel neu oder geändert");
    expect(anzahltext(12)).toBe("12 Artikel neu oder geändert");
    expect(dauertext(0)).toBe("Bis ich ihn wegklicke");
    expect(dauertext(5)).toBe("5 Sekunden");
  });
});
