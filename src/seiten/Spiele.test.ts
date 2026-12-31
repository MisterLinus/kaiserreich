import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeSpiele: vi.fn(),
  ladeHoeher: vi.fn(),
  antworteHoeher: vi.fn(),
  ladeRaten: vi.fn(),
  antworteRaten: vi.fn(),
  ladeSpielnamen: vi.fn(async () => [{ kennung: "a", titel: "Emilia" }]),
  ladeKartenbild: vi.fn(async () => new ArrayBuffer(0)),
  ladeRatebild: vi.fn(async () => new ArrayBuffer(3)),
  ladeZeitstrahl: vi.fn(),
  beginneZeitstrahl: vi.fn(),
  legeZeitkarte: vi.fn(),
  ladeBlind: vi.fn(),
  zaehleBlind: vi.fn(async () => 50),
  beginneBlind: vi.fn(),
  setzeBlind: vi.fn(),
  loescheBlind: vi.fn(),
  ladeRangliste: vi.fn(),
  gleicheSpieleAb: vi.fn(async () => null),
  hoere: vi.fn(async () => () => {}),
}));
const z = { schutz: null, bereiche: [], melde: vi.fn(), darfPenPaper: false, flaeche: { zeige: vi.fn(), oeffne: vi.fn() } };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Blindseite from "./Blindseite.svelte";
import Hoeherseite from "./Hoeherseite.svelte";
import Ratenseite from "./Ratenseite.svelte";
import Spieleseite from "./Spieleseite.svelte";
import Zeitstrahlseite from "./Zeitstrahlseite.svelte";
import * as kern from "../lib/kern";
import { heutigerTag } from "../lib/spiele.svelte";
import { leseWikiseite, spieleseite } from "../lib/wiki.svelte";

const tag = heutigerTag();
const zeit = (mehr: Partial<kern.Zeitansicht> = {}): kern.Zeitansicht => ({ moeglich: true, laeuft: true, fertig: false, vollstaendig: false, punkte: 0, rekord: 2, gelegt: [{ kennung: "a", titel: "Anna", art: "geburt", jahr: "12" }], aktuell: { kennung: "b", titel: "Bert", art: "tod", jahr: null }, falsch: null, richtig: null, ...mehr });
const hoeher = (mehr: Partial<kern.Hoeherseite["spiel"]> = {}): kern.Hoeherseite => ({
  tag,
  spiel: { lage: "offen", messung: "laenge", gruppe: "orte", punkte: 0, hoechstens: 19, geloest: false, karten: [{ kennung: "a", titel: "Anna", wert: "120", richtig: null }, { kennung: "b", titel: "Bert", wert: null, richtig: null }], ...mehr },
});
const stufe = (s: kern.Ratestufe, mehr: Partial<kern.Rateansicht> = {}): kern.Rateansicht => ({ stufe: s, lage: "offen", punkte: 0, hoechstens: 1, antworten: [], geloest: false, antwort: null, loesung: null, ...mehr });
const vier = ["a", "b", "c", "d"].map((k) => ({ kennung: k, titel: `Name ${k}` }));

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(kern.ladeRatebild).mockImplementation(async () => new ArrayBuffer(3));
  URL.createObjectURL = vi.fn(() => "blob:x");
  URL.revokeObjectURL = vi.fn();
});

describe("Spiele (0.6.24)", () => {
  it("kennt für jedes Spiel eine Seite und fällt bei Unbekanntem auf die Übersicht zurück", () => {
    expect(leseWikiseite(spieleseite("w"))).toEqual({ art: "spiele", bereich: "w", spiel: null });
    expect(leseWikiseite(spieleseite("w", "blind"))).toEqual({ art: "spiele", bereich: "w", spiel: "blind" });
    expect(leseWikiseite("spiele:w:constructor")).toEqual({ art: "spiele", bereich: "w", spiel: null });
  });

  it("zeigt alle fünf Spiele mit ihrem Stand", async () => {
    const zeile = (lage: kern.Spiellage, erledigt: number, von: number) => ({ lage, erledigt, von });
    vi.mocked(kern.ladeSpiele).mockResolvedValue({ tag, spiele: { kaiserle: zeile("angefangen", 1, 2), hoeher: zeile("fertig", 12, 19), raten: zeile("offen", 0, 3), serie: 1, laengste: 5, zeitstrahl: zeit({ laeuft: false, rekord: 9 }), blind_laeuft: false, blind_listen: 2 } });
    render(Spieleseite, { bereich: "w" });
    expect((await screen.findByRole("button", { name: /Kaiserle/ })).textContent).toMatch(/angefangen\s+1 von 2 beendet/);
    expect(screen.getByRole("button", { name: /Höher oder Tiefer/ }).textContent).toMatch(/fertig\s+12 von 19 richtig/);
    expect(screen.getByRole("button", { name: /Charakterraten/ }).textContent).toContain("offen");
    expect(screen.getByRole("button", { name: /Zeitstrahl/ }).textContent).toContain("Rekord 9");
    expect(screen.getByRole("button", { name: /Blindranking/ }).textContent).toContain("2 Listen");
    expect(screen.getByText("Deine Serie: 1 Tag")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /Zeitstrahl/ }));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("spiele:w:zeitstrahl");
  });

  it("schickt bei Höher oder Tiefer die richtige Frage und zeigt die Werte erst am Ende als Verweise", async () => {
    vi.mocked(kern.ladeHoeher).mockResolvedValue(hoeher());
    vi.mocked(kern.antworteHoeher).mockResolvedValue(hoeher({ lage: "fertig", karten: [{ kennung: "a", titel: "Anna", wert: "120", richtig: null }, { kennung: "b", titel: "Bert", wert: "80", richtig: false }] }));
    render(Hoeherseite, { bereich: "w" });
    const knopf = await screen.findByRole("button", { name: /Länger/ });
    expect(screen.queryByRole("button", { name: "Anna" })).toBeNull();
    await fireEvent.click(knopf);
    expect(kern.antworteHoeher).toHaveBeenCalledWith("w", tag, 0, true);
    expect(await screen.findByText("Falsch: Bert, 80 Wörter.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Bert" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Länger/ })).toBeNull();
  });

  it("nimmt den Stand von einem anderen PC nach dem Abgleich", async () => {
    vi.mocked(kern.gleicheSpieleAb).mockResolvedValueOnce({});
    vi.mocked(kern.ladeHoeher).mockResolvedValueOnce(hoeher()).mockResolvedValue(hoeher({ lage: "angefangen", punkte: 7 }));
    render(Hoeherseite, { bereich: "w" });
    expect(await screen.findByText("7 von 19 richtig")).toBeTruthy();
  });

  it("lässt beim Charakterraten den Versuch stehen, wenn das Bild fehlt", async () => {
    vi.mocked(kern.ladeRatebild).mockImplementation(async (_i, _t, s) => new ArrayBuffer(s === "leicht" ? 0 : 3));
    vi.mocked(kern.ladeRaten).mockResolvedValue({ tag, stufen: [stufe("leicht", { antworten: vier }), stufe("mittel"), stufe("schwer")] });
    const { container } = render(Ratenseite, { bereich: "w" });
    expect(await screen.findByText(/Dein Versuch bleibt dir/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Name a" })).toBeNull();
    expect(screen.getAllByRole("combobox")).toHaveLength(2);
    // Ein Bild ohne Namen: weder Adresse noch Beschreibung verraten etwas.
    for (const b of container.querySelectorAll("section img")) expect([b.getAttribute("src"), b.getAttribute("alt")]).toEqual(["blob:x", "Das Bild zum Raten"]);
  });

  it("rät mit einem Klick und mit einem Namen aus der Liste", async () => {
    vi.mocked(kern.ladeRaten).mockResolvedValue({ tag, stufen: [stufe("leicht", { antworten: vier }), stufe("mittel"), stufe("schwer", { lage: "fehlt" })] });
    vi.mocked(kern.antworteRaten).mockResolvedValue({ tag, stufen: [stufe("leicht", { antworten: vier, lage: "fertig", antwort: "b", loesung: vier[0] }), stufe("mittel"), stufe("schwer", { lage: "fehlt" })] });
    render(Ratenseite, { bereich: "w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Name b" }));
    expect(kern.antworteRaten).toHaveBeenCalledWith("w", tag, "leicht", "b");
    expect(await screen.findByText("Deine Antwort war Name b.")).toBeTruthy();
    const feld = screen.getByRole("combobox");
    await fireEvent.input(feld, { target: { value: "emi" } });
    await screen.findByRole("option", { name: "Emilia" });
    await fireEvent.keyDown(feld, { key: "Enter" });
    expect(kern.antworteRaten).toHaveBeenCalledTimes(1);
    await fireEvent.keyDown(feld, { key: "Enter" });
    await waitFor(() => expect(kern.antworteRaten).toHaveBeenLastCalledWith("w", tag, "mittel", "a"));
  });

  it("legt eine Karte in den Zeitstrahl, ohne ihr Jahr vorher zu nennen", async () => {
    vi.mocked(kern.ladeZeitstrahl).mockResolvedValue(zeit());
    vi.mocked(kern.legeZeitkarte).mockResolvedValue(zeit({ laeuft: false, fertig: true, aktuell: { kennung: "b", titel: "Bert", art: "tod", jahr: "30" }, falsch: 0, richtig: 1 }));
    render(Zeitstrahlseite, { bereich: "w" });
    await screen.findByText("Bert");
    expect(document.body.innerHTML).not.toContain("30<");
    await fireEvent.click(screen.getByRole("button", { name: "Vor 12 legen" }));
    expect(kern.legeZeitkarte).toHaveBeenCalledWith("w", 0, 0);
    const teile = within(await screen.findByRole("list", { name: /Zeitstrahl/ })).getAllByRole("listitem").map((l) => l.textContent?.replace(/\s+/g, " ").trim());
    expect(teile).toEqual(["✗ Deine Stelle", expect.stringContaining("Anna"), expect.stringMatching(/Bert.*30.*gehört hierhin/)]);
  });

  it("sagt bei Blindranking vorher, wenn die Auswahl nicht reicht, und nimmt höchstens sechs Gruppen", async () => {
    vi.mocked(kern.zaehleBlind).mockImplementation(async (_i, g) => g.length * 3);
    vi.mocked(kern.ladeBlind).mockResolvedValue({ lauf: null, listen: [], kategorien: [{ typ: "x", name: "Dinge", anzahl: 90, unter: [] }, { typ: "y", name: "Leute", anzahl: 90, unter: ["1", "2", "3", "4", "5", "6"].map((n) => [`Sorte ${n}`, 3] as [string, number]) }] });
    vi.mocked(kern.beginneBlind).mockResolvedValue({ lauf: { motto: "Reise", schritt: 0, plaetze: [null, null], aktuell: { kennung: "a", titel: "Anna" }, gegen: null }, listen: [] });
    vi.mocked(kern.setzeBlind).mockResolvedValue({ lauf: { motto: "Reise", schritt: 1, plaetze: [null, { kennung: "a", titel: "Anna" }], aktuell: { kennung: "b", titel: "Bert" }, gegen: null }, listen: [] });
    render(Blindseite, { bereich: "w" });
    const los = (await screen.findByRole("button", { name: "Beginnen" })) as HTMLButtonElement;
    const kasten = (n: RegExp) => screen.getByRole("checkbox", { name: n, hidden: true }) as HTMLInputElement;
    await fireEvent.click(kasten(/Dinge/));
    expect(await screen.findByText(/hat nur 3 Artikel/)).toBeTruthy();
    expect(los.disabled).toBe(true);
    for (const n of [1, 2, 3, 4, 5]) await fireEvent.click(kasten(new RegExp(`Sorte ${n}`)));
    expect(kasten(/Sorte 6/).disabled).toBe(true);
    // Die ganze Kategorie ersetzt ihre Unter-Kategorien.
    await fireEvent.click(kasten(/Leute/));
    expect(kasten(/Sorte 1/).checked).toBe(false);
    await fireEvent.click(kasten(/Sorte 1/));
    expect(kasten(/Leute/).checked).toBe(false);
    for (const n of [2, 3, 4]) await fireEvent.click(kasten(new RegExp(`Sorte ${n}`)));
    await waitFor(() => expect(los.disabled).toBe(false));
    await fireEvent.click(los);
    expect(vi.mocked(kern.beginneBlind).mock.calls[0][1]).toHaveLength(5);
    await fireEvent.click(await screen.findByRole("button", { name: "Auf Platz 2 setzen" }));
    expect(kern.setzeBlind).toHaveBeenCalledWith("w", 0, 1);
    await screen.findByText("Bert");
    expect(screen.queryByRole("button", { name: "Auf Platz 2 setzen" })).toBeNull();
  });

  it("löscht eine fertige Blindliste erst nach der Rückfrage", async () => {
    vi.mocked(kern.ladeBlind).mockResolvedValue({ lauf: null, listen: [{ id: "l1", motto: "Reise", tag: "2027-01-09", plaetze: [{ kennung: "a", titel: "Anna" }], gegen: null, code: "BLIND-1" }], kategorien: [] } as never);
    vi.mocked(kern.loescheBlind).mockResolvedValue({ lauf: null, listen: [], kategorien: [] } as never);
    render(Blindseite, { bereich: "w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Löschen", hidden: true }));
    expect(kern.loescheBlind).not.toHaveBeenCalled();
    const frage = screen.getByRole("alertdialog");
    await fireEvent.click(within(frage).getByRole("button", { name: "Löschen" }));
    await waitFor(() => expect(kern.loescheBlind).toHaveBeenCalledWith("w", "l1"));
    await waitFor(() => expect(screen.queryByText("Reise")).toBeNull());
  });

  it("öffnet die Rangliste mit Stand und eigenem Platz", async () => {
    vi.mocked(kern.ladeZeitstrahl).mockResolvedValue(zeit({ laeuft: false, gelegt: [], aktuell: null }));
    vi.mocked(kern.ladeRangliste).mockResolvedValue({ bis: "2027-01-09", monat: [], gesamt: [{ platz: 1, ich: true, konto: "k", name: "Bena", punkte: 7, geloest: 1 }] });
    render(Zeitstrahlseite, { bereich: "w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Rangliste" }));
    expect(await screen.findByText(/bis einschließlich Samstag, 9. Januar/)).toBeTruthy();
    expect(screen.getByText("In diesem Monat hat noch niemand gepunktet.")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Gesamt" }));
    expect(screen.getByRole("row", { name: /1 Bena du 7/ })).toBeTruthy();
  });

  describe("neuer Stand der Welt", () => {
    const melde = () => vi.mocked(kern.hoere).mock.calls.filter((c) => c[0] === "arbeitsbereiche").forEach((c) => (c[1] as (n: unknown) => void)({ von: "app", inhalt: null }));
    const horcht = () => waitFor(() => expect(kern.hoere).toHaveBeenCalledWith("arbeitsbereiche", expect.any(Function)));

    it("nimmt einen geheim gewordenen Artikel aus dem offenen Charakterraten", async () => {
      vi.mocked(kern.ladeRaten).mockResolvedValueOnce({ tag, stufen: [stufe("leicht", { antworten: vier })] });
      vi.mocked(kern.ladeRaten).mockResolvedValue({ tag, stufen: [stufe("leicht", { antworten: vier.slice(1) })] });
      render(Ratenseite, { bereich: "w" });
      await screen.findByText("Name a");
      await horcht();
      melde();
      await waitFor(() => expect(screen.queryByText("Name a")).toBeNull());
      expect(screen.getByText("Name b")).toBeTruthy();
    });

    it("nimmt ihn auch aus der laufenden Runde im Zeitstrahl", async () => {
      vi.mocked(kern.ladeZeitstrahl).mockResolvedValueOnce(zeit());
      vi.mocked(kern.ladeZeitstrahl).mockResolvedValue(zeit({ aktuell: { kennung: "c", titel: "Clara", art: "tod", jahr: null } }));
      render(Zeitstrahlseite, { bereich: "w" });
      await screen.findAllByText("Bert");
      await horcht();
      melde();
      await waitFor(() => expect(screen.queryAllByText("Bert")).toHaveLength(0));
      expect(screen.getAllByText("Clara").length).toBeGreaterThan(0);
    });

    it("wartet einen laufenden Zug ab und lädt danach", async () => {
      vi.mocked(kern.ladeHoeher).mockResolvedValue(hoeher());
      let fertig!: (s: kern.Hoeherseite) => void;
      vi.mocked(kern.antworteHoeher).mockReturnValue(new Promise((r) => (fertig = r)));
      render(Hoeherseite, { bereich: "w" });
      await fireEvent.click(await screen.findByRole("button", { name: /Länger/ }));
      await horcht();
      const vorher = vi.mocked(kern.ladeHoeher).mock.calls.length;
      melde();
      expect(kern.ladeHoeher).toHaveBeenCalledTimes(vorher);
      fertig(hoeher({ punkte: 1 }));
      await waitFor(() => expect(kern.ladeHoeher).toHaveBeenCalledTimes(vorher + 1));
    });
  });
});
