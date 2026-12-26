import { describe, expect, it } from "vitest";
import type { Regeleintrag } from "./kern";
import { entruempelt, formelsatz, kurzzeile, liesZahl, mitEntwurf, namensnaehe, neueKennung, passt, sucheRegeln, wirkungssatz, zahl } from "./regelwerk";

// Alles erfunden.
const regeln: Regeleintrag[] = [
  { id: "wuchs", liste: "grundwert", name: "Wuchs" },
  { id: "duft", liste: "grundwert", name: "Duft" },
  { id: "p-graben", liste: "probe", name: "Graben", gruppe: "erde" },
  { id: "erde", liste: "probengruppe", name: "Erdarbeit" },
];
const finde = (id: string) => regeln.find((e) => e.id === id);

describe("Regeln als Text (0.6.1)", () => {
  it("liest und schreibt Zahlen genau", () => {
    for (const [text, bruch, wieder] of [["0,8", "4/5", "0,8"], ["6.5", "13/2", "6,5"], ["-3", -3, "−3"], ["1/3", "1/3", "1/3"], ["4/2", 2, "2"], ["0,25", "1/4", "0,25"]] as const) {
      expect(liesZahl(text)).toBe(bruch);
      expect(zahl(bruch)).toBe(wieder);
      expect(liesZahl(zahl(bruch)), "hin und zurück").toBe(bruch);
    }
    for (const falsch of ["", "zwei", "1,2,3", "1/0", "1e5"]) expect(liesZahl(falsch)).toBeNull();
    expect(zahl(undefined)).toBe("0");
  });

  it("macht aus Wirkungen und Formeln Sätze", () => {
    const satz = (w: Parameters<typeof wirkungssatz>[0]) => wirkungssatz(w, finde);
    expect(satz({ art: "plus", ziel: "wuchs", wert: 2, ab_level: 5 })).toBe("Ab Level 5: Wuchs +2");
    expect(satz({ art: "plus", ziel: "wuchs", wert: "-1/2", je: "level" })).toBe("Wuchs −0,5 × Level");
    expect(satz({ art: "statt", ziel: "gruppe:erde", statt: "wuchs", je: "duft" })).toBe("alle aus „Erdarbeit“: Duft statt Wuchs");
    expect(satz({ art: "vorteil", ziel: "p-graben", ab_level: 2, ab_level_neben: 4 })).toBe("Ab Level 2, als Nebenklasse ab Level 4: Vorteil auf Graben");
    expect(satz({ art: "hat", ziel: "merkmal:Nachtduft" })).toBe("Nachtduft");
    expect(satz({ art: "plus", ziel: "weg", wert: 1 })).toContain("fehlt");
    expect(formelsatz([{ von: "wuchs", faktor: "4/5" }, { von: "duft", faktor: "-1/5" }, { faktor: 3 }, { von: "probe:p-graben", faktor: 1 }], finde)).toBe("0,8 × Wuchs − 0,2 × Duft + 3 + Punkte in Graben");
  });

  it("legt den Entwurf über die Regeln und sucht in allem", () => {
    const neu = { id: "neu", liste: "grundwert", name: "Tau", text: "Fällt am Morgen" };
    const mit = mitEntwurf(regeln, { eintraege: [{ ...regeln[0], name: "Wuchskraft" }, neu], entfernt: ["duft"], notiz: "" });
    expect(mit.map((e) => e.name)).toEqual(["Wuchskraft", "Graben", "Erdarbeit", "Tau"]);
    expect(passt(neu, "morgen TAU")).toBe(true);
    expect(passt(neu, "morgen abend")).toBe(false);
  });

  it("findet Kombinationen über ihre Klassen und nur die (0.6.6)", () => {
    const e = (id: string, liste: string, name: string, mehr = {}) => ({ id, liste, name, ...mehr }) as Regeleintrag;
    const alle = [e("g", "klasse", "Gärtner"), e("i", "klasse", "Imker"), e("a", "kombination", "Blütenwächter", { bezug: ["g", "i"] }), e("b", "kombination", "Honigdieb", { bezug: ["i"], text: "Meidet jeden Gärtner" })];
    const finde = (id: string) => alle.find((x) => x.id === id);
    expect(sucheRegeln(alle, "gärtner", finde).map((x) => x.id)).toEqual(["g", "a"]);
    expect(sucheRegeln(alle, "meidet", finde).map((x) => x.id)).toEqual(["b"]);
    expect(sucheRegeln(alle, "imker gärt", finde).map((x) => x.id)).toEqual(["a"]);
    expect(kurzzeile(alle[2], finde)).toBe("Gärtner + Imker");
  });

  it("erkennt Einzahl, Mehrzahl, Klammern und Namensteile (0.6.6)", () => {
    expect(namensnaehe("Kürbis", " kürbis")).toBe("genau");
    for (const [name, titel] of [["Rabe", "Raben"], ["Fee", "Feen"], ["Gnom", "Gnome"], ["Wicht", "Wichte"], ["Igel", "Igels"], ["Faun (Rot)", "Faun"], ["Faune", "Faun"]]) expect(namensnaehe(name, titel), name).toBe("aehnlich");
    expect(namensnaehe("Moorwicht", "Wichte")).toBe("teil");
    for (const [name, titel] of [["Rabe", "Rabenkrieg"], ["Fee", "Fest"], ["Igel", "Gel"], ["Elf", "Elfham"]]) expect(namensnaehe(name, titel), name).toBeNull();
  });

  it("lässt leere Angaben weg und vergibt gültige Kennungen", () => {
    expect(entruempelt({ id: "a", liste: "volk", name: "", text: "", offen: [], felder: {}, nicht_waehlbar: false, deckel: null })).toEqual({ id: "a", liste: "volk", name: "" });
    expect(neueKennung("volk", () => false)).toMatch(/^volk-[0-9a-z]+$/);
  });
});
