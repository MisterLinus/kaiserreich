// Kampagnen in der Oberfläche (0.6.8). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(() => Promise.resolve(null)),
  ladeBoegen: vi.fn(),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  ladeKonten: vi.fn(),
  ladeKampagnen: vi.fn(),
  ladeKampagnendatei: vi.fn(() => Promise.resolve(null)),
  speichereKampagne: vi.fn((_, neu) => Promise.resolve(neu)),
  setzeKampagnenplatz: vi.fn(() => Promise.resolve()),
  bitteUmPlatz: vi.fn(() => Promise.resolve()),
  legeBogenAn: vi.fn(),
}));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: true, bereiche: [] as unknown[], melde: vi.fn(), verlauf: { merke: vi.fn() }, flaeche: { zeige: vi.fn(), aktiveSeite: "kampagnen" }, verlassePenPaper: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import ZuKampagneFenster from "../src/ansichten/ZuKampagneFenster.svelte";
import PenPaperLeiste from "../src/rahmen/PenPaperLeiste.svelte";
import Kampagnen from "../src/seiten/Kampagnen.svelte";
import Kampagnenseite from "../src/seiten/Kampagnenseite.svelte";
import { bogenliste } from "../src/lib/bogenliste.svelte";
import * as kern from "../src/lib/kern";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import { zuKampagne } from "../src/lib/zucharakter.svelte";

const karte = (id: string, name: string, mehr: Partial<kern.Karteikarte> = {}): kern.Karteikarte => ({ id, name, art: "charakter", bild: "", level: 1, volk: "", unterklasse: "", besitzer: "k1", geaendert: 1, problem: null, kampagnen: [], ...mehr });
const grund: kern.Kampagne = {
  formatversion: 1, id: "waben01", name: "Der Wabenstreit", stand: "laeuft", eingeladen: [], plaetze: [{ id: "p1", bogen: "c1" }, { id: "p2" }], mit_fraktionen: true,
  fraktionen: [{ id: "f1", name: "Imker", sympathien: [{ id: "f2", wert: 1, grund: "Honig" }] }, { id: "f2", name: "Bären" }],
};
const sicht = (mehr: Partial<kern.Kampagnensicht> = {}): kern.Kampagnensicht => ({
  id: "waben01", name: "Der Wabenstreit", kurz: "", stand: "laeuft", aussehen: {}, absage: "", absage_bogen: "", nur_voelker: false, voelker: [], freigaben: [], bloecke: [], fraktionen: [],
  plaetze: [{ id: "p1", name: "", freigehalten: false, mein: false, person: { bogen: "c9", name: "Hedda", bild: "", volk: "Rüben", klasse: "Gärtnerin", level: 3 } }, { id: "p2", name: "", freigehalten: false, mein: false, person: null }, { id: "p3", name: "", freigehalten: true, mein: false, person: null }],
  ...mehr,
});
const leitung = (k: kern.Kampagne = grund) => vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [k], unlesbar: [], passt_nicht: {}, sichten: [] });
const spieler = (s: kern.Kampagnensicht[]) => ((z.darfRegeln = false), vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [], unlesbar: [], passt_nicht: {}, sichten: s }));
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
const zuletzt = () => vi.mocked(kern.speichereKampagne).mock.calls.at(-1)![1];

beforeEach(() => {
  vi.clearAllMocks();
  kampagnen.vergiss();
  bogenliste.vergiss();
  z.darfRegeln = true;
  z.flaeche.aktiveSeite = "kampagnen";
  vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c1", "Hedda"), karte("c2", "Bruno")]);
  vi.mocked(kern.ladeKonten).mockResolvedValue({ konten: [{ kennung: "k1", anzeigename: "Mara", name: "mara", geloescht: null }], gruppen: [] } as never);
});

describe("Kampagnen bei der Spielleitung", () => {
  it("lädt ein, legt Plätze an und gibt einen frei", async () => {
    leitung();
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByLabelText("Mara"));
    await waitFor(() => expect(zuletzt().eingeladen).toEqual([{ id: "k1" }]));
    await fireEvent.click(knopf("Platz anlegen"));
    await waitFor(() => expect(zuletzt().plaetze).toHaveLength(3));
    await fireEvent.click(knopf("Platz freigeben"));
    await waitFor(() => expect(kern.setzeKampagnenplatz).toHaveBeenCalledWith("waben01", "p1", null, false));
    screen.getByText(/KAMPAGNE-waben01/);
  });

  it("ändert eine Sympathie mit einem Klick und merkt sich die alte", async () => {
    leitung();
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Fraktionen" }));
    await fireEvent.click(knopf("Eine Stufe besser"));
    await waitFor(() => expect(zuletzt().fraktionen![0].sympathien![0]).toMatchObject({ id: "f2", wert: 2, grund: "Honig" }));
    expect(zuletzt().fraktionen![0].sympathien![0].spruenge).toMatchObject([{ wert: 1, grund: "Honig" }]);
    screen.getByText("verbunden");
  });

  it("blendet Fraktionen aus, ohne sie zu verlieren", async () => {
    leitung();
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Fraktionen" }));
    await fireEvent.click(screen.getByRole("switch", { name: /Fraktionen in dieser Kampagne/ }));
    await waitFor(() => expect(zuletzt().mit_fraktionen).toBe(false));
    expect(zuletzt().fraktionen).toHaveLength(2);
    expect(screen.queryByRole("button", { name: "Eine Stufe besser" })).toBeNull();
  });

  it("hat keinen eigenen Schalter mehr für die Spieleransicht", async () => {
    leitung();
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByRole("tab", { name: "Fraktionen" });
    expect(screen.queryByLabelText("Als Spieler ansehen")).toBeNull();
  });

  it("legt einen Wikiartikel in die Notizen oder auf die Seite", async () => {
    leitung();
    zuKampagne.frage("w1", [{ kennung: "a1", titel: "Honigkrieg" }]);
    render(ZuKampagneFenster);
    await fireEvent.change(await screen.findByLabelText("Wohin"), { target: { value: "seite" } });
    await fireEvent.click(knopf("Hinzufügen"));
    await waitFor(() => expect(zuletzt().bloecke).toMatchObject([{ art: "artikel", titel: "Honigkrieg", ziel: "w1/a1" }]));
    expect(zuKampagne.auftrag).toBeNull();
  });
});

describe("Kampagnen beim Spieler", () => {
  it("nimmt einen freien Platz mit einem neuen Charakter", async () => {
    spieler([sicht()]);
    vi.mocked(kern.legeBogenAn).mockResolvedValue({ bogen: { id: "neu1" } } as never);
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c2", "Bruno", { kampagnen: ["weg99/p1"] })]);
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [{ id: "rueben", liste: "volk", name: "Rüben" }], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    render(Kampagnenseite, { id: "waben01" });
    expect(await screen.findAllByRole("button", { name: "Platz nehmen" }), "nur der freie, nicht der freigehaltene").toHaveLength(1);
    await fireEvent.click(knopf("Platz nehmen"));
    expect((knopf("Bruno nehmen") as HTMLButtonElement).disabled, "seine alte Kampagne ist weggeworfen").toBe(false);
    await fireEvent.click(knopf("Neuen Charakter bauen"));
    await waitFor(() => expect(kern.bitteUmPlatz).toHaveBeenCalledWith("neu1", "waben01", "p2"));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("bogenassistent:neu1");
  });

  it("zeigt eine Anfrage und nimmt sie zurück", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c2", "Bruno", { kampagnen: ["waben01/p2"] })]);
    spieler([sicht()]);
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByText(/Der Platz für „Bruno“ ist angefragt/);
    expect(screen.queryByRole("button", { name: "Platz nehmen" })).toBeNull();
    await fireEvent.click(knopf("Anfrage zurücknehmen"));
    await waitFor(() => expect(kern.bitteUmPlatz).toHaveBeenCalledWith("c2"));
  });

  it("sagt, wenn jemand anderes schneller war", async () => {
    spieler([sicht({ absage: "vergeben" })]);
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByText(/hat gerade schon jemand anderes bekommen/);
    screen.getByRole("button", { name: "Platz nehmen" });
  });

  it("zeigt nach einer Absage die neue Anfrage und nicht mehr die alte Absage", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c2", "Bruno", { kampagnen: ["waben01/p2"] })]);
    spieler([sicht({ absage: "vergeben", absage_bogen: "c2" })]);
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByText(/Der Platz für „Bruno“ ist angefragt/);
    expect(screen.queryByText(/jemand anderes bekommen/)).toBeNull();
  });

  it("sagt dem Spieler, wenn sein Volk nicht vorgesehen ist", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c2", "Bruno", { volk: "=Bohnen", kampagnen: ["waben01/p2"] })]);
    const s = sicht({ nur_voelker: true, voelker: ["rueben"] });
    s.plaetze[1] = { ...s.plaetze[1], mein: true, person: { ...s.plaetze[0].person!, bogen: "c2", name: "Bruno" } };
    spieler([s]);
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByText(/Das Volk „Bohnen“ ist in dieser Kampagne nicht vorgesehen/);
  });

  it("öffnet mit dem Code nur, wozu man eingeladen ist", async () => {
    spieler([sicht()]);
    render(Kampagnen);
    await screen.findByText("Der Wabenstreit");
    expect(screen.queryByRole("button", { name: "Neue Kampagne" })).toBeNull();
    const feld = screen.getByLabelText("Code von deiner Spielleitung");
    await fireEvent.input(feld, { target: { value: "KAMPAGNE-fremd99" } });
    await fireEvent.click(knopf("Öffnen"));
    screen.getByText(/bei dir noch nicht angekommen/);
    expect(z.flaeche.zeige).not.toHaveBeenCalled();
    await fireEvent.input(feld, { target: { value: "KAMPAGNE-waben01" } });
    await fireEvent.click(knopf("Öffnen"));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("kampagne:waben01");
  });

  it("hat ohne Einladung keinen Eintrag in der Leiste", async () => {
    spieler([]);
    const { unmount } = render(PenPaperLeiste);
    await screen.findByText("Hedda");
    expect(screen.queryByRole("button", { name: "Kampagnen" })).toBeNull();
    unmount();
    spieler([sicht()]);
    render(PenPaperLeiste);
    await screen.findByRole("button", { name: "Kampagnen" });
  });
});
