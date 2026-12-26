// @vitest-environment node
// Wacht darüber, dass das Designsystem die einzige Quelle für Farben bleibt
// und die zugesagten Grundregeln enthält.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const src = fileURLToPath(new URL("../src", import.meta.url));
const design = readFileSync(join(src, "design", "design.css"), "utf8");

function alleDateien(ordner: string): string[] {
  return readdirSync(ordner, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? alleDateien(join(ordner, e.name)) : [join(ordner, e.name)],
  );
}

describe("Designsystem", () => {
  it("ist mit den Stilen des Charakterbogens die einzige Stelle mit festen Farbwerten", () => {
    const verstoesse: string[] = [];
    for (const datei of alleDateien(src)) {
      if (!/\.(svelte|css)$/.test(datei) || datei.endsWith("design.css") || datei.endsWith(join("design", "bogenstile.css"))) continue;
      const stil = datei.endsWith(".css")
        ? readFileSync(datei, "utf8")
        : [...readFileSync(datei, "utf8").matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join("\n");
      for (const zeile of stil.split("\n")) {
        if (/#[0-9a-fA-F]{3,8}\b|\b(rgb|rgba|hsl|hsla|oklch|oklab|lab|lch)\(/.test(zeile)) {
          verstoesse.push(`${datei}: ${zeile.trim()}`);
        }
      }
    }
    expect(verstoesse).toEqual([]);
  });

  it("lässt dem Hauptknopf unter dem Mauszeiger seine Farbe", () => {
    const stil = readFileSync(join(src, "design", "Knopf.svelte"), "utf8");
    const regel = (anfang: string) => {
      const selektor = stil.split("\n").find((z) => z.trimStart().startsWith(anfang) && z.includes("{"))!;
      // `:where` zählt nicht mit, `:not` nur mit seinem Inhalt.
      const zaehlt = selektor.replace(/:where\((?:[^()]|\([^()]*\))*\)/g, "").replace(/:not\(/g, "(");
      return { gewicht: zaehlt.match(/[.:][a-z]/g)!.length, stelle: stil.indexOf(selektor) };
    };
    const allgemein = regel(".knopf:hover");
    for (const art of [".haupt:hover", ".gefahr:hover"]) {
      expect(regel(art).gewicht, art).toBeGreaterThanOrEqual(allgemein.gewicht);
      expect(regel(art).stelle, art).toBeGreaterThan(allgemein.stelle);
    }
  });

  it("verwendet nur Variablen, die es gibt", () => {
    const definiert = new Set([...design.matchAll(/(--[a-z0-9-]+)\s*:/g)].map((m) => m[1]));
    const fehlend = new Set<string>();
    for (const datei of alleDateien(src)) {
      if (!/\.(svelte|css)$/.test(datei)) continue;
      const text = readFileSync(datei, "utf8");
      // Örtlich gesetzt: im Stil, als style:--name={…} oder mit setProperty("--name", …).
      const lokal = new Set(
        [...text.matchAll(/(--[a-z0-9-]+)\s*:|style:(--[a-z0-9-]+)=|setProperty\("(--[a-z0-9-]+)"/g)].map((m) => m[1] ?? m[2] ?? m[3]),
      );
      for (const m of text.matchAll(/var\((--[a-z0-9-]+)/g)) {
        if (!definiert.has(m[1]) && !lokal.has(m[1])) fehlend.add(`${m[1]} in ${datei}`);
      }
    }
    expect([...fehlend]).toEqual([]);
  });

  it("enthält die zugesagten Grundregeln", () => {
    expect(design).toMatch(/:focus-visible\s*{[^}]*outline:/);
    expect(design).toMatch(/--ziel:\s*2\.75rem/);
    expect(design).toMatch(/@media \(pointer: coarse\)/);
    expect(design).toMatch(/overflow-x:\s*clip/);
    expect(design).toMatch(/font-size:\s*calc\(100% \* clamp\(0\.5, var\(--schriftgrad\), 2\)\)/);
    expect(design).toMatch(/prefers-reduced-motion/);
    expect(design).toMatch(/color-scheme:\s*light dark/);
  });

  it("gibt jeder Farbe einen hellen und einen dunklen Wert", () => {
    for (const name of ["flaeche-0", "flaeche-1", "flaeche-2", "flaeche-3", "rand", "text", "text-leise", "akzent", "auf-akzent", "gefahr", "warnung", "erfolg", "info"]) {
      expect(design, name).toMatch(new RegExp(`--${name}:\\s*light-dark\\(`));
    }
  });
});
