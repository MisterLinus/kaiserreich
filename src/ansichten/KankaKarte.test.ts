import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeKankastand: vi.fn(),
  ladePruefliste: vi.fn(),
  ladeKankavergleich: vi.fn(),
  entscheidePrueffall: vi.fn(),
  starteKankaImport: vi.fn(),
  waehleKankaAufbau: vi.fn(),
  waehleKankaZuordnung: vi.fn(),
  ladeKankabericht: vi.fn(),
  brecheKankaImportAb: vi.fn(),
}));

import KankaKarte from "./KankaKarte.svelte";
import {
  ladeKankastand,
  ladePruefliste,
  starteKankaImport,
  vergleicheZeilen,
  type Kankastand,
  type Prueffall,
} from "../lib/kern";

const bereit: Kankastand = { aufbau: true, zuordnung: true, letzter_import: null, export: null, artikel: 0, offen: 0, bericht: null };
const fall: Prueffall = { kennung: "kanka100", titel: "Anna", kategorie: "Lebewesen", art: "aenderung", datei: "artikel/Anna.md" };

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(ladeKankastand).mockResolvedValue(bereit);
  vi.mocked(ladePruefliste).mockResolvedValue([]);
});

describe("Kanka-Import", () => {
  it("lässt erst einlesen, wenn Aufbau und Zuordnung hinterlegt sind", async () => {
    vi.mocked(ladeKankastand).mockResolvedValue({ ...bereit, zuordnung: false });
    render(KankaKarte, { bereich: "b1" });
    expect(await screen.findByText("fehlt noch")).toBeTruthy();
    expect((screen.getByRole("button", { name: "Kanka-Export einlesen …" }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("startet den Import für diesen Arbeitsbereich", async () => {
    vi.mocked(starteKankaImport).mockResolvedValue(true);
    render(KankaKarte, { bereich: "b1" });
    const knopf = await screen.findByRole("button", { name: "Kanka-Export einlesen …" });
    await vi.waitFor(() => expect((knopf as HTMLButtonElement).disabled).toBe(false));
    await fireEvent.click(knopf);
    expect(starteKankaImport).toHaveBeenCalledWith("b1");
    expect(await screen.findByText("Schritt 1 von 5: Der jetzige Stand wird gesichert.")).toBeTruthy();
  });

  it("weist auf den Kanka-Abgleich hin, wenn Artikel warten", async () => {
    vi.mocked(ladePruefliste).mockResolvedValue([fall, { ...fall, kennung: "kanka101", titel: "Bert" }]);
    render(KankaKarte, { bereich: "b1" });
    expect(await screen.findByText("Kanka-Abgleich (2)")).toBeTruthy();
    expect(screen.getByText(/2 Artikel haben sich in Kanka geändert/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Kanka-Abgleich öffnen" })).toBeTruthy();
  });
});

describe("Zeilenvergleich", () => {
  it("markiert nur inhaltliche Unterschiede", () => {
    const v = vergleicheZeilen("<!--^ka0001-->\ngeaendert: 1\nGleich\nAlt", "<!--^ab12cd-->\ngeaendert: 2\nGleich\nNeu");
    expect(v.alt.filter((z) => z.anders).map((z) => z.text)).toEqual(["Alt"]);
    expect(v.neu.filter((z) => z.anders).map((z) => z.text)).toEqual(["Neu"]);
  });
});
