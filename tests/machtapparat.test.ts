// Machtapparat, Figuren und Gegner in der Oberfläche (0.6.19). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(() => Promise.resolve(null)),
  ladeBoegen: vi.fn(() => Promise.resolve([])),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  ladeKonten: vi.fn(() => Promise.resolve({ konten: [], gruppen: [] })),
  ladeKampagnen: vi.fn(),
  ladeKampagnendatei: vi.fn((_, name: string) => Promise.resolve(`data:${name}`)),
  waehleKampagnendatei: vi.fn(() => Promise.resolve("bild-neu.png")),
  speichereKampagne: vi.fn((_, neu) => Promise.resolve(neu)),
  berechneLage: vi.fn(),
  verschiebeTage: vi.fn(),
}));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: true, schutz: { eingerichtet: true }, bereiche: [{ art: "welt", id: "welt1" }] as unknown[], melde: vi.fn(), verlauf: { merke: vi.fn() }, flaeche: { zeige: vi.fn(), aktiveSeite: "kampagnen" }, verlassePenPaper: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import Kampagnenansicht from "../src/ansichten/kampagne/Kampagnenansicht.svelte";
import Kampagnenseite from "../src/seiten/Kampagnenseite.svelte";
import * as kern from "../src/lib/kern";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import { aendereLeben, ersterOffener, gesicht, kopiere, neuerKampf, nutze, setzeAnzahl, wannwort } from "../src/lib/machtapparat";

const grund: kern.Kampagne = {
  formatversion: 1, id: "waben01", name: "Der Wabenstreit", stand: "laeuft", plaetze: [], mit_fraktionen: true, heute: "4. Mai 40",
  termine: [{ id: "t1", datum: "9. Mai 40", titel: "Markttag" }],
  fraktionen: [{ id: "f1", name: "Imker", vertretung: [{ id: "v1", name: "Hanne", bild: "bild-hanne.png" }], plaene: [{ id: "p1", titel: "Honig holen", stand: "laeuft", beginn: "3. Mai 40", schritte: [{ id: "s1", text: "Losgehen", dauer: 1 }] }] }, { id: "f2", name: "Bären" }],
  figuren: [{ id: "w1", name: "Wanderer" }],
  gegner: [{ id: "g1", name: "Wache", leben: 20, stuecke: [{ id: "e1" }, { id: "e2" }], aktionen: [{ id: "a1", slot: 1, name: "Hieb" }, { id: "a0", slot: 0, name: "Letzter Schrei" }] }],
};
const lage: kern.Kampagnenlage = {
  heute: "4. Mai 40", fehler: "", termine: [{ id: "t1", datum: "9. Mai 40", tage: 5, fehler: "" }],
  plaene: [{ id: "p1", ende: "4. Mai 40", zu_spaet: 0, schritte: [{ id: "s1", beginn: "3. Mai 40", ende: "4. Mai 40", zu_spaet: 0 }], fehler: [] }],
  faellig: [
    { gruppe: "heute", art: "schritt", fraktion: "f1", plan: "p1", eintrag: "s1", titel: "Losgehen", zusatz: "Honig holen", datum: "4. Mai 40", tage: 0 },
    { gruppe: "bald", art: "termin", fraktion: "", plan: "", eintrag: "t1", titel: "Markttag", zusatz: "", datum: "9. Mai 40", tage: 5 },
  ],
};
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
const zuletzt = () => vi.mocked(kern.speichereKampagne).mock.calls.at(-1)![1];
const reiter = async (name: string) => fireEvent.click(await screen.findByRole("tab", { name }));

beforeEach(() => {
  vi.clearAllMocks();
  kampagnen.vergiss();
  vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [grund], unlesbar: [], passt_nicht: {}, sichten: [], blogs: {} } as never);
  vi.mocked(kern.berechneLage).mockResolvedValue(lage);
  vi.mocked(kern.verschiebeTage).mockResolvedValue(["7. Mai 40"]);
});

describe("Tag der Handlung und Fälligliste", () => {
  it("stellt nur den Tag weiter und lässt sich zurücknehmen", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Machtapparat");
    await fireEvent.input(screen.getAllByLabelText("Tage")[0], { target: { value: "3" } });
    await fireEvent.click(knopf("Um so viele Tage stellen"));
    await waitFor(() => expect(zuletzt()).toMatchObject({ ...grund, heute: "7. Mai 40" }));
    expect(kern.verschiebeTage).toHaveBeenCalledWith("welt1", ["4. Mai 40"], 3);
    await z.verlauf.merke.mock.calls.at(-1)![0].zurueck();
    expect(zuletzt().heute).toBe("4. Mai 40");
  });
  it("hakt aus der Liste genau einen Schritt oder Termin ab", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Machtapparat");
    const liste = screen.getByRole("region", { name: "Fälligliste" });
    expect((await within(liste).findByText("in 5 Tagen", { exact: false })).textContent).toContain("9. Mai 40");
    expect(kern.speichereKampagne).not.toHaveBeenCalled();
    await fireEvent.click(within(liste).getByRole("checkbox", { name: "Erledigt: Losgehen" }));
    await waitFor(() => expect(zuletzt().fraktionen![0].plaene![0].schritte![0].fertig).toBe(true));
    expect(zuletzt().termine).toEqual(grund.termine);
    await fireEvent.click(within(liste).getByRole("checkbox", { name: "Erledigt: Markttag" }));
    await waitFor(() => expect(zuletzt().termine![0].fertig).toBe(true));
  });
  it("öffnet und verschiebt einen Plan, feste Angaben bleiben", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Machtapparat");
    await fireEvent.click(await screen.findByRole("button", { name: "Plan öffnen: Losgehen" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Plan verschieben" }));
    await waitFor(() => expect(zuletzt().fraktionen![0].plaene![0]).toEqual({ ...grund.fraktionen![0].plaene![0], beginn: "7. Mai 40" }));
    expect(kern.verschiebeTage).toHaveBeenCalledWith("welt1", ["3. Mai 40"], 1);
  });
  it("sagt, was der Kalender nicht versteht, und ändert nichts", async () => {
    vi.mocked(kern.verschiebeTage).mockRejectedValue("Das ist kein Tag.");
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Machtapparat");
    await fireEvent.click(knopf("1 Tag weiter"));
    await screen.findByText(/Das ist kein Tag/);
    expect(kern.speichereKampagne).not.toHaveBeenCalled();
  });
  it("nennt Abstände in Worten", () => {
    expect([-3, -1, 0, 1, 4].map(wannwort)).toEqual(["seit 3 Tagen", "seit gestern", "heute", "morgen", "in 4 Tagen"]);
  });
});

describe("Figuren", () => {
  it("deckt Bild und Name getrennt auf", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Fraktionen");
    screen.getByText("Nur du weißt davon");
    await fireEvent.change(screen.getByLabelText("Wer sieht: Bild von Hanne"), { target: { value: "alle" } });
    await waitFor(() => expect(zuletzt().fraktionen![0].vertretung![0]).toEqual({ id: "v1", name: "Hanne", bild: "bild-hanne.png", bild_sicht: "alle" }));
    await screen.findByText("Aufgedeckt: das Bild");
    await fireEvent.click(knopf("Ohne Fraktion (1)"));
    expect(within(screen.getByLabelText("Wer sieht: Name von Wanderer")).queryByText("Zugeordnete Spieler")).toBeNull();
    await fireEvent.click(knopf("Wanderer löschen"));
    await waitFor(() => expect(zuletzt().figuren).toEqual([]));
  });
  it("zeigt einem Spieler ein Gesicht ohne Namen", async () => {
    const sicht = { id: "waben01", name: "W", kurz: "", stand: "laeuft", aussehen: {}, absage: "", absage_bogen: "", nur_voelker: false, voelker: [], freigaben: [], plaetze: [], bloecke: [{ id: "b", art: "fraktionen", titel: "", text: "", bild: "", ziel: "" }], fraktionen: [{ id: "f1", name: "Imker", farbe: "", wappen: "", artikel: "", text: "", stichpunkte: false, charaktere: [], ziele: [], sympathien: [], vertretung: [{ id: "v1", bild: "bild-hanne.png" }, { id: "v2", name: "Ole", rolle: "Bote" }] }], figuren: [{ id: "w1", name: "Wanderer" }] } as unknown as kern.Kampagnensicht;
    render(Kampagnenansicht, { sicht });
    await screen.findByAltText("Eine unbekannte Person");
    for (const t of ["Unbekannt", "Ole", "Bote", "Wanderer"]) screen.getByText(t);
  });
  it("nimmt für die Startseite nur, was alle sehen", () => {
    expect(ersterOffener({ id: "f", vertretung: [{ id: "a", name: "Geheim", bild: "x" }, { id: "b", name: "Auch geheim", bild: "y", bild_sicht: "alle" }] })).toEqual({ name: "", bild: "y" });
  });
});

describe("Gegner", () => {
  it("zieht jedem Stück sein eigenes Leben ab und füllt im neuen Kampf auf", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Gegner");
    await fireEvent.input(screen.getByLabelText("Wie viel bei Wache 2"), { target: { value: "7" } });
    await fireEvent.click(knopf("Schaden an Wache 2"));
    await waitFor(() => expect(zuletzt().gegner![0].stuecke).toEqual([{ id: "e1" }, { id: "e2", leben: 13 }]));
    expect(screen.getByLabelText("Leben von Wache 1").textContent).toBe("20 von 20");
    const haken = screen.getByLabelText<HTMLInputElement>("Letzter Schrei von Wache 1 verbraucht");
    await fireEvent.click(haken);
    await waitFor(() => expect(screen.getByLabelText<HTMLInputElement>("Letzter Schrei von Wache 1 verbraucht").disabled).toBe(true));
    expect(screen.getByLabelText<HTMLInputElement>("Letzter Schrei von Wache 2 verbraucht").disabled).toBe(false);
    await fireEvent.click(knopf("Neuer Kampf"));
    await waitFor(() => expect(zuletzt().gegner![0].stuecke).toEqual([{ id: "e1" }, { id: "e2" }]));
  });
  it("nimmt je Slot beliebig viele Aktionen", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await reiter("Gegner");
    await fireEvent.click(knopf("Aktion anlegen: Slot 1"));
    await waitFor(() => expect(zuletzt().gegner![0].aktionen!.filter((a) => a.slot === 1)).toHaveLength(2));
    await fireEvent.click(knopf("Aktion anlegen: Slot 1"));
    await waitFor(() => expect(within(screen.getByRole("list", { name: "Slot 1" })).getAllByLabelText("Aktion")).toHaveLength(3));
  });
  it("rechnet Leben nie unter null oder über voll, und eine Kopie beginnt frisch", () => {
    const g = grund.gegner![0];
    expect(aendereLeben(g, "e1", -99).stuecke![0].leben).toBe(0);
    expect(aendereLeben(aendereLeben(g, "e1", -5), "e1", 99).stuecke![0]).toEqual({ id: "e1" });
    expect(neuerKampf(nutze(g, "e1", "a0", true))).toEqual(g);
    const verletzt = aendereLeben(g, "e1", -5);
    expect(setzeAnzahl(setzeAnzahl(verletzt, 3), 1).stuecke).toEqual([{ id: "e1", leben: 15 }]);
    const k = kopiere(verletzt, "Wache");
    expect([k.name, k.id === g.id, k.stuecke![0].leben]).toEqual(["Wache (Kopie)", false, undefined]);
  });
  it("nimmt Name und Bild von der verbundenen Figur, bis er eigene hat", () => {
    expect(gesicht(grund, { id: "g", vertreter: "v1" })).toEqual({ name: "Hanne", bild: "bild-hanne.png" });
    expect(gesicht(grund, { id: "g", vertreter: "v1", name: "Hanne, wütend" }).name).toBe("Hanne, wütend");
  });
});
