import { describe, expect, it } from "vitest";
import { deutscheUhr, istHeute, teile, wann } from "./spieltermine";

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
