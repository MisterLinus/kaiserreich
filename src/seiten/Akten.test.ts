// Spieler ohne Konto löschen (0.6.28).
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, expect, it, vi } from "vitest";

const welt = { spieler: [{ id: "w1", name: "Wendel" }, { id: "o1", name: "Ottilie" }], akten: [{ id: "a1", spieler: "w1", stand: "lebt", name: "Mooshut", nr: 0 }, { id: "a2", spieler: "fort", stand: "lebt", name: "Nachzügler", nr: 0 }] };
const speichere = vi.hoisted(() => vi.fn());
vi.mock("../lib/kern", async (echt) => ({ ...(await echt<object>()), ladeAkten: async () => welt, speichereAkten: speichere }));
vi.mock("../lib/spielerwelt.svelte", () => ({ spielerwelt: { stand: { spieler: [{ konto: "k1", name: "Mia", graeber: [], lebende: [] }] }, artikel: {}, oeffne: () => {}, lade: async () => {}, holeArtikel: () => {} } }));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ bereiche: [], melde: () => {}, flaeche: { zeige: () => {} } }) }));
import Akten from "./Akten.svelte";

beforeEach(() => void speichere.mockReset().mockImplementation(async (_alt: unknown, neu: unknown) => neu));

it("löscht nur, wer kein Konto und keine Akte hat", async () => {
  render(Akten);
  const wahl = (await screen.findByLabelText("Spieler")) as HTMLSelectElement;
  await waitFor(() => expect(wahl.options.length).toBe(4));
  expect(screen.queryByRole("button", { name: "Spieler löschen …" })).toBeNull();
  await fireEvent.change(wahl, { target: { value: "w1" } });
  expect(screen.getByRole("button", { name: "Spieler löschen …" })).toHaveProperty("disabled", true);
  expect(screen.getByText(/Noch ist es eine/)).toBeTruthy();
  await fireEvent.change(wahl, { target: { value: "fort" } });
  expect(screen.queryByRole("button", { name: "Spieler löschen …" })).toBeNull();
  await fireEvent.change(wahl, { target: { value: "o1" } });
  await fireEvent.click(screen.getByRole("button", { name: "Spieler löschen …" }));
  expect(speichere).not.toHaveBeenCalled();
  await fireEvent.click(screen.getByRole("button", { name: "Löschen" }));
  await waitFor(() => expect([...wahl.options].map((o) => o.value)).toEqual(["k1", "w1", "fort"]));
  expect(speichere.mock.calls[0][1].spieler).toEqual([welt.spieler[0]]);
});
