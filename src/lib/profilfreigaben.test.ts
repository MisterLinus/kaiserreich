import { describe, expect, it } from "vitest";
import type { Profilfreigabe, Spielersicht } from "./kern";
import { aussehensfreigaben, aussehenskennung, aussehensname, ausgesperrte, gilt, mitSpieler } from "./profilfreigaben";

const bild = (pfad: string) => ({ pfad, art: "bild" as const, an: true, markierung: "" });
describe("Freigaben fürs Aussehen (0.6.27)", () => {
  it("bildet dieselben Kennungen wie der Kern", () => {
    expect(aussehenskennung("menue", "Sturm über Ähre.mp4")).toBe("menue-sturm_20__fc_ber_20__e4_hre_2e_mp4");
  });
  it("zeigt alles, und ohne Eintrag ist es für alle frei", () => {
    const l = aussehensfreigaben([], [bild("E:\\Daten\\hauptmenue\\Palast.png")]);
    expect(l.map((f) => [f.art, aussehensname(f), f.alle])).toEqual([["menue", "Palast", true], ["design", "Tiefenwald", true], ["design", "Sternenregen", true], ["design", "Valcon", true], ["design", "Mylrie", true], ["design", "Weißer Obsidian", true], ["design", "Kaiserliche Akte", true], ["design", "Purpurne See", false], ["design", "Bibliothek des Historikers", false], ["design", "Kaens Flammen", false], ["bogenstil", "Valcon", true], ["bogenstil", "Mylrie", true], ["bogenstil", "Weißer Obsidian", true], ["bogenstil", "Tiefenwald", true], ["bogenstil", "Sternenregen", true], ["bogenstil", "Purpurne See", false], ["bogenstil", "Bibliothek des Historikers", false], ["bogenstil", "Kaens Flammen", false]]);
  });
  it("nimmt den vorhandenen Eintrag und weiß, wer etwas verlöre", () => {
    const da: Profilfreigabe[] = [{ id: aussehenskennung("design", "tiefenwald"), art: "design", name: "tiefenwald", fuer: [{ id: "a" }] }];
    const f = aussehensfreigaben(da, []).find((x) => x.art === "design")!;
    expect(f).toBe(da[0]);
    const leute = [{ konto: "a" }, { konto: "b" }] as Spielersicht[];
    expect(ausgesperrte(f, mitSpieler(f, "a", false), leute).map((s) => s.konto)).toEqual(["a"]);
    expect(gilt(f, "b")).toBe(false);
  });
});
