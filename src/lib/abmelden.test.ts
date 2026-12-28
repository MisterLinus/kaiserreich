// Was erst nach dem Abmelden, Sperren oder Wechseln der Ansicht ankommt, wird verworfen (0.6.11).
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("./kern", async (original) => ({
  ...(await original<typeof import("./kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeKampagnen: vi.fn(),
  ladeKampagnendatei: vi.fn(),
  ladeBoegen: vi.fn(),
  ladeBogenreise: vi.fn(),
  ladeKonten: vi.fn(),
  ladeRegelwerk: vi.fn(),
}));

import { neueAnmelderunde } from "./anmelderunde";
import { Bogenliste } from "./bogenliste.svelte";
import { kampagnen } from "./kampagnen.svelte";
import * as kern from "./kern";
import { regelbuch } from "./regelbuch.svelte";

/** Eine Antwort, die erst kommt, wenn der Test es sagt. */
function spaeter<T>() {
  let gib!: (w: T) => void, wirf!: (e: unknown) => void;
  const p = new Promise<T>((a, b) => ([gib, wirf] = [a, b]));
  return { p, gib, wirf };
}
const fertig = () => new Promise((r) => setTimeout(r, 0));

beforeEach(() => {
  vi.clearAllMocks();
  kampagnen.vergiss();
  regelbuch.vergiss();
});

describe("Nach dem Abmelden bleibt nichts zurück", () => {
  it("verwirft Kampagnen und ihre Bilder, die zu spät kommen", async () => {
    const liste = spaeter<kern.Kampagnenstand>();
    const bild = spaeter<string>();
    vi.mocked(kern.ladeKampagnen).mockReturnValueOnce(liste.p);
    vi.mocked(kern.ladeKampagnendatei).mockReturnValueOnce(bild.p as never);
    const laeuft = kampagnen.lade();
    kampagnen.hole("k1", "banner.png");
    neueAnmelderunde();
    kampagnen.vergiss();
    liste.gib({ kampagnen: [{ id: "k1", name: "Die erste Runde" }], sichten: [] } as unknown as kern.Kampagnenstand);
    bild.gib("data:image/png;base64,AAAA");
    await laeuft;
    await fertig();
    expect(kampagnen.stand).toBeNull();
    expect(kampagnen.dateien).toEqual({});
    // Der Nächste: Scheitert sein Laden, sieht er die Meldung und nichts von vorher.
    vi.mocked(kern.ladeKampagnen).mockRejectedValueOnce({ meldung: "Der Server antwortet nicht." });
    await kampagnen.lade();
    expect([kampagnen.stand, kampagnen.fehler]).toEqual([null, "Der Server antwortet nicht."]);
  });

  it("verwirft die Charakterliste, die zu spät kommt", async () => {
    const liste = spaeter<kern.Karteikarte[]>();
    vi.mocked(kern.ladeBoegen).mockReturnValueOnce(liste.p);
    const b = new Bogenliste();
    const laeuft = b.lade();
    neueAnmelderunde();
    b.vergiss();
    liste.gib([{ id: "c1", name: "Rosa" }] as unknown as kern.Karteikarte[]);
    await laeuft;
    expect(b.karten).toBeNull();
    const zweite = spaeter<kern.Karteikarte[]>();
    vi.mocked(kern.ladeBoegen).mockReturnValueOnce(zweite.p);
    const wieder = b.lade();
    neueAnmelderunde();
    zweite.wirf({ meldung: "Zu spät." });
    await wieder;
    expect(b.fehler, "auch ein später Fehler gehört nicht mehr hierher").toBeNull();
  });

  it("verwirft das Regelbuch, das zu spät kommt", async () => {
    const stand = spaeter<kern.Regelstand | null>();
    vi.mocked(kern.ladeRegelwerk).mockReturnValueOnce(stand.p as never);
    const laeuft = regelbuch.lade();
    neueAnmelderunde();
    regelbuch.vergiss();
    stand.gib({ listen: [], eintraege: [{ id: "g1", liste: "grundwert", name: "Geduld" }], entwurf: { eintraege: [], entfernt: [], notiz: "" }, fassungen: [] } as unknown as kern.Regelstand);
    await laeuft;
    expect(regelbuch.stand).toBeNull();
    expect(regelbuch.eintraege).toEqual([]);
  });
});
