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
  ladeKivorschau: vi.fn(),
  ladeKiauftraege: vi.fn(),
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

import { ladeKiauftraege, ladeKiExport, ladeKivorschau, type Arbeitsbereich } from "../src/lib/kern";
import { alleSeiten, seitentitel } from "../src/lib/seiten";
import { kiseite, leseWikiseite, profilnamen } from "../src/lib/wiki.svelte";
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

describe("Seiten der KI (0.5.0)", () => {
  const mitKi = (rolle: "admin" | "spieler", ki = true) => {
    const z = zustand(rolle);
    z.info = { ki } as Zustand["info"];
    return z;
  };
  /** Die gewöhnliche App, in der die KI auf diesem Gerät eingeschaltet ist oder nicht. */
  const inDerApp = (rolle: "admin" | "spieler", an = true) => {
    const z = mitKi(rolle, false);
    z.kischalter = { sichtbar: true, an, schluessel: true, hindernis: null };
    return z;
  };

  it("bietet „KI-Auftrag …“ am Artikel nur der Spielleitung an, in der gewöhnlichen App nur eingeschaltet", async () => {
    vi.mocked(ladeKivorschau).mockRejectedValue({ art: "ki", meldung: "noch nicht gebaut" });
    for (const z of [mitKi("spieler"), mitKi("admin", false), inDerApp("spieler"), inDerApp("admin", false)]) {
      const { unmount } = render(MitSeite, { zustand: z, seite: "artikel:bereich1:anna00001" });
      await screen.findByText("Anna mahlt Korn.");
      expect(screen.queryByText("KI-Auftrag …")).toBeNull();
      unmount();
    }
    const app = render(MitSeite, { zustand: inDerApp("admin"), seite: "artikel:bereich1:anna00001" });
    await screen.findByText("KI-Auftrag …");
    app.unmount();
    render(MitSeite, { zustand: mitKi("admin"), seite: "artikel:bereich1:anna00001" });
    (await screen.findByText("KI-Auftrag …")).click();
    await screen.findByRole("dialog", { name: "KI-Auftrag" });
    await screen.findByText(/noch nicht gebaut/);
    expect(ladeKivorschau).toHaveBeenLastCalledWith({ bereich: "bereich1", art: "widerspruch", profil: "wiki-lektor", artikel: "anna00001" });
    screen.getByRole("button", { name: "Abbrechen" }).click();
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "KI-Auftrag" })).toBeNull());
  });

  it("Spieler und die Spieleransicht sehen nichts von der KI", async () => {
    vi.mocked(ladeKiauftraege).mockClear();
    vi.mocked(ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [{ offen: 2 }, { offen: 1 }] as never, unlesbar: [], bytes: 0 });
    const { default: Seitenleiste } = await import("../src/rahmen/Seitenleiste.svelte");
    const { default: MitKomponente } = await import("./hilfen/MitKomponente.svelte");
    const mitSchutz = (z: Zustand, schutz: object) => {
      z.schutz = schutz as never;
      return z;
    };
    // Beide Fassungen: die Testversion und die gewöhnliche App.
    const zu = [mitKi, inDerApp].flatMap((neu) => [neu("spieler"), mitSchutz(neu("admin"), { ansicht: { name: "Anna" } }), mitSchutz(neu("admin"), { gesperrt: true }), neu("admin", false)]);
    expect([zu[2].gesperrt, zu[6].gesperrt]).toEqual([true, true]);
    for (const z of [...zu, mitKi("admin"), inDerApp("admin")]) {
      const sieht = z.mitKi;
      expect(sieht).toBe(!zu.includes(z));
      vi.mocked(ladeKiauftraege).mockClear();
      z.bereiche = [{ id: "bereich1", name: "Welt", einstellungen: { wiki: {} } } as never];
      z.flaeche.zeige("bereich:bereich1");
      const leiste = render(MitKomponente, { zustand: z, komponente: Seitenleiste });
      await screen.findByText("Statistiken");
      expect(!!screen.queryByRole("button", { name: "KI" }), "Seitenleiste").toBe(sieht);
      expect(!!screen.queryByText("Posteingang"), "Seitenleiste").toBe(sieht);
      if (sieht) await screen.findByRole("button", { name: "Posteingang 3 offen" });
      else expect(ladeKiauftraege).not.toHaveBeenCalled();
      leiste.unmount();
      // Das Menü „…“ am Artikel.
      const artikel = render(MitSeite, { zustand: z, seite: "artikel:bereich1:anna00001" });
      await screen.findByText("Anna mahlt Korn.");
      expect(!!screen.queryByText("KI-Auftrag …"), "Menü").toBe(sieht);
      artikel.unmount();
      // Ein wiederhergestellter Tab.
      for (const unter of [undefined, "auftraege", "posteingang", "entscheidungen", "verlauf", "bildangaben", "profil-bildarchivar", "bericht-akte00001"]) {
        if (sieht) continue;
        const tab = render(MitSeite, { zustand: z, seite: kiseite("bereich1", unter) });
        await screen.findByText("Diese Seite gibt es nur für die Spielleitung.");
        expect(screen.queryByRole("heading"), unter).toBeNull();
        tab.unmount();
      }
    }
  });

  it("führt zu jeder Unterseite", async () => {
    for (const [unter, titel] of [[undefined, "KI-Übersicht"], ["posteingang", "KI-Posteingang"], ["entscheidungen", "KI-Entscheidungen"], ["bildangaben", "KI-Bildangaben"], ["profil-bildarchivar", "KI-Profil"]] as const) {
      const { unmount } = render(MitSeite, { zustand: mitKi("admin"), seite: kiseite("bereich1", unter) });
      await screen.findByRole("heading", { name: titel });
      expect(seitentitel(kiseite("bereich1", unter), [])).toBe(titel);
      unmount();
    }
    expect(seitentitel(kiseite("bereich1", "auftraege"), [])).toBe("KI-Aufträge");
    // Spieler, Spieleransicht und ausgeschaltete KI: kein Hinweis auf sie.
    for (const unter of ["auftraege", "posteingang", "profil-bildarchivar", "bericht-a"]) {
      expect(seitentitel(kiseite("bereich1", unter), [], false)).toBe("Unbekannte Seite");
    }
    profilnamen["bildarchivar"] = "Bildarchivar";
    expect(seitentitel(kiseite("bereich1", "profil-bildarchivar"), [])).toBe("KI-Profil: Bildarchivar");
    delete profilnamen["bildarchivar"];
  });

  it("zeigt Spielern auf der Seite nichts und steht in keiner Liste", async () => {
    vi.mocked(ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [], unlesbar: [], bytes: 0 });
    const { unmount } = render(MitSeite, { zustand: mitKi("spieler"), seite: kiseite("bereich1") });
    await screen.findByText(/Diese Seite gibt es nur für die Spielleitung\./);
    expect(ladeKiauftraege).not.toHaveBeenCalled();
    unmount();
    const verwaltung = mitKi("admin");
    const { unmount: ab } = render(MitSeite, { zustand: verwaltung, seite: kiseite("bereich1", "auftraege") });
    await screen.findByText("Noch gibt es keinen Auftrag.");
    (await screen.findByRole("button", { name: "Verlauf" })).click();
    expect(verwaltung.flaeche.aktiveSeite).toBe(kiseite("bereich1", "verlauf"));
    ab();
    render(MitSeite, { zustand: mitKi("admin"), seite: kiseite("bereich1", "verlauf") });
    await screen.findByRole("heading", { name: "KI-Verlauf" });
    expect(seitentitel(kiseite("bereich1", "verlauf"), [])).toBe("KI-Verlauf");
    expect(leseWikiseite(kiseite("bereich1", "bericht-akte00001"))).toEqual({ art: "ki", bereich: "bereich1", unter: "bericht-akte00001" });
    const welt = { id: "bereich1", name: "Welt", art: "welt", ordner: "Welt" } as Arbeitsbereich;
    expect(alleSeiten([welt]).some((s) => s.seite.startsWith("ki:"))).toBe(false);
  });
});

describe("Verwalten nur für den Admin", () => {
  for (const rolle of ["admin", "spieler"] as const) {
    const sieht = rolle === "admin";
    it(`${sieht ? "zeigt" : "verbirgt"} „In den Papierkorb“ in der Auswahl für ${rolle === "admin" ? "den Admin" : "Spieler"}`, async () => {
      render(MitSeite, { zustand: zustand(rolle), seite: "kategorie:bereich1:lebewesen" });
      // 0.5.7: Spieler wählen aus, um Artikel in ihre Ordner zu legen. Alles andere sehen sie nicht.
      (await screen.findByRole("button", { name: "Auswählen" })).click();
      await screen.findByRole("region", { name: sieht ? "Umhängen" : "Auswahl" });
      expect(screen.getByRole("form", { name: "In die Lese-Ecke legen" })).toBeTruthy();
      expect(!!screen.queryByRole("button", { name: "Umhängen" })).toBe(sieht);
      expect(!!screen.queryByRole("button", { name: "Freigabe setzen" })).toBe(sieht);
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
