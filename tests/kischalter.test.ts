// 0.5.0, Schritt 8: der Schalter der KI in der gewöhnlichen App. Wer sie
// benutzen darf, entscheidet der Kern; das prüfen die Rust-Tests.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeKistand: vi.fn(),
  entferneKischluessel: vi.fn(),
  ladeKimessstand: vi.fn(),
  ladeKischalter: vi.fn(),
  schalteKi: vi.fn(),
  ladeKizaehler: vi.fn(),
  setzeGemeinsamesLimit: vi.fn(),
  setzeKilimits: vi.fn(),
  stelleKitestfrage: vi.fn(),
}));

import KiKarte from "../src/ansichten/KiKarte.svelte";
import * as kern from "../src/lib/kern";
import { kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import Hauptmenue from "../src/rahmen/Hauptmenue.svelte";
import Tableiste from "../src/rahmen/Tableiste.svelte";
import Einstellungen from "../src/seiten/Einstellungen.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const D = 1_000_000_000;
const stand: kern.Kistand = {
  gesperrt: null,
  schluessel: "WXYZ",
  unlesbar: false,
  modelle: [{ id: "s", name: "Sonnet", eingabe: "2,00 $", ausgabe: "10,00 $" }],
  preisstand: "2026-12-22",
  testfrage: "Wie viele Monate hat ein Jahr?",
  kosten: { limits: { monat: 70 * D, auftrag: D }, verbraucht: 0, reserviert: 0, frei: 70 * D, hinweis: null, eintraege: [] },
  profile: {},
  hoechstes_monatslimit: 70 * D,
  hoechstes_auftragslimit: D,
};
const zaehler: kern.Kizaehler = { stand: { limit: 70 * D, verbraucht: 0, reserviert: 0, frei: 70 * D }, hier: 0, anderswo: 0, hinweis: null, problem: null };
const aus: kern.Kischalter = { sichtbar: true, an: false, schluessel: false, hindernis: null };
const an: kern.Kischalter = { ...aus, an: true, schluessel: true };

const admin = (ki = false) => {
  const z = new Zustand();
  z.rolle = "admin";
  z.info = { ki } as Zustand["info"];
  return z;
};

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(kern.ladeKistand).mockResolvedValue(stand);
  vi.mocked(kern.ladeKizaehler).mockResolvedValue(zaehler);
  vi.mocked(kern.ladeKischalter).mockResolvedValue(aus);
});

describe("Wer den Schalter der KI sieht", () => {
  it("fragt nur für die angemeldete Spielleitung der gewöhnlichen App", async () => {
    const spieler = admin();
    spieler.rolle = "spieler";
    const ansicht = admin();
    ansicht.schutz = { ansicht: { name: "Anna" } } as never;
    const gesperrt = admin();
    gesperrt.schutz = { gesperrt: true } as never;
    for (const z of [spieler, ansicht, gesperrt, admin(true), new Zustand()]) {
      // Selbst ein Rest von vorher zeigt nichts.
      z.kischalter = an;
      if (!z.info?.ki) expect([z.mitKi, z.mitKischalter]).toEqual(z.info ? [false, false] : [true, true]);
      await z.ladeKischalter();
      expect(z.kischalter).toBeNull();
    }
    expect(kern.ladeKischalter).not.toHaveBeenCalled();
  });

  it("zeigt aus nur den Schalter und an die ganze KI", async () => {
    const z = admin();
    expect([z.mitKi, z.mitKischalter]).toEqual([false, false]);
    await z.ladeKischalter();
    expect([z.mitKi, z.mitKischalter]).toEqual([false, true]);
    vi.mocked(kern.ladeKischalter).mockResolvedValue(an);
    await z.ladeKischalter();
    expect([z.mitKi, z.mitKischalter]).toEqual([true, true]);
    // Der Server ist weg, oder der Kern lehnt ab.
    vi.mocked(kern.ladeKischalter).mockResolvedValue({ ...an, sichtbar: false, schluessel: false });
    await z.ladeKischalter();
    expect([z.mitKi, z.mitKischalter]).toEqual([false, false]);
    z.kischalter = an;
    vi.mocked(kern.ladeKischalter).mockRejectedValue({ art: "nur_spielleitung", meldung: "nein" });
    await z.ladeKischalter();
    expect([z.mitKi, z.mitKischalter]).toEqual([false, false]);
  });

  it("nennt die KI auch in gemerkten Tabs nur, wer sie benutzen darf", () => {
    const ansicht = admin(true);
    ansicht.schutz = { ansicht: { name: "Anna" } } as never;
    for (const [z, sichtbar] of [[admin(true), true], [admin(), false], [ansicht, false]] as const) {
      z.begonnen = true;
      z.flaeche.bringe(kiseite("welt", ""));
      z.flaeche.bringe(kiseite("welt", "profil-chronist"));
      for (const [komponente, eigenschaften] of [[Tableiste, { index: 0 }], [Hauptmenue, {}]] as const) {
        const { container, unmount } = render(MitKomponente, { zustand: z, komponente, eigenschaften });
        expect(container.innerHTML.includes("KI-")).toBe(sichtbar);
        unmount();
      }
    }
  });

  it("nimmt eine Antwort von früher nicht mehr an", async () => {
    const z = admin();
    let spaet!: (s: kern.Kischalter) => void;
    vi.mocked(kern.ladeKischalter).mockReturnValueOnce(new Promise((r) => (spaet = r)));
    const alt = z.ladeKischalter();
    await z.ladeKischalter();
    spaet(an);
    await alt;
    expect(z.mitKi).toBe(false);
  });

  it("steht in den Einstellungen nur, wenn der Kern ihn anbietet", async () => {
    vi.mocked(kern.ladeKischalter).mockResolvedValue({ ...aus, sichtbar: false });
    const ohne = render(MitKomponente, { zustand: admin(), komponente: Einstellungen });
    await waitFor(() => expect(kern.ladeKischalter).toHaveBeenCalled());
    expect(ohne.container.querySelector('[data-kategorie="ki"]')).toBeNull();
    ohne.unmount();
    vi.mocked(kern.ladeKischalter).mockResolvedValue(aus);
    const z = admin();
    const mit = render(MitKomponente, { zustand: z, komponente: Einstellungen });
    await waitFor(() => expect(mit.container.querySelector('[data-kategorie="ki"]')).toBeTruthy());
    await fireEvent.click(mit.container.querySelector('[data-kategorie="ki"]')!);
    await screen.findByRole("switch", { name: /KI benutzen/ });
    // Fällt die Kategorie weg, während sie offen ist, bleibt keine leere Seite.
    z.kischalter = null;
    await waitFor(() => expect(mit.container.querySelector('[data-kategorie="aussehen"]')!.getAttribute("aria-current")).toBe("page"));
    expect(screen.queryByRole("switch", { name: /KI benutzen/ })).toBeNull();
  });
});

describe("Die KI-Karte der gewöhnlichen App", () => {
  const schalter = () => screen.getByRole("switch", { name: /KI benutzen/ }) as HTMLInputElement;

  it("zeigt aus nur den Schalter und lädt nichts", async () => {
    render(KiKarte, { schalter: aus });
    expect(schalter().checked).toBe(false);
    expect(screen.queryByText("Schlüssel zu Claude")).toBeNull();
    expect(screen.queryByRole("button", { name: /entfernen/ })).toBeNull();
    expect(kern.ladeKistand).not.toHaveBeenCalled();
    expect(kern.ladeKizaehler).not.toHaveBeenCalled();
  });

  it("schaltet ein und zeigt dann alles ohne Messung, Probelauf und Testversion", async () => {
    vi.mocked(kern.schalteKi).mockResolvedValue(an);
    const onschalter = vi.fn();
    const { rerender, container } = render(KiKarte, { schalter: aus, onschalter });
    await fireEvent.click(schalter());
    await waitFor(() => expect(onschalter).toHaveBeenCalledWith(an));
    expect(kern.schalteKi).toHaveBeenCalledWith(true);
    await rerender({ schalter: an, onschalter });
    await screen.findByText("Schlüssel zu Claude");
    screen.getByText(/im Bereich „Kaiserreich“ an/);
    expect((await screen.findByTestId("ki-frei")).textContent).toContain("70,00");
    expect(container.textContent).not.toMatch(/Testversion|Testwelt|Messung|Probelauf/);
    expect(kern.ladeKimessstand).not.toHaveBeenCalled();
    // In einem anderen Fenster ausgeschaltet: Hier bleibt nichts stehen.
    await rerender({ schalter: aus, onschalter });
    expect(screen.queryByText("Schlüssel zu Claude")).toBeNull();
  });

  it("springt zurück, wenn der Kern ablehnt", async () => {
    vi.mocked(kern.schalteKi).mockRejectedValue({ art: "ki", meldung: "Es läuft noch ein Auftrag." });
    render(KiKarte, { schalter: an });
    await fireEvent.click(schalter());
    await screen.findByText(/Es läuft noch ein Auftrag/);
    expect(schalter().checked).toBe(true);
  });

  it("sagt, warum er sich nicht umlegen lässt", () => {
    render(KiKarte, { schalter: { ...aus, hindernis: "Dein Datenordner enthält den Ordner." } });
    expect(schalter().disabled).toBe(true);
    screen.getByText(/Dein Datenordner enthält/);
  });

  it("sendet keine Testfrage, solange die App nichts senden darf", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue({ ...stand, gesperrt: "Der Kostenzähler fehlt noch." });
    render(KiKarte, { schalter: an });
    await screen.findByText(/Der Kostenzähler fehlt noch/);
    expect((screen.getByRole("button", { name: "Testfrage senden" }) as HTMLButtonElement).disabled).toBe(true);
    expect((screen.getByRole("button", { name: "Verbindung prüfen" }) as HTMLButtonElement).disabled).toBe(false);
  });

  it("entfernt den Schlüssel von diesem PC, an und aus, erst nach einer Rückfrage", async () => {
    vi.mocked(kern.entferneKischluessel).mockResolvedValue({ ...stand, schluessel: null });
    for (const s of [an, { ...an, an: false }]) {
      vi.mocked(kern.entferneKischluessel).mockClear();
      const onschalter = vi.fn();
      const { unmount } = render(KiKarte, { schalter: s, onschalter });
      await fireEvent.click(await screen.findByRole("button", { name: "Schlüssel von diesem PC entfernen" }));
      expect(kern.entferneKischluessel).not.toHaveBeenCalled();
      await fireEvent.click(screen.getByRole("button", { name: "Ja, Schlüssel entfernen" }));
      await screen.findByText(/Der Schlüssel ist von diesem PC gelöscht/);
      expect(onschalter).toHaveBeenCalledWith({ ...s, schluessel: false });
      unmount();
    }
  });

  it("lässt auch einen Schlüssel entfernen, den Windows nicht öffnet", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue({ ...stand, schluessel: null, unlesbar: true });
    render(KiKarte, { schalter: an });
    await screen.findByText(/dieses Windows-Konto kann ihn nicht öffnen/);
    screen.getByRole("button", { name: "Schlüssel von diesem PC entfernen" });
  });
});

describe("Der gemeinsame Zähler", () => {
  const feld = (name: RegExp) => screen.getByLabelText(name) as HTMLInputElement;
  const text = async (id: string) => (await screen.findByTestId(id)).textContent;
  const beide: kern.Kizaehler = { stand: { limit: 60 * D, verbraucht: 31 * D, reserviert: D, frei: 28 * D }, hier: 11 * D, anderswo: 20 * D, hinweis: 30 * D, problem: null };

  it("trennt diesen PC von den anderen und warnt nach dem gemeinsamen Limit", async () => {
    vi.mocked(kern.ladeKizaehler).mockResolvedValue(beide);
    render(KiKarte, { schalter: an });
    expect(await text("ki-verbraucht")).toContain("31,00");
    expect([await text("ki-hier"), await text("ki-anderswo")]).toEqual(["11,00\u00a0$", "20,00\u00a0$"]);
    expect(await text("ki-frei")).toBe("28,00\u00a0$ von 60,00\u00a0$");
    screen.getByText(/schon mehr als 30,00/);
    expect(feld(/Limit im Monat für alle PCs/).value).toBe("60,00");
  });

  it("wartet mit nichts auf einen langsamen Server", async () => {
    let antworte!: (z: kern.Kizaehler) => void;
    vi.mocked(kern.ladeKizaehler).mockReturnValue(new Promise((r) => (antworte = r)));
    render(KiKarte, { schalter: an });
    await screen.findByRole("button", { name: "Der Server wird gefragt …" });
    expect((screen.getByRole("button", { name: "Testfrage senden" }) as HTMLButtonElement).disabled).toBe(false);
    expect(feld(/Limit im Monat für alle PCs/).disabled).toBe(true);
    await fireEvent.input(feld(/Limit je Auftrag/), { target: { value: "0,5" } });
    antworte(beide);
    await screen.findByRole("button", { name: "Aktualisieren" });
    expect(feld(/Limit je Auftrag/).value).toBe("0,5");
    expect(feld(/Limit im Monat für alle PCs/).disabled).toBe(false);
  });

  it("sagt, was fehlt, und fragt auf Knopfdruck noch einmal", async () => {
    vi.mocked(kern.ladeKizaehler).mockResolvedValue({ stand: null, hier: 0, anderswo: 0, hinweis: null, problem: "Dein Server ist nicht erreichbar." });
    render(KiKarte, { schalter: an });
    await screen.findByText("Dein Server ist nicht erreichbar.");
    expect(screen.queryByTestId("ki-frei")).toBeNull();
    // Ohne den Zähler geht nichts hinaus: Der Knopf ist grau und sagt, warum.
    const senden = screen.getByRole("button", { name: "Testfrage senden" }) as HTMLButtonElement;
    expect(senden.disabled).toBe(true);
    screen.getByText(/Ohne ihn startet kein Auftrag/);
    // Das leere, gesperrte Feld sagt, wo sein Wert steht.
    expect(feld(/Limit im Monat für alle PCs/).placeholder).toBe("Steht auf dem Server");
    vi.mocked(kern.ladeKizaehler).mockResolvedValue(beide);
    await fireEvent.click(screen.getByRole("button", { name: "Aktualisieren" }));
    expect(await text("ki-frei")).toContain("28,00");
    expect(screen.queryByText("Dein Server ist nicht erreichbar.")).toBeNull();
    expect(senden.disabled).toBe(false);
  });

  it("stellt das Monatslimit auf dem Server und das je Auftrag hier", async () => {
    vi.mocked(kern.ladeKizaehler).mockResolvedValue(beide);
    vi.mocked(kern.setzeKilimits).mockImplementation(async (limits) => ({ ...stand, kosten: { ...stand.kosten, limits } }));
    vi.mocked(kern.setzeGemeinsamesLimit).mockResolvedValue({ ...beide, stand: { ...beide.stand!, limit: 40 * D } });
    render(KiKarte, { schalter: an });
    await text("ki-frei");
    const speichere = () => fireEvent.click(screen.getByRole("button", { name: "Limits speichern" }));
    await fireEvent.input(feld(/Limit je Auftrag/), { target: { value: "0,5" } });
    await speichere();
    await screen.findByText(/Limits gelten ab sofort/);
    // Das Buch auf dem PC bleibt bei seiner Obergrenze.
    expect(kern.setzeKilimits).toHaveBeenCalledWith({ monat: 70 * D, auftrag: D / 2 });
    expect(kern.setzeGemeinsamesLimit).not.toHaveBeenCalled();
    await fireEvent.input(feld(/Limit im Monat für alle PCs/), { target: { value: "40" } });
    await speichere();
    await waitFor(() => expect(feld(/Limit im Monat für alle PCs/).value).toBe("40,00"));
    expect(kern.setzeGemeinsamesLimit).toHaveBeenCalledWith(40 * D);
    vi.mocked(kern.setzeGemeinsamesLimit).mockRejectedValue({ art: "ki", meldung: "Dein Server ist nicht erreichbar." });
    await fireEvent.input(feld(/Limit im Monat für alle PCs/), { target: { value: "30" } });
    await speichere();
    await screen.findByText(/Das Limit im Monat ist nicht geändert\. Dein Server/);
  });

  it("fragt nach einer Testfrage neu, in der Testversion nie", async () => {
    vi.mocked(kern.stelleKitestfrage).mockResolvedValue({ text: "Zwölf.", ende: "fertig", modell: "s", kosten: 1, hoechstens: 2 });
    const { unmount } = render(KiKarte, { schalter: an });
    await fireEvent.click(await screen.findByRole("button", { name: "Testfrage senden" }));
    await waitFor(() => expect(kern.ladeKizaehler).toHaveBeenCalledTimes(2));
    unmount();
    vi.mocked(kern.ladeKizaehler).mockClear();
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 3 * D, vorschau: null, berichte: [] });
    render(KiKarte);
    await screen.findByText("Schlüssel zu Claude");
    expect(kern.ladeKizaehler).not.toHaveBeenCalled();
    expect(screen.queryByText(/alle PCs/)).toBeNull();
  });
});

describe("Ohne Server oder Schutz", () => {
  const rest: kern.Kischalter = { ...aus, sichtbar: false, schluessel: true };

  it("bleibt nur der Knopf, der den Schlüssel entfernt", async () => {
    const z = admin();
    vi.mocked(kern.ladeKischalter).mockResolvedValue(rest);
    await z.ladeKischalter();
    expect([z.mitKi, z.mitKischalter]).toEqual([false, true]);
    z.schutz = { ansicht: { name: "Anna" } } as never;
    expect(z.mitKischalter).toBe(false);

    vi.mocked(kern.entferneKischluessel).mockResolvedValue(null);
    render(KiKarte, { schalter: rest });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(kern.ladeKistand).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Schlüssel von diesem PC entfernen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Ja, Schlüssel entfernen" }));
    await screen.findByText(/Der Schlüssel ist von diesem PC gelöscht/);
    expect(screen.queryByRole("button")).toBeNull();
  });
});
