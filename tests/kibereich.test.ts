// 0.5.0, Schritt 5: Übersicht, Verlauf mit Prüfstand und Aufträge im Bereich
// „KI“. Was gezählt und gerechnet wird, prüfen die Rust-Tests. Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  ladeKiauftraege: vi.fn(),
  ladeKiprotokoll: vi.fn(),
  ladeKipruefstand: vi.fn(),
  ladeKiuebersicht: vi.fn(),
  nimmKiaenderungZurueck: vi.fn(),
}));

import * as kern from "../src/lib/kern";
import type { Kiaktenzeile, Kiauftragsnachricht, Kiprotokollzeile, Kipruefstand, Kiuebersicht } from "../src/lib/kern";
import { artikelseite, kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import Seite from "../src/seiten/Seite.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const B = "bereich1";
const DOLLAR = 1_000_000_000;
const horcher = new Set<(n: kern.Nachricht<unknown>) => void>();
const sage = (n: Partial<Kiauftragsnachricht>) => horcher.forEach((h) => h({ von: "app", inhalt: { id: "akte00001", bereich: B, art: null, stufe: "fertig", ...n } }));

const uebersicht = (mehr: Partial<Kiuebersicht> = {}): Kiuebersicht => ({
  profile: [{ id: "wiki-lektor", name: "Wiki-Lektor", kosten: 0.42 * DOLLAR, auftraege: 3 }],
  modelle: [{ id: "claude-sonnet-5-6", name: "claude-sonnet-5-6", kosten: 0.5 * DOLLAR }],
  verbraucht: 0.5 * DOLLAR, reserviert: 0.2 * DOLLAR, frei: 9.3 * DOLLAR, offen: 4, berichte: { anzahl: 12, bytes: 3 * 1024 * 1024, unlesbar: 0 }, ...mehr,
});
const geprueft = (mehr: Partial<Kipruefstand> = {}): Kipruefstand => ({ artikel: "muehle0001", titel: "Mühle", wann: "2026-12-23T09:00:00Z", art: "widerspruch", modell: "claude-sonnet-5-6", aktuell: true, akte: "akte00001", ...mehr });
const eintrag = (mehr: Partial<Kiprotokollzeile> = {}): Kiprotokollzeile => ({
  id: "eintrag000001", wann: "2026-12-23T09:00:00Z", artikel: "bach000001", titel: "Bach", absatz: "st0001", alt: "Alt.", neu: "Neu.", akte: "akte00001",
  profil_name: "Wiki-Lektor", modell: "claude-sonnet-5-6", bearbeitet: false, neuigkeit: false, zurueckgenommen: null, lage: "angenommen", ...mehr,
});
const akte = (mehr: Partial<Kiaktenzeile> = {}): Kiaktenzeile => ({
  id: "akte00001", art: "widerspruch", profil: "wiki-lektor", profil_name: "Wiki-Lektor", titel: "Mühle", begonnen: "2026-12-23T08:00:00Z", beendet: "2026-12-23T08:01:00Z",
  stand: "fertig", meldung: null, modell: "claude-sonnet-5-6", kosten: 1, hoechstens: 1, offen: 2, zurueckgestellt: 0, ...mehr,
});

function zustand(rolle = "admin") {
  const z = new Zustand();
  z.rolle = rolle as Zustand["rolle"];
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  return z;
}
function zeige(unter?: string, z = zustand()) {
  render(MitSeite, { zustand: z, seite: kiseite(B, unter) });
  return z;
}
/** Zeigt die Seite in einem echten Tab, damit sie merkt, wann er vorn ist. */
function zeigeImTab(unter?: string) {
  const z = zustand();
  z.flaeche.zeige(kiseite(B, unter));
  const tab = z.flaeche.aktiverTab().nr;
  render(MitKomponente, { zustand: z, komponente: Seite, eigenschaften: { seite: kiseite(B, unter), tab } });
  return { z, tab };
}
const knopf = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const zellen = (name: string) => within(screen.getByRole("table", { name })).getAllByRole("row").map((r) => [...r.children].map((c) => c.textContent!.replace(/\u00a0/g, " ")));

beforeEach(() => {
  vi.resetAllMocks();
  horcher.clear();
  vi.mocked(kern.hoere).mockImplementation((async (ereignis: string, wenn: (n: kern.Nachricht<unknown>) => void) => {
    if (ereignis === "kiauftrag") horcher.add(wenn);
    return () => horcher.delete(wenn);
  }) as unknown as typeof kern.hoere);
  vi.mocked(kern.ladeKiuebersicht).mockResolvedValue(uebersicht());
  vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [], unlesbar: [] });
  vi.mocked(kern.ladeKipruefstand).mockResolvedValue([]);
  vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [], unlesbar: [], bytes: 0 });
});

describe("Übersicht", () => {
  it("nennt Kosten, Profile, Modelle, Offenes und die Größe der Berichte", async () => {
    const z = zeige();
    await screen.findByText("4 Punkte warten auf dich.");
    expect(kern.ladeKiuebersicht).toHaveBeenCalledExactlyOnceWith(B);
    const kosten = screen.getByRole("region", { name: "Kosten in diesem Monat" });
    expect([...kosten.querySelectorAll("dd")].map((d) => d.textContent!.replace(/\u00a0/g, " "))).toEqual(["0,50 $", "0,20 $", "9,30 $"]);
    expect(zellen("Profile")).toEqual([["Profil", "Aufträge", "Kosten"], ["Wiki-Lektor", "3", "0,42 $"]]);
    expect(zellen("Modelle")).toEqual([["Modell", "Kosten"], ["Sonnet 5.6", "0,50 $"]]);
    screen.getByText("12 Berichte, 3 MB. Die App löscht keinen.");
    expect(screen.queryByText(/nichts mehr frei/)).toBeNull();
    await fireEvent.click(knopf("Zum Posteingang"));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "posteingang"));
    await fireEvent.click(knopf("Zugang und Limits"));
    expect(z.einstellungenZiel).toBe("ki");
  });

  it("bleibt auch leer verständlich", async () => {
    vi.mocked(kern.ladeKiuebersicht).mockResolvedValue(uebersicht({ profile: [], modelle: [], verbraucht: 0, reserviert: 0, offen: 0, berichte: { anzahl: 0, bytes: 0, unlesbar: 0 } }));
    zeige();
    await screen.findByText("Nichts offen.");
    screen.getByText("Noch kein Auftrag in diesem Monat.");
    screen.getByText("Noch gibt es keinen Bericht.");
    expect(screen.queryByRole("table")).toBeNull();
  });

  it("sagt, wenn es noch keinen Auftrag gab, auch wenn die Profile schon da sind", async () => {
    vi.mocked(kern.ladeKiuebersicht).mockResolvedValue(uebersicht({ profile: [{ id: "wiki-lektor", name: "Wiki-Lektor", kosten: 0, auftraege: 0 }] }));
    zeige();
    await screen.findByText("Noch kein Auftrag in diesem Monat.");
    expect(screen.queryByRole("table", { name: "Profile" })).toBeNull();
  });

  it("nennt unlesbare Berichte und behauptet dann nicht, es gebe keinen", async () => {
    vi.mocked(kern.ladeKiuebersicht).mockResolvedValue(uebersicht({ offen: 0, berichte: { anzahl: 0, bytes: 9, unlesbar: 2 } }));
    zeige();
    await screen.findByText(/2 Berichte lassen sich nicht lesen\. Was darin offen ist, zählt hier nicht mit\./);
    expect(screen.queryByText("Noch gibt es keinen Bericht.")).toBeNull();
  });

  it("sagt, wenn nichts mehr frei ist, und zählt einen Punkt in der Einzahl", async () => {
    vi.mocked(kern.ladeKiuebersicht).mockResolvedValue(uebersicht({ frei: 0, offen: 1 }));
    zeige();
    await screen.findByText("1 Punkt wartet auf dich.");
    screen.getByText(/Gerade ist nichts mehr frei\. Ein neuer Auftrag startet nicht\./);
  });

  it("lädt bei jedem Auftrag nach, auch aus anderen Bereichen, und behält bei einem Fehler das Letzte", async () => {
    zeige();
    await screen.findByText("4 Punkte warten auf dich.");
    vi.mocked(kern.ladeKiuebersicht).mockResolvedValue(uebersicht({ offen: 5 }));
    sage({ bereich: "anderer01" });
    await screen.findByText("5 Punkte warten auf dich.");
    vi.mocked(kern.ladeKiuebersicht).mockRejectedValue("Gesperrt.");
    sage({});
    await screen.findByText(/Gesperrt\./);
    screen.getByText("5 Punkte warten auf dich.");
  });

  it("lässt eine ältere Antwort nicht die neuere überschreiben", async () => {
    let spaet!: (u: Kiuebersicht) => void;
    vi.mocked(kern.ladeKiuebersicht).mockReturnValueOnce(new Promise((ja) => (spaet = ja))).mockResolvedValue(uebersicht({ offen: 7 }));
    zeige();
    await waitFor(() => expect(horcher.size).toBe(1));
    sage({});
    await screen.findByText("7 Punkte warten auf dich.");
    spaet(uebersicht({ offen: 9 }));
    await new Promise((ja) => setTimeout(ja));
    screen.getByText("7 Punkte warten auf dich.");
  });
});

describe("Verlauf mit Prüfstand", () => {
  it("sagt je Artikel, wann er geprüft wurde und ob er noch gleich ist, Geändertes zuerst", async () => {
    vi.mocked(kern.ladeKipruefstand).mockResolvedValue([
      geprueft({ wann: "2026-12-20T09:00:00Z" }),
      geprueft({ artikel: "bach000001", titel: "Bach", akte: "akte00002" }),
      geprueft({ artikel: "steg000001", titel: "Steg", wann: "2026-12-01T09:00:00Z", aktuell: false, akte: "akte00003" }),
    ]);
    const z = zeige("verlauf");
    const summe = await screen.findByText("Prüfstand: 3 Artikel geprüft, 1 seitdem geändert");
    const kasten = summe.closest("details")!;
    expect([...kasten.querySelectorAll("strong")].map((e) => e.textContent)).toEqual(["Steg", "Bach", "Mühle"]);
    const texte = [...kasten.querySelectorAll("li p:not(.leise)")].map((e) => e.textContent);
    expect(texte[0]).toMatch(/^Geprüft am 01\.12\.2026, \d\d:00\. Seitdem geändert\.$/);
    expect(texte[2]).toMatch(/^Geprüft am 20\.12\.2026, \d\d:00\. Seitdem unverändert\.$/);
    // So geht die Schnellansicht.
    expect(kasten.querySelector("[data-artikel]")!.closest("[data-welt]")!.getAttribute("data-welt")).toBe(B);
    await fireEvent.click(kasten.querySelector('[data-artikel="steg000001"]')!);
    expect(z.flaeche.aktiveSeite).toBe(artikelseite(B, "steg000001"));
    await fireEvent.click(kasten.querySelector('[aria-label="Zum Bericht der Prüfung von „Bach“"]')!);
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00002"));
  });

  it("sagt, wenn alles unverändert oder noch nichts geprüft ist", async () => {
    zeige("verlauf");
    await screen.findByText("Prüfstand: Noch kein Artikel geprüft.");
    vi.mocked(kern.ladeKipruefstand).mockResolvedValue([geprueft()]);
    sage({});
    await screen.findByText("Prüfstand: 1 Artikel geprüft, alle seitdem unverändert");
  });

  it("lässt sich auch ohne Prüfstand zurücknehmen, und der Prüfstand steht auch ohne Protokoll da", async () => {
    vi.mocked(kern.ladeKipruefstand).mockRejectedValue("Kaputt.");
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [eintrag()], unlesbar: [] });
    zeige("verlauf");
    await screen.findByText(/Der Prüfstand lässt sich nicht laden\. Kaputt\./);
    expect(knopf(/^Änderung an „Bach“ vom .* zurücknehmen$/).disabled).toBe(false);
    vi.mocked(kern.ladeKipruefstand).mockResolvedValue([geprueft()]);
    vi.mocked(kern.ladeKiprotokoll).mockRejectedValue("Gesperrt.");
    sage({});
    await screen.findByText(/^Prüfstand: 1 Artikel/);
    await screen.findByText(/Gesperrt\./);
    expect(screen.queryByText(/lässt sich nicht laden/)).toBeNull();
  });

  it("prüft nach dem Zurücknehmen neu, ob der Artikel noch gleich ist", async () => {
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [eintrag()], unlesbar: [] });
    vi.mocked(kern.ladeKipruefstand).mockResolvedValue([geprueft({ artikel: "bach000001", titel: "Bach" })]);
    vi.mocked(kern.nimmKiaenderungZurueck).mockResolvedValue({ art: "zurueckgenommen" });
    zeige("verlauf");
    await screen.findByText("Prüfstand: 1 Artikel geprüft, alle seitdem unverändert");
    vi.mocked(kern.ladeKipruefstand).mockResolvedValue([geprueft({ artikel: "bach000001", titel: "Bach", aktuell: false })]);
    await fireEvent.click(knopf(/zurücknehmen$/));
    await screen.findByText("Prüfstand: 1 Artikel geprüft, 1 seitdem geändert");
  });
});

describe("Aufträge", () => {
  it("führt mit der Zahl aller offenen Punkte zum Posteingang", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [akte(), akte({ id: "akte00002", offen: 1, zurueckgestellt: 5 })], unlesbar: [], bytes: 1 });
    const z = zeige("auftraege");
    await fireEvent.click(await screen.findByRole("button", { name: "Posteingang: 3 offen" }));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "posteingang"));
  });

  it("behauptet nicht, es gebe keinen Auftrag, wenn nur Unlesbares da ist", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [], unlesbar: ["kaputt.json"], bytes: 1 });
    zeige("auftraege");
    await screen.findByText(/kaputt\.json/);
    expect(screen.queryByText("Noch gibt es keinen Auftrag.")).toBeNull();
    knopf("Posteingang");
  });
});

it("lädt neu, wenn man in den Tab zurückkommt", async () => {
  for (const [unter, laden] of [[undefined, kern.ladeKiuebersicht], ["auftraege", kern.ladeKiauftraege], ["verlauf", kern.ladeKipruefstand]] as const) {
    const { z, tab } = zeigeImTab(unter);
    await waitFor(() => expect(laden, unter).toHaveBeenCalledTimes(1));
    z.flaeche.oeffne("start");
    await waitFor(() => expect(z.flaeche.aktiverTab().nr).not.toBe(tab));
    await new Promise((ja) => setTimeout(ja));
    expect(laden, unter).toHaveBeenCalledTimes(1);
    z.flaeche.waehle(0, tab);
    await waitFor(() => expect(laden, unter).toHaveBeenCalledTimes(2));
  }
});

it("fragt für Spieler nichts ab (K1)", () => {
  for (const unter of [undefined, "auftraege", "verlauf"]) {
    zeige(unter, zustand("spieler"));
    expect(screen.queryByRole("heading"), unter).toBeNull();
  }
  for (const f of [kern.ladeKiuebersicht, kern.ladeKiauftraege, kern.ladeKiprotokoll, kern.ladeKipruefstand]) expect(f).not.toHaveBeenCalled();
});
