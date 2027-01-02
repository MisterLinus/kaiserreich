// Die Seite „Freigaben“ (0.6.15). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

const { z } = vi.hoisted(() => ({ z: { darfRegeln: true, bereiche: [{ id: "welt", art: "welt" }], melde: vi.fn(), flaeche: { zeige: vi.fn() } } }));
vi.mock("../src/lib/kern", async (o) => ({
  ...(await o<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeWelt: vi.fn(),
  ladeAkten: vi.fn(),
  ladeWeltbild: vi.fn(() => Promise.resolve(null)),
  ladeArtikelansicht: vi.fn((_, k) => Promise.resolve({ titel: `Artikel ${k}`, bild: null })),
  speichereAkten: vi.fn((_, neu) => Promise.resolve(neu)),
  waehleFreigabebilder: vi.fn(),
  dateiUrl: (p: string) => `url:${p}`,
}));
vi.mock("../src/lib/zustand.svelte", async (o) => ({ ...(await o<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import { weltjahr } from "../src/lib/wiki.svelte";
import { ladeAkten, ladeArtikelansicht, ladeWelt, speichereAkten, waehleFreigabebilder, type Profilfreigabe, type Spielersicht, type Spielerwelt } from "../src/lib/kern";
import { spielerwelt } from "../src/lib/spielerwelt.svelte";
import Freigaben from "../src/ansichten/welt/Freigaben.svelte";
import Spielerseite from "../src/seiten/Spielerseite.svelte";

const wer = (konto: string, name: string, profil: Partial<Spielersicht["profil"]> = {}): Spielersicht => ({ konto, name, mein: false, graeber: [], lebende: [], bilderliste: [], profil: { bild: "", hintergrund: "", zitat: "", aktuell: null, angepinnt: [], notiz: "", besondere: [], bloecke: [], ...profil } });
const HAFEN: Profilfreigabe = { id: "f1", art: "banner", name: "Hafen", bild: "bild-1.jpg", fuer: [{ id: "k1" }] };
const zeige = async (freigaben: Profilfreigabe[], spieler: Spielersicht[]) => {
  vi.mocked(ladeWelt).mockResolvedValue({ spieler });
  vi.mocked(ladeAkten).mockResolvedValue({ formatversion: 1, id: "spielerwelt01", freigaben } as Spielerwelt);
  await spielerwelt.lade();
  render(Freigaben);
  await screen.findByRole("button", { name: "Nach Bild" });
};
const zuletzt = () => vi.mocked(speichereAkten).mock.lastCall![1].freigaben!;
beforeEach(() => {
  vi.clearAllMocks();
  spielerwelt.vergiss();
});

describe("Freigaben", () => {
  it("gibt für einzelne Spieler und für alle frei", async () => {
    await zeige([HAFEN], [wer("k1", "Mia"), wer("k2", "Ole")]);
    await fireEvent.click(screen.getByRole("button", { name: /Hafen/ }));
    await fireEvent.click(screen.getByRole("button", { name: "Ole" }));
    await waitFor(() => expect(speichereAkten).toHaveBeenCalledTimes(1));
    expect(zuletzt()[0].fuer).toEqual([{ id: "k1" }, { id: "k2" }]);
    await waitFor(() => expect((screen.getByRole("switch") as HTMLInputElement).disabled).toBe(false));
    await fireEvent.click(screen.getByRole("switch"));
    await waitFor(() => expect(zuletzt()[0].alle).toBe(true));
    expect(await screen.findByText("Für alle")).toBeTruthy();
  });
  it("nimmt auch als Profilbild eigene Dateien (0.6.16)", async () => {
    vi.mocked(waehleFreigabebilder).mockResolvedValue([["Ritter", "bild-7.jpg"]]);
    await zeige([], [wer("k1", "Mia")]);
    await fireEvent.click(screen.getByRole("button", { name: /^Profilbilder/ }));
    await fireEvent.click(screen.getByRole("button", { name: "Eigene Bilder dazulegen …" }));
    await waitFor(() => expect(zuletzt()[0]).toMatchObject({ art: "profilbild", name: "Ritter", bild: "bild-7.jpg" }));
    expect(zuletzt()[0].fuer ?? []).toEqual([]);
  });
  it("warnt auch bei einem eigenen Profilbild, das jemand benutzt", async () => {
    await zeige([{ ...HAFEN, art: "profilbild", name: "Ritter" }], [wer("k1", "Mia", { bilddatei: "bild-1.jpg" })]);
    await fireEvent.click(screen.getByRole("button", { name: "Nach Spieler" }));
    await fireEvent.click(screen.getByRole("button", { name: /Ritter/ }));
    expect((await screen.findByRole("dialog", { name: "Freigabe entziehen" })).textContent).toMatch(/Mia benutzt gerade: /);
  });
  it("holt ein Artikelbild neu, sobald sich im Wiki etwas ändert (0.6.16)", async () => {
    spielerwelt.holeArtikel("welt/rose");
    await waitFor(() => expect(spielerwelt.artikel["welt/rose"]?.titel).toBe("Artikel rose"));
    expect(spielerwelt.artikel["welt/rose"]?.bild).toBeNull();
    vi.mocked(ladeArtikelansicht).mockResolvedValueOnce({ titel: "Artikel rose", bild: "C:/neu.jpg" } as never);
    spielerwelt.holeArtikel("welt/rose");
    expect(spielerwelt.artikel["welt/rose"]?.bild).toBeNull();
    weltjahr.stand++;
    spielerwelt.holeArtikel("welt/rose");
    await waitFor(() => expect(spielerwelt.artikel["welt/rose"]?.bild).toBeTruthy());
  });
  it("warnt vor dem Entziehen und nennt, wer es benutzt", async () => {
    await zeige([HAFEN], [wer("k1", "Mia", { banner: "bild-1.jpg" }), wer("k2", "Ole")]);
    await fireEvent.click(screen.getByRole("button", { name: "Nach Spieler" }));
    await fireEvent.click(screen.getByRole("button", { name: /Hafen/ }));
    const fenster = await screen.findByRole("dialog", { name: "Freigabe entziehen" });
    expect(fenster.textContent).toMatch(/Mia benutzt gerade: /);
    await fireEvent.click(within(fenster).getByRole("button", { name: "Behalten" }));
    expect(speichereAkten).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: /Hafen/ }));
    await fireEvent.click(await screen.findByRole("button", { name: "Entziehen" }));
    await waitFor(() => expect(zuletzt()[0].fuer).toEqual([]));
  });
  it("nimmt bei schnellen Klicks keinen Entzug zurück", async () => {
    await zeige([{ ...HAFEN, fuer: [{ id: "k1" }, { id: "k2" }] }], [wer("k1", "Mia"), wer("k2", "Ole")]);
    await fireEvent.click(screen.getByRole("button", { name: "Nach Bild" }));
    await fireEvent.click(screen.getByRole("button", { name: /Hafen/ }));
    const mia = screen.getByRole("button", { name: "✓ Mia" });
    const ole = screen.getByRole("button", { name: "✓ Ole" }) as HTMLButtonElement;
    await fireEvent.click(mia);
    expect(ole.disabled).toBe(true); // bis das erste steht, geht kein zweiter Klick
    await waitFor(() => expect(zuletzt()[0].fuer).toEqual([{ id: "k2" }]));
    await waitFor(() => expect(ole.disabled).toBe(false));
    await fireEvent.click(ole);
    await waitFor(() => expect(zuletzt()[0].fuer).toEqual([]));
  });
  it("legt eigene Bilder erst einmal für niemanden dazu", async () => {
    vi.mocked(waehleFreigabebilder).mockResolvedValue([["Wald", "bild-2.jpg"], ["See", "bild-3.jpg"]]);
    await zeige([HAFEN], [wer("k1", "Mia")]);
    await fireEvent.click(screen.getByRole("button", { name: "Eigene Bilder dazulegen …" }));
    await waitFor(() => expect(zuletzt()).toHaveLength(3));
    expect(zuletzt().slice(1).map((f) => [f.art, f.name, f.bild, f.fuer])).toEqual([["banner", "Wald", "bild-2.jpg", undefined], ["banner", "See", "bild-3.jpg", undefined]]);
  });
  it("sieht nur die Spielleitung", async () => {
    vi.mocked(ladeWelt).mockResolvedValue({ spieler: [wer("k1", "Mia")] });
    z.darfRegeln = false;
    render(Spielerseite);
    await screen.findByText("Mia");
    expect(screen.queryByRole("tab", { name: "Freigaben" })).toBeNull();
    z.darfRegeln = true;
  });
});
