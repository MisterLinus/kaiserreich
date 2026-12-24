import { beforeEach, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeAlteOrdner: vi.fn(),
  pruefeAltenOrdner: vi.fn(),
  uebernimmAltenOrdner: vi.fn(),
}));
vi.mock("../lib/zustand.svelte", () => ({
  holeZustand: () => ({
    bereiche: [
      { id: "b1", name: "Reich" },
      { id: "b2", name: "Nord" },
    ],
  }),
}));

import AlteOrdnerKarte from "./AlteOrdnerKarte.svelte";
import { ladeAlteOrdner, pruefeAltenOrdner, uebernimmAltenOrdner } from "../lib/kern";

const was = { neu: 2, neuer: 1, aelter: 0, gleich: 3, andere: 0 };

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(pruefeAltenOrdner).mockResolvedValue(was);
  vi.mocked(uebernimmAltenOrdner).mockResolvedValue(was);
});

it("zeigt ohne alte Ordner nichts", async () => {
  vi.mocked(ladeAlteOrdner).mockResolvedValue([]);
  render(AlteOrdnerKarte);
  await vi.waitFor(() => expect(ladeAlteOrdner).toHaveBeenCalled());
  expect(screen.queryByText("Alte Ordner")).toBeNull();
});

it("übernimmt erst nach Vorschau und Klick", async () => {
  vi.mocked(ladeAlteOrdner).mockResolvedValueOnce([{ ordner: "Welt", artikel: 6, vorschlag: "b1" }]).mockResolvedValue([]);
  render(AlteOrdnerKarte);
  await screen.findByText("Welt");
  expect(screen.queryByText("Übernehmen")).toBeNull();
  await fireEvent.click(screen.getByText("Vorschau"));
  expect((await screen.findByTestId("alter-ordner-vorschau")).textContent).toContain("2: neue Artikel");
  expect(pruefeAltenOrdner).toHaveBeenCalledWith("Welt", "b1");
  expect(uebernimmAltenOrdner).not.toHaveBeenCalled();
  await fireEvent.click(screen.getByText("Übernehmen"));
  expect(uebernimmAltenOrdner).toHaveBeenCalledWith("Welt", "b1");
  expect(await screen.findByText("„Welt“ ist übernommen.")).toBeTruthy();
});

it("ohne Vorschlag wählt man selbst, und eine andere Wahl braucht eine neue Vorschau", async () => {
  vi.mocked(ladeAlteOrdner).mockResolvedValue([{ ordner: "Welt", artikel: 1, vorschlag: null }]);
  render(AlteOrdnerKarte);
  await screen.findByText("Welt");
  const vorschau = screen.getByText("Vorschau").closest("button")!;
  expect(vorschau.disabled).toBe(true);
  const wahl = screen.getByLabelText("Arbeitsbereich");
  await fireEvent.change(wahl, { target: { value: "b2" } });
  await fireEvent.click(vorschau);
  await screen.findByText("Übernehmen");
  await fireEvent.change(wahl, { target: { value: "b1" } });
  expect(screen.queryByText("Übernehmen")).toBeNull();
});
