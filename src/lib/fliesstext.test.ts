import { describe, expect, it } from "vitest";
import { alsBlock, ausAbsaetzen, ausBlock, verbindeZeilen } from "./fliesstext";

describe("Fließtext", () => {
  const texte = [
    "Eine Zeile\nund noch eine",
    "Erst dies.\n\n\nDann das.",
    "## Am Beet\nText darunter\n- eins\n- zwei\n\nSchluss",
    "Vorher\n```\nCode\n\nmit Lücke\n```\nNachher",
    "| a | b |\n|---|---|\n| 1 | 2 |\n\nEnde",
    "> Zitat\nMitte\n---\nEnde",
    "",
  ];
  it("bleibt ein Block ohne Leerzeile und kommt Zeichen für Zeichen zurück", () => {
    for (const t of texte) {
      const block = alsBlock(t);
      if (!t.includes("```")) expect(block.split("\n").some((z) => !z.trim() && block), t).toBeFalsy();
      expect(ausBlock(block)).toBe(t);
    }
  });
  it("bricht jede gewöhnliche Zeile um und lässt Überschriften in Ruhe", () => {
    // Leeres bleibt leer, sonst entstünde ein Absatz, den es nicht gibt.
    expect(alsBlock("")).toBe("");
    expect(alsBlock("\n \n")).toBe("");
    expect(alsBlock("a\nb\n\n## c\nd")).toBe("a\\\nb\\\n\\\n## c\nd");
  });
  it("macht aus Absätzen einen Text, der beim Lesen gleich aussieht", () => {
    expect(ausAbsaetzen(["## Am Beet", "Eine Zeile,\ndie weiterläuft.\\\nNeue Zeile", "", "- eins\n- zwei", "Ende  \nganz"])).toBe("## Am Beet\nEine Zeile, die weiterläuft.\nNeue Zeile\n\n- eins\n- zwei\n\nEnde\nganz");
    expect(ausAbsaetzen(["```\na\n\nb\n```", "-> mittig <-\n-> auch <-"])).toBe("```\na\n\nb\n```\n\n-> mittig <-\n-> auch <-");
  });
  it("verbindet zerhackte Zeilen, aber keine Listen", () => {
    expect(verbindeZeilen("Er ging in den\nGarten und\ngrub.\n\nNeu\n- eins\n- zwei")).toBe("Er ging in den Garten und grub.\n\nNeu\n- eins\n- zwei");
  });
});
