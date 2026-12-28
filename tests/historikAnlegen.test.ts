// Ein Doppelklick auf „Anlegen“ macht genau einen Historikbaum (0.6.15).
import { expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

const { zeige } = vi.hoisted(() => ({ zeige: vi.fn() }));
vi.mock("../src/lib/kern", async (o) => ({
  ...(await o<typeof import("../src/lib/kern")>()),
  legeHistorikbaumAn: vi.fn(),
  ladeWikiuebersicht: vi.fn(() => Promise.resolve({ kategorien: [], gesamt: 0 })),
  ladeWikiliste: vi.fn(() => Promise.resolve({ kacheln: [], gesamt: 0, artikel: 0, seite: 1, seiten: 1 })),
}));
vi.mock("../src/lib/zustand.svelte", async (o) => ({ ...(await o<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => ({ bereiche: [], darfVerwalten: true, melde: vi.fn(), flaeche: { zeige, aktiveSeite: "", bereiche: [] } }) }));

import { ladeWikiuebersicht, legeHistorikbaumAn } from "../src/lib/kern";
import Kategorieseite from "../src/seiten/Kategorieseite.svelte";

it("legt bei zwei schnellen Klicks nur einen an und zählt danach neu", async () => {
  let fertig = (_: string) => {};
  vi.mocked(legeHistorikbaumAn).mockReturnValue(new Promise((ja) => (fertig = ja)));
  render(Kategorieseite, { bereich: "welt", kategorie: "geschichte", unter: "Historikbäume" });
  await fireEvent.click(await screen.findByRole("button", { name: "Neuer Historikbaum" }));
  await fireEvent.input(screen.getByLabelText("Name des neuen Historikbaums"), { target: { value: "Die Wiesen" } });
  const bisher = vi.mocked(ladeWikiuebersicht).mock.calls.length;
  const form = screen.getByRole("button", { name: "Anlegen" }).closest("form")!;
  await fireEvent.submit(form);
  await fireEvent.submit(form);
  fertig("wiesen1");
  await waitFor(() => expect(zeige).toHaveBeenCalledOnce());
  expect(legeHistorikbaumAn).toHaveBeenCalledOnce();
  expect(vi.mocked(ladeWikiuebersicht).mock.calls.length).toBe(bisher + 1);
});
