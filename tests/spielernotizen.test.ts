import { beforeEach, describe, expect, it } from "vitest";
import { neueNotizen, notizsatz } from "../src/lib/spielernotizen";
import type { Spielercloud } from "../src/lib/kern";

const cloud = (feed: { zeit: number; art: string }[]): Spielercloud => ({
  aus: false,
  verschluesselt: true,
  geaendert: null,
  groesse: 0,
  feed: feed.map((f) => ({ ...f, anzahl: 1 })),
  notizen: [],
});

describe("Hinweis auf neue Spielernotizen (0.4.1)", () => {
  beforeEach(() => localStorage.clear());

  it("meldet beim ersten Blick nichts, danach nur Neues", () => {
    expect(neueNotizen({ bena: cloud([{ zeit: 100, art: "notiz" }]) })).toEqual([]);
    expect(neueNotizen({ bena: cloud([{ zeit: 100, art: "notiz" }]) })).toEqual([]);
    const neu = neueNotizen({
      bena: cloud([{ zeit: 100, art: "notiz" }, { zeit: 200, art: "notiz_geaendert" }]),
      carl: cloud([{ zeit: 300, art: "anmeldung" }]),
    });
    expect(neu).toEqual(["bena"]);
    expect(neueNotizen({ bena: cloud([{ zeit: 200, art: "notiz" }]) })).toEqual([]);
  });

  it("nennt einen oder mehrere Namen", () => {
    expect(notizsatz(["Bena"])).toMatch(/^Bena hat dir eine Notiz geschrieben/);
    expect(notizsatz(["Bena", "Carl", "Dora"])).toMatch(/^Bena, Carl und Dora haben/);
  });
});
