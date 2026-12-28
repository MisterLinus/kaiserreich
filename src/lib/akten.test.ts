// Eine Liste früherer Charaktere wird zu Akten (0.6.13). Alles erfunden.
import { describe, expect, it } from "vitest";
import { offeneSpieler, schlageVor, uebernimm } from "./akten";
import type { Charakterzeile, Spielerwelt } from "./kern";

const zeile = (name: string, spieler: string, mehr: Partial<Charakterzeile> = {}): Charakterzeile => ({ kampagnen: ["Honigfest"], name, volk: "Igel", spieler, angabe: "Tot", todestag: "", stand: "gefallen", vorschlaege: [], ...mehr });
const leer: Spielerwelt = { formatversion: 1, id: "spielerwelt01" };
const konten = [{ id: "k1", name: "Mia" }];

describe("Liste einlesen", () => {
  it("schlägt nur Eindeutiges vor und wartet auf alle Zuordnungen", () => {
    const z = schlageVor([zeile("Tinka", "mia", { vorschlaege: [["w/a", "Tinka"]] }), zeile("Anton", "Ole", { vorschlaege: [["w/b", "Anton"], ["w/c", "Anton"]] })], konten, leer);
    expect(z.spieler).toEqual({ mia: "k1", Ole: "" });
    expect(z.zeilen.map((l) => l.artikel)).toEqual(["w/a", ""]);
    expect(offeneSpieler(z)).toEqual(["Ole"]);
    expect(uebernimm(leer, z).neu).toBe(1);
  });
  it("legt jemanden ohne Konto einmal an und niemanden doppelt", () => {
    const z = schlageVor([zeile("Tinka", "Ole"), zeile("Cora", "Ole", { stand: "offen", angabe: "Verschwunden" }), zeile("Bero", "Ole")], konten, leer);
    z.spieler.Ole = "neu";
    z.zeilen[2].nimm = false;
    const eins = uebernimm(leer, z);
    expect([eins.neu, eins.schonDa, eins.welt.spieler!.length]).toEqual([2, 0, 1]);
    expect(eins.welt.spieler![0].name).toBe("Ole");
    expect(eins.welt.akten!.every((a) => a.spieler === eins.welt.spieler![0].id && a.nr === 0)).toBe(true);
    expect(eins.welt.akten!.map((a) => a.notiz)).toEqual([undefined, "Verschwunden"]);
    const nochmal = schlageVor([zeile("tinka", "ole")], konten, eins.welt);
    expect(nochmal.spieler.ole).toBe(eins.welt.spieler![0].id);
    expect([uebernimm(eins.welt, nochmal).neu, uebernimm(eins.welt, nochmal).schonDa]).toEqual([0, 1]);
  });
});
