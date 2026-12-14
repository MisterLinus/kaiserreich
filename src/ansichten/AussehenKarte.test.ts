import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  speichereAussehen: vi.fn(),
  waehleHintergrund: vi.fn(),
  hintergrundUrl: vi.fn((a: { hintergrund_pfad: string | null }) => (a.hintergrund_pfad ? "http://asset.localhost/bild" : null)),
}));

import AussehenKarte from "./AussehenKarte.svelte";
import { speichereAussehen, waehleHintergrund, type Aussehen, type AussehenAntwort } from "../lib/kern";

const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false, rabe: "gold" };
const start: AussehenAntwort = { aussehen: standard, hintergrund_pfad: null, warnung: null };
const wurzel = document.documentElement;

beforeEach(() => {
  vi.resetAllMocks();
  wurzel.removeAttribute("data-design");
  wurzel.removeAttribute("data-sparmodus");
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

  it("schaltet den Sparmodus", async () => {
    render(AussehenKarte, { start });
    await fireEvent.click(screen.getByRole("switch", { name: /Sparmodus/ }));
    expect(wurzel.dataset.sparmodus).toBe("");
    expect(speichereAussehen).toHaveBeenCalledWith({ ...standard, sparmodus: true });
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
});
