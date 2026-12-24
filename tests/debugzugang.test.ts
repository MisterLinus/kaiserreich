// Abnahme Phase 3, Schritt 1: Das Debug-Menü ist nur für den Admin. Spieler
// sehen es weder in den Einstellungen noch in der Seitenleiste und kommen
// auch über Strg+Umschalt+D nicht hinein.
import { fireEvent, render, screen, within } from "@testing-library/svelte";
import { flushSync } from "svelte";
import { describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeFehlerbericht: vi.fn(async () => ({ eintraege: [], datei: "", neue_abstuerze: 0 })),
  merkeFehlerberichtGesehen: vi.fn(async () => ({ eintraege: [], datei: "", neue_abstuerze: 0, gesehen_bis: null })),
}));

import { Zustand } from "../src/lib/zustand.svelte";
import MitZustand from "./hilfen/MitZustand.svelte";

function zustand(rolle: "admin" | "spieler") {
  const z = new Zustand();
  z.rolle = rolle;
  z.ansicht = "arbeit";
  return z;
}

describe("Zugang zum Debug-Menü", () => {
  it("zeigt dem Admin Debug in den Einstellungen und ganz unten in der Seitenleiste", () => {
    render(MitZustand, { zustand: zustand("admin") });
    const kategorien = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    fireEvent.click(kategorien.getByRole("button", { name: "Über die App" }));
    flushSync();
    expect(screen.getByRole("heading", { name: "Debug" })).toBeTruthy();
    const leiste = within(screen.getByRole("navigation", { name: "Seitenleiste" }));
    const knoepfe = leiste.getAllByRole("button");
    expect(knoepfe.at(-1)?.textContent, "Debug steht ganz unten").toContain("Debug");
  });

  it("zeigt einem Spieler Debug nirgends", () => {
    render(MitZustand, { zustand: zustand("spieler") });
    const kategorien = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    fireEvent.click(kategorien.getByRole("button", { name: "Über die App" }));
    flushSync();
    expect(screen.queryByRole("heading", { name: "Debug" })).toBeNull();
    const leiste = within(screen.getByRole("navigation", { name: "Seitenleiste" }));
    expect(leiste.queryByRole("button", { name: /Debug/ })).toBeNull();
  });

  it("öffnet für einen Spieler weder per Tastenkürzel noch über den Fehlerbericht-Hinweis das Menü", () => {
    const z = zustand("spieler");
    z.fuehreAus("debug.oeffnen");
    expect(z.einstellungenZiel, "Strg+Umschalt+D tut für Spieler nichts").toBeNull();
    z.oeffneDebug();
    expect(z.einstellungenZiel).toBeNull();
    expect(z.flaeche.aktiveSeite).not.toBe("einstellungen");
  });

  it("öffnet für den Admin mit dem Tastenkürzel die Debug-Kategorie", () => {
    const z = zustand("admin");
    z.fuehreAus("debug.oeffnen");
    expect(z.einstellungenZiel).toBe("debug");
  });

  it("sperrt das Menü auch für den Admin, solange die App gesperrt ist", () => {
    const z = zustand("admin");
    z.schutz = { eingerichtet: true, gesperrt: true } as Zustand["schutz"];
    expect(z.darfDebug).toBe(false);
  });
});
