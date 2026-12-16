import { describe, expect, it } from "vitest";
import { aufFolie, eingepasst, entlinke, kennungAus, lage, markierterText, textverweise, verlinke, verweisAdresse, type DeckcraftApi } from "./deckcraft";
import { vi } from "vitest";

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

  it("erkennt Verweis-Adressen", () => {
    expect(verweisAdresse("anna00001")).toBe("https://kaiserreich.invalid/artikel/anna00001");
    expect(kennungAus("https://kaiserreich.invalid/artikel/anna00001")).toBe("anna00001");
    expect(kennungAus("https://example.org/anna")).toBeNull();
    expect(kennungAus("https://kaiserreich.invalid/artikel/")).toBeNull();
  });

  describe("Text-Verweise", () => {
    const lauf = (text: string, url?: string, tooltip = "") => ({ text, props: { link: url ? { action: { kind: "url", url }, tooltip } : null } });
    const formen: Record<number, unknown[]> = {
      7: [{ runs: [lauf("Und was hat "), lauf("Leandro", verweisAdresse("leo"), "Leandro"), lauf(" di Lorenzo", verweisAdresse("leo")), lauf(" damit zu tun?")] }, { runs: [lauf("Anna", verweisAdresse("anna"), "Anna"), lauf(" und "), lauf("Netz", "https://example.org")] }],
      8: [],
    };
    const api = (auswahl: unknown = null) => {
      const execute = vi.fn(async (befehl: string, p: Record<string, unknown> = {}) => {
        if (befehl === "slide.inspect") return { shapes: [{ id: 7 }, { id: 8 }, { id: 9 }] };
        if (befehl === "shape.inspect") {
          if (!(Number(p.id) in formen)) throw new Error("keine Form");
          return { shape: { text: { paragraphs: formen[Number(p.id)] } } };
        }
        return null;
      });
      return { execute, uiInspect: async () => ({}), docInspect: async () => ({ selection: { text: auswahl } }) } satisfies DeckcraftApi;
    };

    it("listet die Verweise einer Folie und fasst Läufe zusammen", async () => {
      expect(await textverweise(api(), 0)).toEqual([
        { form: 7, von: [0, 12], bis: [0, 30], text: "Leandro di Lorenzo", kennung: "leo", titel: "Leandro" },
        { form: 7, von: [1, 0], bis: [1, 4], text: "Anna", kennung: "anna", titel: "Anna" },
      ]);
    });

    it("liest die Markierung, auch rückwärts, und setzt und löst Verweise", async () => {
      expect(await markierterText(api(null))).toBeNull();
      expect(await markierterText(api({ shape: 7, anchor: [0, 3], caret: [0, 3] })), "nur ein Strich").toBeNull();
      const d = api({ shape: 7, anchor: [0, 30], caret: [0, 12] });
      const stelle = await markierterText(d);
      expect(stelle).toEqual({ form: 7, von: [0, 12], bis: [0, 30], text: "Leandro di Lorenzo" });
      await verlinke(d, stelle!, "leo", "Leandro");
      expect(d.execute.mock.calls.slice(-4)).toEqual([
        ["text.edit", { id: 7, at: [0, 12] }],
        ["text.select", { anchor: [0, 12], caret: [0, 30] }],
        ["insert.hyperlink", { url: verweisAdresse("leo"), tooltip: "Leandro" }],
        ["text.exit", {}],
      ]);
      await entlinke(d, stelle!);
      expect(d.execute.mock.calls.slice(-2)).toEqual([["text.insert", { text: "Leandro di Lorenzo" }], ["text.exit", {}]]);
      expect(await markierterText(api({ shape: 7, anchor: [0, 30], caret: [1, 4] }))).toEqual(expect.objectContaining({ text: " damit zu tun?\nAnna" }));
    });
  });
});
