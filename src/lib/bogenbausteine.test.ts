import { describe, expect, it } from "vitest";
import { standVon, vorratVon, wertVon } from "./begleiter";
import { kacheln, neueKachel, nimmKachel, plaetze, setzePlatz, setzeVorraete, setzeZurueck, stelle, VORGABEN, vorraete, wendeVorgabeAn, zeigeKachel } from "./bogenbausteine";
import type { Begleiter, Bogen } from "./kern";

const leer: Bogen = { formatversion: 1, id: "x", name: "Tinka" };
const ids = (b: Bogen, ort: string) => plaetze(b).filter((p) => p.ort === ort && !p.aus).map((p) => p.id);

describe("Die Anordnung des Bogens", () => {
  it("stellt einen Baustein um und lässt alles andere stehen", () => {
    const b = stelle(leer, "kampfwerte", "links", "grundwerte");
    expect(ids(b, "links")).toEqual(["kampfwerte", "grundwerte", "zusatz", "schutz"]);
    expect(b.anordnung).toBe("eigen");
    const c = stelle(b, "proben", "rechts");
    expect(ids(c, "rechts")).toEqual(["proben"]);
    expect(ids(c, "links")).toEqual(ids(b, "links"));
    expect(ids(c, "reiter")).not.toContain("proben");
  });
  it("setzt zurück, ohne eine Kachel oder ihren Inhalt zu verlieren", () => {
    let b = neueKachel(leer, "zaehler", "Zähler", "k");
    b = zeigeKachel(b, "verbrauch");
    b = setzePlatz(stelle(b, "seite:k", "links"), "kampf", { aus: true });
    b = setzeVorraete(b, [{ id: "leben", aus: false }, { id: "mana", aus: true }]);
    const z = setzeZurueck(b);
    expect(plaetze(z).filter((p) => !["seite:k", "verbrauch"].includes(p.id))).toEqual(plaetze(leer));
    expect(kacheln(z).map((k) => k.id).sort()).toEqual(["seite:k", "verbrauch"]);
    expect(z.seiten).toBe(b.seiten);
    expect(vorraete(z, ["leben", "mana"]).some((x) => x.aus)).toBe(false);
  });
  it("behält Zeilen einer neueren App und nimmt Unbekanntes nicht als Baustein", () => {
    const b: Bogen = { ...leer, bausteine: [{ id: "wetter", ort: "dach", neu: 1 }, { id: "proben", ort: "kopf" }, { id: "seite:weg", ort: "links" }] };
    expect(plaetze(b).map((p) => p.id)).not.toContain("wetter");
    expect(ids(b, "reiter")).toContain("proben");
    expect(stelle(b, "kampf", "links").bausteine).toContainEqual({ id: "wetter", ort: "dach", neu: 1 });
  });
  it("stellt Vorräte um und blendet Mana aus", () => {
    const b = setzeVorraete(leer, [{ id: "leben", aus: false }, { id: "schild", aus: false }, { id: "mana", aus: true }]);
    expect(vorraete(b, ["schild", "leben", "mana", "neu"])).toEqual([{ id: "leben", aus: false }, { id: "schild", aus: false }, { id: "mana", aus: true }, { id: "neu", aus: false }]);
  });
  it("löscht mit einer Kachel nur, was in ihr steht", () => {
    let b = neueKachel({ ...leer, seiten: [{ id: "n", art: "notiz", titel: "Sitzung 1" }], gegenstaende: [{ id: "g", art: "trank" }], begleiter: [{ id: "m", name: "Moppel" }] }, "effekte", "Effekte", "k");
    b = zeigeKachel(zeigeKachel(b, "seite:n"), "verbrauch");
    for (const k of ["seite:k", "seite:n", "verbrauch", "begleiter"]) b = nimmKachel(b, k);
    expect(kacheln(b)).toEqual([]);
    expect([b.seiten?.map((s) => s.id), b.gegenstaende?.length, b.begleiter?.length]).toEqual([["n"], 1, 1]);
  });
  it("wendet jede fertige Anordnung an, ohne etwas zu verlieren", () => {
    const b = neueKachel(leer, "effekte", "Effekte", "k");
    for (const v of VORGABEN) {
      const n = wendeVorgabeAn(b, v.id);
      for (const [k, ort] of v.orte) expect(ids(n, ort), v.id).toContain(k);
      expect(plaetze(n).filter((p) => p.aus)).toEqual([]);
      expect(plaetze(n).map((p) => p.id)).toEqual(expect.arrayContaining(plaetze(b).map((p) => p.id)));
    }
  });
});

describe("Begleiter", () => {
  const x: Begleiter = { id: "m", name: "Moppel", level: 3, zeigt: ["Leben", "Fähigkeitspunkte", "Leveltabelle"], werte: { Leben: "10", Fähigkeitspunkte: "6", Angriff: "7" }, tabelle: [{ id: "c", name: "5", felder: { Leben: "50" } }, { id: "a", name: "1", felder: { Leben: "20", Angriff: "" } }, { id: "b", name: "3", felder: { Leben: "30" } }] };
  it("nimmt den Wert seines Levels", () => {
    expect([wertVon(x, "Leben"), wertVon(x, "Angriff"), wertVon({ ...x, level: 0 }, "Leben")]).toEqual(["30", "7", "10"]);
    expect(wertVon({ ...x, zeigt: ["Leben"] }, "Leben")).toBe("10");
  });
  it("ist voll, bis jemand etwas abzieht", () => {
    expect(vorratVon(x, "Leben")).toEqual({ aktuell: 30, hoechstens: 30 });
    expect(vorratVon({ ...x, leben: 4 }, "Leben")?.aktuell).toBe(4);
    expect(vorratVon({ ...x, werte: { Fähigkeitspunkte: "viele" } }, "Fähigkeitspunkte")).toBeNull();
    expect(standVon(x)[0]).toMatchObject({ id: "begleiter:m", aktuell: 6 });
  });
});
