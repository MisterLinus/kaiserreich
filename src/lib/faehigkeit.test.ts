import { describe, expect, it } from "vitest";
import * as F from "./faehigkeit";
import type { Bogen, Kampfaktion, Regeleintrag } from "./kern";

const b: Bogen = { formatversion: 1, id: "x", name: "R", verbraucht: [{ id: "a@kampf", je: "kampf", anzahl: 1 }, { id: "a@tag", je: "tag", anzahl: 1 }, { id: "b@gegner", je: "gegner", anzahl: 2 }], vorraete: [{ id: "leben", aktuell: 3 }, { id: "kampf:schild", aktuell: 5 }, { id: "kampf:zaehler", aktuell: 2 }] };
const staende = [{ id: "leben", aktuell: 3, hoechstens: 20, schlaf: 8 }, { id: "mana", aktuell: 9, hoechstens: 10, schlaf: 4 }, { id: "saft", aktuell: 2, hoechstens: 5, schlaf: 0 }];
const stand = (x: Bogen, id: string) => x.vorraete!.find((v) => v.id === id)?.aktuell;

describe("Im Kampf (0.6.3)", () => {
  it("räumt mit jedem Knopf genau das Richtige auf", () => {
    const k = F.beendeKampf(b);
    expect(k.verbraucht!.map((v) => v.id)).toEqual(["a@tag"]);
    expect([stand(k, "kampf:schild"), stand(k, "kampf:zaehler"), stand(k, "leben")]).toEqual([0, 0, 3]);
    const s = F.schlafe(b, staende);
    expect(s.verbraucht!.map((v) => v.id)).toEqual(["a@kampf", "b@gegner"]);
    expect([stand(s, "leben"), stand(s, "mana"), stand(s, "saft"), stand(s, "kampf:schild")]).toEqual([11, 10, undefined, 0]);
  });

  it("zieht Kosten ab, hakt ab und nimmt einzelne Häkchen zurück", () => {
    const a = { kosten: [{ vorrat: "mana", name: "", menge: 4, sonst: null }], grenzen: [{ id: "z@kampf", je: "kampf", anzahl: 2, benutzt: 1 }] } as unknown as Kampfaktion;
    const n = F.setzeEin(b, a, staende);
    expect(stand(n, "mana")).toBe(5);
    expect(n.verbraucht!.at(-1)).toEqual({ id: "z@kampf", faehigkeit: "z", je: "kampf", anzahl: 2 });
    expect(F.setzeBenutzt(n, a.grenzen[0], 5).verbraucht!.at(-1)!.anzahl, "nie mehr als erlaubt").toBe(2);
    expect(F.setzeBenutzt(n, a.grenzen[0], 0).verbraucht).toEqual(b.verbraucht);
  });

  it("zahlt fehlendes Mana eins zu eins mit Leben, aber nie bei höchstens 0 Mana (0.6.4)", () => {
    const finde = (id: string) => (({ mana: { id: "mana", name: "Mana", bezug: ["leben"] }, leben: { id: "leben", name: "Leben" } }) as Record<string, unknown>)[id] as Regeleintrag | undefined;
    const a = (menge: number) => ({ kosten: [{ vorrat: "mana", name: "Mana", menge, sonst: null }], grenzen: [] }) as unknown as Kampfaktion;
    const lage = (leben: number, mana: number, hoechstens = 10) => [{ id: "leben", aktuell: leben, hoechstens: 20, schlaf: 0 }, { id: "mana", aktuell: mana, hoechstens, schlaf: 0 }];
    expect(F.bezahlung(a(5), lage(12, 5), finde)).toMatchObject({ ersatz: false, offen: 0, leer: false });
    const z = F.bezahlung(a(8), lage(12, 5), finde);
    expect(z.teile.map((t) => `${t.menge} ${t.name}`)).toEqual(["5 Mana", "3 Leben"]);
    expect([z.ersatz, z.offen, z.leer]).toEqual([true, 0, false]);
    const n = F.setzeEin(b, a(8), lage(12, 5), finde);
    expect([stand(n, "mana"), stand(n, "leben"), stand(n, "kampf:schild")], "Schildpunkte zahlen nicht mit").toEqual([0, 9, 5]);
    expect(F.bezahlung(a(8), lage(3, 5), finde), "genau auf 0").toMatchObject({ offen: 0, leer: true });
    expect(F.bezahlung(a(9), lage(3, 5), finde), "auch das Leben reicht nicht").toMatchObject({ offen: 1, leer: true });
    expect(stand(F.setzeEin(b, a(9), lage(3, 5), finde), "leben"), "nie unter 0").toBe(0);
    const ohne = F.bezahlung(a(4), lage(12, 0, 0), finde);
    expect([ohne.ersatz, ohne.offen]).toEqual([false, 4]);
    expect(stand(F.setzeEin(b, a(4), lage(12, 0, 0), finde), "leben"), "bleibt unberührt").toBe(3);
  });

  it("nennt zum Element, was man selbst dazugeschrieben hat", () => {
    const finde = (id: string) => (id === "e-nebel" ? ({ id, name: "Nebel" } as Regeleintrag) : undefined);
    expect(F.elementwort({ element: "e-nebel", felder: { [F.ELEMENTTEXT]: " Morgen " } }, finde)).toBe("Nebel (Morgen)");
    expect([F.elementwort({ element: "e-nebel" }, finde), F.elementwort({ element: "Rost" }, finde), F.elementwort({}, finde)]).toEqual(["Nebel", "Rost", ""]);
  });

  it("verlangt bei einem Zauber genau die Pflichtangaben", () => {
    expect(F.fehltNoch({ id: "z" }, "zauber", false)).toEqual(["Name", "Aktionsart", "Begrenzung", "Element", "Kosten"]);
    expect(F.fehltNoch({ id: "z", name: "Regen", aktionsarten: ["haupt"], begrenzungen: [{ je: "beliebig" }], kosten: [{ vorrat: "mana", menge: 0 }] }, "zauber", true)).toEqual([]);
    expect(F.fehltNoch({ id: "z", name: "Zäh" }, "buff", false)).toEqual([]);
  });

  it("teilt einen Zauber über die Regeln und löst ihn wieder heraus", () => {
    const f = { id: "z", art: "zauber", name: " Regen ", aktionsarten: ["haupt"], felder: { Dauer: "2" } };
    const e = F.alsRegel(f, () => undefined);
    expect(e).toMatchObject({ liste: "zauber", name: "Regen", felder: { Dauer: "2" } });
    const nur = F.nurVerweis(f, e.id);
    expect(nur).toEqual({ id: "z", art: "zauber", vorlage: e.id });
    const voll = F.vollstaendig(nur, () => e);
    expect(voll).toMatchObject({ name: "Regen", aktionsarten: ["haupt"] });
    expect(F.nurHier(voll)).not.toHaveProperty("vorlage");
    expect(F.alsRegel({ ...voll, name: "Guss" }, () => e).id, "geändert wird derselbe").toBe(e.id);
  });
});

describe("Runden und laufende Effekte (0.6.11)", () => {
  const leer = (): Bogen => ({ formatversion: 1, id: "x", name: "Rosa", verbraucht: [{ id: "a@runde", je: "runde", anzahl: 1 }, { id: "b@kampf", je: "kampf", anzahl: 1 }, { id: "c@tag", je: "tag", anzahl: 1 }] });

  it("zählt Runden, gibt „pro Runde“ frei und lässt Effekte ablaufen", () => {
    let b = F.merkeEffekt(F.naechsteRunde(leer()), "Rankenwall", 2, "e1");
    expect(F.rundeVon(leer())).toBe(0);
    expect(F.rundeVon(b)).toBe(1);
    expect(b.verbraucht!.map((v) => v.id), "die erste Runde gibt schon frei").toEqual(["b@kampf", "c@tag"]);
    b = F.naechsteRunde(b);
    expect([F.rundeVon(b), F.laufende(b)]).toEqual([2, [{ id: "effekt:e1", name: "Rankenwall", rest: 1 }]]);
    b = F.naechsteRunde(F.naechsteRunde(b));
    expect(F.laufende(b)[0].rest, "abgelaufen bleibt er stehen, bis man ihn wegnimmt").toBe(0);
    b = F.vorigeRunde(b);
    expect([F.rundeVon(b), F.laufende(b)[0].rest]).toEqual([3, 1]);
    expect(F.rundeVon(F.vorigeRunde(F.naechsteRunde(leer()))), "unter Runde 1 geht es nicht").toBe(1);
    expect(F.laufende(F.nimmEffekt(b, "effekt:e1"))).toEqual([]);
    const danach = F.beendeKampf(b);
    expect([F.rundeVon(danach), F.laufende(danach), danach.verbraucht!.map((v) => v.id)]).toEqual([0, [], ["c@tag"]]);
  });

  it("schlägt eine Dauer nur vor, wenn der Text genau eine nennt", () => {
    expect(F.rundenAus({ text: "Für 3 Runden kein Schaden" })).toBe(3);
    expect(F.rundenAus({ text: "Wand für 1R, 5ft" })).toBe(1);
    expect(F.rundenAus({ text: "hält lange", felder: { Dauer: "2 Runden" } })).toBe(2);
    expect(F.rundenAus({ text: "2R betäubt, danach 1 Runde langsam" })).toBeNull();
    expect(F.rundenAus({ text: "Macht 1W6 Schaden" })).toBeNull();
    expect(F.rundenAus({ text: "3 Rosen" })).toBeNull();
  });

  it("rät den Vorrat für freie Kosten aus dem Text", () => {
    const staende = [{ id: "leben", name: "Leben", hoechstens: 20 }, { id: "mana", name: "Wasser", hoechstens: 9 }];
    expect(F.freierVorrat({ text: "Heilt.\nKosten: X Leben" }, staende)).toBe("leben");
    expect(F.freierVorrat({ text: "Kosten: X" }, staende)).toBe("mana");
    expect(F.freierVorrat({ text: "Kosten: X" }, [{ id: "mana", name: "Wasser", hoechstens: 0 }, staende[0]])).toBe("leben");
  });
});
