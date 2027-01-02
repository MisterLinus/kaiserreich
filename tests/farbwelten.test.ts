// @vitest-environment node
// Die Designs aus 0.6.29 müssen lesbar sein: Text und Warnungen haben überall
// mindestens 4,5:1, auch auf den hellsten und dunkelsten Stellen der Bilder.
// Diese Stellen stehen in `farbwelten-bilder.json`, gemessen an den Bildern selbst.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { FARBWELTEN } from "../src/design/aussehen";
import { BOGENSTILE } from "../src/lib/bogenstil";

const lies = (pfad: string) => readFileSync(fileURLToPath(new URL(pfad, import.meta.url)), "utf8");
const design = lies("../src/design/design.css").replace(/\r/g, "");
const stile = lies("../src/design/bogenstile.css").replace(/\r/g, "");
const bilder = JSON.parse(lies("./farbwelten-bilder.json")) as Record<string, Record<string, [number[], number[]]>>;

type Farbe = [r: number, g: number, b: number];
/** In linearem Licht, wie es der Kontrast braucht. */
function oklch(l: number, c: number, h: number): Farbe {
  const [a, b] = [c * Math.cos((h * Math.PI) / 180), c * Math.sin((h * Math.PI) / 180)];
  const [x, y, z] = [l + 0.3963377774 * a + 0.2158037573 * b, l - 0.1055613458 * a - 0.0638541728 * b, l - 0.0894841775 * a - 1.291485548 * b].map((v) => v ** 3);
  return [4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z, -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z, -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z].map((v) => Math.min(1, Math.max(0, v))) as Farbe;
}
const linear = (rgb: number[]) => rgb.map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4)) as Farbe;
const gamma = (v: number) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);
/** Ein Schleier über einem Bild, gemischt wie im Browser. */
const ueber = (oben: Farbe, staerke: number, unten: Farbe) => linear(oben.map((o, i) => 255 * (gamma(o) * staerke + gamma(unten[i]) * (1 - staerke))));
const licht = ([r, g, b]: Farbe) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
const kontrast = (a: Farbe, b: Farbe) => {
  const [x, y] = [licht(a), licht(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
const zahl = (text: string) => text.split(/[\s/]+/).map(Number);
const block = (css: string, kopf: string) => {
  const ab = css.indexOf(`${kopf} {\n`);
  expect(ab, kopf).toBeGreaterThan(-1);
  return css.slice(ab, css.indexOf("\n}", ab));
};
const farbe = (b: string, name: string): Farbe | null => {
  const m = b.match(new RegExp(`\\n  --${name}: oklch\\(([^)]*)\\);`));
  return m ? oklch(...(zahl(m[1]).slice(0, 3) as [number, number, number])) : null;
};
/** Die Statusfarben der App, wo ein Design keine eigenen nennt. */
const status = (b: string, name: string, hell: boolean): Farbe => {
  const eigen = farbe(b, name);
  if (eigen) return eigen;
  const m = design.match(new RegExp(`--${name}: light-dark\\(oklch\\(([^)]*)\\), oklch\\(([^)]*)\\)\\)`))!;
  return oklch(...(zahl(m[hell ? 1 : 2]) as [number, number, number]));
};
const STATUS = ["gefahr", "warnung", "erfolg", "info"];

describe("Farbwelten aus 0.6.29", () => {
  const neue = FARBWELTEN.filter((f) => f.wert !== "tiefenwald" && f.wert !== "sternenregen");
  it.each(neue.map((f) => [f.wert, f] as const))("%s ist lesbar", (wert, f) => {
    const b = block(design, `:root[data-farbwelt="${wert}"]`);
    const von = (n: string) => farbe(b, `welt-${n}`) ?? expect.fail(`${wert}: ${n} fehlt`);
    const hell = f.neben === "hell";
    const flaechen = [0, 1, 2, 3].map((i) => [`Fläche ${i}`, von(`flaeche-${i}`)] as [string, Farbe]);
    const deckung = Number(b.match(/--weltschleier: (\d+)%/)![1]) / 100;
    const grund = bilder[wert].grund.map((s) => ["Hintergrund", ueber(von("flaeche-0"), deckung, linear(s))] as [string, Farbe]);
    const tafel = bilder[wert].tafel.map((s) => ["Kopfleiste", linear(s)] as [string, Farbe]);
    // Der erste Schleier liegt oben, der letzte unten in der Leiste.
    const schleier = [...b.match(/--weltleiste: (.*)/)![1].matchAll(/oklch\(([^)]*)\)/g)].map((m) => zahl(m[1]));
    const leiste = (stellen: number[][], [l, c, h, a]: number[]) => stellen.map((s) => ["Seitenleiste", ueber(oklch(l, c, h), a, linear(s))] as [string, Farbe]);
    const leisten = [...leiste(bilder[wert].leiste, schleier[0]), ...(bilder[wert].leisteUnten ? leiste(bilder[wert].leisteUnten, schleier.at(-1)!) : [])];
    const schlecht: string[] = [];
    const pruefe = (name: string, vorn: Farbe, hinten: [string, Farbe][], min = 4.5) => {
      for (const [ort, h] of hinten) if (kontrast(vorn, h) < min) schlecht.push(`${name} auf ${ort}: ${kontrast(vorn, h).toFixed(2)}`);
    };
    for (const n of ["text", "text-leise", "akzent-text"]) pruefe(n, von(n), [...flaechen, ...grund, ...tafel, ...leisten]);
    for (const n of STATUS) pruefe(n, status(b, n, hell), [...flaechen, ...grund]);
    pruefe("auf-akzent", von("auf-akzent"), [["Akzent", von("akzent")], ["starker Akzent", von("akzent-stark")]]);
    pruefe("Fokus", von("akzent-stark"), [...flaechen, ...grund, ...leisten], 3);
    expect(schlecht).toEqual([]);
  });

  it("hebt in Rabenschwarz alles Bedienbare von seinem Grund ab", () => {
    const welt = block(design, ':root[data-farbwelt="raben"]');
    const ab = design.indexOf("3i. Rabenschwarz");
    const b = block(design.slice(ab), ':root[data-farbwelt="raben"]');
    const r = (n: string) => farbe(b, `raben-${n}`)!;
    for (const i of [0, 1, 2, 3]) expect(kontrast(r("umriss"), farbe(welt, `welt-flaeche-${i}`)!), `Umriss auf Fläche ${i}`).toBeGreaterThanOrEqual(3);
    expect(kontrast(r("umriss"), r("tief"))).toBeGreaterThanOrEqual(3);
    expect(kontrast(r("hell"), r("umriss")), "an und Rinne").toBeGreaterThanOrEqual(2);
    // Schrift auf Listen, auf dem gewählten Eintrag und auf dem aktiven Tab.
    for (const grund of [r("tief"), r("schimmer"), oklch(0.42, 0.06, 252)]) expect(kontrast(farbe(welt, "welt-text")!, grund)).toBeGreaterThanOrEqual(4.5);
    expect(kontrast(farbe(welt, "welt-text-leise")!, r("tief"))).toBeGreaterThanOrEqual(4.5);
  });

  it("gibt jeder ihre drei Bilder", () => {
    for (const { wert } of neue) expect(block(design, `:root[data-farbwelt="${wert}"]`).match(/url\(/g)!.length, wert).toBe(3);
  });

  it.each(["purpursee", "bibliothek", "flammen"])("der Bogenstil %s ist lesbar", (k) => {
    expect(BOGENSTILE.some(([x]) => x === k)).toBe(true);
    const b = block(stile, `.bogenstil.stil-${k}.stil-${k}`);
    const von = (n: string) => farbe(b, n) ?? expect.fail(`${k}: ${n} fehlt`);
    const schlecht: string[] = [];
    for (const n of ["text", "text-leise", "akzent-text", ...STATUS]) {
      for (const g of ["bogen-grund", "flaeche-0", "flaeche-1", "flaeche-2", "flaeche-3"]) if (kontrast(von(n), von(g)) < 4.5) schlecht.push(`${n} auf ${g}: ${kontrast(von(n), von(g)).toFixed(2)}`);
    }
    if (kontrast(von("auf-akzent"), von("akzent-text")) < 4.5) schlecht.push("auf-akzent");
    expect(schlecht).toEqual([]);
  });
});
