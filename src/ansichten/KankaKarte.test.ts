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
  entscheidePrueffall,
  ladeKankastand,
  ladeKankavergleich,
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

  it("zeigt die Prüfliste, vergleicht und entscheidet je Punkt", async () => {
    vi.mocked(ladePruefliste).mockResolvedValue([fall]);
    vi.mocked(ladeKankavergleich).mockResolvedValue({ alt: "titel: Anna\nErste Fassung.", neu: "titel: Anna\nZweite Fassung." });
    vi.mocked(entscheidePrueffall).mockResolvedValue([]);
    render(KankaKarte, { bereich: "b1" });
    expect(await screen.findByText("Prüfliste (1)")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Vergleichen" }));
    const vergleich = await screen.findByTestId("kanka-vergleich");
    expect([...vergleich.querySelectorAll(".anders")].map((e) => e.textContent)).toEqual(["Erste Fassung.", "Zweite Fassung."]);
    await fireEvent.click(screen.getByRole("button", { name: "Behalten" }));
    expect(entscheidePrueffall).toHaveBeenCalledWith("b1", "kanka100", false);
    await vi.waitFor(() => expect(screen.queryByText("Prüfliste (1)")).toBeNull());
  });
});

describe("Zeilenvergleich", () => {
  it("markiert nur inhaltliche Unterschiede", () => {
    const v = vergleicheZeilen("<!--^ka0001-->\ngeaendert: 1\nGleich\nAlt", "<!--^ab12cd-->\ngeaendert: 2\nGleich\nNeu");
    expect(v.alt.filter((z) => z.anders).map((z) => z.text)).toEqual(["Alt"]);
    expect(v.neu.filter((z) => z.anders).map((z) => z.text)).toEqual(["Neu"]);
  });
});
