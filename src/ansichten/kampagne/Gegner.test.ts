import { expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/svelte";

vi.mock("../../lib/zustand.svelte", () => ({ holeZustand: () => ({ melde: vi.fn(), bereiche: [] }) }));
vi.mock("../../lib/kampagnen.svelte", () => ({ kampagnen: { hole: vi.fn(), datei: () => undefined } }));

import Gegner from "./Gegner.svelte";
import { figurVon, gesicht } from "../../lib/machtapparat";
import type { Kampagnenblatt } from "../../lib/kampagnen.svelte";
import type { Kampagne } from "../../lib/kern";

const kampagne = (vertreter: string) =>
  ({
    id: "k1", name: "Garten",
    fraktionen: [
      { id: "f1", name: "Imker", vertretung: [{ id: "vertreter", name: "Tinka" }] },
      { id: "f2", name: "Müller", vertretung: [{ id: "vertreter", name: "Frau Kleie" }] },
    ],
    gegner: [{ id: "g1", vertreter, stuecke: [{ id: "s1" }] }],
  }) as unknown as Kampagne;

it("öffnet einen Gegner auch bei mehreren Vertretern von vor 0.6.19 (0.6.24)", () => {
  render(Gegner, { blatt: { kampagne: kampagne("f2:vertreter"), aendere: vi.fn() } as unknown as Kampagnenblatt });
  const wahl = screen.getByLabelText("Ist diese Figur") as HTMLSelectElement;
  expect([...wahl.options].map((o) => o.text)).toEqual(["Keine", "Tinka", "Frau Kleie"]);
  expect(wahl.selectedOptions[0].text).toBe("Frau Kleie");
});

it("findet die Figur auch ohne Fraktion in der Kennung", () => {
  const k = kampagne("vertreter");
  expect(figurVon(k, k.gegner![0])?.id).toBe("f1:vertreter");
  expect(gesicht(k, k.gegner![0]).name).toBe("Tinka");
});
