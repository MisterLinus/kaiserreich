import { describe, expect, it } from "vitest";
import type { Spielserie } from "./kern";
import { abendeZwischen, abHier, alsSerie, deutscheUhr, endetVor, istHeute, nurDieser, plusMonate, teile, wann, wochen } from "./spieltermine";

const t = (id: string, datum: string, zeit = "19:00") => ({ id, datum, zeit });

describe("Spieltermine", () => {
  it("zeigt im Winter wie im Sommer die deutsche Uhrzeit", () => {
    expect(deutscheUhr(new Date("2027-01-04T18:00:00Z"))).toBe("2027-01-04 19:00");
    expect(deutscheUhr(new Date("2027-07-04T17:00:00Z"))).toBe("2027-07-04 19:00");
    // Die Nacht der Umstellung am 28. März 2027.
    expect(deutscheUhr(new Date("2027-03-28T00:59:00Z"))).toBe("2027-03-28 01:59");
    expect(deutscheUhr(new Date("2027-03-28T01:00:00Z"))).toBe("2027-03-28 03:00");
  });
  it("lässt eine eingetragene Uhrzeit stehen, wie sie ist", () => {
    expect(wann(t("a", "2027-01-04"))).toBe("Montag, 4. Januar 2027, 19:00 Uhr");
    expect(wann(t("b", "2027-07-05"))).toBe("Montag, 5. Juli 2027, 19:00 Uhr");
    expect(wann({ id: "c" })).toBe("Noch ohne Tag");
  });
  it("trennt Kommendes von Vergangenem nach deutschem Tag", () => {
    const alle = [t("spaet", "2027-07-06"), t("heute", "2027-07-05", "20:00"), t("frueh", "2027-07-05", "10:00"), t("alt", "2027-07-04"), { id: "offen" }];
    // 23:30 Uhr UTC am 4. Juli ist in Deutschland schon der 5.
    const jetzt = new Date("2027-07-04T23:30:00Z");
    const { kommend, vorbei } = teile(alle, jetzt);
    expect(kommend.map((x) => x.id)).toEqual(["frueh", "heute", "spaet", "offen"]);
    expect(vorbei.map((x) => x.id)).toEqual(["alt"]);
    expect(istHeute(alle[1], jetzt)).toBe(true);
  });
});

describe("Serien (0.6.27)", () => {
  const serie: Spielserie = { id: "s", beginn: "2027-01-07", takt: 1, zeit: "19:00", text: "Runde", fuer: [{ id: "a" }] };
  const kurz = (s: Spielserie[], von = "2027-01-01", bis = "2027-02-15") => s.flatMap((x) => abendeZwischen(x, von, bis)).map((x) => `${x.aus ? "-" : ""}${x.datum} ${x.zeit}${x.fuer?.length}`);
  const abend = (s: Spielserie, tag: string) => abendeZwischen(s, "2027-01-01", "2028-12-31").find((x) => x.id === `${s.id}:${tag}`)!;

  it("steht jede Woche zur selben Uhrzeit da, auch im nächsten Jahr (M4, M5)", () => {
    expect(kurz([serie], "2027-03-18", "2027-04-01")).toEqual(["2027-03-18 19:001", "2027-03-25 19:001", "2027-04-01 19:001"]);
    expect(kurz([serie], "2027-12-28", "2028-01-07")).toEqual(["2027-12-30 19:001", "2028-01-06 19:001"]);
    expect(kurz([{ ...serie, takt: 2, bis: "2027-02-10" }], "2027-01-08", "2027-12-31")).toEqual(["2027-01-21 19:001", "2027-02-04 19:001"]);
  });
  it("ändert nur den einen Abend (M6)", () => {
    const vorher = kurz([serie]);
    let s = nurDieser(serie, abend(serie, "2027-01-14"), { aus: true });
    s = nurDieser(s, abend(s, "2027-01-21"), { datum: "2027-01-23", zeit: "18:00" });
    expect(kurz([s])).toEqual(["2027-01-07 19:001", "-2027-01-14 19:001", "2027-01-23 18:001", "2027-01-28 19:001", "2027-02-04 19:001", "2027-02-11 19:001"]);
    // Zurückgenommen steht wieder alles da wie vorher.
    s = nurDieser(s, abend(s, "2027-01-14"), { aus: false });
    expect(s.abende?.map((a) => a.id)).toEqual(["2027-01-21"]);
    expect(kurz([nurDieser(nurDieser(serie, abend(serie, "2027-01-14"), { aus: true }), abend(serie, "2027-01-14"), { aus: false })])).toEqual(vorher);
  });
  it("lässt bei „Dieser und alle folgenden“ alles davor stehen (M7)", () => {
    let s = nurDieser(serie, abend(serie, "2027-01-14"), { aus: true });
    s = nurDieser(s, abend(s, "2027-02-04"), { aus: true });
    s = nurDieser(s, abend(s, "2027-02-11"), { zeit: "17:00" });
    const neu = abHier(s, abend(s, "2027-01-28"), { datum: "2027-01-29", zeit: "20:00", fuer: [{ id: "a" }, { id: "b" }] }, "s2");
    expect(neu.map((x) => x.id)).toEqual(["s", "s2"]);
    expect(kurz(neu)).toEqual(["2027-01-07 19:001", "-2027-01-14 19:001", "2027-01-21 19:001", "2027-01-29 20:002", "-2027-02-05 20:002", "2027-02-11 17:002"]);
    // Ab dem ersten Abend bleibt es dieselbe Serie.
    expect(abHier(serie, abend(serie, "2027-01-07"), { takt: 2 }, "x").map((x) => [x.id, x.takt])).toEqual([["s", 2]]);
    expect(kurz(endetVor(s, abend(s, "2027-01-21")))).toEqual(["2027-01-07 19:001", "-2027-01-14 19:001"]);
    expect(endetVor(serie, abend(serie, "2027-01-07"))).toEqual([]);
  });
  it("zeigt in der Liste je Serie nur den nächsten Abend", () => {
    const s = nurDieser(serie, abend(serie, "2027-01-14"), { aus: true });
    const { kommend, vorbei } = teile([...abendeZwischen(s, "2027-01-01", "2027-06-01"), t("einzeln", "2027-05-01")], new Date("2027-01-10T12:00:00Z"));
    expect(kommend.map((x) => x.id)).toEqual(["s:2027-01-14", "s:2027-01-21", "einzeln"]);
    expect(vorbei.map((x) => x.id)).toEqual(["s:2027-01-07"]);
  });
  it("macht aus einem Termin eine Serie", () => {
    expect(kurz([alsSerie({ ...t("a", "2027-01-07"), fuer: [] }, 2, "n")], "2027-01-01", "2027-01-31")).toEqual(["2027-01-07 19:000", "2027-01-21 19:000"]);
  });
});

describe("Monatsübersicht (M1)", () => {
  it("beginnt am Montag und stimmt im Schaltjahr und über den Jahreswechsel", () => {
    expect(wochen("2027-02")).toHaveLength(4);
    expect(wochen("2027-02")[0][0]).toBe("2027-02-01");
    expect(wochen("2028-02").flat().filter(Boolean)).toHaveLength(29);
    expect(wochen("2028-02")[0].indexOf("2028-02-01")).toBe(1);
    expect([plusMonate("2027-12", 1), plusMonate("2027-01", -1), plusMonate("2027-05", 12)]).toEqual(["2028-01", "2026-12", "2028-05"]);
    for (let m = "2026-11"; m < "2029-01"; m = plusMonate(m, 1))
      for (const w of wochen(m)) w.forEach((tag, i) => tag && expect((new Date(`${tag}T12:00:00Z`).getUTCDay() + 6) % 7).toBe(i));
  });
});
