import { describe, expect, it } from "vitest";
import { farben, regeltext } from "./regeltext";

describe("Regeltexte", () => {
  it("erkennt Überschriften, Begriffe, Punkte und Tabellen", () => {
    const text = "### Am Beet\nGießen: Kostet Wasser | nur morgens\nJäten: Geht immer\n\n- **Eins:** erst\n- zwei\n\n| Level | Gabe |\n|---|---|\n| 1 | Spaten |\nEin langer Satz, der mit einem Doppelpunkt endet und weitergeht: so.";
    const b = regeltext(text, farben("Gießen: haupt\nJäten: hellrot"));
    expect(b.map((x) => x.art)).toEqual(["titel", "begriffe", "punkte", "tabelle", "satz"]);
    const begriffe = b[1] as Extract<(typeof b)[number], { art: "begriffe" }>;
    expect(begriffe.zeilen.map((z) => [z.name, z.farbe, z.teile.length])).toEqual([["Gießen", "haupt", 2], ["Jäten", "hellrot", 1]]);
    const punkte = b[2] as Extract<(typeof b)[number], { art: "punkte" }>;
    expect(punkte.zeilen[0][0]).toEqual({ text: "Eins:", fett: true });
    expect((b[3] as Extract<(typeof b)[number], { art: "tabelle" }>).zeilen).toHaveLength(1);
  });
  it("macht aus einem Text nie HTML", () => {
    expect(regeltext("<img src=x onerror=alert(1)>")).toEqual([{ art: "satz", text: [{ text: "<img src=x onerror=alert(1)>", fett: false }] }]);
  });
});
