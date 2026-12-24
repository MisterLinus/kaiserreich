// 0.5.7: „Neu für dich“ im Hauptmenü ausblenden, solange es in der Lese-Ecke steht (K10).
import { render, screen, waitFor } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeGrosseLeseEcke: vi.fn(),
  ladeNeuFuerDich: vi.fn(async () => ({ erstellt: null, eintraege: [{ bereich: "b", kennung: "anna00001", titel: "Anna", art: "neu" }] })),
  ladeVersionsnotizen: vi.fn(async () => null),
}));

import { ladeGrosseLeseEcke } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import Hauptmenue from "../src/rahmen/Hauptmenue.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

async function menue(nurLeseecke: boolean, bausteine: { art: string }[]) {
  vi.mocked(ladeGrosseLeseEcke).mockResolvedValue([{ id: "b", name: "Welt", ecke: { baustein: bausteine } }] as never);
  const z = new Zustand();
  z.rolle = "spieler";
  z.schutz = { spieler: { konto: "k", name: "Test" } } as never;
  z.menue = { einstellung: { neu_nur_leseecke: nurLeseecke, musik: false }, musik: [], bilder: [], hintergruende: [] } as never;
  render(MitKomponente, { zustand: z, komponente: Hauptmenue, eigenschaften: {} } as never);
}

it("steht ohne die Wahl wie bisher im Hauptmenü", async () => {
  await menue(false, []);
  expect(await screen.findByTestId("neu-fuer-dich")).toBeTruthy();
});
it("ist ausgeblendet, solange der Baustein in der Lese-Ecke steht", async () => {
  await menue(true, [{ art: "neu" }]);
  await waitFor(() => expect(ladeGrosseLeseEcke).toHaveBeenCalled());
  await new Promise((r) => setTimeout(r, 50));
  expect(screen.queryByTestId("neu-fuer-dich")).toBeNull();
});
it("kommt zurück, wenn der Baustein dort fehlt", async () => {
  await menue(true, [{ art: "favoriten" }]);
  expect(await screen.findByTestId("neu-fuer-dich")).toBeTruthy();
});
