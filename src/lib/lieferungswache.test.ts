import { describe, expect, it } from "vitest";
import { lieferungssatz, neueLieferungen } from "./lieferungswache.svelte";

describe("Neue Lieferungen", () => {
  it("meldet jede nur einmal, und wieder, wenn sie zurückkommt", () => {
    const gemeldet = new Set<string>();
    const a = { ordner: "E/Honigfest 2", name: "Honigfest 2" };
    expect(neueLieferungen([a], gemeldet)).toEqual(["Honigfest 2"]);
    expect(neueLieferungen([a], gemeldet)).toEqual([]);
    expect(neueLieferungen([], gemeldet)).toEqual([]);
    expect(neueLieferungen([a], gemeldet)).toEqual(["Honigfest 2"]);
    expect(neueLieferungen(undefined, gemeldet)).toEqual([]);
  });
  it("sagt, wo man sie ansieht, und dass nichts übernommen ist", () => {
    expect(lieferungssatz([])).toBe("");
    expect(lieferungssatz(["Honigfest 2"])).toBe("Neue Lieferung vom Kampagnenprojekt: „Honigfest 2“. Ansehen kannst du sie in der Kampagne unter „Für KI“. Übernommen ist noch nichts.");
    expect(lieferungssatz(["A", "B"])).toContain("2 neue Lieferungen");
  });
});
