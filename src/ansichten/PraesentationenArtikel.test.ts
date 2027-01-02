import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, expect, it, vi } from "vitest";

const k = vi.hoisted(() => ({ zu: vi.fn(), lege: vi.fn(), zeige: vi.fn(), darf: true }));
vi.mock("../lib/kern", async (echt) => ({
  ...(await echt<object>()),
  ladePraesentationenZu: k.zu,
  legePraesentationBei: k.lege,
  ladePraesentationen: async () => ({ ordner: [{ name: "Abende", praesentationen: [{ id: "p1", name: "Abend 1" }] }], ohne_ordner: [{ id: "p2", name: "Karte", nur_spielleitung: true }] }),
}));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ get darfVerwalten() { return k.darf; }, melde: () => {}, verlauf: { merke: () => {} }, flaeche: { zeige: k.zeige, oeffne: k.zeige } }) }));
import PraesentationenArtikel from "./PraesentationenArtikel.svelte";
import { zurFolie } from "../lib/wiki.svelte";

const abend = { id: "p1", name: "Abend 1", art: "pptx", nur_spielleitung: false, folie: 4, beigelegt: false };
const props = { bereich: "welt", kennung: "art1" };
beforeEach(() => {
  k.darf = true;
  k.zeige.mockReset();
  k.lege.mockReset().mockResolvedValue(undefined);
});

it("zeigt ohne Präsentation nichts und öffnet sonst bei der Folie", async () => {
  k.zu.mockResolvedValue([]);
  const leer = render(PraesentationenArtikel, props);
  await waitFor(() => expect(k.zu).toHaveBeenCalled());
  expect(leer.container.textContent?.trim()).toBe("");
  leer.unmount();
  k.zu.mockResolvedValue([abend]);
  render(PraesentationenArtikel, props);
  await fireEvent.click(await screen.findByRole("link", { name: "Abend 1" }));
  expect(zurFolie.p1).toBe(4);
  expect(k.zeige).toHaveBeenCalledWith("praesentation:welt:p1");
  expect(screen.queryByRole("button", { name: /vom Artikel nehmen/ }), "von selbst da, also nicht wegzunehmen").toBeNull();
});

it("legt von Hand dazu und nimmt wieder weg, aber nicht für Spieler", async () => {
  k.zu.mockResolvedValue([abend]);
  const r = render(PraesentationenArtikel, { ...props, waehlt: true });
  const knopf = await screen.findByRole("button", { name: "Karte" });
  expect(screen.queryByRole("button", { name: "Abend 1" }), "steht schon da").toBeNull();
  k.zu.mockResolvedValue([abend, { ...abend, id: "p2", name: "Karte", folie: null, beigelegt: true }]);
  await fireEvent.click(knopf);
  expect(k.lege).toHaveBeenCalledWith("welt", "p2", "art1", true);
  await fireEvent.click(await screen.findByRole("button", { name: "„Karte“ vom Artikel nehmen" }));
  expect(k.lege).toHaveBeenLastCalledWith("welt", "p2", "art1", false);
  r.unmount();
  k.darf = false;
  render(PraesentationenArtikel, props);
  await screen.findByRole("link", { name: "Karte" });
  expect(screen.queryAllByRole("button")).toEqual([]);
});
