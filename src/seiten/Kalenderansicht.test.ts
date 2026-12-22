import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeKalenderblatt: vi.fn(),
  ladeWikiuebersicht: vi.fn(async () => ({ kalender: [], kategorien: [] })),
  ladeArtikelansicht: vi.fn(async () => Promise.reject("fehlt")),
  meldeKalender: vi.fn(async () => {}),
}));
const z = { bereiche: [], darfVerwalten: false, melde: vi.fn(), flaeche: { zeige: vi.fn(), oeffne: vi.fn() } };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Kalenderansicht from "./Kalenderansicht.svelte";
import { ladeKalenderblatt, type Kalenderblatt } from "../lib/kern";

/** Erfundener Kalender: drei Monate mit je 30 Tagen, heute ist der 12. Mitte 1252. */
const jahr = (nummer: number) => ({
  jahr: nummer,
  text: `${nummer} n.X.`,
  jahresname: null,
  rhythmen: [],
  termine: [],
  monate: ["Anfang", "Mitte", "Ende"].map((name, i) => ({ nummer: i + 1, name, tage: 30, start: nummer * 90 + i * 30, ab_tag: 1, wochentag: 0, farbe: null, jahreszeiten: [], feste: [], vollmonde: [], termine: [] })),
});
const blatt = (heute: boolean): Kalenderblatt =>
  ({
    kennung: "kal000001",
    name: "Probekalender",
    wochentage: ["A", "B", "C", "D", "E"],
    monde: [],
    jahr_heute: heute ? 1252 : null,
    heute: heute ? 1252 * 90 + 30 + 11 : null,
    erstes_jahr: 1,
    bild_jahr: null,
    bild_monat: null,
    jahre: [jahr(heute ? 1252 : 1), jahr(heute ? 1253 : 2)],
  }) as unknown as Kalenderblatt;

beforeEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
});

describe("Kalender", () => {
  it("öffnet im aktuellen Monat, und von dort geht es zur Jahresansicht (0.4.7)", async () => {
    vi.mocked(ladeKalenderblatt).mockResolvedValue(blatt(true));
    render(Kalenderansicht, { bereich: "w", kennung: "kal000001" });
    expect(await screen.findByRole("heading", { name: "Mitte 1252 n.X." })).toBeTruthy();
    expect(screen.getByRole("gridcell", { name: "12. Mitte" }).classList.contains("heute")).toBe(true);
    await fireEvent.click(screen.getByRole("button", { name: "Zur Jahresansicht" }));
    expect(await screen.findByRole("region", { name: "1253 n.X." })).toBeTruthy();
    // Wer in der Jahresansicht etwas umstellt, landet nicht wieder im Monat.
    const vorher = vi.mocked(ladeKalenderblatt).mock.calls.length;
    await fireEvent.click(screen.getByRole("switch", { name: /^Ereignisse zeigen/ }));
    await waitFor(() => expect(vi.mocked(ladeKalenderblatt).mock.calls.length).toBeGreaterThan(vorher));
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.queryByRole("button", { name: "Zur Jahresansicht" })).toBeNull();
  });

  it("zeigt ohne Weltdatum die Jahresansicht", async () => {
    vi.mocked(ladeKalenderblatt).mockResolvedValue(blatt(false));
    render(Kalenderansicht, { bereich: "w", kennung: "kal000001" });
    expect(await screen.findByRole("region", { name: "1 n.X." })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Zur Jahresansicht" })).toBeNull();
  });
});
