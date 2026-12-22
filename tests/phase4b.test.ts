// Phase 4, Schritt B (0.4.3): die Liste der Verweis-Vorschläge neben einer Präsentation.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

vi.mock("../src/lib/folienvorschlaege", () => ({ sucheVorschlaege: vi.fn(), setzeVorschlaege: vi.fn() }));

import Folienvorschlaege from "../src/ansichten/Folienvorschlaege.svelte";
import { setzeVorschlaege, sucheVorschlaege } from "../src/lib/folienvorschlaege";

it("setzt nur angehakte Vorschläge und sucht danach neu", async () => {
  const a = (kennung: string, titel: string, geheim = false) => ({ kennung, titel, unter: "NPC", nur_spielleitung: geheim });
  const v = (folie: number, text: string, ziele: ReturnType<typeof a>[]) => ({ folie, stelle: { form: 2, von: [0, folie], bis: [0, 9], text }, ziele, ziel: ziele[0].kennung, an: false });
  vi.mocked(sucheVorschlaege).mockResolvedValueOnce([v(0, "Anna", [a("anna00001", "Anna")]), v(2, "Bert", [a("bert00001", "Bert"), a("bert00002", "Bert der Zweite", true)])] as never).mockResolvedValueOnce([]);
  vi.mocked(setzeVorschlaege).mockResolvedValue({ gesetzt: 1, uebersprungen: 0 });
  const gesetzt = vi.fn();
  const gelesen = vi.fn();
  render(Folienvorschlaege, { bereich: "welt", editor: () => ({}) as never, ongesetzt: gesetzt, ongelesen: gelesen, onspringe: () => {}, onschliessen: () => {} });

  const folie = within(await screen.findByRole("region", { name: "Folie 3" }));
  const knopf = () => screen.getByRole("button", { name: /setzen$/ }) as HTMLButtonElement;
  expect(knopf().disabled, "nichts ist von selbst angehakt").toBe(true);
  await fireEvent.click(folie.getByRole("checkbox"));
  await fireEvent.change(folie.getByRole("combobox"), { target: { value: "bert00002" } });
  expect(folie.getByText("nur für die Spielleitung")).toBeTruthy();
  await fireEvent.click(knopf());
  await waitFor(() => expect(gesetzt).toHaveBeenCalledWith("Ein Verweis ist gesetzt. Speichern nicht vergessen."));
  expect(vi.mocked(setzeVorschlaege).mock.lastCall![1].map((x) => [x.folie, x.ziel])).toEqual([[2, "bert00002"]]);
  expect(await screen.findByText(/kein Artikelname/)).toBeTruthy();
  expect(gelesen).toHaveBeenCalledTimes(2);
});
