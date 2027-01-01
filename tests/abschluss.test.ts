// Kampagnen abschließen und wechseln, eingefrorene Bögen, Lebenslauf (0.6.26). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(() => Promise.resolve(null)),
  ladeBoegen: vi.fn(),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  ladeKonten: vi.fn(),
  ladeKampagnen: vi.fn(),
  ladeKampagnendatei: vi.fn(() => Promise.resolve("data:image/webp;base64,AA")),
  speichereKampagne: vi.fn((_, neu) => Promise.resolve(neu)),
  setzeKampagnenplatz: vi.fn(() => Promise.resolve()),
  ladeWechselvorschau: vi.fn(),
  ladeAbschlussvorschau: vi.fn(),
  schliesseKampagneAb: vi.fn(() => Promise.resolve({})),
  oeffneKampagneWieder: vi.fn(() => Promise.resolve({})),
  bitteUmPlatz: vi.fn(() => Promise.resolve()),
  ladeWelt: vi.fn(),
  ladeWeltbild: vi.fn(() => Promise.resolve(null)),
  ladeFest: vi.fn(),
  ladeFeste: vi.fn(),
  ladeKopievorschau: vi.fn(),
  kopiereFest: vi.fn(() => Promise.resolve("neu1")),
  ladeLebenslauf: vi.fn(),
}));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: true, bogensterne: [] as string[], bereiche: [] as unknown[], melde: vi.fn(), verlauf: { merke: vi.fn() }, flaeche: { zeige: vi.fn(), aktiveSeite: "kampagnen" }, verlassePenPaper: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import Lebenslauf from "../src/ansichten/bogen/Lebenslauf.svelte";
import Festseite from "../src/seiten/Festseite.svelte";
import Kampagnenseite from "../src/seiten/Kampagnenseite.svelte";
import PenPaperLeiste from "../src/rahmen/PenPaperLeiste.svelte";
import Druckbogen from "../src/ansichten/bogen/Druckbogen.svelte";
import { texteFuer } from "../src/lib/druck";
import { bogenansicht } from "../src/lib/bogenansicht.svelte";
import { bogenliste } from "../src/lib/bogenliste.svelte";
import { steigeAuf, leereWahl } from "../src/lib/aufstieg";
import * as kern from "../src/lib/kern";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import { spielerwelt } from "../src/lib/spielerwelt.svelte";

const karte = (id: string, name: string, mehr: Partial<kern.Karteikarte> = {}): kern.Karteikarte => ({ id, name, art: "charakter", bild: "", level: 1, volk: "", unterklasse: "", besitzer: "k1", geaendert: 1, problem: null, kampagnen: [], ...mehr });
const waben: kern.Kampagne = {
  formatversion: 1, id: "waben01", name: "Der Wabenstreit", stand: "laeuft", eingeladen: [], plaetze: [{ id: "p1", bogen: "c1" }, { id: "p2" }],
  quests: [{ id: "q1", titel: "Honig suchen", stand: "offen" }, { id: "q2", titel: "Erledigt", stand: "erfuellt" }], ereignisse: [{ id: "e1", text: "Der Bär war da" }],
} as kern.Kampagne;
const sicht = (mehr: Partial<kern.Kampagnensicht> = {}): kern.Kampagnensicht => ({
  id: "waben01", name: "Der Wabenstreit", kurz: "", stand: "laeuft", aussehen: {}, absage: "", absage_bogen: "", nur_voelker: false, voelker: [], freigaben: [], bloecke: [], fraktionen: [],
  plaetze: [{ id: "p2", name: "", freigehalten: false, mein: false, person: null }], ...mehr,
});
const leitung = (k: kern.Kampagne = waben) => vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [k], unlesbar: [], passt_nicht: {}, sichten: [] });
const spieler = (s: kern.Kampagnensicht[]) => ((z.darfRegeln = false), vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [], unlesbar: [], passt_nicht: {}, sichten: s }));
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });

beforeEach(() => {
  vi.clearAllMocks();
  kampagnen.vergiss();
  bogenliste.vergiss();
  spielerwelt.stand = null;
  z.darfRegeln = true;
  vi.mocked(kern.ladeWelt).mockResolvedValue({ spieler: [] } as never);
  vi.mocked(kern.ladeFeste).mockResolvedValue([]);
  vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c1", "Hedda"), karte("c2", "Bruno", { kampagnen: ["alt01/p9"] })]);
  vi.mocked(kern.ladeKonten).mockResolvedValue({ konten: [{ kennung: "k1", anzeigename: "Mara", name: "mara", geloescht: null }], gruppen: [] } as never);
  vi.mocked(kern.ladeAbschlussvorschau).mockResolvedValue({ quests: ["q1"], ereignisse: ["e1"], boegen: [{ bogen: "c1", name: "Hedda", konto: "k1", gefallen: false, zuletzt: 0, unlesbar: false }], graeber: 1 });
});

describe("Kampagne abschließen", () => {
  it("zeigt Offenes und Bögen und fragt nach dem Friedhof, bevor etwas geschieht", async () => {
    leitung();
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("button", { name: "Kampagne abschließen …" }));
    await screen.findByText("Honig suchen");
    screen.getByText("Der Bär war da");
    expect(screen.queryByText("Erledigt")).toBeNull();
    await fireEvent.click(knopf("Weiter"));
    screen.getByText("Noch keine Änderung seines Spielers angekommen");
    await fireEvent.click(knopf("Weiter"));
    expect((knopf("Kampagne abschließen") as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(screen.getByLabelText(/Nein\. Die Spieler erfahren/));
    expect(kern.schliesseKampagneAb).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Kampagne abschließen"));
    await waitFor(() => expect(kern.schliesseKampagneAb).toHaveBeenCalledWith("waben01", false));
  });
  it("hält an, wenn sich ein Bogen nicht lesen lässt", async () => {
    leitung();
    vi.mocked(kern.ladeAbschlussvorschau).mockResolvedValue({ quests: [], ereignisse: [], boegen: [{ bogen: "c1", name: "", konto: "", gefallen: false, zuletzt: 0, unlesbar: true }], graeber: 0 });
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("button", { name: "Kampagne abschließen …" }));
    await screen.findByText(/Alle Quests sind entschieden/);
    await fireEvent.click(knopf("Weiter"));
    expect((knopf("Weiter") as HTMLButtonElement).disabled).toBe(true);
  });
  it("öffnet eine abgeschlossene wieder und holt einen fehlenden Abschluss nach", async () => {
    leitung({ ...waben, stand: "beendet" });
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByRole("button", { name: "Abschluss nachholen …" });
    await fireEvent.click(knopf("Wieder öffnen"));
    await waitFor(() => expect(kern.oeffneKampagneWieder).toHaveBeenCalledWith("waben01"));
  });
});

describe("Kampagne wechseln", () => {
  it("fragt die Spielleitung, bevor ein Charakter seinen alten Platz verliert", async () => {
    leitung();
    vi.mocked(kern.ladeWechselvorschau).mockResolvedValue({ von: "Altes Lied", laeuft: true, werte: [["Parade", "9", "11"]] });
    render(Kampagnenseite, { id: "waben01" });
    const wahl = await screen.findByLabelText("Charakter eintragen");
    await fireEvent.change(wahl, { target: { value: "c2" } });
    const fenster = await screen.findByRole("dialog");
    within(fenster).getByText("Parade");
    within(fenster).getByText("11");
    expect(kern.setzeKampagnenplatz).not.toHaveBeenCalled();
    await fireEvent.click(within(fenster).getByRole("button", { name: "Umsetzen" }));
    await waitFor(() => expect(kern.setzeKampagnenplatz).toHaveBeenCalledWith("waben01", "p2", "c2", true));
  });
  it("lässt Spieler aus einer beendeten wechseln, aus einer laufenden nicht", async () => {
    const alt = (stand: string) => sicht({ id: "alt01", name: "Altes Lied", stand, plaetze: [] });
    spieler([sicht({ wechsel: [{ bogen: "c2", werte: [["Parade", "9", "11"]] }] }), alt("laeuft")]);
    const { unmount } = render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("button", { name: "Platz nehmen" }));
    expect(((await screen.findByRole("button", { name: "Bruno nehmen" })) as HTMLButtonElement).disabled).toBe(true);
    unmount();
    kampagnen.vergiss();
    spieler([sicht({ wechsel: [{ bogen: "c2", werte: [["Parade", "9", "11"]] }] }), alt("beendet")]);
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("button", { name: "Platz nehmen" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Bruno nehmen" }));
    screen.getByText("Parade");
    expect(kern.bitteUmPlatz).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Platz anfragen"));
    await waitFor(() => expect(kern.bitteUmPlatz).toHaveBeenCalledWith("c2", "waben01", "p2"));
  });
  it("bietet früheren Mitspielern keinen Platz an", async () => {
    spieler([sicht({ frueher_seit: Date.UTC(2026, 10, 5, 12) })]);
    render(Kampagnenseite, { id: "waben01" });
    await screen.findByText(/verlassen\. Du siehst sie so wie an diesem Tag/);
    expect(screen.queryByRole("button", { name: "Platz nehmen" })).toBeNull();
  });
});

const wert = (id: string, name: string, zahl: number, gruppe: string) => ({ id, name, zahl, genau: null, gruppe, teile: [], vorteil: 0, gedeckelt: null });
const probe = (id: string, punkte: number, vorteil = 0) => ({ id, name: `Probe ${id}`, gruppe: "g1", punkte, vorteil, werte: [], chance: 0, teile: [] });
const teil = {
  bogen: { formatversion: 1, id: "c1", name: "Malve", zustand: "ruhestand", gegenstaende: [{ id: "i1", name: "Gießkanne", anzahl: 2 }] },
  rechnung: { level: 7, werte: [wert("gw1", "Fleiß", 12, "grundwert"), wert("parade", "Parade", 9, "kampfwert"), wert("leben", "Leben", 41, "vorrat"), wert("schlaf:leben", "Leben bei Schlaf", 8, "vorrat")], proben: [probe("a", 2), probe("b", 9, 1), probe("c", 0)], merkmale: [], budgets: [] },
  kampf: { aktionen: [], staende: [] },
  regeln: [{ id: "gw1", liste: "grundwert", name: "Fleiß" }, { id: "g1", liste: "probengruppe", name: "Garten" }],
} as unknown as kern.Festteil;

describe("Eingefrorener Bogen", () => {
  it("zeigt alle Zahlen, sortiert Proben und lässt nichts ändern", async () => {
    vi.mocked(kern.ladeFest).mockResolvedValue(teil);
    vi.mocked(kern.ladeFeste).mockResolvedValue([{ id: "f1", name: "Der Wabenstreit", am: Date.UTC(2027, 0, 1, 12), level: 7, kampagne: "waben01", kampagnenname: "Der Wabenstreit" }]);
    leitung({ ...waben, aussehen: { rahmen: "r.webp" }, abschluss: { am: 1, rahmen: "eigen.webp" } });
    const { container } = render(Festseite, { bogen: "c1", fassung: "f1", datei: "" });
    await screen.findByRole("heading", { name: "Malve" });
    for (const t of ["12", "9", "41", "8"]) expect(screen.getAllByText(t).length).toBeGreaterThan(0);
    expect([...container.querySelectorAll(".proben li > span")].map((x) => x.textContent?.trim().slice(0, 7))).toEqual(["Probe b", "Probe a"]);
    expect(container.querySelector(".ohne")?.textContent).toContain("Probe c");
    await screen.findByText(/Ende der Kampagne „Der Wabenstreit“/);
    screen.getByText("Im Ruhestand");
    await waitFor(() => expect(kern.ladeKampagnendatei).toHaveBeenCalledWith("waben01", "eigen.webp"));
    expect(screen.getAllByRole("button").map((x) => x.textContent)).toEqual(["Kopie erstellen", "Als PDF speichern …"]);
    expect(container.querySelector("input, textarea, select")).toBeNull();
  });
  it("sagt einem Besucher nichts über Kampagne und Tag und bietet keine Kopie an", async () => {
    vi.mocked(kern.ladeFest).mockResolvedValue(teil);
    spieler([]);
    render(Festseite, { bogen: "c1", fassung: "f1", datei: "x.json" });
    await screen.findByRole("heading", { name: "Malve" });
    expect(screen.queryByText(/Eingefroren am/)).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });
  it("zeigt vor der Kopie, was sich ändert", async () => {
    vi.mocked(kern.ladeFest).mockResolvedValue(teil);
    vi.mocked(kern.ladeFeste).mockResolvedValue([{ id: "f1", name: "auf Level 7", am: 1, level: 7 }]);
    vi.mocked(kern.ladeKopievorschau).mockResolvedValue({ werte: [["Parade", "9", "10"]], fehlt: ["Alter Kniff"] });
    leitung();
    render(Festseite, { bogen: "c1", fassung: "f1", datei: "" });
    await fireEvent.click(await screen.findByRole("button", { name: "Kopie erstellen" }));
    const fenster = screen.getByRole("dialog");
    await within(fenster).findByText(/Alter Kniff/);
    expect((within(fenster).getByLabelText("Name") as HTMLInputElement).value).toBe("Malve (Kopie)");
    expect(kern.kopiereFest).not.toHaveBeenCalled();
    await fireEvent.submit(within(fenster).getByLabelText("Name").closest("form")!);
    await waitFor(() => expect(kern.kopiereFest).toHaveBeenCalledWith("c1", "f1", "Malve (Kopie)"));
  });
});

describe("Lebenslauf", () => {
  const zeile = (mehr: Partial<kern.Lebenszeile>): kern.Lebenszeile => ({ art: "eigen", id: "x", am: 0, bis: 0, laeuft: false, level: 0, titel: "", text: "", wann: "", kampagne: "", fassung: "", datei: "", ...mehr });
  const blatt = () => {
    const b = { formatversion: 1, id: "c1", name: "Malve", lebenslauf: [{ id: "e1", titel: "Fand den Spaten" }] } as kern.Bogen;
    return { id: "c1", bogen: b, aendere: vi.fn((wie: (x: kern.Bogen) => kern.Bogen) => Promise.resolve(!!wie(b))) };
  };
  it("rät kein Datum und lässt nur eigene Einträge ändern", async () => {
    vi.mocked(kern.ladeLebenslauf).mockResolvedValue([zeile({ id: "fassung:f1", art: "fassung", titel: "auf Level 7", am: 5, fassung: "f1", datei: "d.json" }), zeile({ id: "aufstieg:3", art: "aufstieg", level: 3 }), zeile({ id: "eigen:e1", titel: "Fand den Spaten", wann: "Im Frühling" })]);
    const bl = blatt();
    render(Lebenslauf, { blatt: bl as never });
    expect((await screen.findByText("Level 3 erreicht")).closest("li")!.textContent).toContain("Datum unbekannt");
    expect(screen.getByText("Fand den Spaten").closest("li")!.textContent).not.toContain("unbekannt");
    expect(screen.getAllByRole("button", { name: /ändern$/ })).toHaveLength(1);
    await fireEvent.click(knopf(/Bogen von damals ansehen/));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("fest:c1:f1:d.json");
    await fireEvent.click(knopf("Fand den Spaten löschen"));
    expect((bl.aendere.mock.calls[0][0](bl.bogen) as kern.Bogen).lebenslauf).toEqual([]);
  });
  it("merkt sich den Tag eines Aufstiegs und behält ihn beim Nachbessern", () => {
    const b = { formatversion: 1, id: "c1", name: "Malve" } as kern.Bogen;
    const auf = steigeAuf(b, 2, leereWahl());
    expect(auf.aufstiege![0].am).toBeGreaterThan(0);
    const alt = { ...auf, aufstiege: [{ ...auf.aufstiege![0], am: 77 }] };
    expect(steigeAuf(alt, 2, leereWahl()).aufstiege![0].am).toBe(77);
    const ohne = { ...auf, aufstiege: [{ id: "stufe-2", level: 2 }] };
    expect(steigeAuf(ohne, 2, leereWahl()).aufstiege![0].am).toBeUndefined();
  });
});

describe("Leiste der Spielleitung", () => {
  it("klappt Kampagnen auf und zeigt dort jeden mit Platz, aber keine bloße Anfrage", async () => {
    bogenansicht.kampagnenauf = [];
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte("c1", "Hedda"), karte("c2", "Bruno", { kampagnen: ["waben01/p2"] })]);
    leitung();
    render(PenPaperLeiste);
    const klappe = await screen.findByRole("button", { name: "Der Wabenstreit: Charaktere und Blogs" });
    expect(screen.queryByRole("button", { name: "Hedda" })).toBeNull();
    screen.getByTitle("Ein Charakter");
    await fireEvent.click(klappe);
    await fireEvent.click(knopf("Hedda"));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("bogen:c1");
    expect(screen.queryByRole("button", { name: "Bruno" })).toBeNull();
    expect(bogenansicht.kampagnenauf).toEqual(["waben01"]);
  });
});

describe("Bogen als PDF", () => {
  const seiten = [{ id: "s1", art: "notiz", titel: "Plan", text: "Gießen" }, { id: "s2", art: "vorgeschichte", titel: "Früher", text: "Im Beet" }, { id: "s3", art: "schriftstueck", titel: "Brief", text: "Geheim", geheim: true }, { id: "s4", art: "notiz", titel: "Zu", text: "Zu", verdeckt: true }];
  it("nimmt Notizen und Vorgeschichte nur auf Wunsch mit und nie, was verborgen ist", () => {
    const b = { ...teil.bogen, seiten } as kern.Bogen;
    const t = (notizen: boolean, vorgeschichte: boolean) => texteFuer(b, { notizen, vorgeschichte }).map((x) => x.titel);
    expect([t(false, false), t(true, false), t(false, true), t(true, true)]).toEqual([[], ["Plan"], ["Früher"], ["Plan", "Früher"]]);
  });
  it("druckt alle Werte, Proben und das Inventar", () => {
    const finde = (id: string) => teil.regeln.find((r) => r.id === id);
    const { container } = render(Druckbogen, { stand: { bogen: teil.bogen, rechnung: teil.rechnung, kampf: teil.kampf, finde }, bild: null, zeile: "", texte: [] });
    const text = container.textContent!;
    for (const x of ["Malve", "Level 7", "Fleiß", "12", "Parade", "/ 41", "bei Schlaf +8", "Probe a", "Probe b", "Probe c", "Gießkanne", "2×"]) expect(text).toContain(x);
  });
});
