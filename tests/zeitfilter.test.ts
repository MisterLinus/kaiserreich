// Abnahme Phase 3, Schritt 5: das Weltjahr oben im Wiki, blasse und
// ausgeblendete Teile, Hinweise an Artikeln, das Alter im gewählten Jahr,
// der Stempel „zeitlos“, gemerkte Suchen und die Gegenwart, die bei einer
// Ablehnung zurückspringt. Alle Daten sind erfunden.
// Seit E-080 ist der Zeitfilter abgeschaltet: Geprüft wird, dass keine Seite
// Leiste oder Häkchen zeigt; Leiste und Anzeige werden trotzdem weiter
// geprüft, damit sie beim Einschalten stimmen.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Ansicht, Arbeitsbereich, Kurz, Uebersicht, Weltjahr, Weltwahl } from "../src/lib/kern";

const kern = vi.hoisted(() => ({
  setzeWeltjahr: vi.fn(),
  ladeWeltjahr: vi.fn(),
  speichereWikieinstellungen: vi.fn(),
  sucheImWiki: vi.fn(),
  ladeArtikelansicht: vi.fn(),
}));

const uebersicht: Uebersicht = {
  kategorien: [{ kennung: "welt", name: "Welt", anzahl: 2, ohne_unter: 0, ausgeblendet: false, unter: [{ name: "Orte", anzahl: 2 }] }],
  ohne_kategorie: 0,
  gesamt: 2,
  staende: [],
  unlesbar: 0,
  kalender: [{ kennung: "grund0001", titel: "Grundkalender", nur_spielleitung: false }],
  standardkalender: "grund0001",
};

const kurz = (kennung: string, titel: string, zeithinweis: string | null = null): Kurz => ({
  kennung,
  titel,
  typ: "welt",
  unter: "Orte",
  bild: null,
  bildmitte: null,
  stand: null,
  nur_spielleitung: false,
  teils_geheim: false,
  geaendert: "2026-12-01T10:00:00Z",
  beginn: null,
  ende: null,
  untereintraege: 0,
  zeithinweis,
});

function ansicht(extra: Partial<Ansicht>): Ansicht {
  return {
    kennung: "burg00001",
    titel: "Burg",
    typ: "welt",
    kategorie: "Welt",
    unter: "Orte",
    stand: null,
    nur_spielleitung: false,
    bild: null,
    bildmitte: null,
    kopfbild: null,
    tags: [],
    pfad: [],
    zeit: [],
    felder: [],
    beziehungen: [],
    absaetze: [],
    inhalt: [],
    untereintraege: [],
    karten: [],
    erwaehnungen: [],
    erstellt: "2026-12-01T10:00:00Z",
    geaendert: "2026-12-01T10:00:00Z",
    ...extra,
  };
}

const jahr = (wahl: Weltwahl): Weltjahr => ({
  wahl,
  zeit: wahl.text ? { anfang: 1, ende: 2, text: `${wahl.text} n.d.g.K`, blass: wahl.blass, ausblenden: wahl.ausblenden } : null,
  gegenwart: "22. G3 1252 n.d.g.K",
});

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => uebersicht),
  ladeWeltjahr: kern.ladeWeltjahr,
  setzeWeltjahr: kern.setzeWeltjahr,
  ladeArtikelansicht: kern.ladeArtikelansicht,
  ladeWikiliste: vi.fn(async () => ({
    kacheln: [
      { artikel: kurz("burg00001", "Burg"), gehoert_zu: null, kinder: [] },
      { artikel: kurz("neust0001", "Neustadt", "entstanden 1260 n.d.g.K"), gehoert_zu: null, kinder: [] },
    ],
    gesamt: 2,
    artikel: 2,
    seite: 1,
    seiten: 1,
  })),
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: kern.sucheImWiki,
  speichereWikieinstellungen: kern.speichereWikieinstellungen,
}));

import { Zustand } from "../src/lib/zustand.svelte";
import { weltjahr } from "../src/lib/wiki.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import Weltjahrleiste from "../src/ansichten/Weltjahrleiste.svelte";
import { ZEITFILTER_AN } from "../src/lib/wiki.svelte";

function zustand() {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.bereiche = [{ id: "bereich1", name: "Welt", einstellungen: { wiki: { standardkalender: "grund0001" } } } as unknown as Arbeitsbereich];
  return z;
}

beforeEach(() => {
  vi.clearAllMocks();
  weltjahr.wahl = { text: null, blass: false, ausblenden: false };
  kern.ladeWeltjahr.mockImplementation(async () => jahr(weltjahr.wahl));
  kern.setzeWeltjahr.mockImplementation(async (_id: string, wahl: Weltwahl) => jahr(wahl));
  kern.sucheImWiki.mockResolvedValue({ treffer: [], gesamt: 0 });
  kern.speichereWikieinstellungen.mockImplementation(async (_id: string, e: unknown) => e);
  kern.ladeArtikelansicht.mockResolvedValue(ansicht({}));
});

// Die Leiste selbst wird weiter geprüft, auch solange der Filter
// abgeschaltet ist (E-080), damit sie beim Einschalten noch stimmt.
const zeigeLeiste = () => render(MitKomponente, { zustand: zustand(), komponente: Weltjahrleiste, eigenschaften: { bereich: "bereich1" } });

describe("Zeitfilter abgeschaltet (E-080)", () => {
  it("steht im Code auf aus", () => {
    expect(ZEITFILTER_AN).toBe(false);
  });

  it("zeigt auf keiner Seite die Weltjahr-Leiste", async () => {
    for (const seite of ["bereich:bereich1", "kategorie:bereich1:welt", "artikel:bereich1:burg00001", "suche:bereich1"]) {
      const { unmount } = render(MitSeite, { zustand: zustand(), seite });
      await new Promise((r) => setTimeout(r, 0));
      expect(screen.queryByRole("region", { name: "Weltjahr" }), seite).toBeNull();
      unmount();
    }
    expect(kern.ladeWeltjahr).not.toHaveBeenCalled();
  });

  it("zeigt im Editor kein Häkchen „zeitlos“", async () => {
    const { default: quelle } = await import("../src/seiten/Bearbeitungsseite.svelte?raw");
    expect(quelle).toMatch(/\{#if ZEITFILTER_AN\}\s*<label class="haken breit">\s*<input type="checkbox" bind:checked=\{e\.zeitlos\} \/>/);
  });
});

describe("Weltjahr-Leiste (bei eingeschaltetem Filter)", () => {
  it("wählt ein Weltjahr für die ganze App, mit Schaltern, und kehrt zur Gegenwart zurück", async () => {
    zeigeLeiste();
    const leiste = await screen.findByRole("region", { name: "Weltjahr" });
    const feld = within(leiste).getByLabelText("Weltjahr") as HTMLInputElement;
    expect(feld.placeholder).toBe("Gegenwart (22. G3 1252 n.d.g.K)");
    expect(within(leiste).queryByRole("button", { name: "Gegenwart" })).toBeNull();

    await fireEvent.input(feld, { target: { value: "1205" } });
    await fireEvent.click(within(leiste).getByRole("button", { name: "Zeigen" }));
    expect(kern.setzeWeltjahr).toHaveBeenLastCalledWith("bereich1", { text: "1205", blass: false, ausblenden: false });
    expect(await within(leiste).findByText("1205 n.d.g.K")).toBeTruthy();
    expect(weltjahr.stand).toBeGreaterThan(0);

    await fireEvent.click(within(leiste).getByLabelText("Unpassendes blass zeigen"));
    expect(kern.setzeWeltjahr).toHaveBeenLastCalledWith("bereich1", { text: "1205", blass: true, ausblenden: false });
    await fireEvent.click(within(leiste).getByLabelText("Artikel außerhalb der Zeit ausblenden"));
    expect(kern.setzeWeltjahr).toHaveBeenLastCalledWith("bereich1", { text: "1205", blass: true, ausblenden: true });

    await fireEvent.click(within(leiste).getByRole("button", { name: "Gegenwart" }));
    expect(kern.setzeWeltjahr).toHaveBeenLastCalledWith("bereich1", { text: null, blass: true, ausblenden: true });
    await waitFor(() => expect(within(leiste).queryByText(/zeigt den Stand von/)).toBeNull());
  });

  it("zeigt eine Ablehnung, etwa für Spieler über die Gegenwart hinaus", async () => {
    kern.setzeWeltjahr.mockRejectedValueOnce({ art: "kalender", meldung: "Über die Gegenwart hinaus lässt sich nicht blicken." });
    zeigeLeiste();
    const leiste = await screen.findByRole("region", { name: "Weltjahr" });
    await fireEvent.input(within(leiste).getByLabelText("Weltjahr"), { target: { value: "1300" } });
    await fireEvent.click(within(leiste).getByRole("button", { name: "Zeigen" }));
    expect((await within(leiste).findByRole("alert")).textContent).toMatch(/Gegenwart hinaus/);
  });

});

describe("Was nicht zum Weltjahr passt", () => {
  it("zeigt Absätze, Werte und Beziehungen blass, nennt den Hinweis und das Alter im Jahr", async () => {
    kern.ladeArtikelansicht.mockResolvedValue(
      ansicht({
        typ: "lebewesen",
        zeithinweis: "geboren 1260 n.d.g.K",
        absaetze: [
          { id: "a1", html: "<p>Die alte Burg.</p>", nur_spielleitung: false, ueberschrift: null, ausser_zeit: null },
          { id: "a2", html: "<p>Die neue Burg.</p>", nur_spielleitung: false, ueberschrift: null, ausser_zeit: "seit 1211 n.d.g.K" },
        ],
        felder: [{ kennung: "volk", name: "Volk", werte: [{ text: "Bergvolk", verweis: null, fehlt: false, rolle: null, zeit: "seit 1230 n.d.g.K", nur_spielleitung: false, ausser_zeit: true }] }],
        beziehungen: [{ art: "Ehe", name: null, ziel: { kennung: "zwerg0001", titel: "Zwerg", nur_spielleitung: false }, zeit: "seit 1211 n.d.g.K", nur_spielleitung: false, ausser_zeit: true }],
        alter: { jahre: 34, beim_tod: false, ungefaehr: false, im_jahr: "1227 n.d.g.K" },
      }),
    );
    render(MitSeite, { zustand: zustand(), seite: "artikel:bereich1:burg00001" });
    const neu = (await screen.findByText("Die neue Burg.")).closest("section")!;
    expect(neu.classList.contains("ausser-zeit")).toBe(true);
    expect(within(neu).getByText("Nicht im gewählten Weltjahr (seit 1211 n.d.g.K)")).toBeTruthy();
    expect(screen.getByText("Die alte Burg.").closest("section")!.classList.contains("ausser-zeit")).toBe(false);
    expect(screen.getByRole("note").textContent).toMatch(/geboren 1260 n.d.g.K/);
    const steckbrief = screen.getByRole("complementary", { name: "Steckbrief" });
    expect(within(steckbrief).getByText("Bergvolk").closest(".wert")!.classList.contains("ausser-zeit")).toBe(true);
    expect(within(steckbrief).getByText("Zwerg").closest("dd")!.classList.contains("ausser-zeit")).toBe(true);
    expect(within(steckbrief).getByText("34 Jahre im Jahr 1227 n.d.g.K")).toBeTruthy();
  });

  it("lädt die Seite neu, sobald ein anderes Weltjahr gewählt ist", async () => {
    render(MitSeite, { zustand: zustand(), seite: "artikel:bereich1:burg00001" });
    await screen.findByRole("heading", { name: "Burg" });
    const vorher = kern.ladeArtikelansicht.mock.calls.length;
    weltjahr.stand++;
    await waitFor(() => expect(kern.ladeArtikelansicht.mock.calls.length).toBeGreaterThan(vorher));
  });

  it("zeigt Kacheln außerhalb der Zeit blass mit Hinweis", async () => {
    render(MitSeite, { zustand: zustand(), seite: "kategorie:bereich1:welt" });
    const neustadt = (await screen.findByText("Neustadt")).closest("a")!;
    expect(neustadt.classList.contains("ausser-zeit")).toBe(true);
    expect(within(neustadt).getByText("entstanden 1260 n.d.g.K")).toBeTruthy();
    expect(screen.getByText("Burg").closest("a")!.classList.contains("ausser-zeit")).toBe(false);
  });
});


describe("Gemerkte Suchen (C-03)", () => {
  it("merkt eine Suche mit ihren Filtern und öffnet sie aus der Seitenleiste wieder", async () => {
    const z = zustand();
    z.flaeche.zeige("suche:bereich1:Burg");
    const { default: Suchseite } = await import("../src/seiten/Suchseite.svelte");
    const { unmount } = render(MitKomponente, { zustand: z, komponente: Suchseite, eigenschaften: { bereich: "bereich1", anfangstext: "Burg" } });
    await fireEvent.click(await screen.findByLabelText("Nur Titel"));
    await fireEvent.click(screen.getByRole("switch", { name: /In allen Bereichen suchen/ }));
    await fireEvent.input(screen.getByLabelText("Diese Suche merken als"), { target: { value: "Burgen" } });
    await fireEvent.click(screen.getByRole("button", { name: "Suche merken" }));
    await waitFor(() => expect(kern.speichereWikieinstellungen).toHaveBeenCalled());
    const gespeichert = kern.speichereWikieinstellungen.mock.calls.at(-1)![1];
    expect(gespeichert.suchen).toEqual([{ name: "Burgen", anfrage: expect.objectContaining({ text: "Burg", umfang: "nur_titel", ab: 0 }), alle_bereiche: true }]);
    expect(await screen.findByText(/Gemerkt als „Burgen“/)).toBeTruthy();
    unmount();

    // In der Seitenleiste steht sie; ein Klick öffnet die Suche mit allen Filtern.
    const { default: Seitenleiste } = await import("../src/rahmen/Seitenleiste.svelte");
    render(MitKomponente, { zustand: z, komponente: Seitenleiste });
    const liste = screen.getByRole("list", { name: "Gemerkte Suchen" });
    await fireEvent.click(within(liste).getByRole("button", { name: "Burgen" }));
    expect(z.flaeche.aktiveSeite).toBe("suche:bereich1");
    render(MitKomponente, { zustand: z, komponente: Suchseite, eigenschaften: { bereich: "bereich1", anfangstext: "" } });
    await waitFor(() => expect((screen.getAllByLabelText("Suchen nach").at(-1) as HTMLInputElement).value).toBe("Burg"));
    expect((screen.getAllByLabelText("Nur Titel").at(-1) as HTMLInputElement).checked).toBe(true);
    expect((screen.getAllByRole("switch", { name: /In allen Bereichen suchen/ }).at(-1) as HTMLInputElement).checked).toBe(true);

    // Vergessen nimmt sie aus der Liste.
    await fireEvent.click(within(liste).getByRole("button", { name: "Gemerkte Suche „Burgen“ vergessen" }));
    await waitFor(() => expect(kern.speichereWikieinstellungen.mock.calls.at(-1)![1].suchen).toEqual([]));
  });
});

describe("Gegenwart in den Wiki-Einstellungen", () => {
  it("springt nach einer Ablehnung auf den alten Wert zurück", async () => {
    const z = zustand();
    z.bereiche[0].einstellungen!.wiki!.gegenwart = "1252-03-22";
    kern.speichereWikieinstellungen.mockRejectedValueOnce({ art: "kalender", meldung: "Diesen Tag gibt es im Kalender nicht." });
    render(MitSeite, { zustand: z, seite: "wikieinstellungen:bereich1" });
    const feld = (await screen.findByPlaceholderText("z. B. 22.3.1252")) as HTMLInputElement;
    expect(feld.value).toBe("1252-03-22");
    feld.value = "45.3.1252";
    await fireEvent.change(feld);
    await waitFor(() => expect(feld.value).toBe("1252-03-22"));
    feld.value = "Unsinn";
    await fireEvent.change(feld);
    expect(feld.value).toBe("1252-03-22");
  });
});
