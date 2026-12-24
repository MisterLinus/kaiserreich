// Abnahme Phase 3, Schritt 9 (Bonus): Das Familienoberhaupt. Die Spielleitung
// setzt es am Zahnrad einer Person. Spieler öffnen den Baum immer bei ihm,
// die Spielleitung an der Stelle, an der sie zuletzt war.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Baumansicht, Stammbaum } from "../src/lib/kern";

const kern = vi.hoisted(() => ({ lade: vi.fn(), speichere: vi.fn() }));

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => ({ kategorien: [], ohne_kategorie: 0, gesamt: 2, staende: [], unlesbar: 0, kalender: [], standardkalender: null })),
  ladeStammbaum: kern.lade,
  speichereStammbaum: kern.speichere,
  dateiUrl: (pfad: string) => `medien://${pfad}`,
}));

import { Zustand } from "../src/lib/zustand.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const kurz = (kennung: string, titel: string) => ({
  kennung,
  titel,
  typ: "lebewesen",
  unter: null,
  bild: null,
  bildmitte: null,
  stand: null,
  nur_spielleitung: false,
  teils_geheim: false,
  geaendert: "2026-01-01T00:00:00Z",
  beginn: null,
  ende: null,
  untereintraege: 0,
});

function baum(oberhaupt: string | null): Baumansicht {
  return {
    kennung: "baum00001",
    titel: "Stammbaum Müller",
    roh: { rahmen: "gewoehnlich-gold", oberhaupt, personen: [{ id: "anna00001", x: 0, y: 0 }, { id: "bert00001", x: 1000, y: 400 }] },
    familie: null,
    wappen: null,
    personen: [
      { id: "anna00001", titel: "Anna", platzhalter: false, artikel: kurz("anna00001", "Anna"), rahmen: "gewoehnlich-gold", eigener_rahmen: null, x: 0, y: 0, symbole: [], haus: null, im_papierkorb: false },
      { id: "bert00001", titel: "Bert", platzhalter: false, artikel: kurz("bert00001", "Bert"), rahmen: "gewoehnlich-gold", eigener_rahmen: null, x: 1000, y: 400, symbole: [], haus: null, im_papierkorb: false },
    ],
    linien: [],
    arten: [],
    verweise: [],
    baeume: [],
  } as unknown as Baumansicht;
}

function zustand(rolle: "admin" | "spieler") {
  const z = new Zustand();
  z.rolle = rolle;
  z.ansicht = "arbeit";
  return z;
}

const ebene = (c: HTMLElement) => (c.querySelector(".ebene") as HTMLElement).style.transform;
const bild = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
/** Wo Bert in der Mitte steht (die Fläche misst im Test 800 × 600). */
const BEI_BERT = "translate(-600px, -180px) scale(1)";

beforeEach(() => {
  vi.clearAllMocks();
  kern.speichere.mockResolvedValue(undefined);
});

describe("Familienoberhaupt", () => {
  it("setzt die Spielleitung am Zahnrad, mit Krone, und nimmt es mit Strg+Z zurück", async () => {
    kern.lade.mockResolvedValue(baum(null));
    const speichere = async (_b: string, _k: string, b: Stammbaum) => void kern.lade.mockResolvedValue(baum(b.oberhaupt ?? null));
    kern.speichere.mockImplementationOnce(speichere).mockImplementationOnce(speichere);
    const z = zustand("admin");
    render(MitSeite, { zustand: z, seite: "stammbaum:bereich1:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Bert: Rahmen, Linien und mehr" }));
    await fireEvent.click(screen.getByRole("button", { name: "Als Familienoberhaupt setzen" }));
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    expect((kern.speichere.mock.calls[0][2] as Stammbaum).oberhaupt).toBe("bert00001");
    await z.verlauf.zurueck();
    await waitFor(() => expect(kern.speichere).toHaveBeenCalledTimes(2));
    expect((kern.speichere.mock.calls[1][2] as Stammbaum).oberhaupt ?? null).toBeNull();
  });

  it("zeigt am Oberhaupt eine Krone", async () => {
    kern.lade.mockResolvedValue(baum("bert00001"));
    render(MitSeite, { zustand: zustand("admin"), seite: "stammbaum:bereich1:baum00001" });
    expect(await screen.findByLabelText("Familienoberhaupt")).toBeTruthy();
    expect(screen.getAllByLabelText("Familienoberhaupt")).toHaveLength(1);
  });

  it("öffnet für Spieler immer beim Oberhaupt, für die Spielleitung an der letzten Stelle", async () => {
    kern.lade.mockResolvedValue(baum("bert00001"));
    // Frisch geöffnet: auch die Spielleitung steht beim Oberhaupt.
    const erst = render(MitSeite, { zustand: zustand("admin"), seite: "stammbaum:bereich2:baum00001" });
    await screen.findByText("Bert");
    await bild();
    expect(ebene(erst.container)).toBe(BEI_BERT);
    // Die Spielleitung zoomt weg …
    await fireEvent.wheel(erst.container.querySelector(".flaeche")!, { deltaY: 100 });
    const weg = ebene(erst.container);
    expect(weg).not.toBe(BEI_BERT);
    erst.unmount();
    // … und findet den Baum so wieder.
    const wieder = render(MitSeite, { zustand: zustand("admin"), seite: "stammbaum:bereich2:baum00001" });
    await screen.findByText("Bert");
    await bild();
    expect(ebene(wieder.container)).toBe(weg);
    wieder.unmount();
    // Ein Spieler beginnt trotzdem beim Oberhaupt.
    const spieler = render(MitSeite, { zustand: zustand("spieler"), seite: "stammbaum:bereich2:baum00001" });
    await screen.findByText("Bert");
    await bild();
    expect(ebene(spieler.container)).toBe(BEI_BERT);
  });

  it("öffnet ohne Oberhaupt wie bisher", async () => {
    kern.lade.mockResolvedValue(baum(null));
    const { container } = render(MitSeite, { zustand: zustand("spieler"), seite: "stammbaum:bereich3:baum00001" });
    await screen.findByText("Bert");
    await bild();
    expect(ebene(container)).not.toBe(BEI_BERT);
    expect(screen.queryByLabelText("Familienoberhaupt")).toBeNull();
  });
});
