// Unterschriften, Startseite und Paket in der Oberfläche (0.6.14). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(() => Promise.resolve(null)),
  ladeBoegen: vi.fn(() => Promise.resolve([])),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  ladeKonten: vi.fn(() => Promise.resolve({ konten: [], gruppen: [] })),
  ladeKampagnen: vi.fn(),
  ladeKampagnendatei: vi.fn(() => Promise.resolve(null)),
  speichereKampagne: vi.fn((_, neu) => Promise.resolve(neu)),
  ladeUnterschriften: vi.fn(),
  gibStimmeAb: vi.fn(() => Promise.resolve()),
  bringeVorlageEin: vi.fn(() => Promise.resolve()),
  liesKampagnenpaket: vi.fn(),
  uebernimmKampagnenpaket: vi.fn(() => Promise.resolve("neu01")),
}));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: true, bereiche: [] as unknown[], melde: vi.fn(), verlauf: { merke: vi.fn() }, flaeche: { zeige: vi.fn(), aktiveSeite: "kampagnen" }, verlassePenPaper: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import Kampagnen from "../src/seiten/Kampagnen.svelte";
import Kampagnenseite from "../src/seiten/Kampagnenseite.svelte";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import { uebertrage } from "../src/lib/bogen";
import * as kern from "../src/lib/kern";
import { aendereBlatt, alleFertig, anfang, eigenerStand, galtAlt, neuesBlatt, setzeStimmen, setzeWortlaut, stimme, wartende } from "../src/lib/unterschriften";

const rat: kern.Kampagne = {
  formatversion: 1, id: "rat01", name: "Gartenrat", stand: "laeuft", mit_fraktionen: true, plaetze: [{ id: "p1", bogen: "c1", fraktion: "rosen", auftrag: "Hütet das Beet." }],
  fraktionen: [{ id: "rosen", name: "Rosen", sicht: "alle", stimmt: true }, { id: "kohl", name: "Republik Kohl", sicht: "alle", stimmt: true, vertretung: [{ id: "h", name: "Hanne", name_sicht: "alle" }] }, { id: "moos", name: "Moos" }],
  start: { an: true, heute: "t1", tage: [{ id: "t1", name: "Montag", titel: "Säen", punkte: [{ id: "x", text: "Wo der Zaun steht" }] }, { id: "t2", name: "Dienstag", titel: "Ernten" }], tore: [{ id: "a", art: "tage" }, { id: "b", art: "auftrag" }, { id: "c", art: "unterschriften" }] },
  blaetter: [{ id: "zaun", nummer: "1", name: "Zaun", text: "Der Zaun bleibt.", fassung: 1, tag: "t1", stimmen: [{ id: "kohl", vormerkung: "kaum" }] }],
};
const blatt = (mehr: Partial<kern.Blattsicht> = {}): kern.Blattsicht => ({ id: "zaun", nummer: "1", tag: "t1", name: "Zaun", text: "Der Zaun bleibt.", fassung: 1, zu: "", von: "", aufgedeckt: false, mein: { fraktion: "rosen", name: "Rosen", stand: "", text: "", alt: false }, ...mehr });
const sicht = (mehr: Partial<kern.Kampagnensicht> = {}): kern.Kampagnensicht => ({
  id: "rat01", name: "Gartenrat", kurz: "", stand: "laeuft", aussehen: {}, absage: "", absage_bogen: "", nur_voelker: false, voelker: [], freigaben: [], bloecke: [], start: rat.start,
  fraktionen: ["rosen", "kohl"].map((id) => ({ id, name: id === "rosen" ? "Rosen" : "Republik Kohl", farbe: "", wappen: "", artikel: "", text: "", stichpunkte: false, charaktere: [], ziele: [], sympathien: [] })),
  plaetze: [{ id: "p1", name: "", freigehalten: false, mein: true, fraktion: "rosen", auftrag: "Hütet das Beet.", person: { bogen: "c1", name: "Hedda", bild: "", volk: "", klasse: "", level: 3 } }],
  blaetter: [blatt()], ...mehr,
});
const leitung = (k: kern.Kampagne = rat) => vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [k], unlesbar: [], passt_nicht: {}, sichten: [] });
const spieler = (s: kern.Kampagnensicht) => ((z.darfRegeln = false), vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [], unlesbar: [], passt_nicht: {}, sichten: [s] }));
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
const zuletzt = () => vi.mocked(kern.speichereKampagne).mock.calls.at(-1)![1];

beforeEach(() => {
  vi.clearAllMocks();
  kampagnen.vergiss();
  z.darfRegeln = true;
  vi.mocked(kern.ladeUnterschriften).mockResolvedValue({ abgaben: [], antraege: [] });
});

describe("Rechnen mit Blättern", () => {
  it("behält beim neuen Wortlaut den alten und kennzeichnet, was ihm galt", () => {
    let k = setzeWortlaut(setzeStimmen(rat, "zaun", ["kohl"], { stand: "abgelehnt" }), "zaun", "Der Zaun fällt.");
    expect(k.blaetter![0], "noch kennt ihn niemand, auch wenn schon etwas eingetragen ist").toMatchObject({ text: "Der Zaun fällt.", fassung: 1 });
    expect(k.blaetter![0].fassungen).toBeUndefined();
    k = aendereBlatt(aendereBlatt(rat, "zaun", { stand: "ausgelegt" }), "zaun", { stand: "" });
    expect(setzeWortlaut(k, "zaun", "Neu.").blaetter![0].fassung, "eingesammelt, aber schon gelesen").toBe(2);
    k = setzeStimmen(aendereBlatt(rat, "zaun", { stand: "ausgelegt" }), "zaun", ["rosen", "kohl"], { stand: "unterschrieben" }, 5);
    expect(stimme(k.blaetter![0], "kohl")).toMatchObject({ vormerkung: "kaum", stand: "unterschrieben", fassung: 1, am: 5 });
    expect(alleFertig(k, k.blaetter![0]), "Moos stimmt nicht mit").toBe(true);
    k = setzeWortlaut(k, "zaun", "Der Zaun wird rot.", 9);
    expect(k.blaetter![0]).toMatchObject({ fassung: 2, fassungen: [{ nummer: 1, text: "Der Zaun bleibt.", am: 9 }] });
    expect(galtAlt(k.blaetter![0], stimme(k.blaetter![0], "rosen"))).toBe(true);
    expect(setzeWortlaut(k, "zaun", "Der Zaun wird rot."), "gleicher Text ist keine neue Fassung").toEqual(k);
  });
  it("eine geänderte Vormerkung ist keine Entscheidung", () => {
    const s = stimme(setzeStimmen(rat, "zaun", ["kohl"], { vormerkung: "sofort" }).blaetter![0], "kohl");
    expect(s).toEqual({ id: "kohl", vormerkung: "sofort" });
  });
  it("legt einen Nachtrag gleich hinter sein Blatt", () => {
    const [zwei] = neuesBlatt(rat, { name: "Teich" });
    const [k] = neuesBlatt(zwei, { name: "Nachtrag", zu: "zaun" });
    expect(k.blaetter!.map((b) => b.name)).toEqual(["Zaun", "Nachtrag", "Teich"]);
  });
  it("zeigt die eigene Abgabe, solange sie unterwegs ist, danach den Stand der Spielleitung", () => {
    const b = blatt({ mein: { fraktion: "rosen", name: "", stand: "abgelehnt", text: "", alt: false, gezaehlt: 5 } });
    expect(eigenerStand(b, [{ id: "zaun", fraktion: "rosen", stand: "unterschrieben", am: 6, fassung: 1 }])).toMatchObject({ stand: "unterschrieben", unterwegs: true });
    expect(eigenerStand(b, [{ id: "zaun", fraktion: "rosen", stand: "unterschrieben", am: 5, fassung: 1 }])).toMatchObject({ stand: "abgelehnt", unterwegs: false });
    expect(eigenerStand(b, [{ id: "zaun", fraktion: "kohl", stand: "unterschrieben", am: 9, fassung: 1 }]), "von einem früheren Platz").toMatchObject({ stand: "abgelehnt" });
    expect(wartende([blatt({ mein: { ...b.mein!, stand: "", fremd: true } })], []), "schon etwas eingetragen").toBe(0);
    expect(wartende([blatt(), blatt({ aufgedeckt: true }), blatt({ mein: null })], [])).toBe(1);
  });
  it("nimmt für den Buchstaben den eigentlichen Namen", () => {
    expect(["Republik Kohl", "Union der Rüben", "Moos", ""].map(anfang)).toEqual(["K", "R", "M", "?"]);
  });
});

describe("Rückgängig und Plätze", () => {
  it("dreht die Startseite Feld für Feld zurück und macht aus Fehlendem keinen leeren Text", () => {
    const von = { ...rat, antraege: true, level_bis: 5 };
    const nach = { ...rat, start: undefined };
    const da = { ...von, start: { ...von.start, tage: [...von.start!.tage!, { id: "t3", name: "Mittwoch" }] } };
    const k = uebertrage(da as never, von as never, nach as never) as unknown as kern.Kampagne;
    expect(k).toMatchObject({ antraege: false, level_bis: 0, start: { an: false } });
    expect(k.start!.tage!.map((t) => t.id), "kam inzwischen von einem anderen Gerät").toEqual(["t3"]);
  });
  it("nimmt die Völker des Platzes vor denen der Kampagne", async () => {
    leitung({ ...rat, nur_voelker: true, voelker: [{ id: "mensch" }], plaetze: [{ id: "p1", eigene_voelker: true, voelker: [{ id: "elf" }] }, { id: "p2", eigene_voelker: true }] });
    await kampagnen.lade();
    expect(kampagnen.regeln(["rat01/p1"])).toMatchObject({ nurVoelker: true, voelker: ["elf"] });
    expect(kampagnen.regeln(["rat01/p2"]), "leer gilt die Kampagne").toMatchObject({ voelker: ["mensch"] });
  });
});

describe("Beim Spieler", () => {
  it("führt von der Startseite in den Raum, gibt ab und zurück geht es über das Banner", async () => {
    spieler(sicht());
    render(Kampagnenseite, { id: "rat01" });
    await screen.findByText(/1 Blatt wartet auf euch/);
    screen.getByText(/Heute: Säen. Ein Punkt, zuerst „Wo der Zaun steht“/);
    await fireEvent.click(knopf(/^Unterschriften/));
    await fireEvent.click(knopf("Unterschreiben"));
    await waitFor(() => expect(kern.gibStimmeAb).toHaveBeenCalledWith("rat01", "zaun", "unterschrieben", ""));
    await fireEvent.click(knopf("Unter Bedingung"));
    await fireEvent.input(screen.getByLabelText(/wenn der Text so lautet/), { target: { value: "Mit Tor." } });
    await fireEvent.click(knopf("Bedingung abgeben"));
    await waitFor(() => expect(kern.gibStimmeAb).toHaveBeenLastCalledWith("rat01", "zaun", "bedingung", "Mit Tor."));
    await fireEvent.click(knopf(/Zur Startseite/));
    await fireEvent.click(knopf(/^Euer Auftrag/));
    screen.getByText("Hütet das Beet.");
  });
  it("sagt nach der Abgabe, dass sie unterwegs ist, und lässt sie ändern", async () => {
    vi.mocked(kern.ladeUnterschriften).mockResolvedValue({ abgaben: [{ id: "zaun", fraktion: "rosen", stand: "abgelehnt", am: 9, fassung: 1 }], antraege: [] });
    spieler(sicht());
    render(Kampagnenseite, { id: "rat01" });
    await screen.findByText(/Alles abgegeben/);
    await fireEvent.click(knopf(/^Unterschriften/));
    screen.getByText(/unterwegs zu deiner Spielleitung/);
    await fireEvent.click(knopf("Entscheidung ändern"));
    await fireEvent.click(knopf("Zurücknehmen"));
    await waitFor(() => expect(kern.gibStimmeAb).toHaveBeenCalledWith("rat01", "zaun", "", ""));
  });
  it("zeigt offen das Ergebnis und lässt streichen", async () => {
    const s = (fraktion: string, name: string, stand: string, text = "") => ({ fraktion, name, stand, text, alt: false });
    spieler(sicht({ blaetter: [blatt({ aufgedeckt: true, mein: { ...s("rosen", "Rosen", "unterschrieben"), gezaehlt: 3 }, stimmen: [s("rosen", "Rosen", "unterschrieben"), s("kohl", "Kohl", "bedingung", "Nur im Mai.")] })] }));
    render(Kampagnenseite, { id: "rat01" });
    await fireEvent.click(await screen.findByRole("button", { name: /^Unterschriften/ }));
    screen.getByText("Unter Bedingung (1)");
    screen.getByText(/Nur im Mai/);
    await fireEvent.click(knopf("Unsere Unterschrift streichen"));
    await waitFor(() => expect(kern.gibStimmeAb).toHaveBeenCalledWith("rat01", "zaun", "gestrichen", ""));
  });
});

describe("Bei der Spielleitung", () => {
  it("legt aus, trägt für alle ohne Spieler ein und deckt auf", async () => {
    leitung();
    render(Kampagnenseite, { id: "rat01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Unterschriften" }));
    await fireEvent.click(knopf("Auslegen"));
    await waitFor(() => expect(zuletzt().blaetter![0].stand).toBe("ausgelegt"));
    await fireEvent.change(screen.getByLabelText("Auswählen"), { target: { value: "freioffen" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Zeile bleibt leer" }));
    await waitFor(() => expect(zuletzt().blaetter![0].stimmen).toMatchObject([{ id: "kohl", vormerkung: "kaum", stand: "abgelehnt" }]));
    screen.getByText("1 von 2 haben entschieden.");
    await fireEvent.click(knopf("Ergebnis aufdecken"));
    await waitFor(() => expect(zuletzt().blaetter![0].stand).toBe("aufgedeckt"));
  });
  it("stellt den Tag von Hand und zeigt alle Blätter der Plätze", async () => {
    leitung();
    render(Kampagnenseite, { id: "rat01" });
    await fireEvent.change(await screen.findByLabelText("Heute ist"), { target: { value: "t2" } });
    await waitFor(() => expect(zuletzt().start!.heute).toBe("t2"));
    await fireEvent.click(knopf(/^Euer Auftrag/));
    screen.getByText("Hütet das Beet.");
  });
  it("zeigt ein Paket erst und warnt, wenn es die Kampagne schon gibt", async () => {
    leitung();
    vi.mocked(kern.liesKampagnenpaket).mockResolvedValue({ pfad: "C:/rat.kampagne", schau: { name: "Gartenrat", inhalt: [["Plätze", 1]], ohne_regel: 0, ohne_artikel: ["welt/a1"], ohne_datei: 0, schon_da: "Gartenrat" } });
    render(Kampagnen);
    await fireEvent.click(await screen.findByRole("button", { name: "Paket einlesen" }));
    await screen.findByText(/Hier gibt es schon „Gartenrat“/);
    expect(kern.uebernimmKampagnenpaket).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Trotzdem als zweite Kampagne einlesen"));
    await waitFor(() => expect(kern.uebernimmKampagnenpaket).toHaveBeenCalledWith("C:/rat.kampagne"));
  });
});
