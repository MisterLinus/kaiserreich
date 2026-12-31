import { expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../../lib/zustand.svelte", () => ({ holeZustand: () => ({ melde: vi.fn(), bereiche: [] }) }));

import Gegenstandsfenster from "./Gegenstandsfenster.svelte";
import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
import type { Bogen } from "../../lib/kern";

it("behält das Bild, das im offenen Fenster gewählt wurde (0.6.24)", async () => {
  const ding = { id: "g1", name: "Laterne", anzahl: 1, art: "gegenstand" };
  let bogen = { gegenstaende: [ding] } as unknown as Bogen;
  const blatt = {
    get bogen() { return bogen; },
    rechnung: null,
    waehleBild: async (id: string) => void (bogen = { ...bogen, gegenstaende: bogen.gegenstaende?.map((g) => (g.id === id ? { ...g, bild: "neu.jpg" } : g)) }),
    aendere: async (wie: (b: Bogen) => Bogen) => ((bogen = wie(bogen)), true),
  } as unknown as Bogenblatt;
  const onschliessen = vi.fn();
  render(Gegenstandsfenster, { blatt, ding: ding as never, ordner: [], onschliessen });

  await fireEvent.click(screen.getByRole("button", { name: "Bild wählen" }));
  await fireEvent.input(screen.getByLabelText("Beschreibung"), { target: { value: "Leuchtet" } });
  await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
  await waitFor(() => expect(onschliessen).toHaveBeenCalled());
  expect(bogen.gegenstaende?.[0]).toMatchObject({ bild: "neu.jpg", text: "Leuchtet" });
});
