import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/svelte";

vi.mock("../../lib/kern", async (original) => ({
  ...(await original<typeof import("../../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeKiauftraege: vi.fn(),
  ladeKiartikelbilder: vi.fn(async () => []),
  ladeKiprofile: vi.fn(async () => ({ profile: [], unlesbar: [] })),
  ladeKistand: vi.fn(async () => null),
  ladeKivorlagen: vi.fn(async () => ({ vorlagen: [], unlesbar: [] })),
  ladeKivorschau: vi.fn(),
}));
vi.mock("../../lib/zustand.svelte", () => ({ holeZustand: () => ({ oeffneSeite: vi.fn(), melde: vi.fn() }) }));

import Auftraege from "./Auftraege.svelte";
import Auftragsdialog from "./Auftragsdialog.svelte";
import { ladeKiauftraege, ladeKivorschau, type Kiakte, type Kiaktenzeile, type Kivorschau } from "../../lib/kern";
import { berichtsereignis } from "../../lib/kifigur";

const geraet = { kennung: "geraet0000001", name: "Windows-PC (20.12.2026)" };
const zeile: Kiaktenzeile = {
  id: "a1", art: "widerspruch", profil: "wiki-lektor", profil_name: "Wiki-Lektor", titel: "Mühle", begonnen: "2026-12-23T10:00:00Z", beendet: null,
  stand: "anderswo", meldung: null, modell: "claude-sonnet-5-6", kosten: null, hoechstens: 1, offen: 0, zurueckgestellt: 0, geraet,
};
const vorschau: Kivorschau = {
  anbieter: "Claude", modell: "claude-sonnet-5-6", profil_name: "Wiki-Lektor", blick: "alles", artikel: [], mit_geheimem: 0, bilder: 0, entscheidungen: 0,
  zurueckgehalten: [], unlesbar: 0, beschaedigt: 0, doppelt: 0, ausgelassen: [], hoechstens: 1, abdruck: "x", hindernis: null, laeuft_anderswo: [],
};

beforeEach(() => vi.clearAllMocks());

describe("Aufträge auf einem anderen PC", () => {
  it("heißen nicht unterbrochen", async () => {
    vi.mocked(ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [zeile, { ...zeile, id: "a2", titel: "Turm", stand: "unterbrochen" }, { ...zeile, id: "a3", titel: "Alt", stand: "unterbrochen", geraet: null }], unlesbar: [], bytes: 1 });
    render(Auftraege, { bereich: "b1" });
    const [dort, hier, alt] = await screen.findAllByRole("listitem");
    expect(dort.textContent).toContain("Läuft auf einem anderen PC: Windows-PC (20.12.2026)");
    expect(dort.textContent).not.toContain("Unterbrochen");
    expect(hier.textContent).toContain("Unterbrochen: Die App ging zu");
    expect(alt.textContent).toContain("Unterbrochen, oder er läuft noch auf einem anderen Gerät.");
  });

  it("warnen vor demselben Auftrag, ohne ihn zu verbieten", async () => {
    vi.mocked(ladeKivorschau).mockResolvedValue({ ...vorschau, laeuft_anderswo: [{ geraet: geraet.name, begonnen: zeile.begonnen }] });
    const wunsch = { art: "widerspruch" as const, artikel: "muehle0001", profil: "wiki-lektor" };
    const { unmount } = render(Auftragsdialog, { bereich: "b1", wunsch, onschliessen: () => {} });
    expect((await screen.findByText(/Derselbe Auftrag läuft schon auf einem anderen PC/)).textContent).toContain(geraet.name);
    expect((screen.getByRole("button", { name: "Starten" }) as HTMLButtonElement).disabled).toBe(false);
    unmount();
    vi.mocked(ladeKivorschau).mockResolvedValue(vorschau);
    render(Auftragsdialog, { bereich: "b1", wunsch, onschliessen: () => {} });
    await screen.findByTestId("kivorschau");
    expect(screen.queryByText(/Derselbe Auftrag/)).toBeNull();
  });

  it("bringen die Figur nicht zum Reden", () => {
    const akte = { stand: "begonnen", bericht: null } as unknown as Kiakte;
    expect(berichtsereignis({ akte, unterbrochen: false, anderswo: true }, true)).toBeNull();
    expect(berichtsereignis({ akte, unterbrochen: false, anderswo: false }, true)).toBe("gestartet");
  });
});
