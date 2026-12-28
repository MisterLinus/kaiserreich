// Ereignisse in Entwürfen (0.6.13). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
const { kampagnen, speichere } = vi.hoisted(() => ({ kampagnen: vi.fn(), speichere: vi.fn((_, neu) => Promise.resolve(neu)) }));
vi.mock("./kern", async (o) => ({ ...(await o<typeof import("./kern")>()), ladeKampagnen: kampagnen, speichereKampagne: speichere }));
import { gemerkt, hakeGemerkteAb, merkeEreignis, stehtDrin, woerterVon } from "./ereignismerker";

const TEXT = "Tinka fand am Bach eine Spur, die zum Hochbeet führt.";
beforeEach(() => {
  localStorage.clear();
  speichere.mockClear();
  kampagnen.mockResolvedValue({ kampagnen: [{ id: "k1", name: "Honigfest", ereignisse: [{ id: "e1", text: TEXT }, { id: "e2", text: "Anders" }] }] });
});

describe("Ereignisse in einem Entwurf", () => {
  it("werden beim späten „Fertig“ abgehakt, auch wenn der Text umformuliert ist", async () => {
    merkeEreignis("welt", "artikel", "k1", "e1", TEXT);
    expect(await hakeGemerkteAb("welt", "artikel", "Vorher. Am Bach fand Tinka eine Spur. Sie führt zum Hochbeet.")).toBe(1);
    expect(speichere.mock.lastCall![1].ereignisse[0].wohin).toBe("welt/artikel");
    expect(speichere.mock.lastCall![1].ereignisse[1].wohin).toBeUndefined();
    expect(gemerkt("welt", "artikel")).toEqual([]);
  });
  it("bleiben offen, wenn der Text wieder herauskam", async () => {
    merkeEreignis("welt", "artikel", "k1", "e1", TEXT);
    expect(await hakeGemerkteAb("welt", "artikel", "Hier wächst nur Kohl.")).toBe(0);
    expect(speichere).not.toHaveBeenCalled();
    expect(gemerkt("welt", "artikel")).toEqual([]);
  });
  it("bleiben gemerkt, wenn sich die Kampagne nicht speichern lässt", async () => {
    speichere.mockRejectedValueOnce("Platte voll");
    merkeEreignis("welt", "artikel", "k1", "e1", TEXT);
    expect(await hakeGemerkteAb("welt", "artikel", TEXT)).toBe(0);
    expect(gemerkt("welt", "artikel")).toHaveLength(1);
  });
  it("hinterlassen beim Fenster keinen lesbaren Text", () => {
    merkeEreignis("welt", "artikel", "k1", "e1", TEXT);
    expect(JSON.stringify({ ...localStorage }).toLowerCase()).not.toMatch(/tinka|bach|hochbeet/);
    expect(stehtDrin({ kampagne: "k", ereignis: "e", woerter: woerterVon("") }, "egal")).toBe(false);
  });
});
