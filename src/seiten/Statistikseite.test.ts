import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeStatistik: vi.fn(),
  ladeStatistikliste: vi.fn(),
  ladeStatistiktext: vi.fn(),
  ladeBildverwendungen: vi.fn(() => Promise.resolve({ bilder: 3, benutzt: [], unbenutzt: [["a.png", 1]] })),
  setzeStatistikkacheln: vi.fn(async (kacheln: string[] | null) => ({ eingerichtet: true, statistikkacheln: kacheln })),
}));
const zeige = vi.fn();
const z = { statistikkacheln: null as string[] | null, flaeche: { zeige, oeffne: vi.fn() } };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Statistikseite from "./Statistikseite.svelte";
import { ladeStatistik, ladeStatistikliste, setzeStatistikkacheln, type Statistik } from "../lib/kern";
import { AB_WERK, mitVerborgenen, sichtbareKacheln, verschiebe, weitereKacheln } from "../lib/statistik";

const platz = (kennung: string, titel: string, zahl: number) => ({ kennung, titel, typ: "welt", zahl });

function statistik(sl: boolean): Statistik {
  return {
    artikel: 4,
    kategorien: [{ kennung: "welt", name: "Welt", anzahl: 4, woerter: 120, unter: [] }],
    ohne_kategorie: 0,
    woerter: 120,
    laengste: [platz("a", "Wehrstein", 80)],
    mit_bild: 1,
    lebewesen: { lebendig: 1, tot: 0, unbekannt: 0 },
    meistverlinkt: [platz("a", "Wehrstein", 2)],
    ohne_eigene_verweise: 1,
    zeit: { mit: 2, zeitlos: 1, ohne: 1, abschnitte: [{ name: "1250–1259 n.d.g.K", anzahl: 2 }], anderer_kalender: 0 },
    zuletzt: [platz("a", "Wehrstein", 1797800000)],
    werkstatt: sl
      ? { staende: [{ name: "Stand 1252", anzahl: 3 }], ohne_stand: 1, verwaist: 2, verweise_ohne_ziel: 1, mit_toten_verweisen: 1, geheim: { offen: 3, teils_geheim: 0, einzeln: 0, nur_spielleitung: 1 }, wochen: [], verlauf: [] }
      : null,
    eigenes: { meistgelesen: [], sekunden_gesamt: 0, sekunden_jahr: 0, sekunden_heute: 0, laengste_streak: 0 },
    spielleitung: sl,
  };
}

const kachelnamen = () => [...document.querySelectorAll<HTMLElement>("[data-kachel]")].map((r) => r.dataset.kachel);

beforeEach(() => {
  vi.clearAllMocks();
  z.statistikkacheln = null;
});

describe("Auswahl der Kacheln", () => {
  it("ab Werk fünf, für Spieler ohne Werkstatt-Kacheln", () => {
    expect(sichtbareKacheln(null, true)).toEqual(AB_WERK);
    expect(sichtbareKacheln(null, false)).toEqual(["kategorien", "woerter", "meistverlinkt", "zuletzt"]);
    expect(sichtbareKacheln(["meistgelesen", "unbekannt", "meistgelesen", "staende"], false)).toEqual(["meistgelesen"]);
    // 0.4.1: Die Zeitdaten sind vorerst für alle aus, Bilder und Verweise nur für die Spielleitung.
    expect(sichtbareKacheln(["zeit", "bilder", "netz", "lebewesen"], false)).toEqual([]);
    expect(sichtbareKacheln(["zeit", "bilder", "netz", "lebewesen"], true)).toEqual(["bilder", "netz", "lebewesen"]);
    expect(weitereKacheln(sichtbareKacheln(null, false), false).some((k) => k.nurSpielleitung)).toBe(false);
  });
  it("verschiebt und behält verborgene Kacheln beim Speichern als Spieler", () => {
    expect(verschiebe(["a", "b", "c"], "c", -1)).toEqual(["a", "c", "b"]);
    expect(verschiebe(["a", "b"], "a", -1)).toEqual(["a", "b"]);
    expect(mitVerborgenen(null, ["meistgelesen"], false)).toEqual(["meistgelesen", "verwaist"]);
    expect(mitVerborgenen(null, ["meistgelesen"], true)).toEqual(["meistgelesen"]);
  });
});

describe("Statistik-Seite (Schritt 13)", () => {
  it("zeigt der Spielleitung die Werkstatt und öffnet die Liste hinter einer Zahl", async () => {
    vi.mocked(ladeStatistik).mockResolvedValue(statistik(true));
    vi.mocked(ladeStatistikliste).mockResolvedValue([{ kennung: "v", titel: "Vergessener Turm" } as never]);
    render(Statistikseite, { bereich: "b" });
    await waitFor(() => expect(kachelnamen()).toEqual(AB_WERK));
    const verwaist = document.querySelector<HTMLElement>('[data-kachel="verwaist"]')!;
    await fireEvent.click(within(verwaist).getByRole("button", { name: "2" }));
    expect(ladeStatistikliste).toHaveBeenCalledWith("b", { art: "verwaist" });
    const artikel = await screen.findByText("Vergessener Turm");
    // Nur die mittlere Maustaste öffnet, die rechte nicht.
    await fireEvent(artikel, new MouseEvent("auxclick", { bubbles: true, button: 2 }));
    expect(zeige).not.toHaveBeenCalled();
    await fireEvent(artikel, new MouseEvent("auxclick", { bubbles: true, button: 1 }));
    expect(z.flaeche.oeffne).toHaveBeenCalledWith("artikel:b:v");
    await fireEvent.click(screen.getByRole("button", { name: "Welt" }));
    expect(zeige).toHaveBeenCalledWith("kategorie:b:welt");
  });

  it("Spieler sehen keine Werkstatt-Kacheln, auch wenn sie gespeichert sind", async () => {
    z.statistikkacheln = ["staende", "geheim", "meistgelesen", "verwaist"];
    vi.mocked(ladeStatistik).mockResolvedValue(statistik(false));
    render(Statistikseite, { bereich: "b" });
    await waitFor(() => expect(kachelnamen()).toEqual(["meistgelesen"]));
    expect(screen.queryByRole("button", { name: "Als Text für die KI kopieren" }), "nur für die Spielleitung").toBeNull();
    expect(screen.queryByText(/Stand 1252/)).toBeNull();
  });

  it("speichert eine neue Reihenfolge", async () => {
    vi.mocked(ladeStatistik).mockResolvedValue(statistik(true));
    render(Statistikseite, { bereich: "b" });
    await waitFor(() => expect(kachelnamen().length).toBe(5));
    await fireEvent.click(screen.getByRole("button", { name: "Kacheln anpassen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Wörter und längste Artikel nach vorn" }));
    expect(setzeStatistikkacheln).toHaveBeenCalledWith(["woerter", "kategorien", "meistverlinkt", "verwaist", "zuletzt"]);
    expect(screen.queryByRole("button", { name: "+ Zeitdaten und Abschnitte der Welt" }), "vorerst aus").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "+ Bilder" }));
    expect(setzeStatistikkacheln).toHaveBeenLastCalledWith(["kategorien", "woerter", "meistverlinkt", "verwaist", "zuletzt", "bilder"]);
    expect(screen.getByRole("button", { name: "Auf Standard setzen" })).toBeTruthy();
  });
});
