// Ordner der Lese-Ecke mit Spielern teilen (0.6.5). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeKonten: vi.fn(),
  ladeLeseEcke: vi.fn(),
  speichereLeseEcke: vi.fn(),
  setzeSichten: vi.fn(),
}));
const { z } = vi.hoisted(() => ({ z: { darfVerwalten: true, flaeche: { zeige: vi.fn(), oeffne: vi.fn(), aktiveSeite: "" }, melde: vi.fn(), verlauf: { merke: vi.fn() } } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import { freigabeliste, vergissFreigaben, type Empfaenger } from "../src/lib/freigaben.svelte";
import { ladeKonten, ladeLeseEcke, setzeSichten, speichereLeseEcke, type Kontenstand, type Kurz, type Leseansicht } from "../src/lib/kern";
import { leseecken } from "../src/lib/leseecke.svelte";
import { bekommen, dazu, geteilteSeite, hatNeues, nochGeheim } from "../src/lib/teilen";
import Leseecke from "../src/seiten/Leseecke.svelte";

const kurz = (kennung: string, titel: string, mehr: Partial<Kurz> = {}) => ({ kennung, titel, typ: "orte", nur_spielleitung: false, geaendert: "2026-12-01", namen: [], schlagworte: [], ...mehr }) as unknown as Kurz;
const beet = kurz("a1", "Beet");
const keller = kurz("a2", "Rübenkeller", { nur_spielleitung: true, freigabe: { spieler: ["k2"], gruppen: [] } });
const wer = (kennung: string, name: string, gruppen: string[] = [], leitung = false): Empfaenger => ({ kennung, name, art: "spieler", gruppen, leitung });
const alle = [wer("k0", "Chefin", [], true), wer("k1", "Alex", ["g1"]), wer("k2", "Kim")];

describe("Teilen", () => {
  it("sagt, wer den Ordner bekommt und was für ihn noch geheim ist", () => {
    expect(bekommen({ gruppen: ["g1"] }, alle).map((s) => s.name)).toEqual(["Alex"]);
    expect(bekommen({ alle: true }, alle).map((s) => s.name)).toEqual(["Alex", "Kim"]);
    expect(bekommen({ name: "Nur ein Name" }, alle)).toEqual([]);
    expect(nochGeheim({ alle: true }, [beet, keller], alle).map((x) => [x.name, x.artikel.map((a) => a.titel)])).toEqual([["Alex", ["Rübenkeller"]]]);
  });
  it("nimmt beim Freigeben niemandem etwas weg", () => {
    expect(dazu(keller, { spieler: ["k1"] })).toEqual({ spieler: ["k2", "k1"], gruppen: [] });
    expect(dazu(keller, { alle: true })).toBe("alle");
    expect(dazu(beet, { spieler: ["k1"] })).toBe("alle");
  });
});

describe("Der Ordner in der App", () => {
  let platte: Leseansicht;
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
    vergissFreigaben();
    for (const k of Object.keys(leseecken)) delete leseecken[k];
    z.darfVerwalten = true;
    platte = { ordner: [{ name: "Abend", artikel: ["a1", "a2"] }], artikel: { a1: beet, a2: keller } };
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [{ kennung: "k1", anzeigename: "Alex", gruppen: ["g1"], geloescht: null }], gruppen: [{ kennung: "g1", name: "Dienstag" }] } as unknown as Kontenstand);
    vi.mocked(ladeLeseEcke).mockImplementation(async () => structuredClone(platte));
    vi.mocked(speichereLeseEcke).mockImplementation(async (_, e) => (platte = { ...structuredClone(e), artikel: platte.artikel }));
    vi.mocked(setzeSichten).mockResolvedValue([["a2", "spielleiter"]]);
  });

  it("teilt, warnt vor Geheimem und gibt erst auf Klick frei", async () => {
    render(Leseecke, { bereich: "w1", ordner: "Abend" });
    await fireEvent.click(await screen.findByRole("button", { name: "Teilen mit …" }));
    await fireEvent.click(await screen.findByRole("checkbox", { name: "Alex" }));
    await waitFor(() => expect(platte.ordner![0].teilen).toEqual({ spieler: ["k1"] }));
    expect(setzeSichten, "Teilen allein ändert keine Sichtbarkeit").not.toHaveBeenCalled();
    await screen.findByText(/1 Artikel ist für Alex noch geheim: Rübenkeller/);
    await screen.findByText(/mit Spielern geteilt/);
    await fireEvent.click(screen.getByRole("button", { name: "Diesen Artikel für die Gewählten freigeben" }));
    await waitFor(() => expect(setzeSichten).toHaveBeenCalledWith("w1", [["a2", { spieler: ["k2", "k1"], gruppen: [] }]]));
    expect(freigabeliste.geladen).toBe(true);
  });

  it("zeigt dem Spieler den Ordner nur zum Lesen und speichert ihn nie bei ihm", async () => {
    z.darfVerwalten = false;
    const g = { name: "Reise", beschreibung: "Für Dienstag", farbe: "", symbol: "", titelbild: "", sortierung: "", ansicht: "liste", artikel: ["a1"] };
    platte = { ordner: [{ name: "Meins", artikel: [] }], artikel: { a1: beet }, geteilt: [g] };
    const { unmount } = render(Leseecke, { bereich: "w1" });
    await screen.findByRole("region", { name: "Von der Spielleitung" });
    screen.getByText(/1 Artikel · Neu/);
    unmount();
    render(Leseecke, { bereich: "w1", ordner: geteilteSeite("Reise") });
    await screen.findByRole("link", { name: "Beet" });
    screen.getByText("Für Dienstag");
    for (const n of ["Teilen mit …", "Ordnen", "Umbenennen"]) expect(screen.queryByRole("button", { name: n })).toBeNull();
    await waitFor(() => expect(hatNeues("w1", g)).toBe(false));
    expect(hatNeues("w1", { ...g, artikel: ["a1", "a9"] })).toBe(true);
    const { aendereLeseecke } = await import("../src/lib/leseecke.svelte");
    await aendereLeseecke("w1", (e) => ({ ...e, favoriten: ["a1"] }));
    expect(vi.mocked(speichereLeseEcke).mock.calls[0][1]).not.toHaveProperty("geteilt");
  });

  it("sagt, wenn der Ordner nicht mehr geteilt ist", async () => {
    render(Leseecke, { bereich: "w1", ordner: geteilteSeite("Weg") });
    await screen.findByText(/teilt die Spielleitung gerade nicht mit dir/);
  });
});
