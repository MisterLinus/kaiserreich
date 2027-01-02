import { expect, it, vi } from "vitest";
import { sucheFiguren } from "./figurensuche";
import type { Karteikarte, Spielersicht } from "./kern";

const wiki = vi.hoisted(() => vi.fn());
vi.mock("./kern", async (echt) => ({ ...(await echt<object>()), sucheImWiki: wiki }));
const treffer = (kennung: string, titel: string, unter: string) => ({ bereich: "welt", artikel: { kennung, titel, unter, verschlossen: unter === "Tiefenwesen" } });
const karte = (id: string, name: string, besitzer: string, artikel = "") => ({ id, name, besitzer, artikel, art: "charakter", problem: null }) as unknown as Karteikarte;
const bena = { konto: "k1", name: "Bena", graeber: [{ id: "akte1", bogen: "", name: "Alter Alwin", artikel: "" }], lebende: [] } as unknown as Spielersicht;

it("findet jeden Charakter, aber keinen doppelt und keine Völker", async () => {
  wiki.mockResolvedValue({ treffer: [treffer("a", "Alva", "Spieler Charakter"), treffer("b", "Die Uralte", "Tiefenwesen"), treffer("c", "Alben", "Volk")] });
  const karten = [karte("x", "Alva", "k1", "welt/a"), karte("y", "Alrun", "spielleitung"), karte("z", "Bruno", "k1")];
  const da = await sucheFiguren("al", "welt", karten, [bena], "spielleitung");
  expect(da.map((t) => [t.kennung, t.titel, t.unter])).toEqual([
    ["welt/a", "Alva", "Spieler Charakter"],
    ["y", "Alrun", "Eigener Bogen"],
    ["akte1", "Alter Alwin", "Friedhof von Bena"],
    ["welt/b", "Die Uralte", "Tiefenwesen"],
  ]);
  expect(da.map((t) => !!t.ungewiss)).toEqual([false, true, false, false]);
  expect(await sucheFiguren("  ", "welt", karten, [bena], "spielleitung")).toEqual([]);
});
