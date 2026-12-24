import { cleanup, render, waitFor } from "@testing-library/svelte";
import { afterEach, expect, test, vi } from "vitest";

const { zustand } = vi.hoisted(() => ({ zustand: { gesichertesStand: 0, bereiche: [], verlauf: null as unknown } }));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => zustand }));
vi.mock("../lib/kern", async (echt) => ({ ...(await echt<typeof import("../lib/kern")>()), ladePapierkorb: vi.fn() }));

import { ladePapierkorb } from "../lib/kern";
import { Verlauf } from "../lib/verlauf.svelte";
import Papierkorb from "./Papierkorb.svelte";

afterEach(cleanup);

test("Eine offene Papierkorb-Seite zeigt, was danach gelöscht wird, und vergisst es nach Rückgängig", async () => {
  const verlauf = new Verlauf();
  zustand.verlauf = verlauf;
  vi.mocked(ladePapierkorb).mockResolvedValue([]);
  const { findByTestId } = render(Papierkorb);
  await findByTestId("papierkorb-leer");
  vi.mocked(ladePapierkorb).mockResolvedValue([{ id: "e1", art: "artikel", name: "Falk", herkunft: "artikel/Falk.md", geloescht: "2026-12-24T09:00:00Z", bereich: "Salztal", problem: null }]);
  verlauf.merke({ name: "gelöscht", zurueck: async () => {}, wieder: async () => {} });
  expect((await findByTestId("papierkorb-eintrag")).textContent).toContain("Falk");
  vi.mocked(ladePapierkorb).mockResolvedValue([]);
  await verlauf.zurueck();
  await waitFor(() => findByTestId("papierkorb-leer"));
});
