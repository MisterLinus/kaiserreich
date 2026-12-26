import { describe, expect, it } from "vitest";
import { hoechstesLevel, leereWahl, steigeAb, steigeAuf } from "./aufstieg";
import type { Bogen } from "./kern";

const rosa = (): Bogen => ({
  formatversion: 1, id: "x", name: "Rosa",
  wahl: [{ id: "skill-harken", art: "skill", vorlage: "harken" }, { id: "volk-rueben", art: "volk", vorlage: "rueben" }],
  proben: [{ id: "graben", punkte: 3 }], faehigkeiten: [], abweichungen: [], aufstiege: [{ id: "stufe-0", gewaehlt: ["vorteil:graben"] }],
});
const sortiert = (b: Bogen) => ({ ...b, wahl: [...(b.wahl ?? [])].sort((x, y) => x.id.localeCompare(y.id)) });

describe("Aufstieg (0.6.3)", () => {
  it("trägt alles ein und nimmt genau das wieder zurück", () => {
    const vorher = rosa();
    const nachher = steigeAuf(vorher, 1, {
      ...leereWahl(), zuwachs: "leben", gruppe: "draussen", punkte: { graben: 2, jaeten: 1, giessen: 0 }, bonus: "mana", bonuswurf: 3, frei: ["grundwert:wuchs"],
      neu: [{ art: "kampfkunst", vorlage: "schaufeln" }], tausch: [{ art: "skill", weg: "skill-harken", vorlage: "duengen" }], eigene: [{ id: "e1", art: "buff", name: "Grüner Daumen" }, { id: "e2", art: "buff", name: " " }], zahlen: [{ id: "z1", ziel: "wuchs", art: "plus", wert: 1, grund: "Grüner Daumen" }],
    });
    expect(vorher).toEqual(rosa());
    expect(hoechstesLevel(nachher)).toBe(1);
    expect(nachher.proben).toEqual([{ id: "graben", punkte: 5 }, { id: "jaeten", punkte: 1 }]);
    expect(nachher.wahl!.map((w) => w.vorlage)).toEqual(["rueben", "schaufeln", "duengen"]);
    expect(nachher.aufstiege!.at(-1)).toMatchObject({ level: 1, gewaehlt: ["punkte:draussen", "zuwachs:leben", "bonus:mana", "grundwert:wuchs", "skilltausch:duengen"], wuerfe: [{ wofuer: "bonus:mana", ergebnis: 3 }], dazu: ["kampfkunst-schaufeln", "skill-duengen", "e1", "z1"] });
    expect(sortiert(steigeAb(nachher))).toEqual(sortiert(vorher));
  });

  it("lässt stehen, was nach dem Aufstieg geändert wurde", () => {
    const n = steigeAuf(rosa(), 1, { ...leereWahl(), gruppe: "draussen", punkte: { graben: 2 } });
    const spaeter = { ...n, name: "Rosalie", proben: [{ id: "graben", punkte: 6 }] };
    expect(steigeAb(spaeter)).toMatchObject({ name: "Rosalie", proben: [{ id: "graben", punkte: 4 }] });
    expect(steigeAb(rosa()), "unter Level 0 geht es nicht").toEqual(rosa());
  });
});
