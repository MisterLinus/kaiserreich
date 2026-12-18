// Abnahme Fehlerblock A1: Probe-Rücksicherung, Erinnerung nach 30 Tagen und
// der Schalter für den versteckten Sicherungsordner. Alle Daten sind erfunden.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeSicherung: vi.fn(),
  probiereSicherung: vi.fn(),
  stelleSicherungEin: vi.fn(),
}));

import SicherungKarte from "../src/ansichten/SicherungKarte.svelte";
import { ladeSicherung, probiereSicherung, stelleSicherungEin, type Sicherungsstand } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const TAG = 24 * 60 * 60 * 1000;

function stand(letzteProbe: string | null, versteckt?: boolean): Sicherungsstand {
  return {
    einstellung: { beim_start: true, beim_schliessen: true, behalten: 30, ordner: null, videos: true, versteckt, letzte_probe: letzteProbe },
    ordner: "D:/Kaiserreich-Sicherungen",
    standard: true,
    sicherungen: [{ datei: "2026-12-18_hand.zip", erstellt: "2026-12-18T08:00:00Z", anlass: "hand", groesse: 2048, texte: 12, medien: 3, problem: null }],
    problem: null,
  } as Sicherungsstand;
}

function zeige(teil: "liste" | "einstellungen") {
  const z = new Zustand();
  z.rolle = "admin";
  render(MitKomponente, { zustand: z, komponente: SicherungKarte, eigenschaften: { teil } });
}

beforeEach(() => {
  vi.resetAllMocks();
});

describe("Probe-Rücksicherung", () => {
  it("prüft eine Sicherung auf Knopfdruck und meldet „vollständig“", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(stand(new Date().toISOString()));
    vi.mocked(probiereSicherung).mockResolvedValue({ datei: "2026-12-18_hand.zip", texte: 12, medien: 3, vollstaendig: true, abweichungen: [] });
    zeige("liste");
    await fireEvent.click(await screen.findByRole("button", { name: "Probe-Rücksicherung" }));
    expect(probiereSicherung).toHaveBeenCalledWith("2026-12-18_hand.zip");
    const ergebnis = await screen.findByTestId("probe-ergebnis");
    expect(ergebnis.textContent).toContain("Vollständig");
    expect(ergebnis.textContent).toContain("12 Textdateien");
  });

  it("zählt Abweichungen einzeln auf", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(stand(new Date().toISOString()));
    vi.mocked(probiereSicherung).mockResolvedValue({
      datei: "2026-12-18_hand.zip",
      texte: 12,
      medien: 3,
      vollstaendig: false,
      abweichungen: ["Welt/medien/Karte.png fehlt"],
    });
    zeige("liste");
    await fireEvent.click(await screen.findByRole("button", { name: "Probe-Rücksicherung" }));
    const ergebnis = await screen.findByTestId("probe-ergebnis");
    expect(ergebnis.textContent).toContain("1 Abweichung");
    expect(ergebnis.textContent).toContain("Karte.png fehlt");
  });

  it("erinnert nach 30 Tagen ohne Probe, vorher nicht", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(stand(new Date(Date.now() - 31 * TAG).toISOString()));
    zeige("liste");
    expect(await screen.findByText(/Seit 30 Tagen lief keine Probe-Rücksicherung/)).toBeTruthy();
  });

  it("erinnert nicht, wenn die letzte Probe frisch ist", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(stand(new Date(Date.now() - 2 * TAG).toISOString()));
    zeige("liste");
    await screen.findByRole("button", { name: "Probe-Rücksicherung" });
    expect(screen.queryByText(/Seit 30 Tagen/)).toBeNull();
  });
});

describe("Versteckter Sicherungsordner", () => {
  it("ist ohne Angabe an und lässt sich ausschalten", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(stand(null));
    vi.mocked(stelleSicherungEin).mockResolvedValue(stand(null, false));
    zeige("einstellungen");
    const schalter = await screen.findByRole("switch", { name: /Ordner der Sicherungen verstecken/ });
    expect((schalter as HTMLInputElement).checked).toBe(true);
    await fireEvent.click(schalter);
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenCalled());
    expect(vi.mocked(stelleSicherungEin).mock.calls[0][0].versteckt).toBe(false);
  });
});
