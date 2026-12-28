import { describe, expect, it } from "vitest";
import type { Kampagne } from "./kern";
import { setzeSympathie, setzeZiel, zeilen } from "./kampagne";
import { alsAbsatz, beginne, fraktionsverlauf, gefiltert, groesse, laufende, legeEreignis, loescheSitzung, nachOrdnern, nachStand, neueSitzung, neuesEreignis, setzeEreignis, setzeQuest, sitzungen, sitzungsname, tag } from "./sitzungen";

const k: Kampagne = {
  formatversion: 1, id: "w", name: "Waben", stand: "laeuft", plaetze: [{ id: "p1", bogen: "c1" }, { id: "p2" }],
  sitzungen: [{ id: "s1", nummer: 1, stand: "beendet", kapitel: "k1" }, { id: "s2", nummer: 2, titel: "Der Bach", stand: "laeuft", welt_von: "5. Mai", welt_bis: "6. Mai", kapitel: "k1" }],
  ereignisse: [{ id: "a", am: 1, text: "Alt", sitzung: "s1", wohin: "w/x" }, { id: "b", am: 2, text: "Weg", sitzung: "s1", weg: 9 }, { id: "c", am: 3, text: "Ohne" }],
  fraktionen: [{ id: "f1", name: "Imker", sympathien: [{ id: "f2", wert: 1, grund: "Honig" }], ziele: [{ id: "z", text: "Stock", stand: "offen" }] }, { id: "f2", name: "Bären" }],
};

describe("Sitzungen", () => {
  it("zählt weiter und nimmt die Runde und den Zeitraum mit", () => {
    expect(neueSitzung(k)).toMatchObject({ nummer: 3, welt_von: "6. Mai", kapitel: "k1", stand: "geplant", charaktere: [{ id: "c1" }] });
    expect(sitzungen(k).map((s) => s.id)).toEqual(["s2", "s1"]);
  });
  it("lässt immer nur eine laufen", () => {
    const n = beginne(k, "s1");
    expect(laufende(n)?.id).toBe("s1");
    expect(zeilen(n, "sitzungen").map((s) => s.stand)).toEqual(["laeuft", "beendet"]);
  });
  it("behält beim Löschen die Ereignisse", () => {
    const n = loescheSitzung(k, "s1");
    expect(n.sitzungen).toHaveLength(1);
    expect(n.ereignisse!.map((e) => e.sitzung ?? "")).toEqual(["", "", ""]);
  });
  it("benennt und schreibt Tage deutsch", () => {
    expect(sitzungsname(k.sitzungen![1])).toBe("Sitzung 2: Der Bach");
    expect(tag("2026-12-26")).toBe("26.12.2026");
    expect(tag("bald")).toBe("bald");
  });
});

describe("Ereignisse", () => {
  it("hängen an der laufenden Sitzung und übernehmen das letzte Weltdatum", () => {
    const e = neuesEreignis(k, " Spur ", 10);
    expect(e).toMatchObject({ text: "Spur", sitzung: "s2", welt: "5. Mai", am: 10 });
    const n = legeEreignis(k, { ...e, welt: "7. Mai" });
    expect(neuesEreignis(n, "x", 11).welt).toBe("7. Mai");
    expect(alsAbsatz(e)).toBe("**5. Mai:** Spur");
  });
  it("lassen sich nach Sitzung, Kapitel und Verbleib filtern", () => {
    const ids = (f: Parameters<typeof gefiltert>[1]) => gefiltert(k, f).map((e) => e.id);
    expect(ids({ sitzung: "", kapitel: "", art: "offen" })).toEqual(["c"]);
    expect(ids({ sitzung: "", kapitel: "k1", art: "wiki" })).toEqual(["a"]);
    expect(ids({ sitzung: "s1", kapitel: "", art: "geloescht" })).toEqual(["b"]);
    expect(ids({ sitzung: "-", kapitel: "", art: "offen" })).toEqual(["c"]);
    expect(gefiltert(setzeEreignis(k, "b", { weg: 0 }), { sitzung: "", kapitel: "", art: "offen" }).map((e) => e.id)).toEqual(["c", "b"]);
  });
});

it("ordnet Quests nach Stand und ändert nur eine", () => {
  expect(nachStand([{ stand: "erledigt" }, {}, { stand: "laeuft" }]).map((q) => q.stand)).toEqual(["laeuft", undefined, "erledigt"]);
  const q = setzeQuest({ ...k, quests: [{ id: "1", titel: "A" }, { id: "2", titel: "B" }] }, "2", (x) => ({ ...x, titel: "C" }));
  expect(q.quests!.map((x) => x.titel)).toEqual(["A", "C"]);
});

it("zeigt den Verlauf einer Fraktion nach Sitzungen", () => {
  let f = k.fraktionen![0];
  f = setzeSympathie(f, "f2", { wert: 2 }, 5, "s1");
  f = setzeZiel(f, "z", { stand: "erreicht" }, 6, "s2");
  const v = fraktionsverlauf({ ...k, fraktionen: [f, k.fraktionen![1]] }, "f1");
  expect(v.map((g) => g.titel)).toEqual(["Sitzung 2: Der Bach", "Sitzung 1"]);
  expect(v[1].zeilen[0].text).toMatch(/Bären: \+1 auf \+2/);
  expect(v[0].zeilen[0].text).toContain("Stock");
});

it("ordnet Dateien und nennt ihre Größe", () => {
  expect(nachOrdnern([{ ordner: "Karten" }, {}, { ordner: "Briefe" }]).map((o) => o.ordner)).toEqual(["", "Briefe", "Karten"]);
  expect(groesse(1_840_000)).toBe("1,8 MB");
  expect(groesse(10)).toBe("1 KB");
});
