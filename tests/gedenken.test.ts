// Besondere Gräber (0.6.17): Stein, Gedenkseite und Einrichten. Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

const { z, blick } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: false, bereiche: [{ id: "welt", art: "welt" }], melde: vi.fn(), flaeche: { zeige: vi.fn(), aktiveSeite: "" } }, blick: vi.fn() }));
vi.mock("../src/lib/kern", async (o) => ({
  ...(await o<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeWelt: vi.fn(),
  ladeAkten: vi.fn(),
  speichereAkten: vi.fn((_, neu) => Promise.resolve(neu)),
  ladeWeltbild: vi.fn(() => Promise.resolve(null)),
  waehleAktenbild: vi.fn(() => Promise.resolve("bild-neu.jpg")),
  ladeArtikelansicht: vi.fn((_, k) => Promise.resolve({ titel: `Artikel ${k}`, bild: null })),
}));
vi.mock("../src/lib/zustand.svelte", async (o) => ({ ...(await o<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));
vi.mock("../src/lib/seitenblick.svelte", () => ({ seitenblick: { zeige: blick } }));

import { ladeAkten, ladeWelt, speichereAkten, waehleAktenbild, type Gedenken, type Grabsicht } from "../src/lib/kern";
import { leseWeltseite, gedenkseite } from "../src/lib/seiten";
import { spielerwelt } from "../src/lib/spielerwelt.svelte";
import { brauchtHell, helligkeit, verrechne } from "../src/lib/stein";
import Akten from "../src/seiten/Akten.svelte";
import Friedhofseite from "../src/seiten/Friedhofseite.svelte";
import Gedenkseite from "../src/seiten/Gedenkseite.svelte";

const gedenken: Gedenken = { frei: true, zitate: [{ id: "z1", text: "Erst gießen.", quelle: "Alva" }, { id: "z2", text: " " }], dinge: [{ id: "d1", name: "Die Kanne", text: "Aus Blech.", artikel: "welt/kanne" }, { id: "d2", name: "Der Stuhl" }] };
const grab = (mehr: Partial<Grabsicht> = {}): Grabsicht => ({ id: "g1", nr: 1, name: "Alva", bild: "", todestag: "3. Mai", artikel: "welt/alva", besonders: true, bogen: "", blume: false, fassung: "", datei: "", gedenken, ...mehr });
const lege = (g: Grabsicht) => vi.mocked(ladeWelt).mockResolvedValue({ spieler: [{ konto: "k1", name: "Mia", mein: false, graeber: [g], lebende: [], bilderliste: [], profil: { bild: "", hintergrund: "", zitat: "", aktuell: null, angepinnt: [], notiz: "", besondere: [], bloecke: [] } }] });
beforeEach(() => {
  vi.clearAllMocks();
  z.darfRegeln = false;
  spielerwelt.vergiss();
});

describe("Besonderes Grab", () => {
  it("führt vom Stein zur Gedenkseite", async () => {
    lege(grab());
    render(Friedhofseite, { konto: "k1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Alva: Gedenkseite öffnen" }));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("gedenken:k1:g1");
    expect(leseWeltseite(gedenkseite("k1", "g1"))).toMatchObject({ art: "gedenken", id: "k1", fassung: "g1" });
    expect(leseWeltseite("gedenken:k1")).toBeNull();
  });
  it("zeigt Zitat und Dinge, verlinkt nur Sichtbares und ohne Blume keinen Bogen", async () => {
    lege(grab());
    render(Gedenkseite, { konto: "k1", grab: "g1" });
    expect(await screen.findByText("„Erst gießen.“")).toBeTruthy();
    expect(document.querySelectorAll("blockquote")).toHaveLength(1);
    await fireEvent.click(screen.getByRole("button", { name: "Die Kanne" }));
    expect(blick).toHaveBeenCalledWith("welt/kanne");
    expect(screen.queryByRole("button", { name: "Der Stuhl" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Den Bogen ansehen" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Zum Wikiartikel" }));
    expect(blick).toHaveBeenLastCalledWith("welt/alva");
    await fireEvent.click(screen.getByRole("button", { name: /Zum Friedhof/ }));
    expect(z.flaeche.zeige).toHaveBeenLastCalledWith("friedhof:k1");
  });
  it("öffnet mit Blume den Bogen", async () => {
    lege(grab({ blume: true, datei: "fest-1.json" }));
    render(Gedenkseite, { konto: "k1", grab: "g1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Den Bogen ansehen" }));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("fest:::fest-1.json");
  });
  it("gibt es ohne Freigabe beim Spieler nicht", async () => {
    lege(grab({ gedenken: undefined, besonders: false }));
    render(Gedenkseite, { konto: "k1", grab: "g1" });
    expect(await screen.findByText("Dieses Grab gibt es nicht (mehr).")).toBeTruthy();
  });
  it("lässt die Spielleitung Stein, Zitat und Freigabe festlegen", async () => {
    z.darfRegeln = true;
    lege(grab());
    vi.mocked(ladeAkten).mockResolvedValue({ formatversion: 1, id: "spielerwelt", akten: [{ id: "g1", spieler: "k1", stand: "gefallen", name: "Alva", nr: 1, besonders: true }] });
    render(Akten);
    await fireEvent.click(await screen.findByRole("button", { name: /Alva/ }));
    const letzte = () => vi.mocked(speichereAkten).mock.lastCall![1].akten![0].gedenken!;
    await fireEvent.click(screen.getByRole("button", { name: "Stein wählen …" }));
    await waitFor(() => expect(letzte().stein).toBe("bild-neu.jpg"));
    expect(waehleAktenbild).toHaveBeenCalledWith("stein");
    const hoehe = await screen.findByRole("slider", { name: "Höhe" });
    await fireEvent.change(hoehe, { target: { value: "200" } });
    await waitFor(() => expect(letzte().oben).toBe(200));
    await fireEvent.click(screen.getByRole("button", { name: "Zitat hinzufügen" }));
    await waitFor(() => expect(letzte().zitate).toHaveLength(1));
    await fireEvent.click(screen.getByRole("switch", { name: /Für Spieler freigegeben/ }));
    await waitFor(() => expect(letzte()).toMatchObject({ frei: true, stein: "bild-neu.jpg", oben: 200 }));
  });
  it("macht aus der grauen Hälfte die Deckung", () => {
    const oben = new Uint8ClampedArray([9, 9, 9, 255, 9, 9, 9, 255, 9, 9, 9, 255]);
    verrechne(oben, new Uint8ClampedArray([4, 4, 4, 255, 128, 128, 128, 255, 250, 250, 250, 255]));
    expect([oben[3], oben[7], oben[11]]).toEqual([0, 128, 255]);
  });
  it("schreibt hell auf dunklem und dunkel auf hellem Stein", () => {
    const flaeche = (w: number) => helligkeit(new Uint8ClampedArray(60 * 90 * 4).map((_, i) => (i % 4 === 3 ? 255 : w)), 60, 90);
    expect(brauchtHell(flaeche(60), 500, 105, 800)).toBe(true);
    expect(brauchtHell(flaeche(190), 500, 105, 800)).toBe(false);
  });
});
