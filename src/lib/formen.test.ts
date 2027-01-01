import { describe, expect, it } from "vitest";
import { regelziele, wirkungAus, zeileAus } from "./besonderheit";
import { entscheideFormel, gibVonHand, setzeAusruestung } from "./bogen";
import { erfasse, wendeAn } from "./bogenplaetze";
import { beendeKampf, schlafe, verwandle, verwandlungen } from "./faehigkeit";
import { formangebote, nimmForm } from "./formen";
import type { Bogen, Regeleintrag } from "./kern";

const leer: Bogen = { formatversion: 1, id: "x", name: "R", wahl: [{ id: "v", art: "volk", vorlage: "volk-a" }] };
const eintrag = { id: "f", liste: "faehigkeit", name: "Nebelform", bezug: ["volk-a"], formen: [{ ab_level: 5, titel: "Nebelform", form: { id: "n", titel: "Nebel", leben_dazu: 20, deckel_plus: 1, kosten_mal: "1/2", nach_schlaf_voll: ["dunst"], begrenzungen: [{ je: "tag", anzahl: 1 }], wirkung: [{ id: "w", ziel: "at", art: "plus", wert: 2 }], faehigkeiten: [{ id: "h", name: "Hauch" }] } }] } as unknown as Regeleintrag;

describe("Formen (0.6.22)", () => {
  it("bietet eine fertige Form ab ihrem Level und nur einmal an", () => {
    expect(formangebote(leer, [eintrag], 4)).toEqual([]);
    expect(formangebote({ ...leer, wahl: [] }, [eintrag], 9)).toEqual([]);
    const [a] = formangebote(leer, [eintrag], 5);
    expect(a.da).toBe(false);
    const b = nimmForm(leer, a);
    expect(formangebote(b, [eintrag], 5)[0].da).toBe(true);
    const f = b.seiten![0].stufen![0];
    expect(f).toMatchObject({ geschafft: false, vorlage: "f", wirkung: [{ zeitweilig: true, obendrauf: true }], faehigkeiten: [{ art: "eigen", name: "Hauch" }] });
    expect([f.id, f.wirkung![0].id, f.faehigkeiten![0].id].some((x) => ["n", "w", "h"].includes(x))).toBe(false);
  });
  it("gibt beim Verwandeln Leben und nimmt es wieder, ohne umzubringen", () => {
    const b = nimmForm(leer, formangebote(leer, [eintrag], 5)[0]);
    const s = b.seiten![0];
    const an = verwandle(b, s.id, s.stufen![0].id, 30);
    const leben = (x: Bogen) => x.vorraete?.find((v) => v.id === "leben")?.aktuell;
    expect([leben(an), an.seiten![0].stufen![0].geschafft, verwandlungen(an, s.stufen![0])[0].benutzt]).toEqual([50, true, 1]);
    expect(leben(verwandle(an, s.id, s.stufen![0].id, 45))).toBe(25);
    expect(leben(verwandle(an, s.id, s.stufen![0].id, 12))).toBe(1);
    expect(verwandlungen(schlafe(an, []), s.stufen![0])[0].benutzt, "am nächsten Tag wieder frei").toBe(0);
  });
  it("„Kampf beenden“ verwandelt zurück, genau wie von Hand (0.6.25)", () => {
    const b = nimmForm(leer, formangebote(leer, [eintrag], 5)[0]);
    const s = b.seiten![0];
    const an = { ...verwandle(b, s.id, s.stufen![0].id, 30), verbraucht: [{ id: "x@kampf", faehigkeit: "x", je: "kampf", anzahl: 1 }] } as Bogen;
    for (const leben of [45, 12, 0]) {
      const vonHand = beendeKampf(verwandle(an, s.id, s.stufen![0].id, leben), undefined);
      expect(beendeKampf(an, leben)).toEqual(vonHand);
      expect(vonHand.seiten!.flatMap((x) => x.stufen ?? []).some((x) => x.geschafft)).toBe(false);
    }
    expect(beendeKampf(an, 45).vorraete!.find((v) => v.id === "leben")!.aktuell).toBe(25);
    // Andere Kacheln mit Stufen bleiben, auch ein geschaffter Pfad.
    const pfad = { id: "p", art: "pfad", titel: "Weg", stufen: [{ id: "s1", titel: "Eins", geschafft: true }] } as never;
    expect(beendeKampf({ ...b, seiten: [...b.seiten!, pfad] }, 30).seiten![1].stufen![0].geschafft).toBe(true);
    // Ohne Form ändert sich am Leben nichts.
    expect(beendeKampf(b, 30).vorraete!.some((v) => v.id === "leben")).toBe(false);
  });
  it("füllt den Vorrat einer Form im Schlaf ganz", () => {
    const n = schlafe(leer, [{ id: "dunst", aktuell: 0, hoechstens: 0, schlaf: 0, voll: 200 }, { id: "mana", aktuell: 10, hoechstens: 300, schlaf: 194 }]);
    expect(n.vorraete).toEqual([{ id: "dunst", aktuell: 200 }, { id: "mana", aktuell: 204 }]);
  });
  it("reist mit allem, was sie kann, in einem Speicherplatz mit", () => {
    const b = nimmForm(leer, formangebote(leer, [eintrag], 5)[0]);
    const { bogen } = wendeAn({ ...leer, id: "y" }, erfasse(b));
    expect(bogen.seiten![0].stufen![0]).toMatchObject({ leben_dazu: 20, deckel_plus: 1, kosten_mal: "1/2", nach_schlaf_voll: ["dunst"], begrenzungen: [{ je: "tag", anzahl: 1 }], vorlage: "f" });
  });
});

describe("Zahlen aus einem alten Bogen (0.6.22)", () => {
  const alt = { ...leer, uebernommen: [{ id: "u", ziel: "at", zahl: 13 }, { id: "p", ziel: "pa", zahl: 14 }] } as Bogen;
  const schild = { id: "sch", liste: "schild", name: "Brett", wirkungen: [{ ziel: "pa", art: "formel" }, { ziel: "ruestung", art: "plus", wert: 5 }] } as unknown as Regeleintrag;
  it("rechnet zu einem neuen Gegenstand dazu, was die Regeln sagen", () => {
    expect(regelziele(alt, schild)).toEqual(["pa"]);
    expect(gibVonHand(alt, schild, "").gegenstaende![0].regeln_obendrauf).toEqual(["pa"]);
    expect(setzeAusruestung(alt, "schild", "sch", "Brett", schild).gegenstaende![0].regeln_obendrauf).toEqual(["pa"]);
    expect(gibVonHand(leer, schild, "").gegenstaende![0].regeln_obendrauf).toBeUndefined();
  });
  it("hält fest, ob die alte Zahl oder die Formel gilt", () => {
    expect(entscheideFormel(alt, "formel").uebernommen!.map((u) => u.ziel)).toEqual(["pa"]);
    expect(entscheideFormel(alt, "alt").uebernommen).toMatchObject([{ ziel: "at", zahl: 13, bleibt: true }, { ziel: "pa" }]);
  });
  it("liest und schreibt Vorteil, Nachteil und das Häkchen", () => {
    for (const w of [{ id: "1", ziel: "at", art: "vorteil", wert: 1, obendrauf: true }, { id: "2", ziel: "pa", art: "nachteil", wert: 1 }, { id: "3", ziel: "pa", art: "plus", wert: -2, obendrauf: true }]) {
      const [n] = wirkungAus([zeileAus(w)]);
      expect(n).toMatchObject({ ziel: w.ziel, art: w.art, wert: w.wert });
      expect(!!n.obendrauf).toBe(!!w.obendrauf);
    }
  });
});
