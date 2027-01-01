import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { siegelVon, WACHS, ZEICHEN } from "./siegel";

describe("Siegel (0.6.26)", () => {
  it("hat zu jedem Zeichen ein Bild und zu jeder Farbe ein Wachs", () => {
    const design = readFileSync("src/design/design.css", "utf8");
    expect(ZEICHEN).toHaveLength(12);
    for (const [z] of ZEICHEN) expect(siegelVon(`${z}:rot`)?.bild, z).toBeTruthy();
    for (const [f] of WACHS) expect(design, f).toContain(`--wachs-${f}:`);
  });
  it("hat seine Farben überall, nicht nur im Bogen, und der Druck ebenso", () => {
    const design = readFileSync("src/design/design.css", "utf8");
    const bogen = design.slice(design.indexOf("\n.bogenstil {"));
    expect(bogen.length).toBeLessThan(design.length);
    expect(bogen.match(/^\s*--(wachs-[a-z]+|druck-[a-z]+):/gm)).toBeNull();
    expect(design).toContain("--druck-tinte:");
  });
  it("zeigt nichts, was es nicht gibt", () => {
    for (const w of [undefined, "", "wolf", "wolf:karo", "maus:rot"]) expect(siegelVon(w)).toBeNull();
    expect(siegelVon("mond:gruen")?.name).toBe("Mondsichel, Grün");
  });
});
