import { describe, expect, it } from "vitest";
import { loeseOrdnerAuf, pfad, schalteDatei, sichtbarFuer, verschiebeOrdner, ziele } from "./dateiordner";
import type { Dateiordner, Kampagne } from "./kern";

const ordner: Dateiordner[] = [{ id: "a", name: "Post" }, { id: "b", name: "Briefe", im: "a", frei: true, fuer: [{ id: "p1" }] }, { id: "c", name: "Alte", im: "b" }, { id: "d", name: "Karten" }];
const k = { formatversion: 1, id: "k", name: "Garten", dateiordner: ordner, ablage: [{ id: "x", im: "c" }, { id: "y", im: "d", frei: true }, { id: "z", im: "b", zurueck: true }] } as unknown as Kampagne;

describe("Ordner im Reiter „Dateien“ (0.6.23)", () => {
  it("passen höchstens drei Ebenen tief und nie in sich selbst", () => {
    expect(pfad(ordner, "c")).toBe("Post / Briefe / Alte");
    expect(ziele(ordner).map((x) => [x.name, x.tiefe])).toEqual([["Karten", 0], ["Post", 0], ["Briefe", 1], ["Alte", 2]]);
    expect(ziele(ordner, "d").map((x) => x.id)).toEqual(["a", "b"]);
    expect(ziele(ordner, "b").map((x) => x.id)).toEqual(["d", "a"]);
    expect(verschiebeOrdner(k, "a", "c")).toBe(k);
    expect(verschiebeOrdner(k, "a", "d")).toBe(k);
    expect(verschiebeOrdner(k, "b", "d").dateiordner![1].im).toBe("d");
  });
  it("geben alles darin frei, nur nicht, was zurückgehalten ist", () => {
    const [x, y, z] = k.ablage!;
    expect([sichtbarFuer(ordner, x), sichtbarFuer(ordner, y), sichtbarFuer(ordner, z)]).toEqual([[{ id: "p1" }], [], null]);
    expect(schalteDatei(ordner, x, false)).toEqual({ zurueck: true, frei: false });
    expect(schalteDatei(ordner, z, true)).toEqual({ zurueck: false, frei: false });
    expect(schalteDatei(ordner, y, false)).toEqual({ zurueck: false, frei: false });
  });
  it("lassen beim Löschen alles eine Ebene höher rutschen", () => {
    const n = loeseOrdnerAuf(k, "b");
    expect(n.dateiordner!.map((o) => [o.id, o.im ?? ""])).toEqual([["a", ""], ["c", "a"], ["d", ""]]);
    expect(n.ablage!.map((d) => d.im)).toEqual(["c", "d", "a"]);
  });
});
