// Werkzeuge einer Kampagne als Bausteine am Bogen (0.6.13). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: false } }));
vi.mock("../src/lib/kern", async (o) => ({
  ...(await o<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeKampagnendatei: vi.fn(() => Promise.resolve(null)),
  ladeBuch: vi.fn(),
  speichereBucheintrag: vi.fn(() => Promise.resolve()),
}));
vi.mock("../src/lib/zustand.svelte", async (o) => ({ ...(await o<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import { ladeBuch, speichereBucheintrag, type Bogen, type Kampagnenstand, type Werkzeug } from "../src/lib/kern";
import type { Bogenblatt } from "../src/lib/bogenblatt.svelte";
import { nimmKachel, plaetze, zeigeKachel } from "../src/lib/bogenbausteine";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import { werkzeugeVon } from "../src/lib/werkzeugkacheln";
import Werkzeugkachel from "../src/ansichten/bogen/kacheln/Werkzeugkachel.svelte";

const w = (id: string, art: string, mehr: Partial<Werkzeug> = {}) => ({ id, art, name: `Werkzeug ${id}`, ...mehr }) as Werkzeug;
const WERKZEUGE = [
  w("f", "faecher", { anzahl: 4, zeilen: [{ id: "a", platz: 2, name: "Harke", text: "Zum Harken" }, { id: "b", platz: 1, name: "Spaten" }] }),
  w("s", "siegel", { zeilen: [{ id: "a", name: "Erstes", status: "bestanden" }, { id: "b", name: "Zweites", status: "offen" }] }),
  w("b", "buch", { register: [{ id: "Rezepte", felder: [] }] }),
  w("t", "tabelle", { zeilen: Array.from({ length: 7 }, (_, i) => ({ id: `z${i}`, name: `Beet ${i}`, text: i === 6 ? "Minze" : "Kohl" })) }),
  w("k", "sternkarte", { anzahl: 1600, zeilen: [{ id: "a", name: "Glut", status: "erfuellt", x: 400, y: 1500 }, { id: "b", name: "Tau", x: 500, y: 1400, mit: ["a"] }, { id: "c", status: "schemen", x: 600, y: 1300, mit: ["b"] }] }),
  w("x", "siegel", { bogen: "anderer" }),
];
const stand = (mehr: object) => ({ kampagnen: [], sichten: [], unlesbar: [], passt_nicht: {}, ...mehr }) as unknown as Kampagnenstand;
const sicht = stand({ sichten: [{ id: "k1", name: "Honigfest", werkzeuge: WERKZEUGE, plaetze: [{ id: "p1", mein: true, person: { bogen: "b1" } }, { id: "p2", mein: false, person: { bogen: "fremd" } }] }] });
const bogen = (mehr: Partial<Bogen> = {}) => ({ id: "b1", kampagnen: ["k1/p1"], ...mehr }) as Bogen;
const zeige = (id: string, b = bogen()) => {
  kampagnen.stand = sicht;
  const kachel = werkzeugeVon(b, sicht).find((x) => x.id === `werkzeug:k1/${id}`)!;
  render(Werkzeugkachel, { blatt: { bogen: b } as Bogenblatt, kachel });
};
beforeEach(() => {
  vi.clearAllMocks();
  z.darfRegeln = false;
  vi.mocked(ladeBuch).mockResolvedValue({ bogen: "b1", eintraege: [], von: {} });
});

describe("Werkzeuge am Bogen", () => {
  it("bietet nur an, was dieser Bogen über seinen Platz sieht, auch eine Sternkarte", () => {
    expect(werkzeugeVon(bogen(), sicht).map((x) => x.werkzeug.id)).toEqual(["f", "s", "b", "t", "k"]);
    // Nur die Bitte am Bogen genügt nicht, und ein fremder Platz auch nicht.
    expect(werkzeugeVon(bogen({ id: "b2" }), sicht)).toEqual([]);
    expect(werkzeugeVon(bogen({ id: "fremd" }), sicht)).toEqual([]);
    const ganz = stand({ kampagnen: [{ id: "k1", name: "Honigfest", werkzeuge: WERKZEUGE, plaetze: [{ id: "p1", bogen: "b1" }] }] });
    expect(werkzeugeVon(bogen(), ganz)).toHaveLength(5);
    expect(werkzeugeVon(bogen({ id: "b2" }), ganz)).toEqual([]);
    expect(werkzeugeVon(bogen(), null)).toEqual([]);
  });
  it("zeigt die Sternkarte klein, nur mit den Sternen, die da sind, und verrät ihre Höhe nicht", async () => {
    zeige("k");
    const knopf = screen.getByRole("button", { name: /^Ein Stern entfacht: Werkzeug k öffnen/ });
    expect(knopf.querySelectorAll("circle.stern")).toHaveLength(3);
    expect(knopf.querySelectorAll("line")).toHaveLength(2);
    expect(knopf.textContent).toBe("");
    const [, oben, , hoehe] = knopf.querySelector("svg")!.getAttribute("viewBox")!.split(" ").map(Number);
    expect(oben).toBeGreaterThan(1000);
    expect(hoehe).toBeLessThan(500);
  });
  it("steht nur auf Wunsch am Bogen und lässt sich wieder abnehmen", () => {
    const id = "werkzeug:k1/f";
    expect(plaetze(bogen()).some((p) => p.id === id)).toBe(false);
    const mit = zeigeKachel(bogen(), id);
    expect(plaetze(mit).some((p) => p.id === id && !p.aus)).toBe(true);
    // Der Platz bleibt gemerkt, auch wenn der Charakter die Kampagne verlässt.
    expect(plaetze({ ...mit, kampagnen: [] }).some((p) => p.id === id)).toBe(true);
    expect(plaetze(nimmKachel(mit, id)).some((p) => p.id === id && !p.aus)).toBe(false);
  });
  it("reiht belegte Fächer und öffnet sie groß, ohne etwas zu ändern", async () => {
    zeige("f");
    expect(screen.getAllByRole("button", { name: /Werkzeug f öffnen/ }).map((x) => x.getAttribute("aria-label"))).toEqual(["Spaten: Werkzeug f öffnen", "Harke: Werkzeug f öffnen"]);
    await fireEvent.click(screen.getByRole("button", { name: "Harke: Werkzeug f öffnen" }));
    expect(screen.getByRole("dialog", { name: "Werkzeug f" })).toBeTruthy();
  });
  it("zählt Siegel und setzt keines, auch nicht bei der Spielleitung", async () => {
    z.darfRegeln = true;
    zeige("s");
    expect(screen.getByText("Du siehst alles, auch das Verborgene.")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "1 von 2 Siegeln vergeben: Werkzeug s öffnen" }));
    const f = within(screen.getByRole("dialog"));
    expect(f.getByText(/Zweites/)).toBeTruthy();
    expect(f.queryAllByRole("button").map((x) => x.getAttribute("aria-label") ?? x.textContent?.trim())).toEqual(expect.not.arrayContaining([expect.stringMatching(/Zweites|setzen/)]));
    expect(f.queryByRole("combobox")).toBeNull();
  });
  it("zeigt die neuesten eigenen Einträge und schreibt einen neuen ins Buch", async () => {
    const e = (id: string, am: number, buch = "k1/b") => ({ id, am, buch, name: `Eintrag ${id}`, register: "Rezepte" });
    zeige("b", bogen({ bucheintraege: [e("1", 1), e("2", 2), e("3", 3), e("4", 4), e("5", 5, "k1/anderes")] }));
    expect(screen.getAllByText(/^Eintrag \d$/).map((x) => x.textContent)).toEqual(["Eintrag 4", "Eintrag 3", "Eintrag 2"]);
    await fireEvent.click(screen.getByRole("button", { name: "Neuer Eintrag" }));
    const f = within(await screen.findByRole("form", { name: "Neuer Eintrag in „Rezepte“" }));
    await fireEvent.input(f.getByLabelText("Titel"), { target: { value: "Kürbissuppe" } });
    await fireEvent.click(f.getByRole("button", { name: "Eintragen" }));
    await waitFor(() => expect(speichereBucheintrag).toHaveBeenCalledWith("b1", expect.objectContaining({ buch: "k1/b", register: "Rezepte", name: "Kürbissuppe" })));
  });
  it("sucht in der Tabelle", async () => {
    zeige("t");
    expect(screen.getByText("2 weitere")).toBeTruthy();
    await fireEvent.input(screen.getByLabelText("In „Werkzeug t“ suchen"), { target: { value: "Minze" } });
    expect(screen.getByText("Beet 6")).toBeTruthy();
    expect(screen.queryByText("Beet 1")).toBeNull();
  });
});
