import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeKalender: vi.fn(),
  speichereKalender: vi.fn(async () => ({ gespeichert: true, betroffen: [] })),
  ladeFesttermine: vi.fn(async () => [{ jahr: "1253 n. W.", laeuft: false, vorbei: false }, { jahr: null, laeuft: false, vorbei: true }]),
  ladeWikiuebersicht: vi.fn(async () => ({ kalender: [], kategorien: [] })),
  ladeGruppen: vi.fn(async () => []),
}));
const z = { bereiche: [], darfVerwalten: true, rolle: "admin", melde: vi.fn(), flaeche: { zeige: vi.fn(), oeffne: vi.fn(), aktiveSeite: "" } };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Kalenderseite from "./Kalenderseite.svelte";
import { ladeKalender, speichereKalender, type Kalenderregeln } from "../lib/kern";

const feste = [{ name: "Neujahr", monat: 1 }, { name: "Krönung", monat: 1, tag: 3, alle_jahre: 20, ab: 40, bis: "300" }];
const regeln: Kalenderregeln = { monate: [{ name: "Anfang", tage: 30 }], feste };

describe("Das nächste Mal eines Festes (0.5.8)", () => {
  it("steht beim Fest, und Ungespeichertes ist benannt", async () => {
    vi.mocked(ladeKalender).mockResolvedValue({ name: "Probe", regeln, andere: [], nutzer: 0 } as unknown as Awaited<ReturnType<typeof ladeKalender>>);
    const { unmount } = render(Kalenderseite, { bereich: "welt", kennung: "kal000001" });
    await screen.findByText("nächstes Mal 1253 n. W.");
    screen.getByText("war schon zum letzten Mal");
    expect(screen.queryByText(/Noch nicht gespeichert/)).toBeNull();
    await fireEvent.input(screen.getByLabelText("Abstand von Krönung in Jahren"), { target: { value: "7" } });
    await screen.findByText(/Noch nicht gespeichert/);
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(screen.queryByText(/Noch nicht gespeichert/)).toBeNull());
    unmount();
    vi.mocked(speichereKalender).mockClear();
  });
});

describe("Feste mit eigenen Abständen (0.5.3)", () => {
  it("lässt jährliche Feste, wie sie sind, und speichert Abstand, erstes und letztes Jahr", async () => {
    vi.mocked(ladeKalender).mockResolvedValue({ name: "Probe", regeln, andere: [], nutzer: 0 } as unknown as Awaited<ReturnType<typeof ladeKalender>>);
    render(Kalenderseite, { bereich: "welt", kennung: "kal000001" });
    const abstand = (await screen.findByLabelText("Abstand von Krönung in Jahren")) as HTMLInputElement;
    expect(abstand.value).toBe("20");
    expect((screen.getByLabelText("Erstes Jahr von Krönung") as HTMLInputElement).value).toBe("40");
    await fireEvent.input(abstand, { target: { value: "7" } });
    await fireEvent.input(screen.getByLabelText("Letztes Jahr von Krönung"), { target: { value: "" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(speichereKalender).toHaveBeenCalled());
    const [neujahr, kroenung] = vi.mocked(speichereKalender).mock.calls[0][3].feste!;
    expect(Object.keys(neujahr)).not.toContain("alle_jahre");
    expect(Object.keys(neujahr)).not.toContain("ab");
    expect(kroenung).toMatchObject({ alle_jahre: 7, ab: "40" });
    expect(Object.keys(kroenung)).not.toContain("bis");
  });
});
