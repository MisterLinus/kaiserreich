import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  fensterAktion: vi.fn(() => Promise.resolve()),
  ladeFeedbackausgang: vi.fn(() => Promise.resolve({ gesendet: false, wartend: 0, problem: null })),
}));
const z = {
  modus: "fenster",
  ansicht: "menue",
  bereit: true,
  gesperrt: false,
  hauptfenster: false,
  schutz: { spieler: false, ansicht: false, eingerichtet: true },
  verlauf: { naechsterZurueck: null, naechsterWieder: null, arbeitet: false },
  info: { version: "0.3.1" },
  melde: vi.fn(),
};
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Fensterleiste from "./Fensterleiste.svelte";

describe("Feedback-Knopf in der Fensterleiste (Schritt 12g)", () => {
  it("gibt es nur für Spieler, links neben den Fensterknöpfen", async () => {
    z.schutz = { spieler: false, ansicht: true, eingerichtet: true };
    const { unmount } = render(Fensterleiste, { titel: "Übersicht" });
    expect(screen.queryByRole("button", { name: "Feedback" })).toBeNull();
    unmount();

    z.schutz = { spieler: true, ansicht: false, eingerichtet: true };
    render(Fensterleiste, { titel: "Übersicht" });
    const knopf = screen.getByRole("button", { name: "Feedback" });
    expect(knopf.nextElementSibling?.getAttribute("aria-label")).toBe("Minimieren");
    await fireEvent.click(knopf);
    expect(screen.getByRole("dialog", { name: "Feedback an die Spielleitung" })).toBeTruthy();
    expect(screen.getByText(/Seite „Übersicht“/)).toBeTruthy();
  });
});
