import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/svelte";

const z = { darfVerwalten: true };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));
import { freigabeliste } from "../lib/freigaben.svelte";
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

  it("steht einen Spalt offen, wenn nur einzelne den Artikel sehen, und nennt sie (0.6.3)", () => {
    freigabeliste.spieler = [{ kennung: "anna1", name: "Anna", art: "spieler" }];
    freigabeliste.gruppen = [{ kennung: "g1", name: "Mittwochsrunde", art: "gruppe" }];
    render(Geheimtruhe, { artikel: { freigabe: { spieler: ["anna1"], gruppen: ["g1"] } } });
    expect(screen.getByText("(nur für einzelne)").parentElement!.title).toBe("Diesen Artikel sehen nur: Anna, Gruppe Mittwochsrunde");
  });

  it("zeigt sich einem Spieler nie", () => {
    z.darfVerwalten = false;
    render(Geheimtruhe, { artikel: { verschlossen: true } });
    render(Geheimtruhe, { artikel: { freigabe: { spieler: ["anna1"], gruppen: [] } } });
    expect(screen.queryByText("(geheim)")).toBeNull();
    expect(screen.queryByText("(nur für einzelne)")).toBeNull();
  });
});
