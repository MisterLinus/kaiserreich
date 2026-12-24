// 0.5.6: Wer die Sätze der Figuren schreibt. Dass bei festen Sprüchen nichts
// hinausgeht, prüfen die Rust-Tests.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  ladeKireaktionen: vi.fn(),
  setzeKireaktionen: vi.fn(),
}));

import ReaktionenKarte from "../src/ansichten/ki/ReaktionenKarte.svelte";
import * as kern from "../src/lib/kern";
import { NUR_SPIELER } from "../src/lib/einstellungskategorien";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const D = 1_000_000_000;
const stand: kern.Kireaktionsstand = { von: "claude", limit: 3 * D, hoechstes_limit: 20 * D, verbraucht: 0.015 * D };

beforeEach(() => {
  vi.mocked(kern.ladeKireaktionen).mockResolvedValue(stand);
  vi.mocked(kern.setzeKireaktionen).mockReset().mockImplementation(async (von, limit) => ({ ...stand, von, limit }));
});

const oeffne = async () => {
  render(MitKomponente, { zustand: new Zustand(), komponente: ReaktionenKarte, eigenschaften: {} });
  return (await screen.findByRole("combobox", { name: "Woher die Reaktionen kommen" })) as HTMLSelectElement;
};

it("schaltet sofort auf feste Sprüche um und behält das Limit", async () => {
  const wahl = await oeffne();
  expect(wahl.value).toBe("claude");
  expect(screen.getByTestId("ki-reaktionen").textContent).toBe("0,0150\u00a0$");
  await fireEvent.change(wahl, { target: { value: "fest" } });
  await waitFor(() => expect(kern.setzeKireaktionen).toHaveBeenCalledWith("fest", 3 * D));
  expect(await screen.findByText(/Ab sofort gelten feste Sprüche/)).toBeTruthy();
});

it("ändert das Limit und lehnt ab, was zu hoch ist", async () => {
  await oeffne();
  const feld = screen.getByLabelText(/Eigenes Limit im Monat/);
  await fireEvent.input(feld, { target: { value: "50" } });
  await fireEvent.click(screen.getByRole("button", { name: "Limit speichern" }));
  expect(await screen.findByText(/wie 3 oder 0,50, höchstens 20,00/)).toBeTruthy();
  expect(kern.setzeKireaktionen).not.toHaveBeenCalled();
  await fireEvent.input(feld, { target: { value: "1,50" } });
  await fireEvent.click(screen.getByRole("button", { name: "Limit speichern" }));
  await waitFor(() => expect(kern.setzeKireaktionen).toHaveBeenCalledWith("claude", 1.5 * D));
});

it("Spieler haben höchstens vier Kategorien in den Einstellungen", () => {
  expect(NUR_SPIELER.length).toBeLessThanOrEqual(4);
});
