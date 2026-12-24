import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  speichereAussehen: vi.fn(),
  waehleHintergrund: vi.fn(),
  fuegeSchriftHinzu: vi.fn(),
  schriftUrl: vi.fn((a: { aussehen: { eigene_schrift?: string | null }; schrift_pfad?: string | null }) =>
    a.aussehen.eigene_schrift && a.schrift_pfad ? "http://medien.localhost/schrift" : null,
  ),
  hintergrundUrl: vi.fn((a: { hintergrund_pfad: string | null }) => (a.hintergrund_pfad ? "http://asset.localhost/bild" : null)),
}));

import AussehenKarte from "./AussehenKarte.svelte";
import { fuegeSchriftHinzu, speichereAussehen, waehleHintergrund, type Aussehen, type AussehenAntwort } from "../lib/kern";

const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false, rabe: "gold" };
const start: AussehenAntwort = { aussehen: standard, hintergrund_pfad: null, warnung: null };
const wurzel = document.documentElement;

beforeEach(() => {
  vi.resetAllMocks();
  wurzel.removeAttribute("data-design");
  wurzel.removeAttribute("style");
  vi.mocked(speichereAussehen).mockImplementation(async (aussehen) => ({ aussehen, hintergrund_pfad: null, warnung: null }));
});

describe("Aussehen einstellen", () => {
  it("wechselt das Design sofort und speichert es, Unbekanntes bleibt dabei erhalten", async () => {
    render(AussehenKarte, { start });
    await fireEvent.change(screen.getByLabelText("Design"), { target: { value: "hell" } });
    expect(wurzel.dataset.design).toBe("hell");
    expect(speichereAussehen).toHaveBeenCalledWith({ ...standard, design: "hell" });
  });

  it("stellt die Schriftgröße als Zahl ein", async () => {
    render(AussehenKarte, { start });
    await fireEvent.change(screen.getByLabelText("Schriftgröße"), { target: { value: "125" } });
    expect(speichereAussehen).toHaveBeenCalledWith({ ...standard, schriftgrad: 125 });
    expect(wurzel.style.getPropertyValue("--schriftgrad")).toBe("1.25");
  });

  it("erlaubt kleine Schrift bis 50 %", async () => {
    render(AussehenKarte, { start });
    await fireEvent.change(screen.getByLabelText("Schriftgröße"), { target: { value: "50" } });
    expect(speichereAussehen).toHaveBeenCalledWith({ ...standard, schriftgrad: 50 });
    expect(wurzel.style.getPropertyValue("--schriftgrad")).toBe("0.5");
  });

  it("schaltet die Texturen aus und lässt die übrige Gestaltung stehen (0.5.3)", async () => {
    render(AussehenKarte, { start: { ...start, aussehen: { ...standard, gestaltung: { zeilenabstand: 115 } } } });
    await fireEvent.click(screen.getByRole("switch", { name: /Texturen zeigen/ }));
    expect(speichereAussehen).toHaveBeenLastCalledWith({ ...standard, gestaltung: { zeilenabstand: 115, texturen_aus: true } });
    expect(document.documentElement.dataset.ohne).toContain("texturen");
  });

  it("zeigt die Fensterfarbe beim Ziehen und speichert erst beim Loslassen", async () => {
    render(AussehenKarte, { start });
    const farbe = screen.getByLabelText("Fensterfarbe");
    await fireEvent.input(farbe, { target: { value: "#3a5f8c" } });
    expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("#3a5f8c");
    expect(speichereAussehen).not.toHaveBeenCalled();
    await fireEvent.change(farbe);
    expect(speichereAussehen).toHaveBeenCalledWith({ ...standard, fensterfarbe: "#3a5f8c" });

    await fireEvent.click(screen.getByRole("button", { name: "Standardfarbe" }));
    expect(speichereAussehen).toHaveBeenLastCalledWith({ ...standard, fensterfarbe: null });
    expect(wurzel.style.getPropertyValue("--fensterfarbe")).toBe("");
  });

  it("wählt zwischen gemalter und gezeichneter Seitenleiste", async () => {
    render(AussehenKarte, { start });
    const wahl = screen.getByLabelText("Seitenleiste") as HTMLSelectElement;
    expect(wahl.value).toBe("gemalt");
    await fireEvent.change(wahl, { target: { value: "gezeichnet" } });
    expect(wurzel.dataset.seitenleiste).toBe("gezeichnet");
    expect(speichereAussehen).toHaveBeenLastCalledWith({ ...standard, seitenleiste: "gezeichnet" });
  });

  it("übernimmt ein gewähltes Hintergrundbild und entfernt es wieder", async () => {
    vi.mocked(waehleHintergrund).mockResolvedValue({
      aussehen: { ...standard, hintergrund: "Kaiserpalast.png" },
      hintergrund_pfad: "E:\\Daten\\hintergruende\\Kaiserpalast.png",
      warnung: null,
    });
    render(AussehenKarte, { start });
    expect(screen.queryByRole("button", { name: "Bild entfernen" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: /Hintergrundbild wählen/ }));
    expect((await screen.findByTestId("hintergrundname")).textContent).toContain("Kaiserpalast.png");
    expect(wurzel.style.getPropertyValue("--hintergrundbild")).toBe('url("http://asset.localhost/bild")');

    await fireEvent.click(screen.getByRole("button", { name: "Bild entfernen" }));
    expect(speichereAussehen).toHaveBeenCalledWith({ ...standard, hintergrund: null });
    expect(wurzel.style.getPropertyValue("--hintergrundbild")).toBe("");
  });

  it("ändert nichts, wenn die Bildauswahl abgebrochen wird", async () => {
    vi.mocked(waehleHintergrund).mockResolvedValue(null);
    render(AussehenKarte, { start });
    await fireEvent.click(screen.getByRole("button", { name: /Hintergrundbild wählen/ }));
    expect(screen.queryByTestId("hintergrundname")).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("zeigt Fehler beim Speichern und eine Warnung zur Einstellungsdatei", async () => {
    vi.mocked(speichereAussehen).mockRejectedValue({ art: "datei", meldung: "Der Stick ist schreibgeschützt." });
    render(AussehenKarte, { start: { ...start, warnung: "Die Einstellungsdatei ist nicht lesbar." } });
    expect(screen.getByRole("alert").textContent).toContain("nicht lesbar");
    await fireEvent.change(screen.getByLabelText("Design"), { target: { value: "dunkel" } });
    expect((await screen.findByRole("alert")).textContent).toContain("schreibgeschützt");
  });

  it("warnt vor dem Hochladen einer eigenen Schrift und bietet sie danach zur Wahl", async () => {
    vi.mocked(fuegeSchriftHinzu).mockResolvedValue({
      aussehen: { ...standard, eigene_schrift: "Fraktur.ttf" },
      hintergrund_pfad: null,
      schrift_pfad: "E:\\Daten\\schriften\\Fraktur.ttf",
      schriften: ["Fraktur.ttf"],
      warnung: null,
    });
    render(AussehenKarte, { start });
    await fireEvent.click(screen.getByRole("button", { name: "Eigene Schrift hochladen …" }));
    expect(screen.getByTestId("schrift-warnung").textContent).toContain("mit den Standardschriften getestet");
    expect(fuegeSchriftHinzu, "erst nach der Bestätigung").not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Verstanden, Datei wählen …" }));
    expect(fuegeSchriftHinzu).toHaveBeenCalled();
    await screen.findByTestId("schrift-hinweis");
    const wahl = screen.getByLabelText("Schrift") as HTMLSelectElement;
    expect(wahl.value).toBe("eigen:Fraktur.ttf");
    expect([...wahl.options].map((o) => o.textContent)).toContain("Eigene: Fraktur");
    expect(wurzel.style.getPropertyValue("--schrift-eigen")).toContain("Kaiserreich Eigene Schrift");
    expect(document.getElementById("eigene-schrift")?.textContent).toContain("@font-face");

    await fireEvent.change(wahl, { target: { value: "serife" } });
    expect(speichereAussehen).toHaveBeenLastCalledWith({ ...standard, schrift: "serife", eigene_schrift: null });
    expect(wurzel.style.getPropertyValue("--schrift-eigen")).toBe("");
  });

  it("bricht das Hochladen ab, ohne etwas zu ändern", async () => {
    render(AussehenKarte, { start });
    await fireEvent.click(screen.getByRole("button", { name: "Eigene Schrift hochladen …" }));
    await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    expect(screen.queryByTestId("schrift-warnung")).toBeNull();
    expect(fuegeSchriftHinzu).not.toHaveBeenCalled();
  });
});
