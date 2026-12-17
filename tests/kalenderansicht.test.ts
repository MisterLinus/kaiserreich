// Abnahme Phase 3, Schritt 4: Vollmonde an Geburt und Tod, Jahres- und
// Monatsansicht mit abschaltbaren Ereignissen, geheime Monde nur für die
// Spielleitung, Monde und Feste in „Kalender bearbeiten“, Datumsauswahl.
// Alle Kalender und Monde sind erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Ansicht, Blattjahr, Blattmonat, Kalenderblatt, Kalenderregeln, Mondzeichen } from "../src/lib/kern";
import { monatsfarbe, monatsraster } from "../src/lib/kalenderansicht";

const monde: Mondzeichen[] = [
  { name: "Schnell", farbe: "black", nur_spielleitung: false },
  { name: "Geheim", farbe: "green", nur_spielleitung: true },
];
const monat = (nummer: number, extra: Partial<Blattmonat> = {}): Blattmonat => ({
  nummer,
  name: `G${nummer}`,
  farbe: null,
  tage: 6,
  ab_tag: 1,
  start: nummer * 6,
  wochentag: 0,
  jahreszeiten: [],
  vollmonde: [],
  feste: [],
  termine: [],
  ...extra,
});
const jahr = (j: number, termine: boolean): Blattjahr => ({
  jahr: j,
  text: `${j} n.d.g.K`,
  jahresname: null,
  rhythmen: ["Tiere: Jahr des Drachen"],
  monate: [
    monat(1, { feste: [{ tag: 1, name: "Neujahr" }], vollmonde: [{ tag: 2, mond: 0 }] }),
    monat(2, {
      vollmonde: [{ tag: 3, mond: 0 }],
      termine: termine
        ? [
            { tag: null, kennung: "fest00001", titel: "Zwergenfest", art: "Beginn", nur_spielleitung: false },
            { tag: 3, kennung: "zwerg0001", titel: "Zwerg", art: "Geboren", nur_spielleitung: false },
          ]
        : [],
    }),
  ],
});

const kern = vi.hoisted(() => ({ blatt: vi.fn(), datum: vi.fn(), speichere: vi.fn() }));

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
  absaetze: [{ id: "a1", html: "<p>Ein Text über den Kalender.</p>", nur_spielleitung: false, ueberschrift: null }],
  inhalt: [],
  untereintraege: [],
  karten: [],
  erwaehnungen: [],
  stammbaeume: [],
  erstellt: "2026-12-01T10:00:00Z",
  geaendert: "2026-12-01T10:00:00Z",
  ...extra,
});
const regeln: Kalenderregeln = {
  monate: [
    { name: "Eins", tage: 41, farbe: "rot" },
    { name: "Zwei", tage: 38 },
  ],
  monde: [{ name: "Schnell", zyklus: 22, farbe: "black" }],
  feste: [{ name: "Neujahr", monat: 1, tag: 1 }],
};

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => ({
    kategorien: [],
    ohne_kategorie: 0,
    gesamt: 2,
    staende: [],
    unlesbar: 0,
    kalender: [
      { kennung: "grund0001", titel: "Grundkalender", nur_spielleitung: false },
      { kennung: "epoch0001", titel: "Epochenkalender", nur_spielleitung: false },
    ],
    standardkalender: "grund0001",
  })),
  ladeArtikelansicht: vi.fn(async (_id: string, kennung: string) =>
    kennung === "grund0001"
      ? ansicht(kennung, { titel: "Grundkalender", typ: "welt-zeit", kategorie: "Welt-Zeit", ist_kalender: true })
      : ansicht(kennung, {
          zeit: [
            {
              art: "Geboren",
              text: "1. G1 1 n.d.g.K",
              kalender: null,
              umrechnung: [{ kalender: "Grundkalender", kennung: "grund0001", text: "1. G1 1 n.d.g.K", wochentag: null, jahreszeit: null, jahresname: null, rhythmen: [] }],
              vollmonde: monde,
            },
          ],
        }),
  ),
  ladeKalenderblatt: kern.blatt,
  liesKalenderdatum: kern.datum,
  ladeKalender: vi.fn(async () => ({ kennung: "grund0001", name: "Grundkalender", regeln, andere: [], nutzer: 1 })),
  speichereKalender: kern.speichere,
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: vi.fn(async () => ({ treffer: [], gesamt: 0 })),
}));

import { Zustand } from "../src/lib/zustand.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

function zustand(rolle: "admin" | "spieler" = "admin") {
  const z = new Zustand();
  z.rolle = rolle;
  z.ansicht = "arbeit";
  return z;
}

beforeEach(() => {
  localStorage.clear();
  kern.blatt.mockReset();
  kern.blatt.mockImplementation(
    async (_id: string, kennung: string, ab: number | null, anzahl: number, termine: boolean, spielleitung: boolean): Promise<Kalenderblatt> => {
      const start = ab ?? 1252;
      const liste = anzahl > 0 ? Array.from({ length: anzahl }, (_, i) => start + i) : Array.from({ length: -anzahl }, (_, i) => start + anzahl + i);
      return {
        kennung,
        name: kennung === "grund0001" ? "Grundkalender" : "Epochenkalender",
        wochentage: ["W1", "W2", "W3"],
        monde: monde.filter((m) => spielleitung || !m.nur_spielleitung),
        jahre: liste.map((j) => jahr(j, termine)),
        heute: 1252 * 12 + 8,
        jahr_heute: 1252,
        erstes_jahr: null,
      };
    },
  );
  kern.datum.mockReset();
  kern.speichere.mockReset();
});

describe("Hilfen der Kalenderansicht", () => {
  it("legt einen Monat in Wochen mit leeren Feldern vor dem 1. Tag", () => {
    expect(monatsraster(5, 2, 3)).toEqual([
      [null, null, 1],
      [2, 3, 4],
      [5, null, null],
    ]);
    expect(monatsraster(28, 0, 14).length).toBe(2);
  });
  it("nimmt die eigene Monatsfarbe, sonst die Reihe nach der Nummer", () => {
    expect(monatsfarbe("rot", 1)).toBe("var(--monatsfarbe-rot)");
    expect(monatsfarbe(null, 1)).toBe("var(--monatsfarbe-dunkelgrau)");
    expect(monatsfarbe(null, 10)).toBe("var(--monatsfarbe-braun)");
    expect(monatsfarbe("unbekannt", 4)).toBe("var(--monatsfarbe-rot)");
  });
});

describe("Vollmonde an Lebensdaten", () => {
  it("zeigt der Spielleitung alle vollen Monde neben dem Datum", async () => {
    render(MitSeite, { zustand: zustand(), seite: "artikel:bereich1:zwerg0001" });
    await screen.findByRole("button", { name: "1. G1 1 n.d.g.K" });
    expect(screen.getByRole("img", { name: "Vollmond Schnell" })).toBeTruthy();
    expect(screen.getByRole("img", { name: "Vollmond Geheim" })).toBeTruthy();
  });
  it("verbirgt geheime Monde vor Spielern", async () => {
    render(MitSeite, { zustand: zustand("spieler"), seite: "artikel:bereich1:zwerg0001" });
    await screen.findByRole("button", { name: "1. G1 1 n.d.g.K" });
    expect(screen.getByRole("img", { name: "Vollmond Schnell" })).toBeTruthy();
    expect(screen.queryByRole("img", { name: "Vollmond Geheim" })).toBeNull();
  });
});

describe("Kalenderansicht", () => {
  it("öffnet sich vom Kalender-Artikel aus, auch für Spieler", async () => {
    const z = zustand("spieler");
    render(MitSeite, { zustand: z, seite: "artikel:bereich1:grund0001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Kalender öffnen" }));
    expect(z.flaeche.aktiveSeite).toBe("kalenderansicht:bereich1:grund0001");
  });

  it("zeigt zehn Jahre ab der Gegenwart, lädt zehn weitere nach und ändert nichts", async () => {
    render(MitSeite, { zustand: zustand(), seite: "kalenderansicht:bereich1:grund0001" });
    expect(await screen.findByRole("region", { name: "1252 n.d.g.K" })).toBeTruthy();
    expect(screen.getAllByRole("region", { name: /n\.d\.g\.K$/ }).length).toBe(10);
    expect(kern.blatt).toHaveBeenLastCalledWith("bereich1", "grund0001", null, 10, true, true);
    await fireEvent.click(screen.getByRole("button", { name: "Weitere zehn Jahre" }));
    await screen.findByRole("region", { name: "1271 n.d.g.K" });
    expect(screen.getAllByRole("region", { name: /n\.d\.g\.K$/ }).length).toBe(20);
    await fireEvent.click(screen.getByRole("button", { name: "Frühere Jahre" }));
    await screen.findByRole("region", { name: "1242 n.d.g.K" });
    expect(kern.speichere).not.toHaveBeenCalled();
  });

  it("öffnet einen Monat mit Wochentagen, Vollmond, Fest und jedem Ereignis genau einmal", async () => {
    render(MitSeite, { zustand: zustand(), seite: "kalenderansicht:bereich1:grund0001" });
    await fireEvent.click(await screen.findByRole("button", { name: "G2 1252 n.d.g.K öffnen" }));
    const monatsansicht = await screen.findByRole("region", { name: "G2 1252 n.d.g.K" });
    expect(within(monatsansicht).getAllByRole("columnheader").map((x) => x.textContent)).toEqual(["W1", "W2", "W3"]);
    const tag3 = within(monatsansicht).getByRole("gridcell", { name: "3. G2" });
    expect(within(tag3).getByRole("img", { name: "Vollmond Schnell" })).toBeTruthy();
    expect(within(monatsansicht).getAllByText("Zwerg").length).toBe(1);
    expect(within(tag3).getByText("Zwerg")).toBeTruthy();
    expect(within(monatsansicht).getByRole("heading", { name: "In diesem Monat" })).toBeTruthy();
    expect(within(monatsansicht).getAllByText("Zwergenfest").length).toBe(1);
    await fireEvent.click(within(monatsansicht).getByRole("button", { name: "Voriger Monat" }));
    const g1 = await screen.findByRole("region", { name: "G1 1252 n.d.g.K" });
    expect(within(within(g1).getByRole("gridcell", { name: "1. G1" })).getByText("Neujahr")).toBeTruthy();
  });

  it("blendet Ereignisse auf Wunsch aus und merkt sich das", async () => {
    const { unmount } = render(MitSeite, { zustand: zustand(), seite: "kalenderansicht:bereich1:grund0001" });
    await screen.findByRole("region", { name: "1252 n.d.g.K" });
    await fireEvent.click(screen.getByRole("switch", { name: /Ereignisse zeigen/ }));
    await waitFor(() => expect(kern.blatt).toHaveBeenLastCalledWith("bereich1", "grund0001", null, 10, false, true));
    unmount();
    render(MitSeite, { zustand: zustand(), seite: "kalenderansicht:bereich1:grund0001" });
    await screen.findByRole("region", { name: "1252 n.d.g.K" });
    expect(kern.blatt).toHaveBeenLastCalledWith("bereich1", "grund0001", null, 10, false, true);
  });

  it("fragt für Spieler ohne Geheimes und zeigt den geheimen Mond nicht in der Legende", async () => {
    render(MitSeite, { zustand: zustand("spieler"), seite: "kalenderansicht:bereich1:grund0001" });
    await screen.findByRole("region", { name: "1252 n.d.g.K" });
    expect(kern.blatt).toHaveBeenLastCalledWith("bereich1", "grund0001", null, 10, true, false);
    expect(screen.queryByText("Geheim")).toBeNull();
  });

  it("springt zu einem getippten Datum mit Monatsnamen", async () => {
    kern.datum.mockResolvedValue([788, 2, 3]);
    render(MitSeite, { zustand: zustand(), seite: "kalenderansicht:bereich1:grund0001" });
    await screen.findByRole("region", { name: "1252 n.d.g.K" });
    await fireEvent.input(screen.getByRole("textbox", { name: "Zum Datum springen" }), { target: { value: "3. G2 788" } });
    await fireEvent.click(screen.getByRole("button", { name: "Springen" }));
    expect(kern.datum).toHaveBeenCalledWith("bereich1", "grund0001", "3. G2 788");
    const monatsansicht = await screen.findByRole("region", { name: "G2 788 n.d.g.K" });
    expect(within(monatsansicht).getByRole("gridcell", { name: "3. G2" }).classList.contains("gewaehlt")).toBe(true);
  });

  it("zeigt den Artikel des Kalenders daneben, abschaltbar", async () => {
    render(MitSeite, { zustand: zustand(), seite: "kalenderansicht:bereich1:grund0001" });
    expect(await screen.findByText("Ein Text über den Kalender.")).toBeTruthy();
    await fireEvent.click(screen.getByRole("switch", { name: /Artikel daneben/ }));
    expect(screen.queryByText("Ein Text über den Kalender.")).toBeNull();
  });
});

describe("Monde und Feste bearbeiten", () => {
  it("speichert Monatsfarbe, Monde und Feste mit den übrigen Regeln", async () => {
    kern.speichere.mockResolvedValue({ gespeichert: true, betroffen: [] });
    render(MitSeite, { zustand: zustand(), seite: "kalender:bereich1:grund0001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Mond hinzufügen" }));
    const namen = screen.getAllByRole("textbox", { name: "Name des Mondes" });
    await fireEvent.input(namen[1], { target: { value: "Lang" } });
    await fireEvent.input(screen.getByRole("spinbutton", { name: "Zyklus von Lang in Tagen" }), { target: { value: "4022" } });
    await fireEvent.click(screen.getByRole("button", { name: "Fest hinzufügen" }));
    await fireEvent.input(screen.getAllByRole("textbox", { name: "Name des Festes" })[1], { target: { value: "Mondnacht" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    const gesendet = kern.speichere.mock.calls[0][3] as Kalenderregeln;
    expect(gesendet.monate[0].farbe).toBe("rot");
    expect(gesendet.monate[1].farbe).toBeUndefined();
    expect(gesendet.monde?.map((m) => [m.name, m.zyklus])).toEqual([
      ["Schnell", 22],
      ["Lang", 4022],
    ]);
    expect(gesendet.feste?.map((f) => f.name)).toEqual(["Neujahr", "Mondnacht"]);
  });
});

describe("Datumsauswahl im Editor", () => {
  it("setzt Tag, Monatsnamen und Jahr ins Feld", async () => {
    const { default: Datumsauswahl } = await import("../src/ansichten/Datumsauswahl.svelte");
    const onwahl = vi.fn();
    render(Datumsauswahl, { bereich: "bereich1", kalender: "grund0001", beschriftung: "Beginn wählen", onwahl });
    await fireEvent.click(screen.getByRole("button", { name: "Datum wählen" }));
    const fenster = await screen.findByRole("dialog", { name: "Beginn wählen" });
    await within(fenster).findByRole("option", { name: "Zwei" });
    await fireEvent.input(within(fenster).getByRole("spinbutton", { name: "Tag" }), { target: { value: "3" } });
    await fireEvent.change(within(fenster).getByRole("combobox", { name: "Monat" }), { target: { value: "2" } });
    await fireEvent.input(within(fenster).getByRole("textbox", { name: "Jahr" }), { target: { value: "788" } });
    await fireEvent.click(within(fenster).getByRole("button", { name: "Übernehmen" }));
    expect(onwahl).toHaveBeenCalledWith("3. Zwei 788");
  });
});
