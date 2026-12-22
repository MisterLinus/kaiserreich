// Abnahme Phase 3, Schritt 2: Löschen in Mengen, „Artikel leeren“ und
// „Suchen und Ersetzen“ sind nur für den Admin. Spieler sehen die Knöpfe nicht.
import { render, screen, waitFor } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import type { Ansicht, Entwurf, Kurz, Uebersicht } from "../src/lib/kern";

const kurz: Kurz = {
  kennung: "anna00001",
  titel: "Anna",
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
};
const uebersicht: Uebersicht = {
  kategorien: [{ kennung: "lebewesen", name: "Lebewesen", anzahl: 1, ohne_unter: 0, ausgeblendet: false, unter: [{ name: "NPC", anzahl: 1 }] }],
  ohne_kategorie: 0,
  gesamt: 1,
  staende: [],
  unlesbar: 0,
  kalender: [],
  standardkalender: null,
};

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => uebersicht),
  ladeWikiliste: vi.fn(async () => ({ kacheln: [{ artikel: kurz, gehoert_zu: null, kinder: [] }], gesamt: 1, artikel: 1, seite: 1, seiten: 1 })),
  ladeArtikelansicht: vi.fn(
    async (): Promise<Partial<Ansicht>> => ({
      kennung: "anna00001",
      titel: "Anna",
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
      absaetze: [{ id: "a1", html: "<p>Anna mahlt Korn.</p>", nur_spielleitung: false, ueberschrift: null }],
      inhalt: [],
      untereintraege: [],
      karten: [],
      erwaehnungen: [],
      stammbaeume: [],
      erstellt: "2026-12-01T10:00:00Z",
      geaendert: "2026-12-01T10:00:00Z",
    }),
  ),
  ladeKiExport: vi.fn(),
  ladeEntwurf: vi.fn(
    async (): Promise<Partial<Entwurf>> => ({
      kennung: "anna00001",
      basis: "2026-12-01T10:00:00Z",
      titel: "Anna",
      typ: "lebewesen",
      unter: "NPC",
      uebergeordnet: null,
      nur_spielleitung: false,
      stand: null,
      tags: [],
      bild: null,
      von: null,
      bis: null,
      kalender: null,
      felder: [],
      absaetze: [{ id: "a1", text: "Anna mahlt Korn.", nur_spielleitung: false }],
      quelltext: null,
      karten: [],
      namen: {},
    }),
  ),
  ladeFormular: vi.fn(async () => ({ felder: [], staende: [] })),
  ladeVorschau: vi.fn(async (_id: string, texte: string[]) => texte.map((t) => `<p>${t}</p>`)),
  ladeVorschlaege: vi.fn(async () => ({ vorschlaege: [], html: {} })),
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: vi.fn(async () => ({ treffer: [], gesamt: 0 })),
}));

import { ladeKiExport } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

function zustand(rolle: "admin" | "spieler") {
  const z = new Zustand();
  z.rolle = rolle;
  z.ansicht = "arbeit";
  return z;
}

describe("KI-Export (0.4.5)", () => {
  it("nimmt Geheimes nur mit Haken mit, und der Haken gilt nur einmal (D29, D30)", async () => {
    const kopiert = vi.fn(async (_t: string) => {});
    Object.defineProperty(navigator, "clipboard", { value: { writeText: kopiert }, configurable: true });
    vi.mocked(ladeKiExport).mockImplementation(async (_b, _k, _t, geheim) => (geheim ? { text: "mit [GEHEIM]", ausgelassen: false } : { text: "offen", ausgelassen: true }));
    const z = zustand("admin");
    const melde = vi.spyOn(z, "melde");
    render(MitSeite, { zustand: z, seite: "artikel:bereich1:anna00001" });
    await screen.findByText("Anna mahlt Korn.");
    const knopf = screen.getByRole("button", { name: "KI-Export" });
    const haken = screen.getByLabelText("Geheimes mitnehmen") as HTMLInputElement;
    expect(haken.checked).toBe(false);
    knopf.click();
    await waitFor(() => expect(kopiert).toHaveBeenLastCalledWith("offen"));
    expect(ladeKiExport).toHaveBeenLastCalledWith("bereich1", "anna00001", "artikel", false);
    expect(melde).toHaveBeenLastCalledWith(expect.stringContaining("Geheimes ist nicht dabei"));
    haken.click();
    knopf.click();
    await waitFor(() => expect(kopiert).toHaveBeenLastCalledWith("mit [GEHEIM]"));
    await waitFor(() => expect(haken.checked, "beim nächsten Mal ist Geheimes wieder draußen").toBe(false));
    // Ein ganz geheimer Artikel wird ohne Haken gar nicht kopiert.
    vi.mocked(ladeKiExport).mockResolvedValue({ text: null, ausgelassen: true });
    knopf.click();
    await waitFor(() => expect(melde).toHaveBeenLastCalledWith(expect.stringContaining("ganz geheim")));
    expect(kopiert).toHaveBeenCalledTimes(2);
  });
});

describe("Verwalten nur für den Admin", () => {
  for (const rolle of ["admin", "spieler"] as const) {
    const sieht = rolle === "admin";
    it(`${sieht ? "zeigt" : "verbirgt"} „In den Papierkorb“ in der Auswahl für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      render(MitSeite, { zustand: zustand(rolle), seite: "kategorie:bereich1:lebewesen" });
      // 0.4.1: Spieler bekommen das Auswählen gar nicht erst.
      if (!sieht) {
        await screen.findAllByRole("link");
        expect(screen.queryByRole("button", { name: "Auswählen" })).toBeNull();
        return;
      }
      (await screen.findByRole("button", { name: "Auswählen" })).click();
      await screen.findByRole("region", { name: "Umhängen" });
      expect(!!screen.queryByRole("button", { name: "In den Papierkorb" })).toBe(sieht);
    });

    it(`${sieht ? "zeigt" : "verbirgt"} „Artikel leeren“ im Artikelmenü für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      render(MitSeite, { zustand: zustand(rolle), seite: "artikel:bereich1:anna00001" });
      await screen.findByText("Anna mahlt Korn.");
      expect(!!screen.queryByRole("button", { name: "Artikel leeren" })).toBe(sieht);
      expect(!!screen.queryByRole("button", { name: "Leeren und aus Zwischenablage einfügen" })).toBe(sieht);
      expect(!!screen.queryByRole("button", { name: "KI-Export" })).toBe(sieht);
      expect(!!screen.queryByLabelText("Geheimes mitnehmen")).toBe(sieht);
    });

    it(`${sieht ? "zeigt" : "verbirgt"} „Leeren“ im Editor für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      render(MitSeite, { zustand: zustand(rolle), seite: "bearbeiten:bereich1:anna00001" });
      await screen.findByRole("textbox", { name: "Titel" });
      expect(!!screen.queryByRole("button", { name: "Leeren" })).toBe(sieht);
      expect(!!screen.queryByRole("button", { name: "Leeren und einfügen" })).toBe(sieht);
    });
  }

  for (const rolle of ["admin", "spieler"] as const) {
    it(`öffnet Suchen und Ersetzen mit Strg+H ${rolle === "admin" ? "für den Admin" : "für Spieler nicht"}`, async () => {
      const z = zustand(rolle);
      z.flaeche.zeige("bearbeiten:bereich1:anna00001");
      render(MitSeite, { zustand: z, seite: "bearbeiten:bereich1:anna00001" });
      await screen.findByRole("textbox", { name: "Titel" });
      z.fuehreAus("editor.ersetzen");
      await new Promise((r) => setTimeout(r, 20));
      expect(!!screen.queryByRole("region", { name: "Suchen und Ersetzen" })).toBe(rolle === "admin");
    });
  }
});

// Abnahme 0.4.1: Spieler sehen nirgends Bearbeiten, Anlegen oder
// Werkstatt-Seiten; die Spielleitung sieht alles wie bisher.
describe("Spielerversion ohne Werkstatt (0.4.1)", () => {
  for (const rolle of ["admin", "spieler"] as const) {
    const sieht = rolle === "admin";
    it(`${sieht ? "zeigt" : "verbirgt"} Bearbeiten am Artikel für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      render(MitSeite, { zustand: zustand(rolle), seite: "artikel:bereich1:anna00001" });
      await screen.findByText("Anna mahlt Korn.");
      expect(!!screen.queryByRole("button", { name: /Bearbeiten/ })).toBe(sieht);
    });

    it(`${sieht ? "zeigt" : "verbirgt"} Anlegen und Werkstatt in der Seitenleiste für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      const z = zustand(rolle);
      z.bereiche = [{ id: "bereich1", name: "Welt", einstellungen: { wiki: {} } } as never];
      z.flaeche.zeige("bereich:bereich1");
      const { default: Seitenleiste } = await import("../src/rahmen/Seitenleiste.svelte");
      const { default: MitKomponente } = await import("./hilfen/MitKomponente.svelte");
      render(MitKomponente, { zustand: z, komponente: Seitenleiste });
      await screen.findByText("Statistiken");
      for (const name of ["Neuen Eintrag anlegen", "Kategorien und Felder", "Listen", "Verlinkung"]) {
        expect(!!screen.queryByText(new RegExp(name)), name).toBe(sieht);
      }
      if (!sieht) {
        for (const name of ["Gesichertes", "Papierkorb"]) expect(screen.queryByText(name), name).toBeNull();
      }
    });
  }
});
