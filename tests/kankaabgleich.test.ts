// Abnahme Fehlerblock C: die Seite „Kanka-Abgleich“, der Umzugsnachweis im
// Debug-Menü und die Meldung über einen unvollständigen Tausch. Alle Daten
// sind erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladePruefliste: vi.fn(),
  ladeKankaabgleich: vi.fn(),
  entscheideImAbgleich: vi.fn(),
  nimmKankaZurueck: vi.fn(),
  ladeUmzugsnachweis: vi.fn(),
  speichereUmzugsnachweis: vi.fn(),
  ladeSystemangaben: vi.fn(async () => null),
  ladeSicherung: vi.fn(async () => null),
  ladeOffeneTausche: vi.fn(),
  loeseTausch: vi.fn(),
}));

import Kankaabgleich from "../src/seiten/Kankaabgleich.svelte";
import DebugMenue from "../src/ansichten/DebugMenue.svelte";
import TauschMeldung from "../src/ansichten/TauschMeldung.svelte";
import {
  entscheideImAbgleich,
  ladeKankaabgleich,
  ladeOffeneTausche,
  ladePruefliste,
  ladeUmzugsnachweis,
  loeseTausch,
  nimmKankaZurueck,
  type Ansicht,
  type Arbeitsbereich,
  type Prueffall,
} from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

function ansicht(titel: string, absaetze: string[], extra: Partial<Ansicht> = {}): Ansicht {
  return {
    kennung: "kanka100",
    titel,
    typ: "lebewesen",
    kategorie: "Lebewesen",
    unter: null,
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
    absaetze: absaetze.map((html, i) => ({ id: `a${i}`, html, nur_spielleitung: false, ueberschrift: null })),
    inhalt: [],
    untereintraege: [],
    karten: [],
    erwaehnungen: [],
    erstellt: "",
    geaendert: "",
    ...extra,
  };
}

const anna: Prueffall = { kennung: "kanka100", titel: "Anna", kategorie: "Lebewesen", art: "aenderung", datei: "artikel/Anna.md", hier_geaendert: true, unterschiede: ["Text"] };
const bert: Prueffall = { kennung: "kanka101", titel: "Bert", kategorie: "Lebewesen", art: "entfernung", datei: "artikel/Bert.md", hier_geaendert: false, unterschiede: ["In Kanka entfernt"] };

function zustand() {
  const z = new Zustand();
  z.rolle = "admin";
  return z;
}

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(ladeKankaabgleich).mockImplementation(async (_id, kennung) =>
    kennung === "kanka100"
      ? { fall: anna, app: ansicht("Anna", ["<p>Gleich.</p>", "<p>Hier umgeschrieben.</p>"]), kanka: ansicht("Anna", ["<p>Gleich.</p>", "<p>Neu aus Kanka.</p>"]) }
      : { fall: bert, app: ansicht("Bert", ["<p>Bert.</p>"]), kanka: null },
  );
});

describe("Kanka-Abgleich", () => {
  it("zeigt die Liste mit Unterschieden, beide Fassungen und markiert nur, was anders ist", async () => {
    vi.mocked(ladePruefliste).mockResolvedValue([anna, bert]);
    render(MitKomponente, { zustand: zustand(), komponente: Kankaabgleich, eigenschaften: { bereich: "b1" } });
    expect((await screen.findByTestId("abgleich-zaehler")).textContent).toBe("0 von 2 entschieden");
    const liste = within(screen.getByRole("list", { name: "Artikel zum Abgleich" }));
    expect(liste.getByText("auch hier geändert")).toBeTruthy();
    expect(liste.getByText("In Kanka entfernt")).toBeTruthy();
    const app = await screen.findByTestId("fassung-app");
    const kanka = screen.getByTestId("fassung-kanka");
    const markiert = (e: HTMLElement) => [...e.querySelectorAll(".absatz.anders")].map((x) => x.textContent?.trim());
    expect(markiert(app)).toEqual(["Hier umgeschrieben."]);
    expect(markiert(kanka)).toEqual(["Neu aus Kanka."]);
    expect(screen.queryByRole("button", { name: /alle/i }), "keine Mehrfachauswahl").toBeNull();
  });

  it("wählt eine ganze Fassung, geht zum nächsten, und Strg+Z nimmt die Wahl zurück", async () => {
    vi.mocked(ladePruefliste).mockResolvedValue([anna, bert]);
    vi.mocked(entscheideImAbgleich).mockResolvedValue({ liste: [bert], ruecknahme: { merkzeichen: 1 } });
    vi.mocked(nimmKankaZurueck).mockResolvedValue([anna, bert]);
    const z = zustand();
    render(MitKomponente, { zustand: z, komponente: Kankaabgleich, eigenschaften: { bereich: "b1" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Kanka-Fassung übernehmen" }));
    expect(entscheideImAbgleich).toHaveBeenCalledWith("b1", "kanka100", true);
    expect((await screen.findByTestId("abgleich-zaehler")).textContent).toBe("1 von 2 entschieden");
    // Der nächste ist ein in Kanka entfernter Artikel.
    expect(await screen.findByRole("button", { name: "In den Papierkorb" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Artikel behalten" })).toBeTruthy();
    expect(z.verlauf.naechsterZurueck?.name).toBe("Kanka-Abgleich: „Anna“ aus Kanka übernommen");
    await z.verlauf.zurueck();
    expect(nimmKankaZurueck).toHaveBeenCalledWith("b1", { merkzeichen: 1 });
    await waitFor(() => expect(screen.getByTestId("abgleich-zaehler").textContent).toBe("0 von 2 entschieden"));
  });

  it("sagt, wenn alles entschieden ist", async () => {
    vi.mocked(ladePruefliste).mockResolvedValue([]);
    render(MitKomponente, { zustand: zustand(), komponente: Kankaabgleich, eigenschaften: { bereich: "b1" } });
    expect(await screen.findByText(/Alles entschieden/)).toBeTruthy();
  });
});

describe("Umzugsnachweis", () => {
  it("zeigt die Zusammenfassung und jede Lücke", async () => {
    vi.mocked(ladeUmzugsnachweis).mockResolvedValue({
      export: "D:/Export",
      erstellt: "",
      eintraege: 3,
      vollstaendig: 1,
      ohne_regel: 0,
      luecken: [
        { kennung: "kanka100", titel: "Anna", kategorie: "Lebewesen", im_papierkorb: false, fehlt: ["Text", "Bild"] },
        { kennung: "kanka120", titel: "Orden", kategorie: "Völker", im_papierkorb: true, fehlt: ["der ganze Artikel"] },
      ],
    });
    const z = zustand();
    z.bereiche = [{ id: "b1", name: "Welt" } as Arbeitsbereich];
    render(MitKomponente, { zustand: z, komponente: DebugMenue });
    await fireEvent.click(screen.getByRole("tab", { name: "Werkzeuge" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Umzug prüfen" }));
    expect((await screen.findByTestId("umzug-summe")).textContent).toContain("1 von 3 vollständig");
    const luecken = within(screen.getByRole("list", { name: "Lücken im Umzug" }));
    expect(luecken.getByText(/fehlt Text, Bild/)).toBeTruthy();
    expect(luecken.getByText(/im Papierkorb/)).toBeTruthy();
  });
});

describe("Unvollständiger Tausch", () => {
  it("fragt nach und tut nichts von selbst", async () => {
    vi.mocked(ladeOffeneTausche).mockResolvedValue([{ id: "tausch-1", verdraengt: 2, ausstehend: 1, fortsetzbar: true }]);
    vi.mocked(loeseTausch).mockResolvedValue([]);
    render(TauschMeldung);
    expect(await screen.findByRole("alertdialog", { name: "Unvollständiger Tausch gefunden" })).toBeTruthy();
    expect(loeseTausch).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Vorigen Stand zurückholen" }));
    expect(loeseTausch).toHaveBeenCalledWith("tausch-1", true);
    expect(await screen.findByText(/Der vorige Stand ist wieder da/)).toBeTruthy();
  });

  it("bietet ohne Plan nur das Zurückholen an", async () => {
    vi.mocked(ladeOffeneTausche).mockResolvedValue([{ id: "tausch-2", verdraengt: 1, ausstehend: 0, fortsetzbar: false }]);
    render(TauschMeldung);
    await screen.findByRole("alertdialog");
    expect(screen.queryByRole("button", { name: "Zu Ende führen" })).toBeNull();
  });

  it("zeigt nichts, wenn kein Tausch offen ist", async () => {
    vi.mocked(ladeOffeneTausche).mockResolvedValue([]);
    render(TauschMeldung);
    await Promise.resolve();
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });
});
