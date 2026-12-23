import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("./kern", async (original) => ({
  ...(await original<typeof import("./kern")>()),
  ladeLeseEcke: vi.fn(),
  ladeGrosseLeseEcke: vi.fn(),
  speichereLeseEcke: vi.fn(),
}));

import { ladeGrosseLeseEcke, ladeLeseEcke, speichereLeseEcke, type LeseEcke, type Leseansicht } from "./kern";
import { aendereLeseecke, ladeAlleLeseecken, ladeLeseecke, leseecken, mitNotiz, nimmZurueck, setzeLeseecke } from "./leseecke.svelte";

const notiz = (id: string, text: string) => ({ id, artikel: "anna00001", text, geaendert: "2026-12-18T10:00:00Z" });

describe("Lese-Ecke", () => {
  let gespeichert: LeseEcke;
  beforeEach(() => {
    gespeichert = { notiz: [] };
    for (const k of Object.keys(leseecken)) delete leseecken[k];
    vi.mocked(ladeLeseEcke).mockImplementation(async () => ({ ...structuredClone(gespeichert), artikel: {} }) as Leseansicht);
    // Der Kern antwortet mit Verzögerung; neue Notizen bekommen eine ID.
    vi.mocked(speichereLeseEcke).mockImplementation(async (_id, e) => {
      await new Promise((r) => setTimeout(r, 20));
      gespeichert = { ...e, notiz: (e.notiz ?? []).map((n, i) => ({ ...n, id: n.id || `n${i}-${n.text}` })) };
      return { ...structuredClone(gespeichert), artikel: {} } as Leseansicht;
    });
  });

  it("zwei schnelle Notizen überschreiben sich nicht (B-21)", async () => {
    const neu = (text: string) => (e: LeseEcke) => ({ ...e, notiz: [...(e.notiz ?? []), notiz("", text)] });
    await Promise.all([aendereLeseecke("welt", neu("erste")), aendereLeseecke("welt", neu("zweite"))]);
    expect(gespeichert.notiz?.map((n) => n.text)).toEqual(["erste", "zweite"]);
  });

  it("Rückgängig nimmt nur die eine Änderung zurück (B-22)", async () => {
    const vorher = await aendereLeseecke("welt", (e) => ({ ...e, favoriten: ["anna00001"] }));
    await aendereLeseecke("welt", (e) => ({ ...e, notiz: [notiz("x1", "später")] }));
    await setzeLeseecke("welt", vorher);
    expect(gespeichert.favoriten).toEqual([]);
    expect(gespeichert.notiz?.map((n) => n.text), "die spätere Notiz bleibt").toEqual(["später"]);
  });

  describe("eine ältere Antwort, die nach dem Speichern eintrifft", () => {
    const neu = (text: string) => (e: LeseEcke) => mitNotiz(e, notiz("", text));
    const texte = () => gespeichert.notiz?.map((n) => n.text);

    it("ersetzt den neuen Stand nicht", async () => {
      await ladeLeseecke("welt");
      let antworte!: (e: Leseansicht) => void;
      vi.mocked(ladeLeseEcke).mockImplementationOnce(() => new Promise((r) => (antworte = r)));
      const laden = ladeLeseecke("welt");
      await aendereLeseecke("welt", neu("eins"));
      antworte({ notiz: [], artikel: {} });
      expect((await laden).notiz?.map((n) => n.text), "es wird neu gefragt").toEqual(["eins"]);
      await aendereLeseecke("welt", neu("zwei"));
      expect(texte()).toEqual(["eins", "zwei"]);
    });

    it("auch nicht aus der großen Lese-Ecke", async () => {
      await ladeLeseecke("welt");
      let antworte!: (e: never) => void;
      vi.mocked(ladeGrosseLeseEcke).mockImplementationOnce(() => new Promise((r) => (antworte = r)));
      const laden = ladeAlleLeseecken();
      await aendereLeseecke("welt", neu("eins"));
      antworte([{ id: "welt", name: "Welt", ecke: { notiz: [], artikel: {} } }] as never);
      await laden;
      await aendereLeseecke("welt", neu("zwei"));
      expect(texte()).toEqual(["eins", "zwei"]);
    });
  });

  it("legt eine geänderte Notiz neu an, wenn sie inzwischen gelöscht ist", () => {
    expect(mitNotiz({ notiz: [notiz("b", "B")] }, notiz("a", "A neu")).notiz?.map((n) => n.text)).toEqual(["B", "A neu"]);
  });

  it("vereint je Eintrag: geänderte Notizen bleiben, unberührte kehren zurück", () => {
    const von = { notiz: [notiz("a", "A"), notiz("b", "B")] };
    const nach = { notiz: [notiz("a", "A alt"), notiz("b", "B alt")] };
    const jetzt = { notiz: [notiz("a", "A"), notiz("b", "B neu"), notiz("c", "C")] };
    expect(nimmZurueck(jetzt, von, nach).notiz?.map((n) => n.text)).toEqual(["A alt", "B neu", "C"]);
  });
});
