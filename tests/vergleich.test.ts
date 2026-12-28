// @vitest-environment jsdom
// Vergleichen fürs Balancing (0.6.16). Alles erfunden.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (echt) => ({
  ...(await echt<typeof import("../src/lib/kern")>()),
  ladeRegelwerk: vi.fn(),
  ladeBoegen: vi.fn(),
  ladeBogenreise: vi.fn().mockResolvedValue(null),
  ladeKonten: vi.fn(),
  ladeKampagnen: vi.fn(),
  hoere: vi.fn().mockResolvedValue(() => {}),
  vergleicheBoegen: vi.fn(),
  rechneMuster: vi.fn(),
}));
const z = vi.hoisted(() => ({ darfRegeln: true, darfPenPaper: true, flaeche: { zeige: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (echt) => ({ ...(await echt<object>()), holeZustand: () => z }));

import * as kern from "../src/lib/kern";
import { bogenliste } from "../src/lib/bogenliste.svelte";
import { regelbuch } from "../src/lib/regelbuch.svelte";
import { achse, musterzahl, unterscheidetSich, vergleichszeilen } from "../src/lib/vergleich";
import Vergleichsseite from "../src/seiten/Vergleichsseite.svelte";

const wert = (id: string, text: string, mehr = {}) => ({ id, name: id === "kraft" ? "Schwung" : "Witz", gruppe: "", art: "wert" as const, text, eigen: "" as const, ohne: "", ...mehr });
const bogen = (id: string, name: string, level: number, werte: kern.Vergleichswert[]) => ({ id, name, kampagne: "", level, werte });
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });

beforeEach(() => {
  vi.clearAllMocks();
  bogenliste.karten = null;
  regelbuch.vergiss();
  vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [{ id: "rueben", liste: "volk", name: "Rüben" }, { id: "bohnen", liste: "volk", name: "Bohnen" }], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } } as never);
  vi.mocked(kern.ladeBoegen).mockResolvedValue([1, 2, 3, 4, 5].map((n) => ({ id: `b${n}`, name: `Figur ${n}`, besitzer: "spielleitung", geaendert: 0, problem: null })) as never);
  vi.mocked(kern.ladeKonten).mockResolvedValue({ konten: [], gruppen: [] } as never);
  vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [{ id: "k1", name: "Hochbeet", regeln: [{ id: "moehren", liste: "volk", name: "Möhren" }] }], sichten: [] } as never);
});
afterEach(cleanup);

describe("Rechnen für die Anzeige", () => {
  it("setzt gleiche Werte in eine Zeile und lässt Fehlendes leer", () => {
    const [t] = vergleichszeilen([bogen("a", "A", 1, [wert("kraft", "5")]), bogen("b", "B", 1, [wert("kraft", "7"), wert("witz", "3")])]);
    expect(t.zeilen.map((x) => x.werte.map((w) => w?.text ?? null))).toEqual([["5", "7"], [null, "3"]]);
    expect(t.zeilen.map((x) => unterscheidetSich(x.werte))).toEqual([true, true]);
    expect(unterscheidetSich([wert("kraft", "5"), wert("kraft", "5")])).toBe(false);
  });
  it("findet runde Striche, auch bei einer flachen Linie", () => {
    expect(achse(3, 47)).toEqual([0, 20, 40, 60]);
    expect(achse(5, 5)).toEqual([4, 5, 6]);
    for (const [von, bis] of [[0, 1], [-13, 9], [990, 1000]]) {
      const a = achse(von, bis);
      expect(a[0] <= von && a.at(-1)! >= bis && a.length < 9).toBe(true);
    }
  });
  it("schreibt Zahlen wie auf dem Bogen", () => {
    expect([musterzahl({ art: "wert" }, null), musterzahl({ art: "wert" }, 0), musterzahl({ art: "probe" }, 455, 1), musterzahl({ art: "wert" }, 3, -2)]).toEqual(["–", "0", "45,5 %, Vorteil", "3, 2x Nachteil"]);
  });
});

describe("Charaktere vergleichen", () => {
  async function nimm(n: number) {
    const feld = (await screen.findByLabelText("Charakter hinzufügen")) as HTMLSelectElement;
    await waitFor(() => expect([...feld.options].some((o) => o.value === `b${n}`)).toBe(true));
    await fireEvent.change(feld, { target: { value: `b${n}` } });
  }
  it("hebt Unterschiede hervor, nennt Werte von Hand und verschiedene Level", async () => {
    vi.mocked(kern.vergleicheBoegen).mockImplementation(async (ids) => ids.map((id, i) => bogen(id, `Figur ${i + 1}`, i + 1, [wert("kraft", i ? "9" : "5", i ? { eigen: "hand", ohne: "6" } : {}), wert("witz", "4")])));
    render(Vergleichsseite);
    await nimm(1);
    await nimm(2);
    const zeile = (await screen.findByText("von Hand geändert, sonst 6")).closest("tr")!;
    expect(zeile.textContent).toContain("5");
    expect(zeile.className).toContain("anders");
    expect(screen.getByText(/Die Level sind verschieden/).textContent).toContain("Figur 1 1, Figur 2 2");
    expect(screen.getByRole("row", { name: /Witz/ })).toBeTruthy();
    await fireEvent.click(screen.getByRole("switch", { name: /Nur Unterschiede/ }));
    expect(screen.queryByRole("row", { name: /Witz/ })).toBeNull();
    expect(screen.getByRole("row", { name: /Schwung/ })).toBeTruthy();
  });
  it("nimmt höchstens vier und lässt sie wieder heraus", async () => {
    vi.mocked(kern.vergleicheBoegen).mockResolvedValue([]);
    render(Vergleichsseite);
    for (const n of [1, 2, 3, 4]) await nimm(n);
    expect(screen.queryByLabelText("Charakter hinzufügen")).toBeNull();
    expect(kern.vergleicheBoegen).toHaveBeenLastCalledWith(["b1", "b2", "b3", "b4"]);
    await fireEvent.click(knopf("Figur 2 aus dem Vergleich nehmen"));
    await waitFor(() => expect(kern.vergleicheBoegen).toHaveBeenLastCalledWith(["b1", "b3", "b4"]));
  });
});

describe("Völker und Klassen vergleichen", () => {
  const muster = { level: 2, zeilen: [{ id: "kraft", name: "Schwung", gruppe: "", art: "wert" as const, zahlen: [[1, 2, 3], [1, 4, 9]], vorteil: [[0, 0, 0], [0, 0, 0]] }, { id: "witz", name: "Witz", gruppe: "", art: "wert" as const, zahlen: [[5, 5, 5], [5, 5, 5]], vorteil: [[0, 0, 0], [0, 0, 0]] }] };
  it("zeigt Kurve und Tabelle zum gewählten Level", async () => {
    vi.mocked(kern.rechneMuster).mockResolvedValue(muster);
    const { container } = render(Vergleichsseite);
    await fireEvent.click(knopf("Völker und Klassen"));
    await screen.findByRole("img", { name: /Schwung je Level/ });
    expect(container.querySelectorAll("path.linie")).toHaveLength(2);
    await fireEvent.input(screen.getByRole("slider"), { target: { value: "2" } });
    const zeile = await screen.findByRole("row", { name: /Schwung/ });
    expect(within(zeile).getAllByRole("cell").map((c) => c.textContent)).toEqual(["3", "9"]);
    await fireEvent.click(screen.getByRole("switch", { name: /Nur Unterschiede/ }));
    expect(screen.queryByRole("row", { name: /Witz/ })).toBeNull();
  });
  it("rechnet nach den Regeln der gewählten Kampagne und bietet deren Völker an", async () => {
    vi.mocked(kern.rechneMuster).mockResolvedValue(muster);
    render(Vergleichsseite);
    await fireEvent.click(knopf("Völker und Klassen"));
    await fireEvent.change(await screen.findByLabelText("Regeln"), { target: { value: "k1" } });
    await fireEvent.change(screen.getAllByLabelText("Volk")[0], { target: { value: "moehren" } });
    await waitFor(() => expect(kern.rechneMuster).toHaveBeenLastCalledWith([expect.objectContaining({ volk: "moehren" }), expect.objectContaining({ volk: "" })], "k1", null));
    // Zurück bei den Grundregeln gibt es dieses Volk nicht.
    await fireEvent.change(screen.getByLabelText("Regeln"), { target: { value: "" } });
    await waitFor(() => expect(kern.rechneMuster).toHaveBeenLastCalledWith([expect.objectContaining({ volk: "" }), expect.anything()], null, null));
  });
});
