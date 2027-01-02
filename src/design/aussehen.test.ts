import { describe, expect, it } from "vitest";
import type { Aussehen } from "../lib/kern";
import { designwahl, mitDesign, wendeAussehenAn } from "./aussehen";

const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false };

describe("Aussehen anwenden", () => {
  it("setzt bei den Vorgaben nur die Stellschrauben", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn(standard, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({});
    expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("");
    expect(wurzel.style.getPropertyValue("--schriftgrad")).toBe("1");
    expect(wurzel.style.getPropertyValue("--hintergrundbild")).toBe("");
    expect(wurzel.style.getPropertyValue("--hintergrund-staerke")).toBe("0.35");
  });

  it("legt den Tiefenwald neben „dunkel“, damit ältere Apps starten (0.6.23)", () => {
    const wurzel = document.createElement("div");
    const wald: Aussehen = { ...standard, fensterfarbe: "#3a5f8c", ...mitDesign("tiefenwald") };
    expect([wald.design, wald.farbwelt, designwahl(wald)]).toEqual(["dunkel", "tiefenwald", "tiefenwald"]);
    wendeAussehenAn(wald, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({ design: "dunkel", farbwelt: "tiefenwald" });
    expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("");
    for (const wahl of ["hell", "dunkel", "system"] as const) {
      const danach = { ...wald, ...mitDesign(wahl) };
      expect(designwahl(danach)).toBe(wahl);
      wendeAussehenAn(danach, null, wurzel);
      expect(wurzel.dataset.farbwelt).toBeUndefined();
      expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("#3a5f8c");
    }
    // Eine ältere App stellte auf „Hell“ und ließ die unbekannte Angabe stehen.
    expect(designwahl({ ...wald, design: "hell" })).toBe("hell");
  });

  it("legt den Sternenregen ebenso daneben (0.6.28)", () => {
    const wurzel = document.createElement("div");
    const stern: Aussehen = { ...standard, ...mitDesign("sternenregen") };
    wendeAussehenAn(stern, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({ design: "dunkel", farbwelt: "sternenregen" });
    // Eine Farbwelt, die erst eine spätere App kennt, zeigt „Dunkel“.
    wendeAussehenAn({ ...stern, farbwelt: "später" }, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({ design: "dunkel" });
  });

  it("legt Weißer Obsidian neben „hell“, damit ältere Apps „Hell“ zeigen (0.6.29)", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn({ ...standard, ...mitDesign("obsidian") }, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({ design: "hell", farbwelt: "obsidian" });
    // Eine ältere App stellte danach auf „Dunkel“.
    expect(designwahl({ design: "dunkel", farbwelt: "obsidian" })).toBe("dunkel");
    expect(mitDesign("raben")).toEqual({ design: "dunkel", farbwelt: "raben" });
  });

  it("zeigt die Seitenleiste gemalt, außer die gezeichnete ist gewählt", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn({ ...standard, seitenleiste: "gezeichnet" }, null, wurzel);
    expect(wurzel.dataset.seitenleiste).toBe("gezeichnet");
    wendeAussehenAn({ ...standard, seitenleiste: "gemalt" }, null, wurzel);
    expect(wurzel.dataset.seitenleiste).toBeUndefined();
  });

  it("überträgt alle Einstellungen", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn(
      { design: "hell", fensterfarbe: "#3a5f8c", hintergrund: "Palast.png", hintergrund_staerke: 80, schrift: "serife", schriftgrad: 150, sparmodus: true },
      "http://asset.localhost/E%3A%5CDaten%5CPalast.png",
      wurzel,
    );
    expect(wurzel.dataset.design).toBe("hell");
    expect(wurzel.dataset.schrift).toBe("serife");
    expect(wurzel.dataset.bewegung, "der alte Sparmodus gilt als Aus").toBe("aus");
    expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("#3a5f8c");
    expect(wurzel.dataset.fensterfarbe).toBe("");
    expect(wurzel.style.getPropertyValue("--schriftgrad")).toBe("1.5");
    expect(wurzel.style.getPropertyValue("--hintergrundbild")).toBe('url("http://asset.localhost/E%3A%5CDaten%5CPalast.png")');
    expect(wurzel.style.getPropertyValue("--hintergrund-staerke")).toBe("0.8");
  });

  it("nimmt alles wieder zurück", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn({ ...standard, design: "dunkel", fensterfarbe: "#112233", sparmodus: true }, "http://asset.localhost/x.png", wurzel);
    wendeAussehenAn(standard, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({});
    expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("");
    expect(wurzel.style.getPropertyValue("--hintergrundbild")).toBe("");
  });

  it("schaltet mit den Texturen auch Holz, Buch und gemalte Leiste aus, ohne deren Wahl zu ändern (V8)", () => {
    const wurzel = document.createElement("div");
    const ohne = { ...standard, seitenleiste: "gemalt" as const, gestaltung: { texturen_aus: true } };
    wendeAussehenAn(ohne, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({ seitenleiste: "gezeichnet", ohne: "holz buch texturen" });
    wendeAussehenAn({ ...ohne, gestaltung: { texturen_aus: false } }, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({});
  });

  it("setzt vom Gestaltungsmenü nur, was von der Vorgabe abweicht (D8)", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn(standard, null, wurzel);
    const vorher = wurzel.getAttribute("style");
    const vorgabe = { schriftfarbe: null, textbreite: 0, zeilenabstand: 100, erklaertexte: 100, kontrast: false, titelschrift_aus: false, holz_aus: false, buch_aus: false, baummuster: 100, bewegung: "normal" as const };
    wendeAussehenAn({ ...standard, gestaltung: vorgabe }, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({});
    expect(wurzel.getAttribute("style")).toBe(vorher);
    wendeAussehenAn({ ...standard, gestaltung: { schriftfarbe: "#ff00aa", textbreite: 44, zeilenabstand: 115, kontrast: true, holz_aus: true, buch_aus: true, baummuster: 0, bewegung: "aus" } }, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({ schriftfarbe: "", kontrast: "stark", ohne: "holz buch", bewegung: "aus" });
    expect(wurzel.style.getPropertyValue("--textbreite")).toBe("44rem");
    expect(wurzel.style.getPropertyValue("--zeilenfaktor")).toBe("1.15");
    expect(wurzel.style.getPropertyValue("--baummuster-staerke")).toBe("0");
    wendeAussehenAn(standard, null, wurzel);
    expect({ ...wurzel.dataset }).toEqual({});
    expect(wurzel.getAttribute("style")).toBe(vorher);
  });

  it("hält Grenzen ein und lässt sich nicht aus der Adresse ausbrechen", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn({ ...standard, schriftgrad: 20, hintergrund_staerke: 900 }, 'http://asset.localhost/a") ; color: red; x("', wurzel);
    expect(wurzel.style.getPropertyValue("--schriftgrad")).toBe("0.5");
    expect(wurzel.style.getPropertyValue("--hintergrund-staerke")).toBe("1");
    expect(wurzel.style.getPropertyValue("--hintergrundbild")).toBe('url("http://asset.localhost/a%22) ; color: red; x(%22")');
  });

  it("meldet eine eigene Schrift an und nimmt sie wieder zurück", () => {
    const wurzel = document.createElement("div");
    wendeAussehenAn(standard, null, wurzel, 'http://medien.localhost/a") ; x("');
    expect(wurzel.style.getPropertyValue("--schrift-eigen")).toBe('"Kaiserreich Eigene Schrift",');
    const regel = document.getElementById("eigene-schrift")!.textContent!;
    expect(regel).toContain('src: url("http://medien.localhost/a%22) ; x(%22")');
    wendeAussehenAn(standard, null, wurzel);
    expect(wurzel.style.getPropertyValue("--schrift-eigen")).toBe("");
    expect(document.getElementById("eigene-schrift")).toBeNull();
  });
});
