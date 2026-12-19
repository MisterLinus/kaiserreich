// Abnahme Phase 3, Schritt 6: Einrasten im Stammbaum, Ansichtsschalter,
// Verweis-Pfeile und Historikbäume mit Zeitstrahl. Alle Länder, Personen und
// Bäume sind erfunden.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Historikansicht, Historikbaum, Stammbaum } from "../src/lib/kern";
import { jahresschritt, nimmHistorikSchrittZurueck, rasteTagEin, rueckeZeile, verschiebe } from "../src/lib/historik";
import { ABSTAND_X, nimmSchrittZurueck, rasteEin } from "../src/lib/stammbaum";

const kern = vi.hoisted(() => ({ lade: vi.fn(), speichere: vi.fn(), artikelzeit: vi.fn(), zuruecksetzen: vi.fn() }));

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => ({
    kategorien: [],
    ohne_kategorie: 0,
    gesamt: 2,
    staende: [],
    unlesbar: 0,
    kalender: [{ kennung: "grund0001", titel: "Grundkalender", nur_spielleitung: false }],
    standardkalender: "grund0001",
  })),
  ladeHistorikbaum: kern.lade,
  speichereHistorikbaum: kern.speichere,
  setzeArtikelzeitAusTagen: kern.artikelzeit,
  setzeArtikelzeit: kern.zuruecksetzen,
  dateiUrl: (pfad: string) => `medien://${pfad}`,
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

const kurz = (kennung: string, titel: string) => ({
  kennung,
  titel,
  typ: "voelker",
  unter: null,
  bild: null,
  bildmitte: null,
  stand: null,
  nur_spielleitung: false,
  teils_geheim: false,
  geaendert: "2026-01-01T00:00:00Z",
  beginn: null,
  ende: null,
  untereintraege: 0,
});

function historik(roh: Partial<Historikbaum> = {}): Historikansicht {
  return {
    kennung: "hist00001",
    titel: "Länder der Welt",
    roh: {
      zeilen: [
        { id: "zeile-reich", artikel: "reich0001", von: 0, bis: 4000, eintraege: ["krieg0001", "kaiser001"] },
        { id: "zeile-prov", name: "Nordprovinz", unter: "zeile-reich", von: 500, bis: null, sicht: "spielleiter" },
      ],
      ...roh,
    },
    kalender: { kennung: "grund0001", titel: "Grundkalender", nur_spielleitung: false },
    jahreslaenge: 400,
    zeilen: [
      {
        id: "zeile-reich",
        ebene: 0,
        unter: null,
        titel: "Altes Reich",
        artikel: kurz("reich0001", "Altes Reich"),
        farbe: null,
        von: 0,
        bis: 4000,
        offen: false,
        zeit_text: "1 bis 10",
        artikel_von: 0,
        artikel_bis: 4000,
        marken: [
          { kennung: "krieg0001", titel: "Großer Krieg", art: "krieg", tag: 1000, bis: 1400, text: "3 bis 4", bild: null, bildmitte: null },
          { kennung: "kaiser001", titel: "Kaiser", art: "geburt", tag: 2000, bis: null, text: "Geboren 6", bild: "kaiser.png", bildmitte: null },
          { kennung: "kaiser001", titel: "Kaiser", art: "tod", tag: 3000, bis: null, text: "Gestorben 8", bild: "kaiser.png", bildmitte: null },
        ],
        fehlt: false,
        nur_spielleitung: false,
      },
      {
        id: "zeile-prov",
        ebene: 1,
        unter: "zeile-reich",
        titel: "Nordprovinz",
        artikel: null,
        farbe: "gruen",
        von: 500,
        bis: null,
        offen: true,
        zeit_text: "seit 2",
        artikel_von: null,
        artikel_bis: null,
        marken: [],
        fehlt: false,
        nur_spielleitung: true,
      },
    ],
    jahre: Array.from({ length: 18 }, (_, i) => ({ tag: (i - 3) * 400, jahr: i - 2, text: `${i - 2}` })),
    gegenwart: 5000,
    von: -1000,
    bis: 6000,
  };
}

beforeEach(() => {
  localStorage.clear();
  kern.lade.mockReset();
  kern.lade.mockImplementation(async () => historik());
  kern.speichere.mockReset();
  kern.speichere.mockResolvedValue(undefined);
  kern.artikelzeit.mockReset();
  kern.artikelzeit.mockResolvedValue({ von: "1", bis: "10" });
  kern.zuruecksetzen.mockReset();
  kern.zuruecksetzen.mockResolvedValue(undefined);
});

describe("Einrasten im Stammbaum", () => {
  const personen = [
    { id: "vater", x: 0, y: 0 },
    { id: "mutter", x: 200, y: 0 },
    { id: "bruder", x: 40, y: 330 },
    { id: "schwester", x: 230, y: 330 },
    { id: "ich", x: 0, y: 0 },
  ];
  const linien = [
    { von: "ich", nach: "vater", eltern: true },
    { von: "ich", nach: "mutter", eltern: true },
    { von: "bruder", nach: "vater", eltern: true },
    { von: "schwester", nach: "vater", eltern: true },
  ];
  it("rastet an der Reihe und mittig unter den Eltern ein", () => {
    const r = rasteEin("ich", { x: 104, y: 335 }, personen, linien, 8);
    expect(r.y).toBe(330);
    expect(r.x).toBe(100);
    expect(r.hilfen.length).toBe(2);
  });
  it("hält gleichen Abstand zu den Geschwistern", () => {
    // Geschwister bei 40 und 230: Abstand 190, also rechts bei 420.
    const r = rasteEin("ich", { x: 415, y: 331 }, personen, linien, 8);
    expect([r.x, r.y]).toEqual([420, 330]);
  });
  it("bleibt, wo es ist, wenn nichts in Reichweite liegt", () => {
    const r = rasteEin("ich", { x: 600, y: 700 }, personen, linien, 8);
    expect(r).toEqual({ x: 600, y: 700, hilfen: [] });
  });
  it("nimmt bei einem einzigen Geschwister den üblichen Abstand", () => {
    const zwei = [
      { id: "vater", x: 0, y: 0 },
      { id: "bruder", x: 0, y: 330 },
      { id: "ich", x: 0, y: 0 },
    ];
    const r = rasteEin("ich", { x: ABSTAND_X + 5, y: 330 }, zwei, [linien[0], linien[2]], 8);
    expect(r.x).toBe(ABSTAND_X);
  });
  it("nimmt auch die neuen Schalter mit Rückgängig zurück", () => {
    const vorher: Stammbaum = { rahmen: "gewoehnlich-gold", personen: [], linien: [] };
    const nachher: Stammbaum = { rahmen: "gewoehnlich-gold", personen: [], linien: [], namen_aus: true, textgroesse: 140, einrasten_aus: true, weiter: [{ personen: ["a"], baum: "b" }] };
    const zurueck = nimmSchrittZurueck(nachher, nachher, vorher);
    expect([zurueck.namen_aus, zurueck.textgroesse, zurueck.einrasten_aus, zurueck.weiter]).toEqual([undefined, undefined, undefined, undefined]);
  });
});

describe("Zeitstrahl rechnen", () => {
  it("rastet lieber an Balken und Ereignissen als an Jahren ein", () => {
    const ziele = [
      { tag: 400, art: "jahr" as const },
      { tag: 405, art: "balken" as const },
    ];
    expect(rasteTagEin(401, ziele, 10).tag).toBe(405);
    expect(rasteTagEin(401, [ziele[0]], 10).tag).toBe(400);
    expect(rasteTagEin(450, ziele, 10)).toEqual({ tag: 450, ziel: null });
  });
  it("verschiebt Balken ganz oder an einem Ende, nie kürzer als ein Tag", () => {
    expect(verschiebe({ von: 10, bis: 20 }, "ganz", 5)).toEqual({ von: 15, bis: 25 });
    expect(verschiebe({ von: 10, bis: 20 }, "anfang", 50)).toEqual({ von: 19, bis: 20 });
    expect(verschiebe({ von: 10, bis: 20 }, "ende", -50)).toEqual({ von: 10, bis: 11 });
    expect(verschiebe({ von: 10, bis: null }, "ganz", 5)).toEqual({ von: 15, bis: null });
  });
  it("beschriftet nur so viele Jahre, dass sie sich nicht drängen", () => {
    expect(jahresschritt(100)).toBe(1);
    expect(jahresschritt(1)).toBe(100);
    expect(jahresschritt(0.05)).toBe(2000);
  });
  it("rückt eine Zeile unter ihren Geschwistern", () => {
    const z = [{ id: "a" }, { id: "b", unter: "a" }, { id: "c" }];
    expect(rueckeZeile(z, "c", -1).map((x) => x.id)).toEqual(["c", "b", "a"]);
    expect(rueckeZeile(z, "a", -1)).toBe(z);
  });
  it("nimmt einen Schritt zurück, ohne spätere Arbeit zu verlieren", () => {
    const vorher: Historikbaum = { zeilen: [{ id: "a", von: 1 }] };
    const nachher: Historikbaum = { zeilen: [{ id: "a", von: 5 }], lebensdaten_aus: true };
    const spaeter: Historikbaum = { zeilen: [{ id: "a", von: 5 }, { id: "b", name: "Neu" }], lebensdaten_aus: true };
    const zurueck = nimmHistorikSchrittZurueck(spaeter, nachher, vorher);
    expect(zurueck.zeilen).toEqual([{ id: "a", von: 1 }, { id: "b", name: "Neu" }]);
    expect(zurueck.lebensdaten_aus).toBeUndefined();
  });
});

describe("Historikbaum ansehen", () => {
  it("zeigt Zeilen, Marken und Gegenwart; ein Klick öffnet den Artikel", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await screen.findByRole("heading", { name: "Länder der Welt" });
    expect(screen.getByRole("button", { name: "Altes Reich" })).toBeTruthy();
    expect(screen.getByText("Nordprovinz")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Großer Krieg: 3 bis 4" }).querySelector("img")).toBeTruthy();
    const geburt = screen.getByRole("button", { name: "Kaiser: Geboren 6" });
    const tod = screen.getByRole("button", { name: "Kaiser: Gestorben 8" });
    expect(geburt.classList.contains("geburt") && tod.classList.contains("tod")).toBe(true);
    expect(geburt.querySelector("img")?.getAttribute("src")).toBe("medien://kaiser.png");
    expect(container.querySelector(".gegenwart")).toBeTruthy();
    expect(container.querySelectorAll(".balken").length).toBe(2);
    expect(container.querySelectorAll(".siegel").length).toBe(3); // Die offene Provinz hat am Ende kein Siegel.
    await fireEvent.click(screen.getByRole("button", { name: "Großer Krieg: 3 bis 4" }));
    expect(z.flaeche.aktiveSeite).toBe("artikel:bereich1:krieg0001");
  });

  it("schaltet Geburten und Tode aus und lässt sich zurücknehmen", async () => {
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Geburten und Tode ausblenden" }));
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    expect(kern.speichere.mock.calls[0][2].lebensdaten_aus).toBe(true);
    kern.lade.mockImplementation(async () => historik({ lebensdaten_aus: true }));
    await z.verlauf.zurueck();
    expect(kern.speichere.mock.calls[1][2].lebensdaten_aus).toBeFalsy();
  });

  it("zieht einen Balken und fragt, ob der Artikel die Zeit mitbekommt", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await screen.findByRole("heading", { name: "Länder der Welt" });
    await new Promise((r) => requestAnimationFrame(r));
    const balken = container.querySelector(".balken") as HTMLElement;
    await fireEvent.pointerDown(balken, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 200, clientY: 10, altKey: true });
    await fireEvent.pointerUp(window, { clientX: 200, clientY: 10 });
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    const zeile = kern.speichere.mock.calls[0][2].zeilen[0];
    expect(zeile.von).toBeGreaterThan(0);
    expect(zeile.bis - zeile.von).toBe(4000);
    await fireEvent.click(await screen.findByRole("button", { name: "Ja, Artikel ändern" }));
    await waitFor(() => expect(kern.artikelzeit).toHaveBeenCalledWith("bereich1", "reich0001", zeile.von, zeile.bis));
    await z.verlauf.zurueck();
    expect(kern.zuruecksetzen).toHaveBeenCalledWith("bereich1", "reich0001", { von: "1", bis: "10" });
  });

  it("rastet beim Ziehen an einem Jahresanfang ein, außer mit Alt", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await screen.findByRole("heading", { name: "Länder der Welt" });
    await new Promise((r) => requestAnimationFrame(r));
    const balken = container.querySelector(".balken") as HTMLElement;
    await fireEvent.pointerDown(balken, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 112, clientY: 10 });
    expect(container.querySelector(".hilfslinie")).toBeTruthy();
    await fireEvent.pointerUp(window, { clientX: 112, clientY: 10 });
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    const zeile = kern.speichere.mock.calls[0][2].zeilen[0];
    // Ein Ende sitzt genau auf einem Jahresanfang, Ereignis, Balkenende oder der Gegenwart.
    const ziele = new Set([...historik().jahre.map((j) => j.tag), 500, 1000, 2000, 3000, 5000]);
    expect(ziele.has(zeile.von) || ziele.has(zeile.bis)).toBe(true);

    // Mit Alt erscheint keine Hilfslinie.
    await fireEvent.pointerDown(container.querySelector(".balken") as HTMLElement, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 112, clientY: 10, altKey: true });
    expect(container.querySelector(".hilfslinie")).toBeNull();
    await fireEvent.pointerUp(window, { clientX: 112, clientY: 10 });
  });

  it("zeigt unten eine Scrollleiste, die zur Ansicht passt (Schritt 9)", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await screen.findByRole("heading", { name: "Länder der Welt" });
    const leiste = screen.getByRole("scrollbar", { name: "Position im Zeitraum" });
    const schieber = leiste.querySelector(".schieber") as HTMLElement;
    const wert = () => Number(leiste.getAttribute("aria-valuenow"));
    const balkenLinks = () => (container.querySelector(".balken") as HTMLElement).style.left;
    expect(parseFloat(schieber.style.width), "der Schieber ist so breit wie der sichtbare Teil").toBeGreaterThan(0);
    const vorher = { wert: wert(), balken: balkenLinks() };

    // Pfeiltaste: Schieber und Balken wandern gemeinsam.
    await fireEvent.keyDown(leiste, { key: "ArrowRight" });
    expect(wert()).toBeGreaterThan(vorher.wert);
    expect(balkenLinks(), "die Ansicht folgt der Leiste").not.toBe(vorher.balken);
    await fireEvent.keyDown(leiste, { key: "ArrowLeft" });
    expect(wert()).toBe(vorher.wert);

    // Ziehen am Schieber verschiebt die Ansicht, ein Klick in die Leiste springt.
    await fireEvent.pointerDown(schieber, { button: 0, clientX: 0, pointerId: 1 });
    await fireEvent.pointerMove(schieber, { clientX: 1, pointerId: 1 });
    await fireEvent.pointerUp(schieber, { clientX: 1, pointerId: 1 });
    expect(wert()).toBeGreaterThan(vorher.wert);
    leiste.getBoundingClientRect = () => ({ left: 0, width: 200, top: 0, height: 10, right: 200, bottom: 10, x: 0, y: 0, toJSON: () => ({}) });
    await fireEvent.click(leiste, { clientX: 0 });
    expect(wert(), "ganz links").toBe(0);
  });

  it("zeigt Spielern keine Werkzeuge", async () => {
    render(MitSeite, { zustand: zustand("spieler"), seite: "historik:bereich1:hist00001" });
    await screen.findByRole("heading", { name: "Länder der Welt" });
    expect(screen.queryByRole("button", { name: /Einstellungen für/ })).toBeNull();
    expect(screen.queryByRole("button", { name: "Zeile hinzufügen" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Geburten und Tode ausblenden" })).toBeNull();
  });

  it("zeigt einen leeren Baum mit der Chronik", async () => {
    kern.lade.mockImplementation(async () => ({ ...historik({ zeilen: [] }), zeilen: [] }));
    render(MitSeite, { zustand: zustand(), seite: "historik:bereich1:hist00001" });
    expect(await screen.findByText("Dieser Historikbaum ist noch leer.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Erste Zeile hinzufügen" })).toBeTruthy();
  });
});
