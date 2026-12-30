// Notiz in eigenem Tab, Zauberknopf und eingeschränkte Wahlen (0.6.19). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

const { horcher } = vi.hoisted(() => ({ horcher: [] as (() => void)[] }));
vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn((was: string, f: () => void) => {
    if (was === "boegen") horcher.push(f);
    return Promise.resolve(() => {});
  }),
  ladeRegelwerk: vi.fn(),
  ladeBoegen: vi.fn(() => Promise.resolve([])),
  liesBogen: vi.fn(),
  speichereBogen: vi.fn(),
  teileZauber: vi.fn(),
  ladeVorschau: vi.fn(async (_: string, t: string[]) => t.map((x) => `<p>${x}</p>`)),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  ladeKonten: vi.fn(() => Promise.resolve({ konten: [], gruppen: [] })),
}));
const { z } = vi.hoisted(() => ({ z: { bereiche: [{ id: "w1", art: "welt", name: "Garten" }], darfPenPaper: true, darfRegeln: true, flaeche: { zeige: vi.fn(), imEigenenTab: vi.fn(), aktiveSeite: "" }, melde: vi.fn(), verlauf: { merke: vi.fn() } } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import Mappenblock from "../src/ansichten/bogen/Mappenblock.svelte";
import Zauberliste from "../src/ansichten/bogen/Zauberliste.svelte";
import { Arbeitsflaeche } from "../src/lib/arbeitsflaeche.svelte";
import { erlaubtAus, jeLevelSeitWahl, vertraegtSich } from "../src/lib/bogen";
import { Bogenblatt } from "../src/lib/bogenblatt.svelte";
import { notiznamen } from "../src/lib/bogennamen.svelte";
import { bogenordner } from "../src/lib/bogenordner.svelte";
import * as kern from "../src/lib/kern";
import type { Bogen, Regeleintrag } from "../src/lib/kern";
import { regelbuch } from "../src/lib/regelbuch.svelte";
import { kennzeichnung } from "../src/lib/regelwerk";
import { istPenPaper, leseNotizseite, notizseite, seitentitel } from "../src/lib/seiten";
import { vergissWikistand } from "../src/lib/wiki.svelte";
import Notizseite from "../src/seiten/Notizseite.svelte";

const ID = "01HZZZZZZZZZZZZZZZZZZZZZZZ";
const auf = (b: Bogen) => ({ bogen: b, rechnung: { level: 0, werte: [], proben: [], budgets: [], merkmale: [], wahlen: [], startwuerfe: [], preise: {} }, kampf: { aktionen: [] } }) as unknown as kern.OffenerBogen;
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
let platte: Bogen;
let regeln: Regeleintrag[];
beforeEach(() => {
  vi.clearAllMocks();
  horcher.splice(0);
  z.darfRegeln = true;
  localStorage.clear();
  bogenordner.vergiss();
  regelbuch.vergiss();
  regeln = [{ id: "glut", liste: "element", name: "Glut" }, { id: "saft", liste: "vorrat", name: "Saft" }, { id: "z-alt", liste: "zauber", name: "Gießguss", element: "glut", kosten: [{ vorrat: "saft", menge: 3 }] }];
  vi.mocked(kern.ladeRegelwerk).mockImplementation(async () => ({ listen: [], eintraege: regeln, verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } }));
  vi.mocked(kern.liesBogen).mockImplementation(async () => auf(platte));
  vi.mocked(kern.speichereBogen).mockImplementation(async (_, neu) => auf((platte = neu)));
});
const rosa = (mehr: Partial<Bogen>): Bogen => ({ formatversion: 1, id: ID, name: "Rosa", art: "charakter", besitzer: "k1", ...mehr });
const notiz = (mehr: Partial<kern.Bogenseite> = {}): kern.Bogenseite => ({ id: "n1", art: "notiz", titel: "Beetplan", text: "Erst jäten", ...mehr });

describe("Eine Notiz in eigenem Tab", () => {
  const seite = notizseite(ID, "n1");
  it("öffnet sich vom Bogen aus und heißt wie die Notiz", async () => {
    platte = rosa({ seiten: [notiz(), { id: "a1", art: "artikel", titel: "Das Beet", ziel: "w1/a1" }] });
    const blatt = new Bogenblatt(ID);
    await blatt.lade();
    render(Mappenblock, { blatt });
    await fireEvent.click(knopf(/^Beetplan( Neu)?$/));
    await fireEvent.click(knopf("In eigenem Tab öffnen"));
    expect(z.flaeche.imEigenenTab).toHaveBeenCalledWith(seite);
    expect([leseNotizseite(seite), istPenPaper(seite), leseNotizseite(`bogen:${ID}`)]).toEqual([{ bogen: ID, notiz: "n1" }, true, null]);
    render(Notizseite, { bogen: ID, notiz: "n1" });
    await waitFor(() => expect(seitentitel(seite, [])).toBe("Beetplan"));
    vergissWikistand();
    expect(seitentitel(seite, []), "nach dem Abmelden bleibt kein Titel stehen").toBe("Notiz");
  });

  it("kommt nach vorn, statt ein zweites Mal aufzugehen", () => {
    const f = new Arbeitsflaeche(`bogen:${ID}`);
    f.imEigenenTab(seite);
    f.waehle(0, f.bereiche[0].tabs[0].nr);
    f.imEigenenTab(seite);
    expect(f.bereiche[0].tabs.map((t) => t.seite)).toEqual([`bogen:${ID}`, seite]);
    expect(f.aktiveSeite).toBe(seite);
  });

  it("schreibt in denselben Bogen und übernimmt, was dort geändert wird", async () => {
    platte = rosa({ seiten: [notiz(), notiz({ id: "n2", titel: "Anderes" })] });
    render(Notizseite, { bogen: ID, notiz: "n1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Text ändern" }));
    await fireEvent.input(screen.getByLabelText("Text: Beetplan"), { target: { value: "Erst gießen" } });
    await fireEvent.click(knopf("Fertig"));
    await waitFor(() => expect(platte.seiten!.map((s) => s.text)).toEqual(["Erst gießen", "Erst jäten"]));
    platte = rosa({ seiten: [notiz({ titel: "Hochbeet", text: "Vom Bogen" })] });
    horcher.forEach((f) => f());
    await screen.findByText("Vom Bogen");
    await waitFor(() => expect(seitentitel(seite, [])).toBe("Hochbeet"));
  });

  it("überschreibt nicht, was gerade getippt wird", async () => {
    platte = rosa({ seiten: [notiz()] });
    render(Notizseite, { bogen: ID, notiz: "n1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Text ändern" }));
    const feld = screen.getByLabelText("Text: Beetplan") as HTMLTextAreaElement;
    await fireEvent.input(feld, { target: { value: "Mitten im Satz" } });
    platte = rosa({ seiten: [notiz({ text: "Am Bogen geändert" })] });
    horcher.forEach((f) => f());
    await waitFor(() => expect(kern.liesBogen).toHaveBeenCalledTimes(2));
    await new Promise((f) => setTimeout(f, 50));
    expect(feld.value).toBe("Mitten im Satz");
  });

  it("verliert nichts, wenn Bogen und Tab im selben Augenblick speichern", async () => {
    platte = rosa({ seiten: [notiz()] });
    const [bogen, tab] = [new Bogenblatt(ID), new Bogenblatt(ID)];
    const zu = [bogen.oeffne(), tab.oeffne()];
    await waitFor(() => expect(bogen.bogen && tab.bogen).toBeTruthy());
    const setze = (mehr: Partial<kern.Bogenseite>) => (b: Bogen) => ({ ...b, seiten: b.seiten!.map((s) => ({ ...s, ...mehr })) });
    await Promise.all([bogen.aendere(setze({ titel: "Hochbeet" })), tab.aendere(setze({ text: "neu" }))]);
    expect(platte.seiten).toMatchObject([{ titel: "Hochbeet", text: "neu" }]);
    expect(bogen.bogen).toEqual(tab.bogen);
    zu.forEach((f) => f());
  });

  it("zeigt einem Spieler nur, was am Bogen steht, und Fremdes nur zum Lesen", async () => {
    z.darfRegeln = false;
    platte = rosa({ seiten: [notiz({ art: "schriftstueck", von: "spielleitung", text: "Komm zum Tor" })] });
    render(Notizseite, { bogen: ID, notiz: "n1" });
    await screen.findByText("Komm zum Tor");
    for (const n of ["Text ändern", "Löschen", "An weitere Charaktere geben"]) expect(screen.queryByRole("button", { name: n })).toBeNull();
    // Die Spielleitung nimmt es zurück: Beim Spieler fehlt es dann im Bogen.
    platte = rosa({ seiten: [] });
    horcher.forEach((f) => f());
    await screen.findByText("Diese Notiz gibt es nicht mehr.");
    expect(screen.queryByText("Komm zum Tor")).toBeNull();
    expect(notiznamen[seite]).toBeUndefined();
  });
});

describe("In die Zauberliste aufnehmen", () => {
  const zauber = (mehr: Partial<kern.Bogenfaehigkeit> = {}): kern.Bogenfaehigkeit => ({ id: "f1", art: "zauber", name: "Sprühregen", text: "Nass.", aktionsarten: ["haupt"], begrenzungen: [{ je: "kampf", anzahl: 1 }], kosten: [{ vorrat: "saft", menge: 2 }], element: "glut", ...mehr });
  async function zeige(...faehigkeiten: kern.Bogenfaehigkeit[]) {
    platte = rosa({ faehigkeiten });
    const blatt = new Bogenblatt(ID);
    await blatt.lade();
    await regelbuch.lade();
    render(Zauberliste, { blatt });
  }
  const NAME = /in die Zauberliste aufnehmen$/;

  it("legt ihn nicht öffentlich an und lässt den Bogen darauf verweisen", async () => {
    await zeige(zauber(), { id: "f2", art: "zauber", vorlage: "z-alt" });
    expect(screen.getAllByRole("button", { name: NAME }), "nur am eigenen").toHaveLength(1);
    await fireEvent.click(knopf(NAME));
    await waitFor(() => expect(platte.faehigkeiten![0].vorlage).toBeTruthy());
    const neu = vi.mocked(kern.teileZauber).mock.calls[0][0];
    expect(neu).toMatchObject({ liste: "zauber", name: "Sprühregen", text: "Nass.", element: "glut", oeffentlich: false });
    expect(platte.faehigkeiten![0]).toEqual({ id: "f1", art: "zauber", vorlage: neu.id });
  });

  it("ist für Spieler nicht da", async () => {
    z.darfRegeln = false;
    await zeige(zauber());
    expect(screen.queryByRole("button", { name: NAME })).toBeNull();
  });

  it("fragt bei gleichem Namen und überschreibt nichts", async () => {
    await zeige(zauber({ name: "gießguss" }));
    await fireEvent.click(knopf(NAME));
    const auf = () => screen.getByRole("button", { name: "In die Zauberliste aufnehmen" }) as HTMLButtonElement;
    await screen.findByText(/gibt es schon „Gießguss“ \(Glut, 3 Saft\)/);
    expect(auf().disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Name (nötig)"), { target: { value: "Anderer Guss" } });
    await waitFor(() => expect(auf().disabled).toBe(false));
    await fireEvent.input(screen.getByLabelText("Name (nötig)"), { target: { value: "Gießguss" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Den aus der Liste nehmen" }));
    await waitFor(() => expect(platte.faehigkeiten).toEqual([{ id: "f1", art: "zauber", vorlage: "z-alt" }]));
    expect(kern.teileZauber).not.toHaveBeenCalled();
  });

  it("verlangt ein Element", async () => {
    await zeige(zauber({ element: "" }));
    await fireEvent.click(knopf(NAME));
    expect((await screen.findByRole("button", { name: "In die Zauberliste aufnehmen" }) as HTMLButtonElement).disabled).toBe(true);
    expect(kern.teileZauber).not.toHaveBeenCalled();
  });
});

describe("Was sich wählen lässt", () => {
  const e = (id: string, mehr: Partial<Regeleintrag> = {}): Regeleintrag => ({ id, liste: "skill", name: id, ...mehr });
  it("hält sich an Einträge und Gruppen", () => {
    const beet = e("a", { gruppe: "Beet-Skill" });
    expect([erlaubtAus(["beet-skill"], beet), erlaubtAus(["a"], beet), erlaubtAus(["b"], beet), erlaubtAus([], beet), erlaubtAus(undefined, beet)]).toEqual([true, true, false, true, true]);
  });
  it("lässt weg, was sich ausschließt, in beide Richtungen", () => {
    const alle = [e("steinvolk", { liste: "volk", schliesst_aus: ["liste:waffe", "u1"] }), e("u1", { liste: "unterklasse" }), e("u2", { liste: "unterklasse", schliesst_aus: ["kies"] }), e("u3", { liste: "unterklasse" }), e("kies", { liste: "eigenschaft" })];
    const finde = (id: string) => alle.find((x) => x.id === id);
    const b = rosa({ wahl: [{ id: "1", art: "volk", vorlage: "steinvolk" }, { id: "2", art: "eigenschaft", vorlage: "kies" }] });
    expect(["u1", "u2", "u3"].map((u) => vertraegtSich(b, finde(u)!, finde))).toEqual([false, false, true]);
  });
  it("kennzeichnet Skills und behauptet nie zu viel", () => {
    const w = [{ ziel: "saft", art: "plus", wert: 2, je: "level_seit" }] as Regeleintrag["wirkungen"];
    const k = (mehr: Partial<Regeleintrag>) => kennzeichnung(e("s", mehr));
    expect([k({ wirkungen: w }), k({ felder: { Kennzeichnung: "gilt am Tisch" } }), k({ felder: { Kennzeichnung: "Selbst eintragen" }, wirkungen: w }), k({ felder: { Kennzeichnung: "rechnet die App" } }), k({ offen: ["fehlt"] }), k({}), k({ liste: "volk", wirkungen: w })]).toEqual(["rechnet die App", "gilt am Tisch", "selbst eintragen", null, "selbst eintragen", null, null]);
    const finde = (id: string) => (id === "s" ? e("s", { wirkungen: w }) : undefined);
    const b = rosa({ wahl: [{ id: "1", art: "skill", vorlage: "s" }] });
    expect([jeLevelSeitWahl(b, "saft", finde), jeLevelSeitWahl(b, "blatt", finde)]).toEqual([["s"], []]);
  });
});
