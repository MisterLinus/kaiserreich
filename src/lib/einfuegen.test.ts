import { describe, expect, it } from "vitest";
import { ersteFundstellen, glaette, lohntUmwandeln, wandleKankaUm } from "./einfuegen";

describe("Einfügen", () => {
  it("wandelt Kanka-Verweise um", () => {
    expect(wandleKankaUm("Die [race:6976428|Dunkelelfenarmee] und [location:4534877].", (k) => (k === "kanka4534877" ? "Wilder Kontinent" : null))).toBe(
      "Die [Dunkelelfenarmee](artikel:kanka6976428) und [Wilder Kontinent](artikel:kanka4534877).",
    );
    expect(wandleKankaUm("[character:1]")).toBe("[character](artikel:kanka1)");
  });

  it("lohnt sich nur bei Absätzen oder Kanka-Verweisen", () => {
    expect(lohntUmwandeln("ein Satz")).toBe(false);
    expect(lohntUmwandeln("eins\n\nzwei")).toBe(true);
    expect(lohntUmwandeln("mit [race:1|X]")).toBe(true);
  });

  it("glättet Zeilenenden", () => {
    expect(glaette("a  \r\n\r\n\r\n\r\nb\r\n")).toBe("a\n\nb");
  });

  it("nimmt je Artikel nur die erste eindeutige Stelle", () => {
    const v = (absatz: number, start: number, ...ziele: string[]) => ({ absatz, start, ende: start + 1, text: "x", ziele: ziele.map((kennung) => ({ kennung })) });
    const gewaehlt = ersteFundstellen([v(2, 5, "a"), v(1, 9, "a"), v(1, 2, "b", "c"), v(3, 0, "d"), v(0, 0, "e"), v(3, 4, "f")], new Set([1, 2, 3]), ["f"]);
    expect(gewaehlt.map((x) => [x.absatz, x.start])).toEqual([
      [1, 9],
      [3, 0],
    ]);
  });
});
