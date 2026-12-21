import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  richteGeraetEin: vi.fn(),
}));
const nachAnmeldung = vi.fn();
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ ort: { pfad: "C:/Daten" }, nachAnmeldung }) }));

import Geraeteeinrichtung from "./Geraeteeinrichtung.svelte";
import { richteGeraetEin } from "../lib/kern";

describe("Von meinem anderen PC holen (Schritt 12f)", () => {
  it("holt mit Passwort, und mit Notfall-Code nur zusammen mit einem neuen Passwort", async () => {
    vi.mocked(richteGeraetEin).mockResolvedValue({ schutz: {} as never, notfallcode_benutzt: false });
    const fertig = vi.fn();
    render(Geraeteeinrichtung, { fertig, zurueck: vi.fn() });
    await fireEvent.input(screen.getByLabelText("Admin-Passwort"), { target: { value: "Admin Passwort 1" } });
    await fireEvent.click(screen.getByRole("button", { name: "Holen und anmelden" }));
    await waitFor(() => expect(fertig).toHaveBeenCalled());
    expect(richteGeraetEin).toHaveBeenCalledWith("https://kaiserreich-pen-and-paper.de", "Admin Passwort 1", null, null);
    expect(nachAnmeldung).toHaveBeenCalled();

    await fireEvent.click(screen.getByRole("button", { name: "Mit Notfall-Code" }));
    await fireEvent.input(screen.getByLabelText("Notfall-Code"), { target: { value: "ABCD-EFGH" } });
    const los = screen.getByRole("button", { name: "Holen und anmelden" }) as HTMLButtonElement;
    expect(los.disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Neues Admin-Passwort (mindestens 8 Zeichen)"), { target: { value: "Neues Passwort 2" } });
    await fireEvent.input(screen.getByLabelText("Neues Passwort wiederholen"), { target: { value: "Neues Passwort 2" } });
    await fireEvent.click(los);
    await waitFor(() => expect(richteGeraetEin).toHaveBeenLastCalledWith("https://kaiserreich-pen-and-paper.de", "ABCD-EFGH", null, "Neues Passwort 2"));
  });
});
