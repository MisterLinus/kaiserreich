import { describe, expect, it } from "vitest";
import { setzeMittig, zeilenbereich } from "./mittig";
import { bereiteVor, ordneAbsaetze } from "./einfuegen";

describe("Gedicht und mittige Zeilen (0.5.8)", () => {
  it("setzt jede Zeile eines Gedichts für sich in die Mitte und nimmt es zurück", () => {
    const vers = "Am Morgen\\\nkam der Schnee\n\nund blieb.";
    const mitte = "-> Am Morgen <-\n-> kam der Schnee <-\n\n-> und blieb. <-";
    expect(setzeMittig(vers, "gedicht")).toBe(mitte);
    expect(setzeMittig(mitte, "gedicht")).toBe(vers);
    expect(setzeMittig(mitte, "mittig")).toBe(vers);
  });

  it("hält bei „Mittig“ den Fließtext zusammen und lässt Überschriften und Listen", () => {
    expect(setzeMittig("Ein Satz\nüber zwei Zeilen.", "mittig")).toBe("-> Ein Satz über zwei Zeilen. <-");
    expect(setzeMittig("## Titel\nText\n- Punkt", "mittig")).toBe("## Titel\n-> Text <-\n- Punkt");
  });

  it("nimmt ohne Auswahl den Absatz, sonst die markierten Zeilen ganz", () => {
    const t = "eins\nzwei\n\ndrei\nvier";
    expect(t.slice(...zeilenbereich(t, 6, 6))).toBe("eins\nzwei");
    expect(t.slice(...zeilenbereich(t, 12, 12))).toBe("drei\nvier");
    expect(t.slice(...zeilenbereich(t, 12, 13))).toBe("drei");
    expect(t.slice(...zeilenbereich(t, 0, 5))).toBe("eins");
  });

  it("hält eingefügte Verse getrennt, Fließtext bleibt Fließtext", () => {
    expect(ordneAbsaetze("Am Morgen\nkam der Schnee\n\nund blieb\nbis zum Mai.")).toBe("Am Morgen\\\nkam der Schnee\n\nund blieb\\\nbis zum Mai.");
    expect(bereiteVor("Am Morgen\nkam der Schnee\nund blieb.")).toBe("Am Morgen\\\nkam der Schnee\\\nund blieb.");
    const lang = `${"Wort ".repeat(14).trim()}\nkurzer Rest\n\nNeuer Absatz`;
    expect(ordneAbsaetze(lang)).toBe(lang);
    const code = "```\nkurz\nkurz\n```\n\nText";
    expect(ordneAbsaetze(code)).toBe(code);
  });
});
