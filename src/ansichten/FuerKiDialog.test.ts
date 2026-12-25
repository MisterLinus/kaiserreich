import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeKizusammenstellung: vi.fn(),
  sichereKizusammenstellung: vi.fn(),
  sucheImWiki: vi.fn(async () => ({ treffer: [{ artikel: { kennung: "see0000001", titel: "Schwarzsee" } }] })),
}));

import { ladeKizusammenstellung, sichereKizusammenstellung } from "../lib/kern";
import FuerKiDialog from "./FuerKiDialog.svelte";

const stand = { zeichen: 12345, grenze: 250000, kern: ["Burg Falkenau"], fundstellen: 7, ausgelassen: ["Anselm", "Berta"], geheim: true };

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeKizusammenstellung).mockResolvedValue(stand);
});

it("zeigt Umfang, Ausgelassenes und die Warnung vor dem Speichern", async () => {
  vi.mocked(sichereKizusammenstellung).mockResolvedValueOnce(null).mockResolvedValueOnce("C:\\Texte\\Burg.md");
  render(FuerKiDialog, { bereich: "welt", kennung: "burg000001", titel: "Burg Falkenau", onschliessen: () => {} });
  expect(await screen.findByText("12.345 von höchstens 250.000 Zeichen.")).toBeTruthy();
  expect(screen.getByText("Die Datei enthält Geheimes")).toBeTruthy();
  expect(screen.getByText("Anselm; Berta")).toBeTruthy();
  expect(ladeKizusammenstellung, "zählt einmal, nicht im Kreis").toHaveBeenCalledTimes(1);
  expect(sichereKizusammenstellung, "nichts von selbst").not.toHaveBeenCalled();

  // Ein weiterer Artikel kommt dazu und zählt neu.
  const feld = screen.getByRole("combobox", { name: "Weiteren Artikel ganz mitnehmen" });
  await fireEvent.input(feld, { target: { value: "Schwarz" } });
  await fireEvent.click(await screen.findByRole("option", { name: /Schwarzsee/ }));
  await waitFor(() => expect(ladeKizusammenstellung).toHaveBeenLastCalledWith("welt", ["burg000001", "see0000001"], ""));
  const knopf = screen.getByRole("button", { name: "Speichern unter …" }) as HTMLButtonElement;
  await waitFor(() => expect(knopf.disabled).toBe(false));
  await fireEvent.click(knopf);
  await waitFor(() => expect(knopf.disabled).toBe(false));
  expect(screen.queryByText(/^Gespeichert:/), "abgebrochen heißt nicht gespeichert").toBeNull();
  await fireEvent.click(knopf);
  expect(await screen.findByText(/Gespeichert: C:/)).toBeTruthy();
  expect(sichereKizusammenstellung).toHaveBeenLastCalledWith("welt", ["burg000001", "see0000001"], "");
});
