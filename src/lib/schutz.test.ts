import { describe, expect, it } from "vitest";
import { ausgeschaltete, schalteEin, verwirf } from "./aufnull";
import { besonderheiten, nimmBesonderheit, schalteBesonderheit, setzeBesonderheit } from "./besonderheit";
import { grenzensatz, grenzeVoll, schalteWahl, selbstGewaehlt, waehlbareKampfkuenste, waehlbareSkills } from "./bogen";
import { leereWahl, steigeAb, steigeAuf } from "./aufstieg";
import { beendeKampf, fuelleUm, umfuellbar } from "./faehigkeit";
import type { Bogen, Rechnung, Regeleintrag } from "./kern";
import { feldzeichen, kennzeichnung, rechensaetze } from "./regelwerk";
import { schutzgruppen, waehleSchutz } from "./schutz";

const bogen = (dazu: Partial<Bogen> = {}): Bogen => ({ formatversion: 1, id: "b", name: "Rosa", ...dazu });
const skill = (id: string, gruppe = "Beet"): Regeleintrag => ({ id, liste: "skill", name: id.toUpperCase(), gruppe });

describe("Schutz aus den Regeln (0.6.21)", () => {
  const regel = (art: string, name: string) => ({ art, name, text: "", quellen: ["Wurzelvolk"] });
  it("zeigt Gleiches nur einmal und behält den eigenen Eintrag", () => {
    const hand = [{ id: "1", art: "immunitaet", name: "Giftimmunität", text: "Amulett" }, { id: "2", art: "resistenz", name: "Gift" }, { id: "3", art: "resistenz", name: "Flüche" }];
    const g = schutzgruppen(hand, [regel("immunitaet", "Gift"), regel("resistenz", "Fluch")]);
    expect(g.map((x) => [x.wert, x.zeilen.map((z) => [z.name, z.quellen.length, z.hand?.id])])).toEqual([
      ["resistenz", [["Fluch", 1, "3"], ["Gift", 0, "2"]]],
      ["immunitaet", [["Gift", 1, "1"]]],
    ]);
  });
  it("hält Verschiedenes auseinander", () => {
    const hand = ["Staubschaden", "Feuer", "Eis", "Wind"].map((name, i) => ({ id: String(i), art: "resistenz", name }));
    const [g] = schutzgruppen(hand, [regel("resistenz", "Eis"), regel("resistenz", "Kälte")]);
    expect(g.zeilen.map((z) => z.name)).toEqual(["Eis", "Kälte", "Staubschaden", "Feuer", "Wind"]);
  });
});

describe("Kennzeichnung und Sätze (0.6.21)", () => {
  const e: Regeleintrag = { id: "s", liste: "skill", name: "S", bedingt: [{ bei: "schild", wirkungen: [{ ziel: "wuchs", art: "plus", wert: 2 }] }, { bei: "immer", wirkungen: [{ ziel: "wurf:saft", art: "plus", wert: 2, je: "w4", ab_level: 1 }] }], schutz: [{ art: "resistenz", name: "Frost", ab_level: 5 }] };
  const finde = (id: string) => (({ wuchs: { id, liste: "wert", name: "Wuchs" }, saft: { id, liste: "vorrat", name: "Saft" } }) as Record<string, Regeleintrag>)[id];
  it("nennt Bedingtes, Würfe und Schutz", () => {
    expect(rechensaetze(e, finde)).toEqual(["Mit angelegtem Schild: Wuchs +2", "Ab Level 1: Saft bei jedem Aufstieg +2W4", "Ab Level 5: Resistenz gegen Frost"]);
    expect(kennzeichnung(e)).toBe("rechnet die App");
  });
  it("steht bei Völkern je Angabe", () => {
    const v: Regeleintrag = { id: "v", liste: "volk", name: "V", felder: { "Zu Beginn": "Nachtsicht" }, kennzeichen: { "Zu Beginn": "gilt am Tisch" } };
    expect([feldzeichen(v, "Zu Beginn"), feldzeichen(v, "Größe")]).toEqual(["gilt am Tisch", undefined]);
  });
});

describe("Umfüllen (0.6.21)", () => {
  const stand = (id: string, aktuell: number, hoechstens: number) => ({ id, aktuell, hoechstens });
  it("hält die Summe und beide Grenzen", () => {
    const [mana, ring] = [stand("mana", 12, 30), stand("ring", 5, 10)];
    expect([umfuellbar(mana, ring), umfuellbar(ring, mana)]).toEqual([5, 5]);
    expect(fuelleUm(bogen(), mana, ring, 99).vorraete).toEqual([{ id: "mana", aktuell: 7 }, { id: "ring", aktuell: 10 }]);
    const b = bogen();
    expect(fuelleUm(b, mana, stand("ring", 10, 10), 3)).toBe(b);
    expect(fuelleUm(b, mana, ring, -4)).toBe(b);
  });
  it("„Kampf beenden“ lässt den Ring in Ruhe", () => {
    expect(beendeKampf(bogen({ vorraete: [{ id: "ring", aktuell: 4 }] })).vorraete).toContainEqual({ id: "ring", aktuell: 4 });
  });
});

describe("Grenze je Art (0.6.21)", () => {
  const r = { grenzen: [{ art: "skill", gruppe: "Beet", name: "", hat: 1, hoechstens: 1 }, { art: "skill", gruppe: "Tisch", name: "", hat: 0, hoechstens: 2 }] } as unknown as Rechnung;
  it("nennt den Grund und lässt anderes zu", () => {
    expect(grenzensatz(r, "skill")).toBe("Beet 1 von 1, Tisch 0 von 2");
    expect(grenzeVoll(r, "skill", skill("a"))).toContain("1 von 1");
    expect(grenzeVoll(r, "skill", skill("b", "Tisch"))).toBeNull();
    expect(grenzeVoll(r, "skill", skill("a"), [skill("c")])).toBeNull();
    expect(grenzeVoll(r, "skill", skill("a"), [skill("c", "Tisch")])).not.toBeNull();
  });
  it("fremde Kampfkünste nur, wenn der Kern sie nennt", () => {
    const regeln: Regeleintrag[] = [{ id: "k", liste: "kampfkunst", name: "K", bezug: ["fremd"] }];
    expect([waehlbareKampfkuenste(regeln, bogen()).length, waehlbareKampfkuenste(regeln, bogen(), ["k"]).length]).toEqual([0, 1]);
  });
});

describe("Skills als Besonderheit (0.6.21)", () => {
  const zeile = { ziel: "wuchs", art: "plus" as const, zahl: "2" };
  const b = setzeBesonderheit(bogen({ wahl: [{ id: "skill-s1", art: "skill", vorlage: "s1" }] }), "x", "Vom Mond geküsst", [zeile], "", ["s1", "s2"], 4);
  it("steht wie von Hand gegeben in der Wahl", () => {
    expect(b.wahl!.slice(1)).toEqual(["s1", "s2"].map((s) => ({ id: `besonderheit-x-${s}`, art: "skill", vorlage: s, von_hand: true, besonderheit: "x", seit_level: 4, text: "Vom Mond geküsst" })));
    expect(besonderheiten(b).map((x) => [x.grund, x.ruht, x.teile.length, x.skills.length])).toEqual([["Vom Mond geküsst", false, 1, 2]]);
    expect(selbstGewaehlt(b, "skill")).toEqual(["s1"]);
    expect(schalteWahl(b, "skill", "s1").wahl!.map((w) => w.id)).toEqual(["besonderheit-x-s1", "besonderheit-x-s2"]);
  });
  it("verschwindet beim Ausschalten und kommt genauso wieder", () => {
    const aus = schalteBesonderheit(b, "x", true);
    expect([aus.wahl!.length, aus.ausgeschaltet!.length, besonderheiten(aus)[0].ruht]).toEqual([1, 2, true]);
    // Von Hand ausgeschaltet zählt nicht als „seit Auf Null“.
    expect(ausgeschaltete(aus, null, () => undefined)).toEqual([]);
    const an = schalteBesonderheit(aus, "x", false);
    expect([an.wahl, an.ausgeschaltet]).toEqual([b.wahl, []]);
    const weg = nimmBesonderheit(aus, "x");
    expect([weg.wahl!.length, weg.ausgeschaltet, weg.abweichungen]).toEqual([1, [], []]);
  });
  it("behält beim Ändern Level und Zustand", () => {
    const aus = setzeBesonderheit(schalteBesonderheit(b, "x", true), "x", "Neu", [], "", ["s2", "s3"], 9);
    expect(aus.ausgeschaltet!.map((a) => [a.wahl!.vorlage, a.wahl!.seit_level, a.wahl!.text, a.selbst])).toEqual([["s2", 4, "Neu", true], ["s3", 9, "Neu", true]]);
    expect(besonderheiten(aus)).toHaveLength(1);
  });
  it("kommt nach „Auf Null“ mit einem Klick zurück, auch für Spieler", () => {
    const null_ = bogen({ abweichungen: b.abweichungen!.map((a) => ({ ...a, ruht: true, genullt: true })), wahl: [], ausgeschaltet: b.wahl!.slice(1).map((w) => ({ id: `wahl-${w.id}`, wahl: w })) });
    const alle = ausgeschaltete(null_, null, () => undefined);
    expect(alle).toHaveLength(1);
    expect(alle[0].nurLeitung).toBeUndefined();
    const an = schalteEin(null_, [alle[0].id]);
    expect([an.wahl!.length, an.ausgeschaltet!.length, an.abweichungen![0].ruht]).toEqual([2, 0, false]);
    expect(verwirf(null_, alle[0].id)).toMatchObject({ ausgeschaltet: [], abweichungen: [] });
  });
  it("zählt nicht als zweiter Skill", () => {
    const regeln: Regeleintrag[] = [skill("s1"), skill("s2"), { ...skill("spaet", "Beet"), gruppe: "Spät" }, { id: "fruehestens_skill_spät", liste: "zahl", name: "", formel: [{ faktor: 3 }] }];
    expect(waehlbareSkills(regeln, b, 4).map((e) => e.id)).toEqual(["s1", "s2"]);
  });
});

describe("Wurf beim Aufstieg (0.6.21)", () => {
  it("steht beim Level und geht mit ihm zurück", () => {
    const b = bogen({ aufstiege: [{ id: "stufe-0", level: 0 }] });
    const hoch = steigeAuf(b, 1, { ...leereWahl(), bonus: "saft", bonuswurf: 3, wuerfe: [{ wofuer: "wurf:saft", ergebnis: 6 }] });
    expect(hoch.aufstiege!.at(-1)!.wuerfe).toEqual([{ wofuer: "bonus:saft", ergebnis: 3 }, { wofuer: "wurf:saft", ergebnis: 6 }]);
    expect(steigeAb(hoch).aufstiege).toEqual(b.aufstiege);
  });
});

describe("Schutz zum Aussuchen (0.6.23)", () => {
  const w = { aus: "volk-x/0", art: "resistenz", name: "Wetterfest", auswahl: ["Frost", "Hagel"], gewaehlt: "", quelle: "Kürbisse" };
  it("merkt sich genau eines, lässt sich ändern und zurücknehmen", () => {
    const eins = waehleSchutz(bogen({ schutz: [{ id: "h", art: "resistenz", name: "Frost" }] }), w, "Frost");
    const zwei = waehleSchutz(eins, w, "Hagel");
    expect(zwei.schutz!.map((s) => [s.name, s.aus])).toEqual([["Frost", undefined], ["Hagel", "volk-x/0"]]);
    expect(zwei.schutz![1].id).toBe(eins.schutz![1].id);
    expect(waehleSchutz(zwei, w, "").schutz).toEqual([{ id: "h", art: "resistenz", name: "Frost" }]);
  });
  it("steht mit einem gleichen Eintrag von Hand nur einmal da", () => {
    const b = waehleSchutz(bogen({ schutz: [{ id: "h", art: "resistenz", name: "Elementresistenz Frost" }] }), w, "Frost");
    const [g] = schutzgruppen(b.schutz!, [{ art: "resistenz", name: "Frost", text: "", quellen: ["Kürbisse"] }]);
    expect(g.zeilen).toMatchObject([{ name: "Frost", quellen: ["Kürbisse"], hand: { id: "h" } }]);
  });
});
