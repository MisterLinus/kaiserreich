// Abnahme Phase 3, Schritt 3 und 3b: Daten in allen Kalendern, Jahresrhythmus
// unter dem Namen, Alter im Steckbrief, verstorbene Charaktere grau und
// „Kalender bearbeiten“ nur für den Admin. Alle Kalender sind erfunden.
import { fireEvent, render, screen, within } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import type { Ansicht, Kalenderregeln, Kurz, Uebersicht } from "../src/lib/kern";

const kurz = (kennung: string, titel: string, tot: boolean): Kurz => ({
  kennung,
  titel,
  typ: "lebewesen",
  unter: "NPC",
  bild: null,
  bildmitte: null,
  stand: null,
  nur_spielleitung: false,
  teils_geheim: false,
  geaendert: "2026-12-01T10:00:00Z",
  beginn: null,
  ende: null,
  untereintraege: 0,
  tot,
});
const uebersicht: Uebersicht = {
  kategorien: [{ kennung: "lebewesen", name: "Lebewesen", anzahl: 2, ohne_unter: 0, ausgeblendet: false, unter: [{ name: "NPC", anzahl: 2 }] }],
  ohne_kategorie: 0,
  gesamt: 2,
  staende: [],
  unlesbar: 0,
  kalender: [{ kennung: "grund0001", titel: "Grundkalender", nur_spielleitung: false }],
  standardkalender: "grund0001",
};
const ansicht = (kennung: string, extra: Partial<Ansicht>): Partial<Ansicht> => ({
  kennung,
  titel: "Zwerg",
  typ: "lebewesen",
  kategorie: "Lebewesen",
  unter: "NPC",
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
  absaetze: [{ id: "a1", html: "<p>Ein Zwerg.</p>", nur_spielleitung: false, ueberschrift: null }],
  inhalt: [],
  untereintraege: [],
  karten: [],
  erwaehnungen: [],
  stammbaeume: [],
  erstellt: "2026-12-01T10:00:00Z",
  geaendert: "2026-12-01T10:00:00Z",
  ...extra,
});
const umrechnung = [
  { kalender: "Grundkalender", kennung: "grund0001", text: "3. G6 788 n.d.g.K", wochentag: "W3", jahreszeit: "Sommer", jahresname: null, rhythmen: ["Tiere: Jahr des Drachen"] },
  { kalender: "Epochenkalender", kennung: "epoch0001", text: "3. E6 2961 2E", wochentag: "W3", jahreszeit: null, jahresname: null, rhythmen: [] },
  { kalender: "Fünferkalender", kennung: "fuenf0001", text: "vor dem Beginn von Fünferkalender", wochentag: null, jahreszeit: null, jahresname: null, rhythmen: [] },
];
const regeln: Kalenderregeln = {
  monate: [
    { name: "Eins", tage: 41 },
    { name: "Zwei", tage: 38 },
  ],
  wochentage: ["W1", "W2", "W3"],
  zaehlung: "vorwaerts",
  epochen: { jahre: 3000, zeichen: "E", ohne_angabe: 3 },
  rhythmen: [{ name: "Tiere", jahre: ["Jahr des Bären", "Jahr des Drachen"], ab: 1, unter_namen: true }],
};

const kern = vi.hoisted(() => ({
  speichereKalender: vi.fn(),
  kalenderAusDatei: vi.fn(),
}));

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => uebersicht),
  ladeWikiliste: vi.fn(async () => ({
    kacheln: [
      { artikel: kurz("zwerg0001", "Zwerg", false), gehoert_zu: null, kinder: [] },
      { artikel: kurz("zwergin01", "Zwergin", true), gehoert_zu: null, kinder: [] },
    ],
    gesamt: 2,
    artikel: 2,
    seite: 1,
    seiten: 1,
  })),
  ladeArtikelansicht: vi.fn(async (_id: string, kennung: string) =>
    kennung === "grund0001"
      ? ansicht(kennung, { titel: "Grundkalender", typ: "welt-zeit", kategorie: "Welt-Zeit", ist_kalender: true })
      : ansicht(kennung, {
          zeit: [{ art: "Geboren", text: "3. G6 788 n.d.g.K", kalender: null, rhythmus: "im Jahr des Drachen", umrechnung }],
          felder: [{ kennung: "volk", name: "Volk", werte: [{ text: "Bergvolk", verweis: null, fehlt: false, nur_spielleitung: false, rolle: null, zeit: null }] }],
          alter: kennung === "zwergin01" ? { jahre: 60, beim_tod: true, ungefaehr: true } : { jahre: 463, beim_tod: false, ungefaehr: false },
        }),
  ),
  ladeKalender: vi.fn(async () => ({ kennung: "grund0001", name: "Grundkalender", regeln, andere: [], nutzer: 4 })),
  speichereKalender: kern.speichereKalender,
  kalenderAusDatei: kern.kalenderAusDatei,
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: vi.fn(async () => ({ treffer: [], gesamt: 0 })),
}));

import { ohneMonat } from "../src/lib/kalenderansicht";
import { ladeKalender } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

function zustand(rolle: "admin" | "spieler" = "admin") {
  const z = new Zustand();
  z.rolle = rolle;
  z.ansicht = "arbeit";
  return z;
}

describe("Lebensdaten unter dem Namen", () => {
  it("zeigt Geboren mit Jahresrhythmus und öffnet per Klick das Datum in allen Kalendern", async () => {
    render(MitSeite, { zustand: zustand(), seite: "artikel:bereich1:zwerg0001" });
    const datum = await screen.findByRole("button", { name: "3. G6 788 n.d.g.K" });
    expect(datum.closest("p")?.textContent?.replace(/\s+/g, " ").trim()).toBe("Geboren 3. G6 788 n.d.g.K im Jahr des Drachen");
    await fireEvent.click(datum);
    const fenster = screen.getByRole("dialog", { name: "Geboren in allen Kalendern" });
    for (const t of ["Grundkalender", "3. E6 2961 2E", "vor dem Beginn von Fünferkalender", "Sommer", "Tiere: Jahr des Drachen"]) {
      expect(within(fenster).getByText(t)).toBeTruthy();
    }
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("zeigt das Alter im Steckbrief direkt unter dem Volk, bei Toten das Alter beim Tod", async () => {
    const { unmount } = render(MitSeite, { zustand: zustand(), seite: "artikel:bereich1:zwerg0001" });
    const steckbrief = await screen.findByRole("complementary", { name: "Steckbrief" });
    await within(steckbrief).findByText("463 Jahre");
    const begriffe = [...steckbrief.querySelectorAll("dt")].map((d) => d.textContent);
    expect(begriffe.slice(begriffe.indexOf("Volk"), begriffe.indexOf("Volk") + 2)).toEqual(["Volk", "Alter"]);
    unmount();
    render(MitSeite, { zustand: zustand(), seite: "artikel:bereich1:zwergin01" });
    const tot = await screen.findByRole("complementary", { name: "Steckbrief" });
    expect(await within(tot).findByText("etwa 60 Jahre")).toBeTruthy();
    expect(within(tot).getByText("Alter beim Tod")).toBeTruthy();
  });
});

describe("Verstorbene in der Kachelansicht", () => {
  it("graut tote Charaktere aus, lebende nicht", async () => {
    render(MitSeite, { zustand: zustand(), seite: "kategorie:bereich1:lebewesen" });
    const zwergin = (await screen.findByText("Zwergin")).closest("a")!;
    const zwerg = screen.getByText("Zwerg").closest("a")!;
    expect(zwergin.classList.contains("tot")).toBe(true);
    expect(zwergin.title).toBe("Zwergin (verstorben)");
    expect(zwerg.classList.contains("tot")).toBe(false);
  });
});

describe("Aus dem Archiv", () => {
  it("graut Tote dort nicht aus (Schritt 4c)", async () => {
    const { default: Kachel } = await import("../src/ansichten/Kachel.svelte");
    const { default: MitKomponente } = await import("./hilfen/MitKomponente.svelte");
    const { default: dashboard } = await import("../src/seiten/Dashboard.svelte?raw");
    render(MitKomponente, { zustand: zustand(), komponente: Kachel, eigenschaften: { bereich: "bereich1", artikel: kurz("zwergin01", "Zwergin", true), kategorie: "Lebewesen", ohneTod: true } });
    const zwergin = screen.getByText("Zwergin").closest("a")!;
    expect(zwergin.classList.contains("tot")).toBe(false);
    expect(zwergin.title).not.toContain("verstorben");
    // „Aus dem Archiv“ zeigt seine Kacheln so; die übrigen Kachelansichten nicht.
    const archiv = dashboard.slice(dashboard.indexOf("Aus dem Archiv"));
    expect(archiv).toMatch(/<Kachel [^>]*ohneTod/);
  });
});

describe("Kalender bearbeiten", () => {
  for (const rolle of ["admin", "spieler"] as const) {
    it(`${rolle === "admin" ? "zeigt" : "verbirgt"} den Knopf am Kalender-Artikel für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      render(MitSeite, { zustand: zustand(rolle), seite: "artikel:bereich1:grund0001" });
      await screen.findByText("Ein Zwerg.");
      expect(!!screen.queryByRole("button", { name: "Kalender bearbeiten" })).toBe(rolle === "admin");
    });
  }

  it("lässt Spieler die Seite nicht bearbeiten", async () => {
    render(MitSeite, { zustand: zustand("spieler"), seite: "kalender:bereich1:grund0001" });
    expect(await screen.findByText("Kalender kann nur der Admin bearbeiten.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Speichern" })).toBeNull();
  });

  it("nennt vor dem Speichern die Artikel, deren Daten nicht mehr passen, und speichert erst nach Bestätigung", async () => {
    kern.speichereKalender.mockReset();
    kern.speichereKalender
      .mockResolvedValueOnce({ gespeichert: false, betroffen: [{ kennung: "zwerg0001", titel: "Zwerg", grund: "41.2.788: Der Zwei hat nur 38 Tage." }] })
      .mockResolvedValueOnce({ gespeichert: true, betroffen: [{ kennung: "zwerg0001", titel: "Zwerg", grund: "x" }] });
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    const tage = await screen.findByRole("spinbutton", { name: "Tage des 2. Monats" });
    expect((tage as HTMLInputElement).value).toBe("38");
    expect(screen.getByText("Monate · 79 Tage im Jahr")).toBeTruthy();
    await fireEvent.input(tage, { target: { value: "30" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    const frage = await screen.findByRole("alertdialog");
    expect(within(frage).getByText("Zwerg: 41.2.788: Der Zwei hat nur 38 Tage.")).toBeTruthy();
    expect(within(frage).getByText(/Ein Datum passt nicht mehr zum geänderten Kalender, in einem Artikel\./)).toBeTruthy();
    const [, , , gesendet, erzwingen] = kern.speichereKalender.mock.calls[0];
    expect(erzwingen).toBe(false);
    expect(gesendet.monate[1]).toEqual({ name: "Zwei", tage: 30 });
    expect(gesendet.epochen).toEqual({ jahre: 3000, zeichen: "E", ohne_angabe: 3 });
    expect(gesendet.rhythmen).toEqual([{ name: "Tiere", jahre: ["Jahr des Bären", "Jahr des Drachen"], ab: 1, unter_namen: true }]);
    await fireEvent.click(within(frage).getByRole("button", { name: "Trotzdem speichern" }));
    await screen.findByText(/Gespeichert\. Ein Datum passt jetzt nicht zum Kalender/);
    expect(kern.speichereKalender.mock.calls[1][4]).toBe(true);
    expect(screen.getByRole("button", { name: "Rückgängig" })).toBeTruthy();
  });

  it("überschreibt einen Kalender nicht still, den ein anderes Fenster inzwischen geändert hat (0.5.1)", async () => {
    kern.speichereKalender.mockReset().mockResolvedValue({ gespeichert: true, betroffen: [] });
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    await screen.findByRole("spinbutton", { name: "Tage des 2. Monats" });
    const da = { kennung: "grund0001", name: "Grundkalender", andere: [], nutzer: 0, regeln };
    vi.mocked(ladeKalender).mockResolvedValue({ ...da, regeln: { ...regeln, wochentage: ["Neutag"] } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await screen.findByText(/Der Kalender wurde inzwischen anderswo geändert/);
    expect(kern.speichereKalender).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await screen.findByText("Gespeichert.");
    expect(kern.speichereKalender).toHaveBeenCalledTimes(1);
    vi.mocked(ladeKalender).mockResolvedValue(da);
  });

  it("nimmt mit „Rückgängig“ nicht zurück, was ein anderes Fenster danach gespeichert hat (0.5.1)", async () => {
    kern.speichereKalender.mockReset().mockResolvedValue({ gespeichert: true, betroffen: [] });
    const da = { kennung: "grund0001", name: "Grundkalender", andere: [], nutzer: 0, regeln };
    vi.mocked(ladeKalender).mockResolvedValue(da);
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    await screen.findByRole("spinbutton", { name: "Tage des 2. Monats" });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await screen.findByText("Gespeichert.");
    vi.mocked(ladeKalender).mockResolvedValue({ ...da, regeln: { ...regeln, wochentage: ["Neutag"] } });
    await fireEvent.click(screen.getByRole("button", { name: "Rückgängig" }));
    await screen.findByText(/Zurückgenommen ist nichts/);
    expect(kern.speichereKalender).toHaveBeenCalledTimes(1);
    vi.mocked(ladeKalender).mockResolvedValue(da);
  });

  it("fragt vor dem Entfernen eines Monats, nennt was mitgeht, und alles dahinter rückt vor (0.4.9)", async () => {
    kern.speichereKalender.mockReset().mockResolvedValue({ gespeichert: true, betroffen: [] });
    vi.mocked(ladeKalender).mockResolvedValue({
      kennung: "grund0001",
      name: "Grundkalender",
      andere: [],
      nutzer: 0,
      regeln: {
        ...regeln,
        monate: [{ name: "Eins", tage: 41 }, { name: "Zwei", tage: 38 }, { name: "Drei", tage: 30 }],
        erster_tag: "2.3.0",
        jahreszeiten: [{ name: "Winter", monat: 1, tag: 1 }, { name: "Sommer", monat: 2, tag: 4 }, { name: "Herbst", monat: 3, tag: 5 }],
        feste: [{ name: "Lichtfest", monat: 2, tag: 7, tage: 1, nur_spielleitung: false }, { name: "Erntefest", monat: 3, tag: 9, tage: 2, nur_spielleitung: false }],
      },
    });
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    const weg = await screen.findByRole("button", { name: "2. Monat entfernen" });
    await fireEvent.click(weg);
    const frage = screen.getByRole("alertdialog", { name: "„Zwei“ entfernen?" });
    expect(within(frage).getAllByRole("listitem").map((x) => x.textContent)).toEqual(["Fest: Lichtfest, am 7.", "Jahreszeit: Sommer, ab dem 4."]);
    await fireEvent.click(within(frage).getByRole("button", { name: "Abbrechen" }));
    expect(screen.getByText("Monate · 109 Tage im Jahr"), "ohne Ja ändert sich nichts").toBeTruthy();
    await fireEvent.click(weg);
    await fireEvent.click(screen.getByRole("button", { name: "Monat entfernen" }));
    expect(screen.getByText("Monate · 71 Tage im Jahr")).toBeTruthy();
    expect((screen.getAllByRole("combobox", { name: "Monat" }) as HTMLSelectElement[]).map((s) => s.selectedOptions[0]?.textContent)).toEqual(["Eins", "Drei", "Drei"]);
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await screen.findByText("Gespeichert.");
    const gesendet = kern.speichereKalender.mock.calls[0][3];
    expect(gesendet.jahreszeiten).toEqual([{ name: "Winter", monat: 1, tag: 1 }, { name: "Herbst", monat: 2, tag: 5 }]);
    expect(gesendet.feste.map((x: { name: string; monat: number; tag: number }) => [x.name, x.monat, x.tag])).toEqual([["Erntefest", 2, 9]]);
    expect(gesendet.erster_tag).toBe("2.2.0");
  });

  it("rückt ein getipptes Datum mit, wenn ein Monat davor wegfällt", () => {
    expect(["2.5.0", "5.12", "0-05-02", "-3-05", "2. 5. 10 v.d.g.K", "7", "200 v.d.g.K"].map((d) => ohneMonat(d, 2))).toEqual(["2.4.0", "4.12", "0-04-02", "-3-04", "2. 4. 10 v.d.g.K", "7", "200 v.d.g.K"]);
    expect(["2.5.0", "5.12", "0-05-02"].map((d) => ohneMonat(d, 5)), "der Tag selbst fällt weg").toEqual([null, null, null]);
    expect(ohneMonat("2.5.0", 6)).toBe("2.5.0");
  });

  it("meldet zwei Namen für dasselbe Jahr, statt einen zu verlieren (0.4.9)", async () => {
    kern.speichereKalender.mockReset().mockResolvedValue({ gespeichert: true, betroffen: [] });
    vi.mocked(ladeKalender).mockResolvedValue({ kennung: "grund0001", name: "Grundkalender", andere: [], nutzer: 0, regeln: { ...regeln, jahresnamen: { "1": "Siegesjahr" } } });
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Jahresnamen hinzufügen" }));
    await fireEvent.input(screen.getAllByRole("textbox", { name: "Name des Jahres" })[1], { target: { value: "Hungerjahr" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    expect((await screen.findByText(/Für das Jahr 1 stehen zwei Namen/)).textContent).toMatch(/Siegesjahr.*Hungerjahr/);
    expect(kern.speichereKalender).not.toHaveBeenCalled();
    const jahr = screen.getAllByRole("spinbutton", { name: "Jahr" })[1];
    await fireEvent.input(jahr, { target: { value: "" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    expect(await screen.findByText(/„Hungerjahr“ fehlt das Jahr/)).toBeTruthy();
    await fireEvent.input(jahr, { target: { value: "2" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await screen.findByText("Gespeichert.");
    expect(kern.speichereKalender.mock.calls[0][3].jahresnamen).toEqual({ "1": "Siegesjahr", "2": "Hungerjahr" });
  });

  it("übernimmt Regeln und Namen aus einer Kalender-Datei ins Formular, ohne zu speichern", async () => {
    kern.speichereKalender.mockReset();
    kern.kalenderAusDatei.mockResolvedValueOnce({ name: "Kalender des Nordens", monate: [{ name: "Frost", tage: 100 }], zaehlung: "rueckwaerts" });
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Aus Datei übernehmen" }));
    expect(await screen.findByText(/Aus der Datei übernommen/)).toBeTruthy();
    expect((screen.getByRole("textbox", { name: "Name des Kalenders" }) as HTMLInputElement).value).toBe("Kalender des Nordens");
    expect(screen.getByText("Monate · 100 Tage im Jahr")).toBeTruthy();
    expect(kern.speichereKalender).not.toHaveBeenCalled();
  });
});
