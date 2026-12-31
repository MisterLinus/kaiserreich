import { describe, expect, it } from "vitest";
import { anteile, beutefenster, fehlt, leer, teileGleich, uebrig, vereinzele, type Entwurf } from "./beute.svelte";
import { beutelVon, setzeBeutel } from "./geld";
import type { Bogen } from "./kern";
import { Verlauf } from "./verlauf.svelte";

const LEUTE = ["rosa", "emil", "fee"];
const mit = (neu: Partial<Entwurf>): Entwurf => ({ ...leer(), ...neu });
const dinge = { gegenstaende: [{ id: "kelle", art: "waffe", name: "Kelle", anzahl: 1 }, { id: "keks", name: "Keks", anzahl: 3 }], abweichungen: [{ id: "a", ziel: "waffe:kelle", art: "setzt", wert: 7 }] } as unknown as Bogen;

describe("Beute verteilen (0.6.23)", () => {
  it("teilt Geld gleichmäßig und zeigt den Rest", () => {
    const e = mit({ geld: { knopf: 11, perle: 2 }, je: teileGleich({ knopf: 11, perle: 2 }, LEUTE) });
    expect(e.je.rosa).toEqual({ knopf: 3, perle: 0 });
    expect(uebrig(e, LEUTE)).toEqual({ knopf: 2, perle: 2 });
    expect(fehlt(e, LEUTE, (m) => m)).toBe("Noch zu vergeben: 2 knopf, 2 perle.");
    expect(fehlt({ ...e, je: { rosa: { knopf: 12, perle: 2 } } }, LEUTE, (m) => m)).toContain("mehr vergeben, als da ist: 1 knopf");
    expect(fehlt({ ...e, je: { rosa: { knopf: 11, perle: 2 } } }, LEUTE, (m) => m)).toBeNull();
  });
  it("lässt nichts ohne Empfänger durch und gibt der Waffe ihre Attacke mit", () => {
    const e = mit({ bogen: dinge, wer: { kelle: "emil" } });
    expect(fehlt(e, LEUTE, String)).toBe("„Keks“ hat noch niemand.");
    const a = anteile({ ...e, wer: { kelle: "emil", keks: "rosa" } }, LEUTE);
    expect(a.map((x) => [x.bogen, x.dinge?.length, x.abweichungen?.length])).toEqual([["rosa", 1, 0], ["emil", 1, 1]]);
    expect(fehlt(e, ["rosa"], String)).toBe("2 Gegenstände hat noch niemand.");
  });
  it("macht aus dreien einzelne", () => {
    const e = vereinzele(mit({ bogen: dinge, wer: { keks: "rosa" } }), "keks");
    expect(e.bogen.gegenstaende?.map((g) => [g.name, g.anzahl])).toEqual([["Kelle", 1], ["Keks", 1], ["Keks", 1], ["Keks", 1]]);
    expect(new Set(e.bogen.gegenstaende?.map((g) => g.id)).size).toBe(4);
    expect(Object.values(e.wer)).toEqual(["rosa", "rosa", "rosa"]);
  });
  it("zählt Beute im Geldbeutel mit und rechnet sie beim Ausgeben nicht doppelt", () => {
    const b = { vorraete: [{ id: "geld:knopf", aktuell: 10 }], beute: [{ id: "v", geld: { knopf: 5, perle: 1 } }] } as unknown as Bogen;
    expect(beutelVon(b)).toEqual({ knopf: 15, perle: 1 });
    const danach = setzeBeutel(b, { knopf: 3, perle: 1 });
    expect(danach.vorraete).toEqual([{ id: "geld:knopf", aktuell: -2 }]);
    expect(beutelVon(danach)).toEqual({ knopf: 3, perle: 1 });
    expect(danach.beute).toBe(b.beute);
  });
  it("fragt vor dem Zurücknehmen, und bei „Nein“ bleibt der Schritt", async () => {
    const v = new Verlauf();
    let zurueck = 0;
    v.merke({ name: "Beute", fragt: () => beutefenster.frageVorher(["Rosa hat den Keks nicht mehr."]), zurueck: async () => void zurueck++, wieder: async () => {} });
    const erst = v.zurueck();
    await Promise.resolve();
    beutefenster.frage!.antwort(false);
    expect([await erst, zurueck, v.getan.length]).toEqual([null, 0, 1]);
    const dann = v.zurueck();
    await Promise.resolve();
    beutefenster.frage!.antwort(true);
    expect((await dann)?.name).toBe("Beute");
    expect([zurueck, v.getan.length]).toEqual([1, 0]);
  });
});
