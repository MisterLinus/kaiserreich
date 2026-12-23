// Abnahme Phase 3, Schritt 6: Einrasten im Stammbaum, Ansichtsschalter,
// Verweis-Pfeile und Historikbäume mit Zeitstrahl. Alle Länder, Personen und
// Bäume sind erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Historikansicht, Historikbaum, Stammbaum } from "../src/lib/kern";
import { freieReihe, jahresschritt, mitReihen, nimmHistorikSchrittZurueck, rasteTagEin, reiheDarueber, verschiebe } from "../src/lib/historik";
import { ABSTAND_X, nimmSchrittZurueck, rasteEin } from "../src/lib/stammbaum";

const kern = vi.hoisted(() => ({ lade: vi.fn(), speichere: vi.fn(), artikelzeit: vi.fn(), zuruecksetzen: vi.fn(), neueZeile: vi.fn(), tage: vi.fn(), suche: vi.fn() }));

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
  neueHistorikzeile: kern.neueZeile,
  historikTage: kern.tage,
  dateiUrl: (pfad: string) => `medien://${pfad}`,
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: kern.suche,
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
        eintraege: [
          { kennung: "krieg0001", titel: "Großer Krieg", nur_spielleitung: false },
          { kennung: "kaiser001", titel: "Kaiser", nur_spielleitung: false },
        ],
        reihe: 0,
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
        eintraege: [],
        reihe: 1,
        fehlt: false,
        nur_spielleitung: true,
      },
    ],
    jahre: Array.from({ length: 18 }, (_, i) => ({ tag: (i - 3) * 400, jahr: i - 2, text: `${i - 2}` })),
    gegenwart: 5000,
    von: -1000,
    bis: 6000,
    anfang_text: null,
    ende_text: null,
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
  kern.neueZeile.mockReset();
  kern.neueZeile.mockResolvedValue({ id: "x", artikel: "stadt0001", von: 800, bis: 1199 });
  kern.tage.mockReset();
  // „Jahr n“ beginnt am Tag (n - 1) · 400.
  kern.tage.mockImplementation(async (_b: string, _k: string, text: string) => {
    if (!/^-?\d+$/.test(text)) throw { meldung: "Das ist kein Datum." };
    return [(Number(text) - 1) * 400, Number(text) * 400 - 1];
  });
  kern.suche.mockReset();
  kern.suche.mockResolvedValue({ treffer: [], gesamt: 0 });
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
  it("legt Balken in die nächste freie Reihe, damit sich nie zwei überdecken (H5)", () => {
    const alle = [
      { id: "a", reihe: 0, von: 0, bis: 100 },
      { id: "b", reihe: 1, von: 50, bis: null },
      { id: "c", reihe: 3, von: null, bis: null },
    ];
    const frei = (von: number, bis: number | null, reihe: number) => freieReihe(alle, { id: "neu", reihe, von, bis }, 200);
    expect(frei(100, 150, 0), "wo einer endet, beginnt der nächste").toBe(0);
    expect(frei(90, 150, 0), "Reihe 1 ist bis heute belegt").toBe(2);
    expect(frei(200, 300, 1), "ein offener Balken reicht bis heute").toBe(1);
    expect(frei(500, 600, 3), "ohne Zeit belegt ein Balken die ganze Reihe").toBe(4);
    expect(freieReihe(alle, alle[0], 200), "sich selbst ist keiner im Weg").toBe(0);
  });
  it("macht über einem Balken eine Reihe frei", () => {
    const b = mitReihen({ zeilen: [{ id: "a" }, { id: "b" }, { id: "c" }] }, [
      { id: "a", reihe: 0, von: 0, bis: 1 },
      { id: "b", reihe: 1, von: 0, bis: 1 },
      { id: "c", reihe: 2, von: 0, bis: 1 },
    ]);
    expect(reiheDarueber(b, "b").zeilen?.map((z) => z.reihe)).toEqual([0, 2, 3]);
  });
  it("nimmt einen Schritt zurück, ohne spätere Arbeit zu verlieren", () => {
    const vorher: Historikbaum = { zeilen: [{ id: "a", von: 1 }] };
    const nachher: Historikbaum = { zeilen: [{ id: "a", von: 5 }], lebensdaten_aus: true, anfang: 5, ende: 9 };
    const spaeter: Historikbaum = { zeilen: [{ id: "a", von: 5 }, { id: "b", name: "Neu" }], lebensdaten_aus: true, anfang: 5, ende: 9 };
    const zurueck = nimmHistorikSchrittZurueck(spaeter, nachher, vorher);
    expect(zurueck.zeilen).toEqual([{ id: "a", von: 1 }, { id: "b", name: "Neu" }]);
    expect([zurueck.lebensdaten_aus, zurueck.anfang, zurueck.ende]).toEqual([undefined, undefined, undefined]);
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
    const speichere = async (_b: string, _k: string, b: { lebensdaten_aus?: boolean }) => void kern.lade.mockImplementation(async () => historik({ lebensdaten_aus: !!b.lebensdaten_aus }));
    kern.speichere.mockImplementationOnce(speichere).mockImplementationOnce(speichere);
    render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await fireEvent.click(screen.getByRole("button", { name: "Geburten und Tode ausblenden" }));
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    expect(kern.speichere.mock.calls[0][2].lebensdaten_aus).toBe(true);
    await z.verlauf.zurueck();
    expect(kern.speichere.mock.calls[1][2].lebensdaten_aus).toBeFalsy();
  });

  it("zieht einen Balken; der Artikel bekommt die Zeit nur auf Klick (H6, H12)", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await bearbeite();
    // Nach dem Speichern steht der Balken, wo er losgelassen wurde.
    kern.lade.mockImplementation(async () => {
      const h = historik();
      const neu = kern.speichere.mock.lastCall?.[2].zeilen[0];
      if (neu) Object.assign(h.zeilen[0], { von: neu.von, bis: neu.bis });
      return h;
    });
    const balken = container.querySelector(".balken") as HTMLElement;
    await fireEvent.pointerDown(balken, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 200, clientY: 10, altKey: true });
    await fireEvent.pointerUp(window, { clientX: 200, clientY: 10 });
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    const zeile = kern.speichere.mock.calls[0][2].zeilen[0];
    expect(zeile.von).toBeGreaterThan(0);
    expect(zeile.bis - zeile.von).toBe(4000);
    expect(screen.queryByRole("dialog"), "kein Fenster fragt nach").toBeNull();
    expect(kern.artikelzeit).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Altes Reich bearbeiten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Artikel anpassen" }));
    await waitFor(() => expect(kern.artikelzeit).toHaveBeenCalledWith("bereich1", "reich0001", zeile.von, zeile.bis));
    await z.verlauf.zurueck();
    expect(kern.zuruecksetzen).toHaveBeenCalledWith("bereich1", "reich0001", { von: "1", bis: "10" });
  });

  it("rastet beim Ziehen an einem Jahresanfang ein, außer mit Alt", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await bearbeite();
    const balken = container.querySelector(".balken") as HTMLElement;
    await fireEvent.pointerDown(balken, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 150, clientY: 10 });
    expect(container.querySelector(".hilfslinie")).toBeTruthy();
    await fireEvent.pointerUp(window, { clientX: 150, clientY: 10 });
    await waitFor(() => expect(kern.speichere).toHaveBeenCalled());
    const zeile = kern.speichere.mock.calls[0][2].zeilen[0];
    // Ein Ende sitzt genau auf einem Jahresanfang, Ereignis, Balkenende oder der Gegenwart.
    const ziele = new Set([...historik().jahre.map((j) => j.tag), 500, 1000, 2000, 3000, 5000]);
    expect(ziele.has(zeile.von) || ziele.has(zeile.bis)).toBe(true);

    // Mit Alt erscheint keine Hilfslinie.
    await fireEvent.pointerDown(container.querySelector(".balken") as HTMLElement, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 150, clientY: 10, altKey: true });
    expect(container.querySelector(".hilfslinie")).toBeNull();
    await fireEvent.pointerUp(window, { clientX: 150, clientY: 10 });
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
    expect(screen.queryByRole("button", { name: "Bearbeiten" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Balken" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Geburten und Tode ausblenden" })).toBeNull();
  });

  it("zeigt einen leeren Baum gleich als Buch mit Zeitstrahl (H1)", async () => {
    kern.lade.mockImplementation(async () => ({ ...historik({ zeilen: [] }), zeilen: [] }));
    const { container } = render(MitSeite, { zustand: zustand(), seite: "historik:bereich1:hist00001" });
    expect(await screen.findByText("Dieser Historikbaum ist noch leer.")).toBeTruthy();
    await bearbeite();
    expect(container.querySelector(".buch .strahl")).toBeTruthy();
    expect(container.querySelectorAll(".strich").length).toBeGreaterThan(2);
    expect(kern.speichere, "Ansehen und Bearbeiten schreibt noch nichts").not.toHaveBeenCalled();
  });
});

/** Schaltet das Bearbeiten ein, wenn die Seite steht. */
async function bearbeite() {
  await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
  await new Promise((r) => requestAnimationFrame(r));
}

describe("Historikbaum bearbeiten (Umbau in 0.4.4)", () => {
  /** Ein Kern im Kleinen: Was gespeichert wird, kommt beim nächsten Laden zurück. */
  function mitGedaechtnis(roh: Historikbaum = { zeilen: [] }) {
    let jetzt = roh;
    kern.speichere.mockImplementation(async (_b: string, _k: string, neu: Historikbaum) => void (jetzt = structuredClone(neu)));
    kern.lade.mockImplementation(async () => ({
      ...historik(),
      roh: structuredClone(jetzt),
      zeilen: (jetzt.zeilen ?? []).map((z, i) => ({
        ...historik().zeilen[1],
        id: z.id,
        titel: z.artikel ? "Hafenstadt" : (z.name ?? "Ohne Namen"),
        artikel: z.artikel ? kurz(z.artikel, "Hafenstadt") : null,
        unter: null,
        von: z.von ?? null,
        bis: z.bis ?? null,
        reihe: z.reihe ?? i,
        zeit_text: "1 bis 2",
        artikel_von: z.artikel ? 800 : null,
        artikel_bis: z.artikel ? 1199 : null,
        nur_spielleitung: false,
      })),
    }));
    return { jetzt: () => jetzt };
  }
  const oeffne = async (z = zustand()) => {
    const r = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    await bearbeite();
    return { z, blatt: r.container.querySelector(".blatt") as HTMLElement, ...r };
  };

  it("legt mit Doppelklick, langem Fingerdruck und Knopf Balken an, ohne den Baum zu verdecken (H3, H7)", async () => {
    const kernlein = mitGedaechtnis();
    const { z, blatt } = await oeffne();
    await fireEvent.dblClick(blatt, { clientX: 300, clientY: 70 });
    await waitFor(() => expect(kernlein.jetzt().zeilen).toHaveLength(1));
    const erster = kernlein.jetzt().zeilen![0];
    expect(erster.reihe, "in der Reihe unter dem Zeiger").toBe(1);
    expect(erster.von! % 400, "am Jahresanfang eingerastet").toBe(0);
    expect(erster.bis!).toBeGreaterThan(erster.von!);
    expect(await screen.findByLabelText("Name des Balkens")).toBeTruthy();
    expect(screen.queryByRole("dialog")).toBeNull();

    await fireEvent.pointerDown(blatt, { button: 0, pointerType: "touch", clientX: 300, clientY: 70 });
    await waitFor(() => expect(kernlein.jetzt().zeilen).toHaveLength(2), { timeout: 1500 });
    await fireEvent.pointerUp(window);
    expect(kernlein.jetzt().zeilen![1].reihe, "die Stelle ist belegt, also die nächste Reihe").toBe(2);

    await fireEvent.click(screen.getByRole("button", { name: "Balken" }));
    await waitFor(() => expect(kernlein.jetzt().zeilen).toHaveLength(3));
    for (const uebrig of [2, 1, 0]) {
      await z.verlauf.zurueck();
      expect(kernlein.jetzt().zeilen, "jedes Anlegen einzeln zurück").toHaveLength(uebrig);
    }
  });

  it("verknüpft einen Balken, wechselt und löst; nur ein frischer springt auf die Zeit des Artikels (H4)", async () => {
    const kernlein = mitGedaechtnis({ zeilen: [{ id: "alt", name: "Von Hand", von: 0, bis: 399 }] });
    kern.suche.mockResolvedValue({ treffer: [{ artikel: kurz("stadt0001", "Hafenstadt"), stellen: [] }], gesamt: 1 });
    const { z, blatt } = await oeffne();
    const waehle = async () => {
      await fireEvent.input(await screen.findByRole("combobox", { name: "Artikel für den Balken" }), { target: { value: "Hafen" } });
      await fireEvent.click(await within(await screen.findByRole("listbox")).findByRole("option", { name: /Hafenstadt/ }));
    };
    await fireEvent.click(await screen.findByRole("button", { name: "Von Hand bearbeiten" }));
    await waehle();
    await waitFor(() => expect(kernlein.jetzt().zeilen![0].artikel).toBe("stadt0001"));
    expect([kernlein.jetzt().zeilen![0].von, kernlein.jetzt().zeilen![0].bis], "die eigene Zeit bleibt").toEqual([0, 399]);
    expect(kern.suche.mock.calls.every(([, a]) => a.kategorie === null), "jede Kategorie").toBe(true);

    // Lösen: Der Name bleibt am Balken stehen. Strg+Z verknüpft wieder.
    await fireEvent.click(await screen.findByRole("button", { name: "Lösen" }));
    await waitFor(() => expect(kernlein.jetzt().zeilen![0].artikel).toBeNull());
    expect(kernlein.jetzt().zeilen![0].name).toBe("Hafenstadt");
    await z.verlauf.zurueck();
    expect(kernlein.jetzt().zeilen![0].artikel).toBe("stadt0001");

    // Ein frischer Balken mit demselben Artikel springt auf dessen Zeit.
    await fireEvent.dblClick(blatt, { clientX: 600, clientY: 200 });
    await waitFor(() => expect(kernlein.jetzt().zeilen).toHaveLength(2));
    await waehle();
    await waitFor(() => expect(kernlein.jetzt().zeilen![1]).toMatchObject({ artikel: "stadt0001", von: 800, bis: 1199 }));
  });

  it("zieht Balken in eine andere Reihe, ohne ihre Zeit zu ändern, und nimmt getippte Zeiten (H6)", async () => {
    const kernlein = mitGedaechtnis({ zeilen: [{ id: "a", name: "A", von: 0, bis: 399 }, { id: "b", name: "B", von: 0, bis: 399 }] });
    await oeffne();
    const a = await screen.findByRole("button", { name: "A bearbeiten" });
    await fireEvent.pointerDown(a, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 104, clientY: 74 });
    await fireEvent.pointerUp(window);
    await waitFor(() => expect(kernlein.jetzt().zeilen![0].reihe, "Reihe 1 ist belegt").toBe(2));
    expect([kernlein.jetzt().zeilen![0].von, kernlein.jetzt().zeilen![0].bis]).toEqual([0, 399]);

    await fireEvent.click(screen.getByRole("button", { name: "A bearbeiten" }));
    await fireEvent.input(await screen.findByLabelText("Beginn"), { target: { value: "3" } });
    await fireEvent.input(screen.getByLabelText("Ende"), { target: { value: "4" } });
    await fireEvent.click(screen.getByRole("button", { name: "Setzen" }));
    await waitFor(() => expect(kernlein.jetzt().zeilen![0]).toMatchObject({ von: 800, bis: 1599 }));
    await fireEvent.input(screen.getByLabelText("Ende"), { target: { value: "Unsinn" } });
    await fireEvent.click(screen.getByRole("button", { name: "Setzen" }));
    expect(await screen.findByText(/kein Datum/)).toBeTruthy();
  });

  it("trägt ein, von wann bis wann der Strahl reicht (H2, H7)", async () => {
    const kernlein = mitGedaechtnis();
    const { z } = await oeffne();
    await fireEvent.change(screen.getByLabelText("Der Zeitstrahl beginnt"), { target: { value: "2" } });
    await waitFor(() => expect(kernlein.jetzt().anfang).toBe(400));
    await fireEvent.change(screen.getByLabelText("Der Zeitstrahl endet"), { target: { value: "9" } });
    await waitFor(() => expect(kernlein.jetzt().ende).toBe(3599));
    await fireEvent.change(screen.getByLabelText("Der Zeitstrahl endet"), { target: { value: "1" } });
    expect(await screen.findByText(/liegt vor seinem Anfang/)).toBeTruthy();
    await z.verlauf.zurueck();
    expect([kernlein.jetzt().anfang, kernlein.jetzt().ende ?? null]).toEqual([400, null]);
  });

  it("lässt außerhalb des Bearbeitens nichts verrutschen; ein Klick öffnet den Artikel (H8)", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite: "historik:bereich1:hist00001" });
    const balken = await screen.findByRole("button", { name: "Altes Reich" });
    await fireEvent.pointerDown(balken, { button: 0, clientX: 100, clientY: 10 });
    await fireEvent.pointerMove(window, { clientX: 300, clientY: 90 });
    await fireEvent.pointerUp(window);
    await fireEvent.dblClick(container.querySelector(".blatt") as HTMLElement, { clientX: 300, clientY: 200 });
    await fireEvent.keyDown(balken, { key: "Delete" });
    expect(kern.speichere).not.toHaveBeenCalled();
    await fireEvent.click(balken);
    expect(z.flaeche.aktiveSeite).toBe("artikel:bereich1:reich0001");
  });

  it("rückt Balken mit der Tastatur um ein Jahr oder eine Reihe", async () => {
    const kernlein = mitGedaechtnis({ zeilen: [{ id: "a", name: "A", von: 0, bis: 399 }] });
    await oeffne();
    const taste = async (key: string, shiftKey = false) => fireEvent.keyDown(await screen.findByRole("button", { name: "A bearbeiten" }), { key, shiftKey });
    await taste("ArrowRight");
    await waitFor(() => expect(kernlein.jetzt().zeilen![0]).toMatchObject({ von: 400, bis: 799, reihe: 0 }));
    await taste("ArrowRight", true);
    await waitFor(() => expect(kernlein.jetzt().zeilen![0]).toMatchObject({ von: 400, bis: 1199 }));
    await taste("ArrowDown");
    await waitFor(() => expect(kernlein.jetzt().zeilen![0].reihe).toBe(1));
  });
});
