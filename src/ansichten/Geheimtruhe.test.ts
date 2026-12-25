import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";

const z = { darfVerwalten: true };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));
import Geheimtruhe from "./Geheimtruhe.svelte";

afterEach(() => {
  cleanup();
  z.darfVerwalten = true;
});

describe("Truhe neben geheimen Artikeln (0.5.8)", () => {
  it("steht nur bei Artikeln, die noch kein Spieler sieht, mit Text für Vorleseprogramme", () => {
    render(Geheimtruhe, { artikel: { verschlossen: true } });
    screen.getByText("(geheim)");
    cleanup();
    render(Geheimtruhe, { artikel: {} });
    expect(screen.queryByText("(geheim)")).toBeNull();
  });

  it("zeigt sich einem Spieler nie", () => {
    z.darfVerwalten = false;
    render(Geheimtruhe, { artikel: { verschlossen: true } });
    expect(screen.queryByText("(geheim)")).toBeNull();
  });
});
