import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Kampagnensicht } from "./kern";

const quest = (id: string, mehr = {}) => ({ id, titel: `Quest ${id}`, art: "", text: "", auftrag: "", artikel: "", belohnung: "", stand: "offen", schritte: [], ...mehr });
const sicht = (mehr = {}) => ({ id: "k", quests: [quest("a")], ablage: [{ id: "d", name: "Brief", datei: "x.pdf" }], sitzungen: [], ...mehr }) as unknown as Kampagnensicht;
/** Wie nach einem Neustart: nur, was gespeichert ist, zählt noch. */
const frisch = async (schauer = "mia") => {
  vi.resetModules();
  const { neues } = await import("./neues.svelte");
  neues.schauer = schauer;
  return neues;
};

describe("Neu in deiner Kampagne (0.6.23)", () => {
  beforeEach(() => localStorage.clear());
  it("hält beim ersten Mal alles für gesehen und nennt danach nur Neues", async () => {
    let n = await frisch();
    n.grundlage([sicht()]);
    expect(n.in(sicht())).toEqual([]);
    const spaeter = sicht({ quests: [quest("a"), quest("b")], sitzungen: [{ id: "s", nummer: 1, titel: "Am Bach" }] });
    n.grundlage([spaeter]);
    expect(n.in(spaeter).map((x) => [x.schluessel, x.was])).toEqual([["quests:b", "Neue Quest"], ["sitzungen:s", "Neue Zusammenfassung"]]);
    n.gesehen("k", n.in(spaeter).slice(0, 1));
    n = await frisch();
    expect(n.in(spaeter).map((x) => x.schluessel)).toEqual(["sitzungen:s"]);
  });
  it("zählt eine erledigte Quest, aber keinen Tippfehler", async () => {
    const n = await frisch();
    n.grundlage([sicht()]);
    expect(n.in(sicht({ quests: [quest("a", { titel: "Anders", text: "Neu geschrieben" })] }))).toEqual([]);
    expect(n.in(sicht({ quests: [quest("a", { stand: "erledigt" })] }))[0].was).toBe("Quest, Erledigt");
    expect(n.in(sicht({ quests: [quest("a", { schritte: [{ id: "s", text: "x", fertig: false }] })] }))).toHaveLength(1);
  });
  it("trennt die Konten eines PCs", async () => {
    const n = await frisch();
    n.grundlage([sicht({ quests: [] })]);
    n.schauer = "tom";
    n.grundlage([sicht()]);
    expect(n.in(sicht())).toEqual([]);
    n.schauer = "mia";
    expect(n.in(sicht())).toHaveLength(1);
  });
});
