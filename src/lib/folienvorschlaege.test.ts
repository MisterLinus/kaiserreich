import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("./kern", async (original) => ({ ...(await original<typeof import("./kern")>()), ladeVorschlaege: vi.fn() }));

import { verweisAdresse, type DeckcraftApi } from "./deckcraft";
import { setzeVorschlaege, sucheVorschlaege, zeichenstelle } from "./folienvorschlaege";
import { ladeVorschlaege, type Kurz } from "./kern";

const ziel = (kennung: string, titel: string) => ({ kennung, titel }) as Kurz;
const lauf = (text: string, url?: string) => ({ text, props: { link: url ? { action: { kind: "url", url } } : null } });

/** Ein Editor mit zwei Folien. Texte gibt er wie der echte nur von der gezeigten heraus. */
function editor() {
  let folie = 1;
  const texte: Record<string, unknown>[] = [
    { 2: { text: { paragraphs: [{ runs: [lauf("Ägidius trifft "), lauf("Bert")] }] } } },
    {
      2: { text: { paragraphs: [{ runs: [lauf("Anna", verweisAdresse("anna00001")), lauf(" und "), lauf("Bert", "https://example.org"), lauf(" ruhen")] }] } },
      10: { text: { paragraphs: [{ runs: [lauf("Gruppe")] }] } },
      11: { kind: { rows: [{ cells: [{ text: { paragraphs: [{ runs: [lauf("Zelle")] }] } }] }] } },
    },
  ];
  const execute = vi.fn(async (befehl: string, p: Record<string, any> = {}) => {
    if (befehl === "slide.go") folie = p.index;
    if (befehl === "slide.inspect") return { shapes: p.index === 0 ? [{ id: 2 }] : [{ id: 2 }, { id: 9, children: [{ id: 10 }] }, { id: 11 }] };
    if (befehl === "shape.inspect") {
      if (!texte[folie][p.id]) throw new Error("no shape");
      return { shape: texte[folie][p.id] };
    }
    return null;
  });
  const d: DeckcraftApi = { execute, uiInspect: async () => ({}), docInspect: async () => ({ slides: [{}, {}], selection: { slide: folie } }) };
  return { d, execute, texte, folie: () => folie };
}

beforeEach(() => {
  vi.mocked(ladeVorschlaege).mockReset().mockImplementation(async (_b, _k, absaetze) => ({
    html: {},
    vorschlaege: absaetze[0].startsWith("Ägidius")
      ? [
          { nr: 0, absatz: 0, start: 0, ende: 8, text: "Ägidius", ziele: [ziel("aegi00001", "Ägidius der Alte")] },
          { nr: 1, absatz: 0, start: 16, ende: 20, text: "Bert", ziele: [ziel("bert00001", "Bert"), ziel("bert00002", "Bert")] },
        ]
      : [{ nr: 0, absatz: 2, start: 0, ende: 5, text: "Zelle", ziele: [ziel("zelle0001", "Zelle")] }],
  }));
});

describe("Verweise im Folientext vorschlagen (0.4.3)", () => {
  it("rechnet Bytes in Zeichen um", () => {
    expect([zeichenstelle("Ägidius trifft", 8), zeichenstelle("Ägidius trifft", 0), zeichenstelle("🐉 Bert", 5)]).toEqual([7, 0, 3]);
  });

  it("fragt den Kern je Folie, nennt Verlinktes und ändert dabei nichts", async () => {
    const e = editor();
    const liste = await sucheVorschlaege(e.d, "welt", () => true);
    expect(vi.mocked(ladeVorschlaege).mock.calls.map((c) => c[2])).toEqual([
      ["Ägidius trifft Bert", ""],
      ["     und      ruhen", "Gruppe", "Zelle", "[x](artikel:anna00001)"],
    ]);
    expect(liste.map((v) => [v.folie, v.stelle, v.ziel, v.an])).toEqual([
      [0, { form: 2, von: [0, 0], bis: [0, 7], text: "Ägidius" }, "aegi00001", false],
      [0, { form: 2, von: [0, 15], bis: [0, 19], text: "Bert" }, "bert00001", false],
      [1, { form: 11, zelle: [0, 0], von: [0, 0], bis: [0, 5], text: "Zelle" }, "zelle0001", false],
    ]);
    expect(e.folie(), "zurück auf der Folie von vorher").toBe(1);
    expect(e.execute.mock.calls.every(([b]) => ["slide.go", "slide.inspect", "shape.inspect"].includes(b))).toBe(true);
  });

  it("setzt nur, was noch so dasteht, auch in Tabellen", async () => {
    const e = editor();
    const liste = await sucheVorschlaege(e.d, "welt", () => true);
    e.texte[0] = { 2: { text: { paragraphs: [{ runs: [lauf("Ägidius trifft Anna")] }] } } };
    e.execute.mockClear();
    liste[1].ziel = "bert00002";
    expect(await setzeVorschlaege(e.d, liste)).toEqual({ gesetzt: 2, uebersprungen: 1 });
    expect(e.execute.mock.calls.filter(([b]) => b === "insert.hyperlink").map(([, p]) => p)).toEqual([
      { url: verweisAdresse("aegi00001"), tooltip: "Ägidius der Alte" },
      { url: verweisAdresse("zelle0001"), tooltip: "Zelle" },
    ]);
    expect(e.execute.mock.calls.filter(([b]) => b === "text.edit").at(-1)![1]).toEqual({ id: 11, cell: [0, 0], at: [0, 0] });
  });

  it("hört auf, wenn die Liste geschlossen wird", async () => {
    const e = editor();
    expect(await sucheVorschlaege(e.d, "welt", () => false)).toEqual([]);
    expect(ladeVorschlaege).not.toHaveBeenCalled();
  });
});
