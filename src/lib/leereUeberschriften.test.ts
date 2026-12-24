import { describe, expect, it } from "vitest";
import { leereUeberschriften, type Sichtteil } from "./leereUeberschriften";
import faelle from "./ueberschriftfaelle.json";

const sicht = (s = "alle") => ({
  nur_spielleitung: s !== "alle",
  freigabe: s.startsWith("s:") ? { spieler: [s.slice(2)], gruppen: [] } : s.startsWith("g:") ? { spieler: [], gruppen: [s.slice(2)] } : null,
});

describe("Überschriften ohne sichtbaren Inhalt", () => {
  it.each(faelle)("$name", (f) => {
    const teile = f.absaetze.map(([text, s, beitrag]): Sichtteil => ({ text, ...sicht(s), beitrag: !!beitrag }));
    expect([...leereUeberschriften(sicht(f.artikel), teile).keys()]).toEqual(f.leer);
  });

  it("nennt, für wen der Inhalt darunter freigegeben ist", () => {
    const teile = [["## A", "alle"], ["x", "s:anna"], ["y", "g:reiter"]].map(([text, s]) => ({ text, ...sicht(s) }));
    expect(leereUeberschriften(sicht(), teile).get(0)).toEqual({ spieler: ["anna"], gruppen: ["reiter"] });
  });
});
