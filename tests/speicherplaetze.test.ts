// Ein Speicherplatz, der sich nicht mehr lesen lässt, zeigt Name und Grund,
// aber kein „Laden“. Die anderen Plätze bleiben benutzbar.
import { render, screen } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  ladeBereichsplaetze: vi.fn(),
}));

import { ladeBereichsplaetze, type Speicherplatz } from "../src/lib/kern";
import SpeicherKarte from "../src/ansichten/SpeicherKarte.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

it("bietet für einen unlesbaren Speicherplatz kein Laden an", async () => {
  const platz = (nr: number, name: string | null, problem: string | null): Speicherplatz => ({ platz: nr, name, gespeichert: null, problem });
  vi.mocked(ladeBereichsplaetze).mockResolvedValue([
    { id: "welt00001", name: "Welt", plaetze: [platz(1, "Damals", "Speicherplatz 1 lässt sich nicht mehr lesen."), platz(2, "Heute", null)] },
  ]);
  render(MitKomponente, { zustand: new Zustand(), komponente: SpeicherKarte, eigenschaften: { bereich: { id: "welt00001", name: "Welt" } } });
  expect(await screen.findByText(/lässt sich nicht mehr lesen/)).toBeTruthy();
  expect(screen.getByText(/Damals/)).toBeTruthy();
  expect(screen.getAllByText("Laden")).toHaveLength(1);
});
