// 0.5.0, Schritt 1: das Band der Testversion, die Seite „Testwelt“ und das
// Testprotokoll. Was mit den Dateien geschieht, prüfen die Rust-Tests.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  starteTestweltNeu: vi.fn(async () => {}),
  fuehreTestauftragAus: vi.fn(async () => {}),
  brichTestauftragAb: vi.fn(async () => {}),
  ladeTestlaeufe: vi.fn(async () => []),
  ladeTestprotokoll: vi.fn(async () => ({ punkte: {}, sonstiges: "" })),
  speichereTestprotokoll: vi.fn(async () => {}),
}));
vi.mock("../src/App.svelte", async () => await import("./hilfen/Appstatt.svelte"));

import { brichTestauftragAb, fuehreTestauftragAus, ladeTestlaeufe, speichereTestprotokoll, starteTestweltNeu, type Testeintrag, type Teststand } from "../src/lib/kern";
import Testrahmen from "../src/testversion/Testrahmen.svelte";
import { groesse } from "../src/testversion/texte";

const kopie = { vom: "2026-12-22T15:40:00Z", dateien: 4706, bytes: 5 * 1024 ** 3 };
const leer: Teststand = { schritt: 1, version: "0.5.0-test.3", ordner: "C:/Test", quelle: "C:/Echt", auftrag: null, testwelt: null, anfang: null, offen: false };
const da: Teststand = { ...leer, testwelt: kopie, anfang: kopie, offen: true };
const knopf = (name: string) => screen.getByRole("button", { name });

beforeEach(() => vi.clearAllMocks());

describe("Testversion", () => {
  it("zeigt das Band über der App und lässt sich nicht wegklicken", async () => {
    render(Testrahmen, { stand: da });
    const band = screen.getByTestId("testband");
    expect(band.textContent).toContain("TESTVERSION");
    expect(band.textContent).toContain("Kopie der Welt vom 22.12.2026");
    expect(screen.getByTestId("app-statt")).toBeTruthy();
    expect(document.documentElement.style.getPropertyValue("--testband")).toBe("1.75rem");
  });

  it("legt die Testwelt erst nach einer Rückfrage an und öffnet sie danach", async () => {
    render(Testrahmen, { stand: leer });
    expect(screen.queryByTestId("app-statt")).toBeNull();
    expect(screen.getByText("C:/Echt")).toBeTruthy();
    expect(screen.getByText("C:/Test")).toBeTruthy();
    await fireEvent.click(knopf("Testwelt anlegen"));
    expect(fuehreTestauftragAus).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Ja, anlegen"));
    expect(fuehreTestauftragAus).toHaveBeenCalledWith("auffrischen");
    await waitFor(() => expect(starteTestweltNeu).toHaveBeenCalledWith(null));
  });

  it("ohne gefundene Welt lässt sich nichts anlegen", () => {
    render(Testrahmen, { stand: { ...leer, quelle: null } });
    expect((knopf("Testwelt anlegen") as HTMLButtonElement).disabled).toBe(true);
  });

  it("merkt bei offener Welt nur vor und startet neu, statt zu kopieren", async () => {
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    await fireEvent.click(screen.getByText("Zurücksetzen", { selector: "button" }));
    expect(screen.getByText(/Alles, was du in ihr geändert hast/)).toBeTruthy();
    await fireEvent.click(screen.getByText("Ja, zurücksetzen"));
    await waitFor(() => expect(starteTestweltNeu).toHaveBeenCalledWith("zuruecksetzen"));
    expect(fuehreTestauftragAus).not.toHaveBeenCalled();
  });

  it("erledigt einen wartenden Auftrag von selbst; ein Fehler lässt die alte Welt wählbar", async () => {
    vi.mocked(fuehreTestauftragAus).mockRejectedValueOnce({ art: "testwelt", meldung: "Die echte Welt hat sich geändert." });
    render(Testrahmen, { stand: { ...da, offen: false, auftrag: "auffrischen" } });
    await screen.findByText(/Die echte Welt hat sich geändert/);
    expect(starteTestweltNeu).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Vorhandene Testwelt öffnen"));
    expect(starteTestweltNeu).toHaveBeenCalledWith(null);
  });

  it("bricht auf Wunsch ab", async () => {
    vi.mocked(fuehreTestauftragAus).mockReturnValueOnce(new Promise(() => {}));
    render(Testrahmen, { stand: { ...da, offen: false, auftrag: "zuruecksetzen" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Abbrechen" }));
    expect(brichTestauftragAb).toHaveBeenCalled();
  });

  it("speichert das Testprotokoll von selbst", async () => {
    render(Testrahmen, { stand: { ...da, offen: false } });
    const gruppe = await screen.findByRole("group", { name: "Zurücksetzen" });
    await fireEvent.click(gruppe.querySelector(".nicht")!);
    await fireEvent.input(screen.getByLabelText("Notiz zu Zurücksetzen"), { target: { value: "dauert lange" } });
    await fireEvent.input(screen.getByLabelText("Was dir sonst auffällt"), { target: { value: "alles gut" } });
    await waitFor(() => expect(speichereTestprotokoll).toHaveBeenLastCalledWith({ punkte: { zuruecksetzen: { geht: false, notiz: "dauert lange" } }, sonstiges: "alles gut" }));
    await screen.findByText("Gespeichert.");
  });

  it("zeigt je Punkt, ob er wirklich gelaufen ist", async () => {
    const l = (was: string, ausgang: Testeintrag["ausgang"], angaben = "") => ({ id: was + ausgang, was, wann: "2026-12-22T17:00:00Z", ausgang, angaben });
    vi.mocked(ladeTestlaeufe).mockResolvedValueOnce([l("testfrage", "gescheitert", "Nicht gestartet: Der Auftrag könnte bis zu 0,01 $ kosten."), l("testfrage", "fertig", "Sonnet 5.6, 0,0003 $"), l("auffrischen", "abgebrochen")]);
    render(Testrahmen, { stand: { ...da, offen: false } });
    await waitFor(() => expect(screen.getByTestId("lauf-testfrage").textContent).toMatch(/Gelaufen am .*fertig\. Sonnet/));
    expect(screen.getByTestId("lauf-limit").textContent).toMatch(/Gelaufen am .*Nicht gestartet/);
    expect(screen.getByTestId("lauf-auffrischen").textContent).toMatch(/Noch nicht so gelaufen.*abgebrochen/s);
    const nie = screen.getByTestId("lauf-verbindung");
    expect(nie.textContent!.trim()).toBe("Noch nicht gelaufen");
    // Abhaken geht trotzdem, der Vermerk bleibt stehen.
    await fireEvent.click(screen.getByRole("group", { name: "Verbindung prüfen" }).querySelector(".geht")!);
    expect(nie.textContent!.trim()).toBe("Noch nicht gelaufen");
    expect(screen.queryByTestId("lauf-schluessel")).toBeNull();
  });

  it("nennt Größen lesbar", () => {
    expect([groesse(12), groesse(2048), groesse(5 * 1024 ** 3)]).toEqual(["12 Byte", "2 KB", "5 GB"]);
  });
});
