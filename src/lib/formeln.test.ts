import { describe, expect, it } from "vitest";
import { formelquellen, formelziele, hoechstwertNachFormel, nimmFormel, schalteFormel, setzeFormel, zaehlerziel, zielname } from "./formeln";
import type { Bogen, Rechnung, Regeleintrag } from "./kern";

const regeln: Regeleintrag[] = [
  { id: "wuchs", liste: "grundwert", name: "Wuchs" },
  { id: "giessen", liste: "wert", name: "Gießen", gruppe: "kampfwert" },
  { id: "waffenangriff", liste: "wert", name: "Angriff" },
  { id: "harken", liste: "probe", name: "Harken" },
  { id: "spaten", liste: "waffe", name: "Spaten" },
];
const finde = (id: string) => regeln.find((e) => e.id === id);
const b: Bogen = { formatversion: 1, id: "x", name: "Rosa", gegenstaende: [{ id: "g1", art: "waffe", vorlage: "spaten" }], seiten: [{ id: "s1", art: "zaehler", titel: "Vorrat", zeilen: [{ id: "z1", name: "Mondtau" }] }] };
const r = { werte: [{ id: "wuchs", name: "Wuchs", gruppe: "", zahl: 12 }, { id: "giessen", name: "Gießen", gruppe: "kampfwert", zahl: 9 }], eigene: [{ id: "zaehler:s1/z1", name: "", zahl: 130, genau: "130", teile: [] }] } as unknown as Rechnung;

describe("Eigene Formeln (0.6.11)", () => {
  it("bietet Werte, Waffen des Bogens und Zähler an, keine Grundwerte", () => {
    expect(formelziele(b, r, finde).map((x) => [x.id, x.gruppe])).toEqual([["giessen", "Kampfwerte"], ["waffe:g1", "Waffen"], ["zaehler:s1/z1", "Zähler"]]);
    expect(zielname("waffe:g1", b, r, finde)).toBe("Attacke: Spaten");
    expect(zielname("zaehler:weg/weg", b, r, finde)).toBe("etwas, das es nicht mehr gibt");
    expect(formelquellen(regeln).map((q) => q.wert)).toEqual(["level", "wuchs", "giessen", "probe:harken"]);
    expect(hoechstwertNachFormel(r, "s1", "z1")).toBe(130);
    expect(hoechstwertNachFormel(r, "s1", "anders")).toBeNull();
  });

  it("hält je Ziel eine Formel, merkt wer sie eintrug und schaltet sie ab", () => {
    let x = setzeFormel(b, { ziel: "giessen", grund: " Leichte Kanne ", glieder: [{ von: "wuchs", faktor: "7/10" }, { faktor: 2 }, { von: "", faktor: "" }] }, "");
    expect(x.formeln).toMatchObject([{ ziel: "giessen", grund: "Leichte Kanne", glieder: [{ von: "wuchs", faktor: "7/10" }, { faktor: 2 }] }]);
    expect(x.formeln![0].von).toBeUndefined();
    const id = x.formeln![0].id;
    x = setzeFormel(x, { ziel: "giessen", grund: "Neu", glieder: [{ faktor: 5 }] }, "spielleitung");
    expect(x.formeln).toHaveLength(1);
    expect(x.formeln![0]).toMatchObject({ grund: "Neu", von: "spielleitung" });
    x = setzeFormel(x, { id: x.formeln![0].id, ziel: zaehlerziel("s1", "z1"), grund: "Mond", glieder: [{ faktor: 100 }, { von: "level", faktor: 10 }] }, "");
    expect(x.formeln).toMatchObject([{ ziel: "zaehler:s1/z1", von: "spielleitung" }]);
    expect(schalteFormel(x, x.formeln![0].id, true).formeln![0].ruht).toBe(true);
    expect("ruht" in schalteFormel(schalteFormel(x, x.formeln![0].id, true), x.formeln![0].id, false).formeln![0]).toBe(false);
    expect(nimmFormel(x, x.formeln![0].id).formeln).toEqual([]);
    expect(id).toBeTruthy();
  });
});
