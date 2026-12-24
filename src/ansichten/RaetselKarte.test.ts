import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeRaetselausschluss: vi.fn(async () => []),
  ladeTippstand: vi.fn(),
  liesTippsEin: vi.fn(),
}));
const z = { schutz: { eingerichtet: true }, bereiche: [{ id: "w", name: "Welt", einstellungen: {} }], melde: vi.fn() };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import RaetselKarte from "./RaetselKarte.svelte";
import { ladeTippstand, liesTippsEin } from "../lib/kern";

const stand = (vollstaendig: number, aktiv: boolean) => [
  { art: "charakter" as const, geeignet: 40, vollstaendig, geaendert: 2, aktiv },
  { art: "ort" as const, geeignet: 20, vollstaendig: 0, geaendert: 0, aktiv: false },
];

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeTippstand).mockResolvedValue(stand(5, false));
});

describe("Kaiserle in den Wiki-Einstellungen (0.5.5)", () => {
  it("nennt nur Anzahlen und berichtet, was zurückgehalten wurde", async () => {
    vi.mocked(liesTippsEin).mockResolvedValue({ bericht: { uebernommen: 35, verborgen: 1, geaendert: 0, titel: 2, unvollstaendig: 0, unbekannt: 0 }, stand: stand(40, true) });
    render(RaetselKarte, { bereich: "w" });
    expect((await screen.findByText(/Charaktere: 5 von 40 mit Tipps, davon 2 mit inzwischen geändertem Text/)).textContent).toContain("Es gelten noch die alten Hinweise.");
    await fireEvent.click(screen.getByRole("button", { name: "Tipps einlesen …" }));
    const meldung = await screen.findByRole("status");
    expect(meldung.textContent).toContain("Tipps für 35 Artikel übernommen. Zurückgehalten: 1 Artikel (die Textstelle ist nicht mehr für alle sichtbar), 2 Artikel (ein Tipp nennt den Namen).");
    expect(screen.getByText(/Charaktere: 40 von 40/).textContent).toContain("Umgestellt ab dem nächsten Tag.");
  });
});
