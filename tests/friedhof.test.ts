// Friedhof und Profil in der Oberfläche (0.6.13). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

const { z, blick } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: false, bereiche: [{ id: "welt", art: "welt" }], melde: vi.fn(), flaeche: { zeige: vi.fn(), aktiveSeite: "" } }, blick: vi.fn() }));
vi.mock("../src/lib/kern", async (o) => ({
  ...(await o<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeWelt: vi.fn(),
  ladeWeltbild: vi.fn(() => Promise.resolve(null)),
  ladeArtikelansicht: vi.fn((_, k) => Promise.resolve({ titel: `Artikel ${k}`, bild: null })),
  setzeBlume: vi.fn(() => Promise.resolve()),
  setzeProfil: vi.fn(() => Promise.resolve()),
}));
vi.mock("../src/lib/zustand.svelte", async (o) => ({ ...(await o<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));
vi.mock("../src/lib/seitenblick.svelte", () => ({ seitenblick: { zeige: blick } }));

import { ladeWelt, setzeBlume, setzeProfil, type Grabsicht, type Spielersicht } from "../src/lib/kern";
import { bloeckeVon, alsBloecke, spielerwelt } from "../src/lib/spielerwelt.svelte";
import Friedhofseite from "../src/seiten/Friedhofseite.svelte";
import Profilseite from "../src/seiten/Profilseite.svelte";

const grab = (nr: number, mehr: Partial<Grabsicht> = {}): Grabsicht => ({ id: `g${nr}`, nr, name: `Figur ${nr}`, bild: "", todestag: "", artikel: "", besonders: false, bogen: "", blume: false, fassung: "", datei: "", ...mehr });
const lebt = (name: string, artikel = "", ruhestand = false) => ({ person: { bogen: `b-${name}`, name, bild: "", volk: "Igel", klasse: "", level: 3 }, artikel, ruhestand });
const spieler = (mehr: Partial<Spielersicht> = {}): Spielersicht => ({
  konto: "k1", name: "Mia", mein: false, graeber: [], lebende: [], bilderliste: [],
  profil: { bild: "", hintergrund: "", zitat: "", aktuell: null, angepinnt: [], notiz: "", besondere: [], bloecke: [] }, ...mehr,
});
const zeige = async (s: Spielersicht, Seite: typeof Friedhofseite | typeof Profilseite = Friedhofseite) => {
  vi.mocked(ladeWelt).mockResolvedValue({ spieler: [s] });
  render(Seite, { konto: "k1" });
  await screen.findByRole("heading", { level: 1 });
};
beforeEach(() => {
  vi.clearAllMocks();
  spielerwelt.vergiss();
});

describe("Friedhof", () => {
  it("zeigt höchstens zehn Steine je Seite und blättert", async () => {
    await zeige(spieler({ graeber: Array.from({ length: 11 }, (_, i) => grab(i + 1)), lebende: [lebt("Alva")] }));
    const park = () => screen.getByRole("region", { name: /Seite \d von 2/ });
    expect(within(park()).getAllByText(/^Figur \d+$/)).toHaveLength(10);
    expect(screen.getByLabelText("Tafel der Lebenden")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Vorige Seite" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Nächste Seite" }));
    expect(within(park()).getAllByText(/^Figur \d+$/).map((x) => x.textContent)).toEqual(["Figur 11"]);
    expect(screen.queryByLabelText("Tafel der Lebenden")).toBeNull();
  });
  it("führt mit Artikel dorthin und ist ohne Artikel nicht anklickbar", async () => {
    await zeige(spieler({ graeber: [grab(1, { artikel: "welt/a1", todestag: "1240" }), grab(2)] }));
    await fireEvent.click(screen.getByRole("button", { name: "Figur 1: Artikel öffnen" }));
    expect(blick).toHaveBeenCalledWith("welt/a1");
    expect(screen.queryByRole("button", { name: /Figur 2/ })).toBeNull();
    expect(screen.getByText("† 1240")).toBeTruthy();
  });
  it("öffnet über die Blume den Bogen, legen kann sie nur der Besitzer", async () => {
    await zeige(spieler({ graeber: [grab(1, { blume: true, datei: "fest-1.json" })] }));
    expect(screen.queryByText("Deine Blumen")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Den Bogen von Figur 1 ansehen" }));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("fest:::fest-1.json");
  });
  it("lässt den Besitzer eine Blume hinlegen", async () => {
    await zeige(spieler({ mein: true, graeber: [grab(1, { bogen: "b1", fassung: "f1" }), grab(2)] }));
    await fireEvent.click(screen.getByRole("button", { name: "Blume hinlegen" }));
    await waitFor(() => expect(setzeBlume).toHaveBeenCalledWith("b1", true));
  });
  it("blättert die Tafel und nennt den Ruhestand", async () => {
    await zeige(spieler({ lebende: [lebt("Alva", "welt/a"), lebt("Bero", "", true), ...["C", "D", "E", "F", "G"].map((n) => lebt(n))] }));
    const tafel = within(screen.getByLabelText("Tafel der Lebenden"));
    expect(tafel.getByRole("button", { name: "Alva" })).toBeTruthy();
    expect(tafel.queryByRole("button", { name: "Bero" })).toBeNull();
    expect(tafel.getByText(/Im Ruhestand/)).toBeTruthy();
    expect(tafel.queryByText("G")).toBeNull();
    await fireEvent.click(tafel.getByRole("button", { name: "Tafel weiterblättern" }));
    expect(tafel.getByText("G")).toBeTruthy();
  });
});

describe("Blume per Rechtsklick", () => {
  const klick = (name: string) => fireEvent.contextMenu(screen.getAllByText(name)[0]);
  it("legt und nimmt sie nur am angeklickten eigenen Grab", async () => {
    await zeige(spieler({ mein: true, graeber: [grab(1, { bogen: "b1", fassung: "f1" }), grab(2, { bogen: "b2", fassung: "f2", blume: true }), grab(3)] }));
    expect(await klick("Figur 3")).toBe(true); // ohne Bogen gibt es nichts freizugeben
    expect(setzeBlume).not.toHaveBeenCalled();
    expect(await klick("Figur 1")).toBe(false);
    await waitFor(() => expect(setzeBlume).toHaveBeenCalledWith("b1", true));
    await waitFor(() => expect(ladeWelt).toHaveBeenCalledTimes(2));
    await klick("Figur 2");
    await waitFor(() => expect(setzeBlume).toHaveBeenLastCalledWith("b2", false));
    expect(setzeBlume).toHaveBeenCalledTimes(2);
  });
  it("tut an einem fremden Grab nichts", async () => {
    await zeige(spieler({ graeber: [grab(1, { bogen: "b1", fassung: "f1", blume: true })] }));
    await klick("Figur 1");
    expect(setzeBlume).not.toHaveBeenCalled();
  });
});

describe("Profil", () => {
  beforeEach(() => void vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} }));
  it("sortiert und versteckt Blöcke und behält neue hinten", () => {
    const b = bloeckeVon(["notiz", "-besondere", "unbekannt", "notiz"]);
    expect(b.slice(0, 2).map((x) => [x.id, x.aus])).toEqual([["notiz", false], ["besondere", true]]);
    expect(b).toHaveLength(8);
    expect(alsBloecke(b).startsWith("notiz,-besondere,")).toBe(true);
  });
  it("zeigt Gästen nur, was da ist, und keinen Knopf zum Einrichten", async () => {
    const p = spieler().profil;
    await zeige(spieler({ profil: { ...p, zitat: "Erst gießen.", notiz: "Hallo", besondere: [{ art: "liebling", person: lebt("Alva").person, artikel: "" }], bloecke: ["-notiz"] } }), Profilseite);
    expect(screen.getByText(/Erst gießen/)).toBeTruthy();
    expect(screen.getByText("Lieblingscharakter")).toBeTruthy();
    expect(screen.queryByText("Hallo")).toBeNull();
    expect(screen.queryByRole("button", { name: "Profil einrichten" })).toBeNull();
    expect(document.body.textContent).not.toMatch(/Erfolg/);
  });
  it("zeigt alles auf einem Blick, auch die Notiz (0.6.27)", async () => {
    const p = spieler().profil;
    await zeige(spieler({ lebende: [lebt("Alva")], profil: { ...p, zitat: "„Erst gießen.“", angepinnt: ["welt/rose"], notiz: "Hallo" } }), Profilseite);
    expect(screen.getByText("Erst gießen.")).toBeTruthy(); // die eigenen Zeichen setzt die Seite
    expect(await screen.findByRole("button", { name: "Artikel rose" })).toBeTruthy();
    expect(screen.getByText("Hallo")).toBeTruthy();
    expect(screen.queryByRole("tab")).toBeNull();
    expect(screen.getByRole("button", { name: "Friedhof" }).title).toMatch(/Ein lebender Charakter/);
  });
  it("wählt Banner und Hintergrund nur aus dem Freigegebenen", async () => {
    const auswahl = [{ id: "f1", art: "banner", name: "Hafen", bild: "welt-1.jpg" }, { id: "f2", art: "hintergrund", name: "Wald", bild: "welt-2.jpg" }];
    await zeige(spieler({ mein: true, auswahl, profil: { ...spieler().profil, banner: "welt-1.jpg", seitenbild: "" } }), Profilseite);
    await fireEvent.click(screen.getByRole("button", { name: "Profil einrichten" }));
    expect((await screen.findByRole("button", { name: "Banner: Hafen" })).getAttribute("aria-pressed")).toBe("true");
    expect(screen.queryByRole("button", { name: "Banner: Wald" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Hintergrund der Seite: Wald" }));
    await waitFor(() => expect(setzeProfil).toHaveBeenCalledWith([{ id: "seitenbild", wert: "f2" }]));
  });
  it("speichert, was der Besitzer wählt", async () => {
    await zeige(spieler({ mein: true, bilderliste: ["welt/rose"] }), Profilseite);
    await fireEvent.click(screen.getByRole("button", { name: "Profil einrichten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Profilbild: Artikel rose" }));
    await waitFor(() => expect(setzeProfil).toHaveBeenCalledWith([{ id: "bild", wert: "welt/rose" }, { id: "ausschnitt", wert: "" }]));
  });
});
