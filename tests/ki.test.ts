// 0.5.0, Schritt 2: die Seite „KI: Zugang und Kosten“. Was hinausgeht und
// was es kostet, prüfen die Rust-Tests.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  ladeKistand: vi.fn(),
  speichereKischluessel: vi.fn(),
  entferneKischluessel: vi.fn(),
  setzeKilimits: vi.fn(),
  pruefeKiverbindung: vi.fn(),
  stelleKitestfrage: vi.fn(),
  machKiprobelauf: vi.fn(),
  ladeKimessstand: vi.fn(),
  messeKi: vi.fn(),
}));

import KiKarte from "../src/ansichten/KiKarte.svelte";
import * as kern from "../src/lib/kern";
import { ausDollar, inDollar } from "../src/lib/ki";

const D = 1_000_000_000;
const ohne: kern.Kistand = {
  schluessel: null,
  unlesbar: false,
  modelle: [
    { id: "s", name: "Sonnet", eingabe: "2,00 $", ausgabe: "10,00 $" },
    { id: "h", name: "Haiku", eingabe: "0,10 $", ausgabe: "0,50 $" },
  ],
  preisstand: "2026-12-22",
  testfrage: "Wie viele Monate hat ein Jahr?",
  kosten: { limits: { monat: 20 * D, auftrag: D }, verbraucht: 0, reserviert: 0, frei: 20 * D, hinweis: null, eintraege: [] },
  profile: { "wiki-lektor": "Wiki-Lektor", chronist: "Der Chronist von Ebrunn" },
  hoechstes_monatslimit: 20 * D,
  hoechstes_auftragslimit: D,
};
const mit: kern.Kistand = { ...ohne, schluessel: "WXYZ" };
const knopf = (name: string) => screen.getByRole("button", { name }) as HTMLButtonElement;

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(kern.ladeKistand).mockResolvedValue(ohne);
  vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 3 * D, vorschau: null, berichte: [] });
});

describe("KI: Zugang und Kosten", () => {
  it("nimmt den Schlüssel an und zeigt danach nur vier Zeichen", async () => {
    vi.mocked(kern.speichereKischluessel).mockResolvedValue(mit);
    render(KiKarte);
    const feld = (await screen.findByLabelText("Schlüssel einfügen")) as HTMLInputElement;
    expect([feld.type, feld.getAttribute("autocomplete")]).toEqual(["password", "off"]);
    expect(knopf("Testfrage senden").disabled).toBe(true);
    await fireEvent.input(feld, { target: { value: "geheim-WXYZ" } });
    await fireEvent.click(knopf("Speichern"));
    await screen.findByText("WXYZ");
    expect(kern.speichereKischluessel).toHaveBeenCalledWith("geheim-WXYZ");
    expect((screen.getByLabelText("Durch einen neuen ersetzen") as HTMLInputElement).value).toBe("");
    expect(document.body.innerHTML).not.toContain("geheim");
    expect(knopf("Testfrage senden").disabled).toBe(false);
  });

  it("leert das Feld auch, wenn der Schlüssel nicht passt", async () => {
    vi.mocked(kern.speichereKischluessel).mockRejectedValue({ art: "testwelt", meldung: "Das ist kein Schlüssel." });
    render(KiKarte);
    const feld = (await screen.findByLabelText("Schlüssel einfügen")) as HTMLInputElement;
    await fireEvent.input(feld, { target: { value: "geheim" } });
    await fireEvent.click(knopf("Speichern"));
    await screen.findByText(/Das ist kein Schlüssel/);
    expect(feld.value).toBe("");
  });

  it("entfernt den Schlüssel erst nach einer Rückfrage", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue(mit);
    vi.mocked(kern.entferneKischluessel).mockResolvedValue(ohne);
    render(KiKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Entfernen" }));
    expect(kern.entferneKischluessel).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Ja, Schlüssel entfernen"));
    await screen.findByText("Noch keiner eingetragen.");
  });

  it("sendet die Testfrage mit dem gewählten Modell und nennt den Preis", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue(mit);
    vi.mocked(kern.stelleKitestfrage).mockResolvedValue({ text: "Zwölf.", ende: "fertig", modell: "s", kosten: 202_000, hoechstens: 9_000_000 });
    render(KiKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Testfrage senden" }));
    await screen.findByText(/Sonnet antwortet: „Zwölf.“ Gekostet hat das 0,0003 \$/);
    expect(kern.stelleKitestfrage).toHaveBeenCalledWith("s");
    expect(kern.ladeKistand).toHaveBeenCalledTimes(2);
  });

  it("schreibt die Antwort dem Modell zu, das geantwortet hat, nicht dem gerade gewählten", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue(mit);
    let antworte!: (a: kern.Kitestantwort) => void;
    vi.mocked(kern.stelleKitestfrage).mockReturnValue(new Promise((r) => (antworte = r)));
    render(KiKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Testfrage senden" }));
    await fireEvent.change(screen.getByLabelText("Modell"), { target: { value: "h" } });
    antworte({ text: "Zwölf.", ende: "fertig", modell: "s", kosten: 202_000, hoechstens: 9_000_000 });
    await screen.findByText(/Sonnet antwortet: „Zwölf.“/);
    expect(screen.queryByText(/Haiku antwortet/)).toBeNull();
  });

  it("nennt Aufträge in der Liste der Kosten beim Namen", async () => {
    const eintrag = (id: string, zweck: string) => ({ id, wann: "2026-12-22T18:00:00Z", zweck, modell: "s", ausgang: "fertig" as const, hoechstens: D, kosten: D });
    vi.mocked(kern.ladeKistand).mockResolvedValue({ ...mit, kosten: { ...mit.kosten, eintraege: [eintrag("1", "profil:wiki-lektor"), eintrag("2", "Messung"), eintrag("3", "Testfrage"), eintrag("4", "profil:chronist"), eintrag("5", "profil:frueher-da")] } });
    render(KiKarte);
    await screen.findByRole("cell", { name: "Wiki-Lektor" });
    screen.getByRole("cell", { name: "Messung" });
    screen.getByRole("cell", { name: "Testfrage" });
    // Der Name aus dem Profil, nicht aus der Kennung gebaut.
    screen.getByRole("cell", { name: "Der Chronist von Ebrunn" });
    screen.getByRole("cell", { name: "frueher-da" });
    expect(screen.queryByText(/profil:/)).toBeNull();
  });

  it("nennt eine Antwort, die nicht passt, nicht zu gebrauchen", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue(mit);
    for (const ende of ["form_verfehlt", "unerwartet"] as const) {
      vi.mocked(kern.stelleKitestfrage).mockResolvedValue({ text: "", ende, modell: "s", kosten: 202_000, hoechstens: 9_000_000 });
      const { unmount } = render(KiKarte);
      await fireEvent.click(await screen.findByRole("button", { name: "Testfrage senden" }));
      await screen.findByText(/nicht zu gebrauchen\. Gekostet hat das/);
      unmount();
    }
  });

  it("zeigt den Messknopf ganz oben, mit eigenem Deckel und Vorschau", async () => {
    const vorschau = { anbieter: "Claude", modell: "Sonnet", auftraege: 5, artikel: 40, mit_geheimem: 4, hoechstens: D / 2, erster_hoechstens: D / 10, einzeln: [], abdruck: "abc" };
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 3 * D, vorschau, berichte: [] });
    vi.mocked(kern.messeKi).mockRejectedValue({ art: "ki", meldung: "noch nicht gebaut" });
    const { unmount } = render(KiKarte);
    await screen.findByText(/5 Aufträge mit zusammen 40 Artikeln, davon 4 mit Geheimem, höchstens 0,50/);
    expect(knopf("Messung starten").disabled, "ohne Schlüssel").toBe(true);
    unmount();
    vi.mocked(kern.ladeKistand).mockResolvedValue(mit);
    const zweite = render(KiKarte);
    await waitFor(() => expect(knopf("Messung starten").disabled).toBe(false));
    expect(zweite.container.querySelector("h2")!.textContent).toBe("Messung");
    expect(screen.getByText(/Für alle Messungen zusammen gibt es 3/)).toBeTruthy();
    await fireEvent.click(knopf("Messung starten"));
    await screen.findByText(/noch nicht gebaut/);
    expect(kern.messeKi).toHaveBeenCalledWith("abc");
  });

  it("zeigt den Grund, wenn ein Limit den Auftrag aufhält, und bleibt bedienbar", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue(mit);
    vi.mocked(kern.stelleKitestfrage).mockRejectedValue({ art: "ki", meldung: "Das Monatslimit reicht nicht." });
    render(KiKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Testfrage senden" }));
    await screen.findByText(/Das Monatslimit reicht nicht/);
    expect(knopf("Testfrage senden").disabled).toBe(false);
  });

  it("setzt Limits und lehnt Unlesbares gleich ab", async () => {
    vi.mocked(kern.setzeKilimits).mockResolvedValue({ ...ohne, kosten: { ...ohne.kosten, limits: { monat: 5 * D, auftrag: D / 1000 } } });
    render(KiKarte);
    const monat = await screen.findByLabelText(/Limit im Monat/);
    await fireEvent.input(monat, { target: { value: "viel" } });
    await fireEvent.click(knopf("Limits speichern"));
    await screen.findByText(/Schreibe Beträge wie/);
    expect(kern.setzeKilimits).not.toHaveBeenCalled();
    await fireEvent.input(monat, { target: { value: "5" } });
    await fireEvent.input(screen.getByLabelText(/Limit je Auftrag/), { target: { value: "0,001" } });
    await fireEvent.click(knopf("Limits speichern"));
    await waitFor(() => expect(kern.setzeKilimits).toHaveBeenCalledWith({ monat: 5 * D, auftrag: D / 1000 }));
  });

  it("zeigt jeden Fall des Probelaufs, auch einen unerwarteten", async () => {
    vi.mocked(kern.machKiprobelauf).mockResolvedValue([
      { was: "Antwort", meldung: "da", gut: true },
      { was: "Limit", meldung: "fehlt", gut: false },
    ]);
    render(KiKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Probelauf starten" }));
    await screen.findByText(/1 von 2 Fällen/);
    expect(screen.getByText(/nicht wie erwartet/)).toBeTruthy();
  });

  it("rechnet Beträge hin und zurück", () => {
    expect([inDollar(0), inDollar(202_000), inDollar(12.5 * D), inDollar(100_000_000), inDollar(19_999_798_000, true)].map((t) => t.replace("\u00a0", " "))).toEqual(["0,00 $", "0,0003 $", "12,50 $", "0,10 $", "19,99 $"]);
    expect([ausDollar("5"), ausDollar("0,001"), ausDollar("1.5 $"), ausDollar("1.000,5"), ausDollar("-1"), ausDollar("")]).toEqual([5 * D, D / 1000, 1.5 * D, null, null, null]);
  });
});
