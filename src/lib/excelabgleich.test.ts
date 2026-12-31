import { describe, expect, it } from "vitest";
import { gewaehlt, kannBeide, setzeAlle, sortiert, vorauswahl } from "./excelabgleich";
import type { Abgleich, Abgleichpunkt } from "./kern";

const punkt = (id: string, lage: Abgleichpunkt["lage"]): Abgleichpunkt => ({ id, name: id, lage, bisher: "", excel: "x", vorschlag: lage === "neu" ? "excel" : "bisher" });
const punkte = [punkt("ding:a", "neu"), punkt("ding:b", "aehnlich"), punkt("wert:c", "anders")];
const abgleich = { bereiche: [{ titel: "Alles", punkte }] } as unknown as Abgleich;

describe("Auffrischen aus Excel", () => {
  it("beginnt mit dem Fehlenden und lässt sonst den Bogen gelten", () => {
    const w = vorauswahl(abgleich);
    expect(w).toEqual({ "ding:a": "excel", "ding:b": "bisher", "wert:c": "bisher" });
    expect(gewaehlt(w, punkte)).toBe(1);
  });
  it("bietet beide nur an, wo zwei nebeneinander stehen können", () => {
    expect(punkte.map(kannBeide)).toEqual([false, true, false]);
  });
  it("setzt einen ganzen Bereich und lässt andere in Ruhe", () => {
    expect(setzeAlle({ "geld:x": "excel" }, punkte, "bisher")).toEqual({ "geld:x": "excel", "ding:a": "bisher", "ding:b": "bisher", "wert:c": "bisher" });
  });
  it("zeigt zuerst, worüber zu entscheiden ist", () => {
    expect(sortiert(punkte).map((p) => p.id)).toEqual(["ding:b", "wert:c", "ding:a"]);
  });
});
