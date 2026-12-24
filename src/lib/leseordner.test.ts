import { describe, expect, it } from "vitest";
import type { LeseEcke } from "./kern";
import { alsBaum, benenneOrdnerUm, FAVORITEN, legeArtikel, legeOrdner, loeseOrdnerAuf, mitNeuemOrdner, moeglicheZiele, reiheOrdner, schritt, weg } from "./leseordner";

const ecke = (): LeseEcke => ({
  favoriten: ["a", "b", "c"],
  ordner: [
    { name: "Reise", artikel: ["a", "b"] },
    { name: "Norden", in: "Reise", artikel: ["c", "a"] },
    { name: "Burgen", in: "Norden", artikel: ["d"] },
    { name: "Abend", artikel: [] },
  ],
});
const alleArtikel = (e: LeseEcke) => new Set(e.ordner!.flatMap((o) => o.artikel));
const baum = (e: LeseEcke) => alsBaum(e.ordner!).map((z) => "  ".repeat(z.tiefe) + z.ordner.name);

describe("Ordner der Lese-Ecke", () => {
  it("stellt sie als Baum dar und kennt den Weg", () => {
    expect(baum(ecke())).toEqual(["Reise", "  Norden", "    Burgen", "Abend"]);
    expect(weg(ecke().ordner!, "Burgen").map((o) => o.name)).toEqual(["Reise", "Norden", "Burgen"]);
  });

  it("legt keinen Ordner in sich selbst, auch nicht über Umwege", () => {
    const e = ecke();
    expect(moeglicheZiele(e.ordner!, "Reise").map((z) => z.ordner.name)).toEqual(["Abend"]);
    expect(legeOrdner(e, "Reise", "Burgen")).toBe(e);
    expect(legeOrdner(e, "Reise", "Reise")).toBe(e);
    expect(baum(legeOrdner(e, "Norden", "Abend"))).toEqual(["Reise", "Abend", "  Norden", "    Burgen"]);
    expect(baum(legeOrdner(e, "Norden", null))).toEqual(["Reise", "Norden", "  Burgen", "Abend"]);
  });

  it("benennt einen Ordner um, und alles darin bleibt darin", () => {
    expect(baum(benenneOrdnerUm(ecke(), "Norden", " Süden "))).toEqual(["Reise", "  Süden", "    Burgen", "Abend"]);
    expect(alleArtikel(benenneOrdnerUm(ecke(), "Norden", "Süden"))).toEqual(alleArtikel(ecke()));
    expect(baum(benenneOrdnerUm(ecke(), "Abend", "ABEND"))[3], "nur die Schreibweise").toBe("ABEND");
    const e = ecke();
    expect(benenneOrdnerUm(e, "Norden", "reise"), "vergeben").toBe(e);
    expect(benenneOrdnerUm(e, "Norden", "  ")).toBe(e);
  });

  it("verliert beim Auflösen eines Unterordners keinen Artikel", () => {
    const e = loeseOrdnerAuf(ecke(), "Norden");
    expect(baum(e)).toEqual(["Reise", "  Burgen", "Abend"]);
    expect(e.ordner![0].artikel).toEqual(["a", "b", "c"]);
    expect(alleArtikel(e)).toEqual(alleArtikel(ecke()));
    // Oben gibt ein Ordner seine Artikel frei, die Unterordner bleiben.
    expect(baum(loeseOrdnerAuf(ecke(), "Reise"))).toEqual(["Norden", "  Burgen", "Abend"]);
  });

  it("ordnet Artikel und zieht sie um", () => {
    expect(legeArtikel(ecke(), "c", FAVORITEN, FAVORITEN, "a").favoriten).toEqual(["c", "a", "b"]);
    const um = legeArtikel(ecke(), "d", "Burgen", "Reise", "b");
    expect(um.ordner!.map((o) => o.artikel)).toEqual([["a", "d", "b"], ["c", "a"], [], []]);
    // Ein Favorit bleibt Favorit, wenn er in einen Ordner kommt.
    const fav = legeArtikel(ecke(), "c", FAVORITEN, "Abend");
    expect([fav.favoriten, fav.ordner![3].artikel]).toEqual([["a", "b", "c"], ["c"]]);
    expect(schritt(["a", "b", "c"], "a", -1)).toBeUndefined();
    expect(schritt(["a", "b", "c"], "a", 1)).toBe("c");
    expect(schritt(["a", "b", "c"], "b", 1)).toBeNull();
    expect(schritt(["a", "b", "c"], "c", -1)).toBe("b");
  });

  it("reiht Ordner nur unter ihren Geschwistern", () => {
    expect(baum(reiheOrdner(ecke(), "Abend", "Reise"))).toEqual(["Abend", "Reise", "  Norden", "    Burgen"]);
    expect(baum(reiheOrdner(ecke(), "Reise", null))).toEqual(["Abend", "Reise", "  Norden", "    Burgen"]);
  });

  it("legt keinen zweiten Ordner gleichen Namens an", () => {
    const e = mitNeuemOrdner(ecke(), " abend ", "Reise", ["x"]);
    expect(e.ordner!.length).toBe(4);
    expect(e.ordner![3]).toEqual({ name: "Abend", artikel: ["x"] });
    expect(baum(mitNeuemOrdner(ecke(), "Süden", "Reise"))).toEqual(["Reise", "  Norden", "    Burgen", "  Süden", "Abend"]);
  });
});
