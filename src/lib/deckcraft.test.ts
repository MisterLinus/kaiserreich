import { describe, expect, it } from "vitest";
import { aufFolie, eingepasst, lage, type DeckcraftApi } from "./deckcraft";

describe("DeckCraft-Verbindung", () => {
  it("rechnet Klicks in Prozent der Folie um", () => {
    expect(aufFolie([100, 50, 300, 150], 200, 100)).toEqual({ x: 50, y: 50 });
    expect(aufFolie([100, 50, 300, 150], 133.3, 75)).toEqual({ x: 16.7, y: 25 });
    expect(aufFolie([100, 50, 300, 150], 99, 100), "neben der Folie").toBeNull();
    expect(aufFolie(null, 10, 10)).toBeNull();
  });

  it("passt die Folie für die Vorführung mittig ein", () => {
    expect(eingepasst(1000, 400, 720, 405)).toEqual([500 - 355.55555555555554, 0, 500 + 355.55555555555554, 400]);
    expect(eingepasst(160, 900, 16, 9)).toEqual([0, 405, 160, 495]);
  });

  it("nimmt im Editor die gewählte Folie, in der Vorführung die gezeigte", async () => {
    const api = (showing: unknown): DeckcraftApi => ({
      execute: async () => null,
      uiInspect: async () => ({ showing, slideRect: [10, 20, 200, 100] }),
      docInspect: async () => ({ selection: { slide: 3 } }),
    });
    expect(await lage(api(null), { breite: 400, hoehe: 300 }, [4, 3])).toEqual({ folie: 3, vorfuehrung: false, folienfeld: [10, 20, 210, 120] });
    expect(await lage(api({ slide: 7, ended: false }), { breite: 400, hoehe: 300 }, [4, 3])).toEqual({ folie: 7, vorfuehrung: true, folienfeld: [0, 0, 400, 300] });
    expect((await lage(api({ slide: 7, ended: true }), { breite: 400, hoehe: 300 }, [4, 3])).vorfuehrung, "beendet zählt nicht").toBe(false);
  });
});
