import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const flaeche = vi.hoisted(() => ({ zeige: vi.fn(), oeffne: vi.fn() }));
const rolle = vi.hoisted(() => ({ verwalten: false }));
vi.mock("../lib/kern", async (echt) => ({ ...(await echt<typeof import("../lib/kern")>()), ladeKalenderblatt: vi.fn() }));
vi.mock("../lib/zustand.svelte", async (echt) => ({
  ...(await echt<typeof import("../lib/zustand.svelte")>()),
  holeZustand: () => ({ bereiche: [], flaeche, get darfVerwalten() { return rolle.verwalten; } }),
}));

import { ladeKalenderblatt, type Kalenderblatt } from "../lib/kern";
import Monatsblatt from "./Monatsblatt.svelte";

const blatt = (woche: number, tage: number, heute: number | null): Kalenderblatt =>
  ({
    kennung: "kal000001", name: "Probe", wochentage: Array.from({ length: woche }, (_, i) => `T${i + 1}`), monde: [],
    jahr_heute: heute === null ? null : 5, heute, erstes_jahr: 1,
    jahre: [{ jahr: 5, text: "5 n.X.", jahresname: null, rhythmen: [], termine: [], monate: [
      { nummer: 1, name: "Langmond", farbe: null, tage, ab_tag: 1, start: 1000, wochentag: 2, jahreszeiten: [], vollmonde: [], feste: [{ tag: 3, name: "Lichterfest" }], termine: [{ tag: 4, kennung: "a", titel: "Schlacht", art: "Beginn", nur_spielleitung: false }] },
    ] }],
  }) as unknown as Kalenderblatt;

beforeEach(() => (vi.clearAllMocks(), (rolle.verwalten = false)));
afterEach(cleanup);

describe("Monatsblatt am Kalenderartikel (0.5.1)", () => {
  it("zeigt Weltdatum, Feste und Ereignisse und öffnet die große Ansicht", async () => {
    vi.mocked(ladeKalenderblatt).mockResolvedValue(blatt(7, 30, 1011));
    render(Monatsblatt, { bereich: "w", kennung: "kal000001" });
    expect(await screen.findByText("12. Langmond 5 n.X.")).toBeTruthy();
    expect(screen.getByText("T7")).toBeTruthy();
    expect(screen.getByTitle(/^3\. Langmond\s+Lichterfest$/)).toBeTruthy();
    expect(screen.getByTitle(/Beginn: Schlacht/).querySelector(".punkt")).toBeTruthy();
    // Spieler fragen ohne Geheimes.
    expect(vi.mocked(ladeKalenderblatt).mock.calls[0][5]).toBe(false);
    await fireEvent.click(screen.getByRole("button", { name: /im Kalender öffnen/ }));
    expect(flaeche.zeige).toHaveBeenCalledWith("kalenderansicht:w:kal000001");
  });

  it("fasst Wochen mit 14 Tagen und Monate mit 121 Tagen", async () => {
    vi.mocked(ladeKalenderblatt).mockResolvedValue(blatt(14, 121, 1120));
    const { container } = render(Monatsblatt, { bereich: "w", kennung: "kal000001" });
    expect(await screen.findByText("121. Langmond 5 n.X.")).toBeTruthy();
    expect(container.querySelectorAll(".tag").length).toBe(121);
    expect([...container.querySelectorAll(".zahl")].map((e) => e.textContent)).toEqual(["121"]);
  });

  it("steht ohne Weltdatum nicht da", async () => {
    vi.mocked(ladeKalenderblatt).mockResolvedValue(blatt(7, 30, null));
    const { container } = render(Monatsblatt, { bereich: "w", kennung: "kal000001" });
    await waitFor(() => expect(ladeKalenderblatt).toHaveBeenCalled());
    await new Promise((r) => setTimeout(r, 10));
    expect(container.querySelector("section")).toBeNull();
  });
});
