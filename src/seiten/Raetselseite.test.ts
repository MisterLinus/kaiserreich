import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  ladeRaetsel: vi.fn(),
  rate: vi.fn(),
  gleicheRaetselAb: vi.fn(),
  ladeRaetselvorschlaege: vi.fn(),
  ladeLoesungsbild: vi.fn(async () => null),
  dateiUrl: (p: string) => p,
  ladeRaetselausschluss: vi.fn(),
  schliesseRaetselAus: vi.fn(),
  ladeKiExport: vi.fn(async () => ({ text: "x", ausgelassen: false })),
}));
const zeige = vi.fn();
const z = { schutz: null, bereiche: [], melde: vi.fn(), flaeche: { zeige, oeffne: vi.fn() } };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import KiExport from "../ansichten/KiExport.svelte";
import Raetselhaken from "../ansichten/Raetselhaken.svelte";
import Raetselseite from "./Raetselseite.svelte";
import { gleicheRaetselAb, ladeKiExport, ladeRaetsel, ladeLoesungsbild, ladeRaetselausschluss, ladeRaetselvorschlaege, rate, schliesseRaetselAus, type Raetselansicht } from "../lib/kern";

const heute = new Intl.DateTimeFormat("sv-SE", { timeZone: "Europe/Berlin" }).format(new Date());
const brett = (art: "charakter" | "ort", mehr: Partial<Raetselansicht> = {}): Raetselansicht => ({
  art,
  lage: "offen",
  versuche: 5,
  hinweise: [{ name: "Wörter", wert: "120" }, { name: "Verlinkungen", wert: "7" }],
  aus_artikel: [],
  weitere: 4,
  tipps: [],
  loesung: null,
  statistik: { gespielt: 0, geloest: 0, verteilung: [0, 0, 0, 0, 0], serie: 0, laengste: 0 },
  ...mehr,
});
const seite = (charakter: Partial<Raetselansicht> = {}, ort: Partial<Raetselansicht> = {}) => ({ tag: heute, raetsel: [brett("charakter", charakter), brett("ort", ort)] });

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeRaetsel).mockResolvedValue(seite());
  vi.mocked(gleicheRaetselAb).mockRejectedValue({ meldung: "Kein Netz" });
  vi.mocked(ladeRaetselvorschlaege).mockResolvedValue([
    { kennung: "a", titel: "Emilia", typ: "NPC" },
    { kennung: "b", titel: "Emil", typ: "Gottheit" },
  ]);
});

describe("Kaiserle", () => {
  it("rät ganz mit der Tastatur, und ein Vorschlag kostet noch keinen Versuch", async () => {
    render(Raetselseite, { bereich: "w" });
    const feld = await screen.findByRole("combobox", { name: "Charakter raten" });
    const knopf = within(feld.closest("section")!).getByRole("button", { name: "Raten" }) as HTMLButtonElement;
    expect(knopf.disabled).toBe(true);
    await fireEvent.input(feld, { target: { value: "emi" } });
    await screen.findByRole("option", { name: /Emilia/ });
    await fireEvent.keyDown(feld, { key: "ArrowDown" });
    expect(screen.getByRole("option", { selected: true }).textContent).toContain("Emil");
    await fireEvent.keyDown(feld, { key: "Enter" });
    expect((feld as HTMLInputElement).value).toBe("Emil");
    expect(rate).not.toHaveBeenCalled();
    vi.mocked(rate).mockResolvedValue(
      seite({ weitere: 3, tipps: [{ titel: "Emil", richtig: false, vergleich: [{ name: "Typ", wert: "Gottheit", ergebnis: "anders" }, { name: "Wörter", wert: "90", ergebnis: "mehr" }] }] }),
    );
    await fireEvent.keyDown(feld, { key: "Enter" });
    expect(rate).toHaveBeenCalledWith("w", heute, "charakter", "b");
    // Der Vergleich steht in Worten da, nicht nur als Farbe.
    const tipps = await screen.findByRole("list", { name: "Deine Tipps" });
    expect(tipps.textContent).toMatch(/Typ\s*Gottheit\s*✗ anders/);
    expect(tipps.textContent).toMatch(/Wörter\s*90\s*▲ Lösung hat mehr/);
    expect(screen.getByText("Noch 4 Versuche")).toBeTruthy();
  });

  it("zeigt Tipps aus dem Artikel der Reihe nach unter den Angaben (0.5.5)", async () => {
    vi.mocked(ladeRaetsel).mockResolvedValue(seite({ aus_artikel: ["Vage Spur", "Engere Spur"], weitere: 2 }));
    render(Raetselseite, { bereich: "w" });
    const liste = await screen.findByRole("list", { name: "Hinweise aus dem Artikel" });
    expect(within(liste).getAllByRole("listitem").map((l) => l.textContent)).toEqual(["Vage Spur", "Engere Spur"]);
    expect(screen.getAllByRole("list", { name: "Hinweise aus dem Artikel" })).toHaveLength(1);
  });

  it("klappt nur den neuesten Tipp aus, oben, und ältere auf Klick (0.4.7)", async () => {
    const tipp = (titel: string) => ({ titel, richtig: false, vergleich: [{ name: "Typ", wert: `Typ von ${titel}`, ergebnis: "gleich" as const }, { name: "Volk", wert: "Elf", ergebnis: "anders" as const }] });
    vi.mocked(ladeRaetsel).mockResolvedValue(seite({ weitere: 2, tipps: [tipp("Alma"), tipp("Bruno"), tipp("Carla")] }));
    render(Raetselseite, { bereich: "w" });
    const liste = within(await screen.findByRole("list", { name: "Deine Tipps" }));
    const knoepfe = () => liste.getAllByRole("button");
    expect(knoepfe().map((k) => k.querySelector(".tippname")!.textContent)).toEqual(["3. Carla", "2. Bruno", "1. Alma"]);
    expect(knoepfe().map((k) => k.getAttribute("aria-expanded"))).toEqual(["true", "false", "false"]);
    expect(liste.queryByText("Typ von Alma")).toBeNull();
    // Zusammengeklappt stehen die Zeichen da, zum Vorlesen auch in Worten.
    expect(knoepfe()[2].textContent).toContain("Typ: stimmt, Volk: anders");
    expect([...knoepfe()[2].querySelectorAll(".kurz [aria-hidden]")].map((x) => x.textContent)).toEqual(["✓", "✗"]);
    await fireEvent.click(knoepfe()[2]);
    expect(liste.getByText("Typ von Alma")).toBeTruthy();
  });

  it("nennt die Lösung erst am Ende und öffnet dann den Artikel", async () => {
    vi.mocked(ladeRaetsel).mockResolvedValue(seite({ lage: "verloren", weitere: 0, loesung: { kennung: "x", titel: "Arvid" } }, { lage: "entfaellt", hinweise: [] }));
    render(Raetselseite, { bereich: "w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Arvid" }));
    expect(zeige).toHaveBeenCalledWith("artikel:w:x");
    expect(screen.queryByRole("combobox")).toBeNull();
    expect(screen.getByText(/fällt heute aus/)).toBeTruthy();
  });

  it("zeigt das Bild der Lösung nur beim beendeten Rätsel", async () => {
    vi.mocked(ladeLoesungsbild).mockClear().mockResolvedValue({ bild: "C:/w/arvid.webp", mitte: null });
    vi.mocked(ladeRaetsel).mockResolvedValue(seite({ lage: "geloest", loesung: { kennung: "x", titel: "Arvid" } }));
    render(Raetselseite, { bereich: "w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Arvid öffnen" }));
    expect(zeige).toHaveBeenCalledWith("artikel:w:x");
    // Nach dem offenen Ort wird gar nicht erst gefragt.
    expect(vi.mocked(ladeLoesungsbild).mock.calls).toEqual([["w", heute, "charakter"]]);
    vi.mocked(ladeLoesungsbild).mockResolvedValue(null);
  });

  it("zeigt nach einem abgelehnten Tipp den Grund und lädt neu", async () => {
    vi.mocked(rate).mockRejectedValue({ art: "raetsel", meldung: "Das hast du schon geraten." });
    render(Raetselseite, { bereich: "w" });
    const feld = await screen.findByRole("combobox", { name: "Ort raten" });
    await fireEvent.input(feld, { target: { value: "emi" } });
    await fireEvent.click(await screen.findByRole("option", { name: /Emilia/ }));
    await fireEvent.click(within(feld.closest("section")!).getByRole("button", { name: "Raten" }));
    expect(await screen.findByText("Das hast du schon geraten.")).toBeTruthy();
    expect(ladeRaetsel).toHaveBeenCalledTimes(2);
  });

  it("zeigt die anderen erst am eigenen Ende, und offline warum sie fehlen", async () => {
    const fertig = seite({ lage: "geloest", loesung: { kennung: "x", titel: "Arvid" }, tipps: [{ titel: "Arvid", richtig: true, vergleich: [] }] });
    vi.mocked(ladeRaetsel).mockResolvedValue(fertig);
    const { unmount } = render(Raetselseite, { bereich: "w" });
    expect(await screen.findByText(/sobald der Server erreichbar ist/)).toBeTruthy();
    unmount();
    vi.mocked(gleicheRaetselAb).mockResolvedValue({ seite: fertig, andere: { charakter: [{ name: "Bena", geloest: true, versuche: 2 }, { name: "Cora", geloest: false, versuche: 5 }] } });
    render(Raetselseite, { bereich: "w" });
    const liste = await screen.findByRole("list", { name: "Ergebnisse der anderen" });
    expect(within(liste).getAllByRole("listitem").map((l) => l.textContent)).toEqual(["B Bena✓ in 2 Versuchen", "C Cora✗ nicht gelöst"]);
    // Der Ort ist noch offen: Dort steht nichts von anderen.
    expect(screen.getAllByText("Die anderen heute")).toHaveLength(1);
  });

  it("sagt, wenn noch keine Rätsel angekommen sind", async () => {
    vi.mocked(ladeRaetsel).mockResolvedValue({ tag: heute, raetsel: null });
    render(Raetselseite, { bereich: "w" });
    expect(await screen.findByText(/noch keine Rätsel angekommen/)).toBeTruthy();
  });
});

describe("Im Menü eines Artikels", () => {
  it("setzt den Haken „Nicht als Rätsel verwenden“", async () => {
    vi.mocked(ladeRaetselausschluss).mockResolvedValue([]);
    vi.mocked(schliesseRaetselAus).mockResolvedValue([{ kennung: "a", titel: "Emilia" }]);
    render(Raetselhaken, { bereich: "w", kennung: "a", offen: true });
    const haken = screen.getByRole("checkbox", { name: "Nicht als Rätsel verwenden" }) as HTMLInputElement;
    await waitFor(() => expect(haken.disabled).toBe(false));
    await fireEvent.click(haken);
    expect(schliesseRaetselAus).toHaveBeenCalledWith("w", "a", true);
    await waitFor(() => expect(haken.checked).toBe(true));
  });

  it("hat für Beiträge einen eigenen Knopf, aber nur, wenn es welche gibt", async () => {
    Object.assign(navigator, { clipboard: { writeText: vi.fn(async () => {}) } });
    const { rerender } = render(KiExport, { bereich: "w", kennung: "a" });
    expect(screen.queryByRole("button", { name: "KI-Export Beiträge" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "KI-Export" }));
    expect(ladeKiExport).toHaveBeenLastCalledWith("w", "a", "artikel", false);
    await rerender({ beitraege: true });
    await fireEvent.click(screen.getByRole("button", { name: "KI-Export Beiträge" }));
    expect(ladeKiExport).toHaveBeenLastCalledWith("w", "a", "beitraege", false);
  });
});
