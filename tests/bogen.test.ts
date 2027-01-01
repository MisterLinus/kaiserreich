// Der Charakterbogen (0.6.2). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(),
  ladeBoegen: vi.fn(),
  liesBogen: vi.fn(),
  legeBogenAn: vi.fn(),
  liesAltenBogen: vi.fn(),
  legeAltenBogenAn: vi.fn(),
  rechneBeiLevel: vi.fn(),
  speichereBogen: vi.fn(),
  kopiereBogen: vi.fn(),
  wirfBogenWeg: vi.fn(),
  waehleBogenbild: vi.fn(),
  ladeBogenbild: vi.fn(() => Promise.resolve(null)),
  pruefeBogen: vi.fn(),
  ladeBogenverlauf: vi.fn(() => Promise.resolve([])),
  rechneAufstieg: vi.fn(),
  teileZauber: vi.fn(),
  ladeVorschau: vi.fn(async (_: string, t: string[]) => t.map((x) => `<p>${x}</p>`)),
  ladeArtikelansicht: vi.fn(),
  sucheImWiki: vi.fn(),
  haengeBogenUm: vi.fn(),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  gleicheBoegenAb: vi.fn(),
  ladeKonten: vi.fn(() => Promise.resolve({ konten: [], gruppen: [] })),
}));
const { z } = vi.hoisted(() => ({ z: { bereiche: [{ id: "w1", art: "welt", name: "Garten" }], darfPenPaper: true, darfRegeln: true, bogensterne: [] as string[], setzeBogenstern: vi.fn(), flaeche: { zeige: vi.fn(), aktiveSeite: "charaktere" }, melde: vi.fn(), verlauf: { merke: vi.fn() } } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import * as B from "../src/lib/bogen";
import * as kern from "../src/lib/kern";
import type { Bogen, Rechnung } from "../src/lib/kern";
import { beutelVon } from "../src/lib/geld";
import { liesBogenansicht, setzeBogenansicht } from "../src/lib/bogenansicht.svelte";
import { bogenliste } from "../src/lib/bogenliste.svelte";
import PenPaperLeiste from "../src/rahmen/PenPaperLeiste.svelte";
import Spielerregeln from "../src/seiten/Spielerregeln.svelte";
import { bogenordner } from "../src/lib/bogenordner.svelte";
import { seitenblick } from "../src/lib/seitenblick.svelte";
import { zuCharakter } from "../src/lib/zucharakter.svelte";
import ZuCharakterFenster from "../src/ansichten/ZuCharakterFenster.svelte";
import { regelnVeraltet, REGELSTAND } from "../src/lib/regelwerk";
import { regelbuch } from "../src/lib/regelbuch.svelte";
import { leseBogenseite, seitentitel } from "../src/lib/seiten";
import Bogenassistent from "../src/seiten/Bogenassistent.svelte";
import Bogenseite from "../src/seiten/Bogenseite.svelte";
import Charaktere from "../src/seiten/Charaktere.svelte";
import Seite from "../src/seiten/Seite.svelte";

const eintraege: kern.Regeleintrag[] = [
  { id: "wuchs", liste: "grundwert", name: "Wuchs", andere_namen: ["WU"] },
  { id: "geduld", liste: "grundwert", name: "Geduld" },
  { id: "giessen", liste: "wert", name: "Gießen", gruppe: "kampfwert", formel: [{ von: "wuchs", faktor: 1 }] },
  { id: "draussen", liste: "probengruppe", name: "Draußen" },
  { id: "harken", liste: "probe", name: "Harken", gruppe: "draussen", bezug: ["wuchs", "wuchs", "geduld"] },
  { id: "rueben", liste: "volk", name: "Rüben", wirkungen: [{ ziel: "wuchs", art: "setzt", wert: 10 }] },
  { id: "bohnen", liste: "volk", name: "Bohnen", text: "Ranken gern" },
  { id: "gaertner", liste: "klasse", name: "Gärtner" },
  { id: "rosen", liste: "unterklasse", name: "Rosenfreund", bezug: ["gaertner"] },
  { id: "tapfer", liste: "eigenschaft", name: "Kräftig", wirkungen: [{ ziel: "wuchs", art: "plus", wert: 1 }] },
  { id: "hastig", liste: "eigenschaft", name: "Hastig", wirkungen: [{ ziel: "geduld", art: "plus", wert: -1 }] },
  { id: "jaeten", liste: "kampfkunst", name: "Jäten", text: "Alles muss raus.", aktionsarten: ["haupt"] },
  { id: "knopf", liste: "muenze", name: "Knopf", gruppe: "Beete", formel: [{ faktor: 1 }] },
  { id: "schnalle", liste: "muenze", name: "Schnalle", gruppe: "Beete", formel: [{ faktor: 10 }] },
  { id: "spaten", liste: "waffe", name: "Spaten", braucht: ["wuchs>=12", "merkmal:Handschuhe"], schliesst_aus: ["liste:schild"] },
];
const rechnung = (mehr: Partial<Rechnung> = {}): Rechnung => ({
  level: 0,
  werte: [
    { id: "wuchs", name: "Wuchs", gruppe: "", zahl: 12, genau: "11,5", teile: [{ text: "", quelle: "Rüben", zahl: "10" }], gedeckelt: null, uebernommen: false, vorteil: 0 },
    { id: "giessen", name: "Gießen", gruppe: "kampfwert", zahl: 9, genau: "9", teile: [], gedeckelt: 9, uebernommen: false, vorteil: 1 },
    { id: "leben", name: "Leben", gruppe: "vorrat", zahl: 21, genau: "21", teile: [], gedeckelt: null, uebernommen: false, vorteil: 0 },
  ],
  proben: [{ id: "harken", name: "Harken", gruppe: "draussen", werte: [["Wuchs", 12], ["Wuchs", 12], ["Geduld", 8]], punkte: 3, vorteil: 0, teile: [], chance: 455 }],
  budgets: [{ id: "kaufpunkte", name: "Punkte", hat: 5, ausgegeben: 3 }, { id: "draussen", name: "Draußen", hat: 4, ausgegeben: 5 }],
  merkmale: [{ name: "Nachtsicht", quellen: ["Rüben"] }],
  wahlen: [{ id: "vorteil", name: "vorteil", hat: 1, ausgegeben: 0 }],
  startwuerfe: [{ wofuer: "start:leben", name: "Leben", seiten: 6, ergebnis: null }],
  preise: { wuchs: { gekauft: 2, wert: 2, verfaellt: 0, naechster: 3 }, geduld: { gekauft: 0, wert: 0, verfaellt: 0, naechster: null }, harken: { gekauft: 3, wert: 3, verfaellt: 0, naechster: 1 } },
  ...mehr,
});
const kampf = (mehr: Partial<kern.Kampf> = {}): kern.Kampf => ({
  aktionen: [
    { id: "z1", art: "zauber", name: "Gießkanne", text: "Macht nass.", quelle: "", aktionsarten: ["neben"], grenzen: [{ id: "z1@kampf", je: "kampf", anzahl: 1, benutzt: 0 }], kosten: [{ vorrat: "mana", name: "Wasser", menge: 3, sonst: 4 }], element: "", felder: { Reichweite: "ein Beet" }, angriff: null },
    { id: "w1", art: "waffe", name: "Spaten", text: "", quelle: "", aktionsarten: ["haupt"], grenzen: [], kosten: [], element: "", felder: { Schaden: "1W4" }, angriff: 11 },
    { id: "s1", art: "faehigkeit", name: "Träumen", text: "", quelle: "", aktionsarten: [], grenzen: [], kosten: [], element: "", felder: {}, angriff: null },
  ],
  staende: [{ id: "leben", name: "Leben", hoechstens: 21, aktuell: 20, schlaf: 2 }, { id: "mana", name: "Wasser", hoechstens: 9, aktuell: 5, schlaf: 1 }],
  schild: 0,
  zaehler: 0,
  zaehlername: "",
  abwehr: [],
  angriffe: { spaten: [11, 7] },
  schilde: {},
  ...mehr,
});
const auf = (b: Bogen, r: Rechnung = rechnung()): kern.OffenerBogen => ({ bogen: b, rechnung: r, kampf: kampf() });
const ID = "01HZZZZZZZZZZZZZZZZZZZZZZZ";
const rosa = (mehr: Partial<Bogen> = {}): Bogen => ({ formatversion: 1, id: ID, name: "Rosa", art: "charakter", wahl: [{ id: "volk-rueben", art: "volk", vorlage: "rueben" }], grundwerte: [{ id: "wuchs", punkte: 2 }], ...mehr });
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
let platte: Bogen;

beforeEach(() => {
  vi.clearAllMocks();
  regelbuch.vergiss();
  bogenliste.vergiss();
  z.darfRegeln = z.darfPenPaper = true;
  setzeBogenansicht({ ansicht: "reiter", groesse: "mittel", zu: false, versteckt: [] });
  platte = rosa();
  vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege, verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
  vi.mocked(kern.liesBogen).mockImplementation(async () => auf(platte));
  vi.mocked(kern.speichereBogen).mockImplementation(async (_, neu) => auf((platte = neu)));
  vi.mocked(kern.ladeBogenbild).mockResolvedValue(null);
});

describe("Änderungen am Bogen", () => {
  it("lassen den alten Bogen, wie er war, und räumen Leeres weg", () => {
    const b = rosa();
    expect(B.setzePunkte(b, "grundwerte", "wuchs", 0).grundwerte).toEqual([]);
    expect(B.gewaehlt(B.setzeWahl(b, "volk", "bohnen"), "volk")).toEqual(["bohnen"]);
    expect(B.gewaehlt(B.schalteWahl(B.schalteWahl(b, "skill", "x"), "skill", "x"), "skill")).toEqual([]);
    const f = B.waehleFrei(B.waehleFrei(b, "vorteil:harken"), "vorteil:harken");
    expect(f.aufstiege).toEqual([{ id: "stufe-0", level: 0, gewaehlt: ["vorteil:harken", "vorteil:harken"] }]);
    expect(B.freieWahlen(B.nimmFrei(f, "vorteil:harken", 0), "vorteil:")).toHaveLength(1);
    expect(B.setzeWurf(f, "start:leben", 4).aufstiege![0].wuerfe).toEqual([{ wofuer: "start:leben", ergebnis: 4 }]);
    expect(b).toEqual(rosa());
  });

  it("nehmen beim Rückgängigmachen nur das Eigene zurück", () => {
    const vorher = rosa();
    const nachher = B.setzePunkte(vorher, "grundwerte", "wuchs", 5);
    const spaeter = B.setzePunkte({ ...nachher, name: "Rosalie" }, "grundwerte", "geduld", 1);
    const zurueck = B.uebertrage(spaeter, nachher, vorher);
    expect(zurueck.name).toBe("Rosalie");
    expect(zurueck.grundwerte).toEqual([{ id: "wuchs", punkte: 2 }, { id: "geduld", punkte: 1 }]);
  });

  it("würfelt nur, was der Würfel hergibt", () => {
    const wuerfe = Array.from({ length: 300 }, () => B.wuerfle(6));
    expect(new Set(wuerfe)).toEqual(new Set([1, 2, 3, 4, 5, 6]));
  });

  it("schreibt den Verlauf in Worten", () => {
    const finde = (id: string) => eintraege.find((e) => e.id === id);
    const s = (a: Partial<kern.Bogenaenderung>) => B.verlaufszeile({ am: 1, wer: "spielleitung", ort: "", ...a }, finde);
    expect(s({}).was).toBe("Charakter angelegt");
    expect(s({ ort: "grundwerte/wuchs", neu: { id: "wuchs", punkte: 3 } })).toEqual({ was: "Wuchs (Punkte)", alt: "0", neu: "3" });
    expect(s({ ort: "wahl/x", alt: { art: "volk", vorlage: "rueben" }, neu: { art: "volk", vorlage: "bohnen" } })).toEqual({ was: "Volk", alt: "Rüben", neu: "Bohnen" });
    expect(s({ ort: "abweichungen/x", neu: { ziel: "wuchs", art: "plus", wert: 2, grund: "Dünger" } }).neu).toBe("Wuchs +2, Dünger");
  });

  it("zählt Eigenschaften nach Gruppen und lässt Unwählbares weg", () => {
    const e = (id: string, liste: string, mehr: Partial<kern.Regeleintrag> = {}): kern.Regeleintrag => ({ id, liste, name: id, ...mehr });
    const regeln = [e("a", "eigenschaft", { gruppe: "Sonnig" }), e("b", "eigenschaft", { gruppe: "Schattig" }), e("c", "eigenschaft", { gruppe: "Sonnig" }), e("hoechstens_eigenschaft_sonnig", "zahl", { formel: [{ faktor: "1" }] }), e("unterschied_eigenschaft_sonnig_schattig", "zahl", { formel: [{ faktor: "0" }] })];
    const w = (...ids: string[]) => rosa({ wahl: ids.map((v) => ({ id: v, art: "eigenschaft", vorlage: v })) });
    expect(B.gruppensatz(w("a", "b"), regeln, "eigenschaft")).toEqual({ satz: "Sonnig 1 von 1; sonnig und schattig immer gleich viele", falsch: false });
    expect(B.gruppensatz(w("a"), regeln, "eigenschaft").falsch).toBe(true);
    expect(B.gruppensatz(w("a", "b", "c"), regeln, "eigenschaft").falsch).toBe(true);
    const fremd = [e("k", "kampfkunst", { felder: { Volk: "Kürbisse" } }), e("l", "kampfkunst"), e("m", "kampfkunst", { nicht_waehlbar: true })];
    expect(B.waehlbareKampfkuenste(fremd, rosa()).map((x) => x.id)).toEqual(["l"]);
    expect(regelnVeraltet([])).toBe(false);
    expect(regelnVeraltet(fremd)).toBe(true);
    expect(regelnVeraltet([e("regelstand", "zahl", { formel: [{ faktor: String(REGELSTAND) }] })])).toBe(false);
  });

  it("kennt seine Seiten", () => {
    expect(leseBogenseite(`bogen:${ID}`)).toEqual({ art: "bogen", id: ID, schritt: "" });
    expect(leseBogenseite(`bogenassistent:${ID}:proben`)).toEqual({ art: "assistent", id: ID, schritt: "proben" });
    expect(leseBogenseite("regelwerk")).toBeNull();
    expect(seitentitel("charaktere", [])).toBe("Charaktere");
  });
});

describe("Übersicht", () => {
  it("zeigt zu einer Zahl die Herkunft und nimmt freie Einträge nur mit Grund", async () => {
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: /^Wuchs: 12/ }));
    const fenster = screen.getByRole("dialog", { name: "Wuchs" });
    expect(fenster.textContent).toContain("Rüben");
    expect(fenster.textContent).toContain("11,5");
    expect(fenster.textContent).toContain("Zählt für Gießen und wird bei einer Probe gewürfelt.");
    await fireEvent.click(knopf("Freien Eintrag hinzufügen"));
    await fireEvent.input(screen.getByLabelText("Zahl (weg: mit Minus)"), { target: { value: "-2" } });
    expect((knopf("Eintragen") as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Grund (nötig)"), { target: { value: "Frost" } });
    await fireEvent.click(knopf("Eintragen"));
    await screen.findByText("Frost");
    expect(platte.abweichungen).toMatchObject([{ ziel: "wuchs", art: "plus", wert: -2, grund: "Frost" }]);
    await fireEvent.click(knopf("Freien Eintrag „Frost“ zurücknehmen"));
    await waitFor(() => expect(platte.abweichungen).toEqual([]));
    expect(z.verlauf.merke).toHaveBeenCalledTimes(2);
  });

  it("lässt das Element beim Wirken wählen und merkt es sich", async () => {
    platte = rosa({ faehigkeiten: [{ id: "guss", art: "zauber", name: "Guss" }] });
    const guss = (element: string) => kampf({ aktionen: [{ id: "guss", art: "zauber", name: "Guss", text: "", quelle: "", aktionsarten: ["haupt"], grenzen: [], kosten: [{ vorrat: "mana", name: "Wasser", menge: 3, sonst: null }], element, element_frei: true, felder: {}, angriff: null }] });
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, { id: "tau", liste: "element", name: "Tau" }, { id: "frei", liste: "element", name: "Beliebig", felder: { "Beim Wirken wählen": "ja" } }], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    vi.mocked(kern.liesBogen).mockImplementation(async () => ({ ...auf(platte), kampf: guss("") }));
    vi.mocked(kern.speichereBogen).mockImplementation(async (_, neu) => ({ ...auf((platte = neu)), kampf: guss(neu.faehigkeiten![0].gewirkt ?? "") }));
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("tab", { name: "Kampf" }));
    const wahl = screen.getByLabelText("Element für Guss") as HTMLSelectElement;
    expect([...wahl.options].map((o) => o.text)).toEqual(["Element wählen …", "Tau"]);
    expect((knopf(/^Guss einsetzen/) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.change(wahl, { target: { value: "tau" } });
    await waitFor(() => expect((knopf(/^Guss einsetzen/) as HTMLButtonElement).disabled).toBe(false));
    await fireEvent.click(knopf(/^Guss einsetzen/));
    await waitFor(() => expect(platte.vorraete).toEqual([{ id: "mana", aktuell: 2 }]));
    expect(platte.faehigkeiten![0].gewirkt, "beim nächsten Mal steht es schon da").toBe("tau");
  });

  it("findet Zauber der Sammlung über Suche und Element", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, { id: "tau", liste: "element", name: "Tau" }, { id: "reif", liste: "element", name: "Reif", bezug: ["tau"] }, { id: "guss", liste: "zauber", name: "Guss", element: "reif", aktionsarten: ["haupt"] }, { id: "welken", liste: "zauber", name: "Welken", text: "Trocknet", aktionsarten: ["neben"] }], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("tab", { name: "Zauber und Inventar" }));
    await fireEvent.click(knopf("Aus der Sammlung nehmen"));
    const f = within(screen.getByRole("dialog"));
    await fireEvent.input(f.getByLabelText("Suchen"), { target: { value: "trock" } });
    expect(f.getByRole("status").textContent).toBe("1 Zauber");
    expect(f.getByText("Welken")).toBeTruthy();
    await fireEvent.input(f.getByLabelText("Suchen"), { target: { value: "" } });
    await fireEvent.change(f.getByLabelText("Element"), { target: { value: "reif" } });
    expect(f.queryByText("Welken")).toBeNull();
    await fireEvent.click(f.getByRole("button", { name: "Guss nehmen" }));
    await f.findByText("schon dabei");
    expect(platte.faehigkeiten).toMatchObject([{ art: "zauber", vorlage: "guss" }]);
  });

  it("stellt den Bogen um, blendet Mana aus und setzt alles zurück", async () => {
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Anpassen" }));
    // Nur hinzusehen ändert nichts am Bogen.
    expect(kern.speichereBogen).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Wasser ausblenden"));
    await waitFor(() => expect(platte.anordnung).toBe("eigen"));
    await fireEvent.change(screen.getByLabelText("Platz für Proben"), { target: { value: "rechts" } });
    await waitFor(() => expect(platte.bausteine).toContainEqual(expect.objectContaining({ id: "proben", ort: "rechts" })));
    await fireEvent.click(knopf("Fertig"));
    expect(screen.queryByRole("group", { name: "Wasser" })).toBeNull();
    expect(screen.getByRole("group", { name: "Leben" })).toBeTruthy();
    expect(screen.queryByRole("tab", { name: "Proben" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Proben" })).toBeTruthy();
    await fireEvent.click(knopf("Anpassen"));
    await fireEvent.click(knopf("Zurücksetzen"));
    await waitFor(() => expect(platte.anordnung).toBe(""));
    await fireEvent.click(knopf("Fertig"));
    expect(screen.getByRole("group", { name: "Wasser" })).toBeTruthy();
    expect(screen.getByRole("tab", { name: "Zauber und Inventar" })).toBeTruthy();
    // Eine Kachel, die man beim Anpassen dazunimmt, steht danach auch dort.
    await fireEvent.click(knopf("Anpassen"));
    await fireEvent.click(knopf("Kachel hinzufügen"));
    await fireEvent.click(knopf(/^Zähler/));
    await waitFor(() => expect(platte.anordnung).toBe("eigen"));
    await fireEvent.click(knopf("Fertig"));
    expect(screen.getByRole("heading", { name: "Zähler" })).toBeTruthy();
  });

  it("legt einen Begleiter an, und seine Fähigkeit zehrt von seinen Punkten", async () => {
    vi.mocked(kern.speichereBogen).mockImplementation(async (_, neu) => {
      platte = neu;
      const begleitung = (neu.begleiter ?? []).map((x) => ({ id: x.id, name: x.name!, aktionen: (x.faehigkeiten ?? []).map((f) => ({ id: f.id, art: "eigen", name: f.name!, text: "", quelle: x.name!, aktionsarten: f.aktionsarten!, grenzen: [], kosten: [{ vorrat: "begleiter:", name: "begleiter:", menge: 2, sonst: null }], element: "", felder: {}, angriff: null })) }));
      return { ...auf(neu), kampf: kampf({ begleitung }) };
    });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("tab", { name: "Kacheln und Begleiter" }));
    await fireEvent.click(knopf("Begleiter hinzufügen"));
    await fireEvent.click(await screen.findByRole("button", { name: "Begleiter anlegen" }));
    await fireEvent.click(knopf(/^Naturgeist/));
    const f = within(screen.getByRole("dialog"));
    await fireEvent.input(f.getByLabelText("Name (nötig)"), { target: { value: "Moppel" } });
    await fireEvent.input(f.getByLabelText("Leben, höchstens"), { target: { value: "12" } });
    await fireEvent.input(f.getByLabelText("Fähigkeitspunkte, höchstens"), { target: { value: "6" } });
    await fireEvent.click(f.getByRole("button", { name: "Fähigkeit eintragen" }));
    const g = within(screen.getByRole("dialog", { name: "Fähigkeit eintragen" }));
    await fireEvent.input(g.getByLabelText("Name (nötig)"), { target: { value: "Funkeln" } });
    await fireEvent.change(g.getByLabelText(/^Aktionsart/), { target: { value: "haupt" } });
    await fireEvent.input(g.getByLabelText("Kosten in Fähigkeitspunkten"), { target: { value: "2" } });
    await fireEvent.click(g.getByRole("button", { name: "Eintragen" }));
    await fireEvent.click(f.getByRole("button", { name: "Anlegen" }));
    await waitFor(() => expect(platte.begleiter).toMatchObject([{ name: "Moppel", vorlage: "naturgeist", werte: { Leben: "12" }, faehigkeiten: [{ name: "Funkeln", kosten: [{ vorrat: "begleiter:", menge: 2 }] }] }]));
    await fireEvent.click(screen.getByRole("tab", { name: "Kampf" }));
    await fireEvent.click(knopf("Funkeln einsetzen, kostet 2 Fähigkeitspunkte"));
    await waitFor(() => expect(platte.begleiter![0].punkte).toBe(4));
    expect(platte.vorraete ?? [], "der Charakter zahlt nichts").toEqual([]);
  });

  it("zählt, verwandelt und listet in Kacheln", async () => {
    platte = rosa({ seiten: [{ id: "f", art: "form", titel: "Zweite Form", stufen: [{ id: "a", titel: "Fuchs", geschafft: true }, { id: "b", titel: "Dachs" }] }, { id: "z", art: "zaehler", titel: "Zähler" }, { id: "l", art: "liste", titel: "Sprachen", spalten: ["Name", "Notiz"], zeilen: [{ id: "1", felder: { Name: "Bienisch", Notiz: "leise" } }] }] });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("tab", { name: "Kacheln und Begleiter" }));
    await fireEvent.click(knopf("Dachs: Verwandeln"));
    // Es gilt immer nur eine Form.
    await waitFor(() => expect(platte.seiten![0].stufen).toMatchObject([{ geschafft: false }, { geschafft: true }]));
    await fireEvent.click(knopf("Zähler eintragen"));
    await fireEvent.input(screen.getByLabelText("Was zählst du?"), { target: { value: "Nüsse" } });
    await fireEvent.input(screen.getByLabelText("Höchstens (freiwillig)"), { target: { value: "5" } });
    await fireEvent.click(knopf("Eintragen"));
    await fireEvent.click(await screen.findByRole("button", { name: "Nüsse: eins weniger" }));
    await waitFor(() => expect(platte.seiten![1].zeilen).toMatchObject([{ name: "Nüsse", aktuell: 4, hoechstens: 5 }]));
    await fireEvent.click(knopf("Spalten ändern"));
    await fireEvent.input(screen.getByLabelText("2. Spalte"), { target: { value: "Klang" } });
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(platte.seiten![2]).toMatchObject({ spalten: ["Name", "Klang"], zeilen: [{ felder: { Name: "Bienisch", Klang: "leise" } }] }));
  });

  it("sammelt eigene Boni und Mali unter einem Grund und schaltet sie zusammen", async () => {
    platte = rosa({ abweichungen: [{ id: "frost", ziel: "geduld", art: "plus", wert: 1, grund: "Alter Segen", von: "spielleitung" }] });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("tab", { name: "Besonderheiten" }));
    expect(screen.getByRole("heading", { name: "Alter Segen" }), "auch der einzelne Eintrag").toBeTruthy();
    await fireEvent.click(knopf("Neue Besonderheit"));
    expect(screen.queryByRole("button", { name: /Harken/ }), "erst die Gruppe").toBeNull();
    await fireEvent.click(knopf("Grundwert"));
    await fireEvent.click(within(screen.getByRole("form")).getByRole("button", { name: /^Wuchs/ }));
    await fireEvent.click(knopf("Probe"));
    await fireEvent.click(within(screen.getByRole("form")).getByRole("button", { name: /^Harken/ }));
    await fireEvent.change(screen.getAllByLabelText("Was geschieht")[0], { target: { value: "minus" } });
    await fireEvent.input(screen.getByLabelText("Zahl für Wuchs"), { target: { value: "5" } });
    await fireEvent.input(screen.getByLabelText("Zahl für Harken"), { target: { value: "2" } });
    expect((knopf("Eintragen") as HTMLButtonElement).disabled, "ohne Begründung geht nichts").toBe(true);
    await fireEvent.input(screen.getByLabelText("Begründung (nötig)"), { target: { value: "Steifes Bein" } });
    await fireEvent.click(knopf("Eintragen"));
    await screen.findByRole("heading", { name: "Steifes Bein" });
    const neu = platte.abweichungen!.slice(1);
    expect(neu).toMatchObject([{ ziel: "wuchs", art: "plus", wert: -5, grund: "Steifes Bein" }, { ziel: "harken", art: "plus", wert: 2, grund: "Steifes Bein" }]);
    expect(neu[0].besonderheit).toBeTruthy();
    expect(neu[0].besonderheit).toBe(neu[1].besonderheit);
    await fireEvent.click(knopf("„Steifes Bein“ ausschalten"));
    await screen.findByRole("button", { name: "„Steifes Bein“ einschalten" });
    expect(platte.abweichungen!.map((x) => !!x.ruht)).toEqual([false, true, true]);
    // Beim Ändern bleibt alles andere, wie es war, auch dass sie aus ist.
    await fireEvent.click(knopf("„Steifes Bein“ ändern"));
    expect((screen.getByLabelText("Zahl für Wuchs") as HTMLInputElement).value).toBe("5");
    await fireEvent.input(screen.getByLabelText("Zahl für Wuchs"), { target: { value: "4" } });
    await fireEvent.click(knopf("Harken nicht ändern"));
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(platte.abweichungen!.slice(1)).toEqual([{ ...neu[0], wert: -4, ruht: true }]));
    await fireEvent.click(knopf("„Alter Segen“ wegnehmen"));
    await waitFor(() => expect(platte.abweichungen).toHaveLength(1));
  });

  it("sagt, was offen ist, und prüft auf Knopfdruck", async () => {
    vi.mocked(kern.pruefeBogen).mockResolvedValue({ befunde: [{ gruppe: "fehler", text: "1 Punkt zu viel.", stelle: "budget:draussen", vermutungen: [{ stelle: "probe:harken", text: "Bei „Harken“.", sicher: true }, { stelle: "wahl:volk", text: "Beim Volk.", sicher: false }], folge_von: "" }, { gruppe: "fehler", text: "Das folgt daraus.", stelle: "x", vermutungen: [], folge_von: "budget:draussen" }], ungeprueft: ["Das Wetter."] });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Prüfen" }));
    await screen.findByText("Passt nicht (1)");
    expect(screen.getByText(/Bei „Harken“/)).toBeTruthy();
    expect(screen.getByText("Das folgt daraus.").closest("details"), "Folgen stehen eingeklappt").toBeTruthy();
    expect(screen.getByText("Das Wetter.")).toBeTruthy();
    expect(kern.speichereBogen, "Prüfen ändert nichts").not.toHaveBeenCalled();
    await fireEvent.click(screen.getAllByRole("button", { name: /Dort ändern/ })[0]);
    expect(z.flaeche.zeige).toHaveBeenCalledWith(`bogenassistent:${ID}:proben`);
  });

  it("gibt von Hand, was die Regeln verbieten", async () => {
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Von Hand geben" }));
    await fireEvent.input(screen.getByLabelText("Suchen in allen Listen"), { target: { value: "raus" } });
    await fireEvent.click(await screen.findByRole("button", { name: /^Jäten/ }));
    await fireEvent.input(screen.getByLabelText("Grund (freiwillig)"), { target: { value: "Geschenk" } });
    await fireEvent.click(knopf("Geben"));
    await waitFor(() => expect(platte.wahl).toContainEqual({ id: "kampfkunst-jaeten", art: "kampfkunst", vorlage: "jaeten", von_hand: true, text: "Geschenk" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Jäten wegnehmen" }));
    await waitFor(() => expect(platte.wahl).toEqual(rosa().wahl));
  });

  it("lässt Spieler nichts von Hand geben und zeigt keinen Verlauf", async () => {
    z.darfRegeln = false;
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("tab", { name: "Eigenschaften und Skills" }));
    expect(screen.queryByRole("button", { name: "Von Hand geben" })).toBeNull();
    expect(screen.queryByRole("region", { name: "Verlauf" })).toBeNull();
    expect(kern.ladeBogenverlauf).not.toHaveBeenCalled();
  });

  it("sagt es, wenn es den Bogen nicht mehr gibt", async () => {
    vi.mocked(kern.liesBogen).mockRejectedValue({ meldung: "Diesen Charakter gibt es nicht." });
    render(Bogenseite, { id: ID });
    await screen.findByText("Diesen Charakter gibt es nicht.");
    expect(knopf("Zu allen Charakteren")).toBeTruthy();
  });
});

describe("Ordner am Bogen", () => {
  beforeEach(() => {
    bogenordner.vergiss();
    seitenblick.schliesse();
    localStorage.clear();
    vi.mocked(kern.ladeArtikelansicht).mockImplementation(async (_, k) => (k === "a1" ? ({ kennung: "a1", titel: "Das Beet" } as kern.Ansicht) : Promise.reject({ meldung: "weg" })));
  });
  const hin = async () => fireEvent.click(await screen.findByRole("tab", { name: /^Ordner und Notizen/ }));

  it("legt Ordner und Sitzungen an und zeigt alte Texte unverändert", async () => {
    platte = rosa({ seiten: [{ id: "hintergrund", art: "frei", titel: "Hintergrund", text: "Kam aus\n\ndem Beet" }] });
    render(Bogenseite, { id: ID });
    await hin();
    await fireEvent.click(await screen.findByRole("button", { name: "Hintergrund" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Text ändern" }));
    expect((screen.getByLabelText("Text: Hintergrund") as HTMLTextAreaElement).value).toBe("Kam aus\n\ndem Beet");
    await fireEvent.click(knopf("Fertig"));
    expect(kern.speichereBogen, "nur Lesen ändert nichts").not.toHaveBeenCalled();
    await fireEvent.click(knopf("+ Ordner anlegen"));
    await fireEvent.input(await screen.findByLabelText("Name des Ordners"), { target: { value: "Reise" } });
    await fireEvent.blur(screen.getByLabelText("Name des Ordners"));
    await waitFor(() => expect(platte.mappen!.map((m) => m.titel)).toEqual(["Reise"]));
    await fireEvent.click(knopf("Sitzungstagebuch"));
    await waitFor(() => expect(platte.seiten!.at(-1)).toMatchObject({ art: "notiz", titel: "Sitzung 1", mappe: platte.mappen![0].id, felder: { Nummer: "1", Beginn: "", Ende: "" } }));
    expect(platte.seiten![0].text).toBe("Kam aus\n\ndem Beet");
  });

  it("bereitet ein Schriftstück geheim vor und übergibt es", async () => {
    platte = rosa({ besitzer: "k1" });
    render(Bogenseite, { id: ID });
    await hin();
    await fireEvent.click(await screen.findByRole("button", { name: "Schriftstück" }));
    await waitFor(() => expect(platte.seiten![0]).toMatchObject({ art: "schriftstueck", geheim: true, von: "spielleitung" }));
    await fireEvent.click(await screen.findByRole("switch", { name: /^Noch geheim/ }));
    await waitFor(() => expect(platte.seiten![0].geheim).toBe(false));
  });

  it("lässt einen Spieler Schriftstücke nur lesen", async () => {
    z.darfRegeln = false;
    platte = rosa({ besitzer: "k1", seiten: [{ id: "s1", art: "schriftstueck", titel: "Brief", text: "Komm um Mitternacht", von: "spielleitung" }] });
    render(Bogenseite, { id: ID });
    expect((await screen.findByRole("tab", { name: /Ordner und Notizen.*Neues/ }))).toBeTruthy();
    await hin();
    screen.getByText(/Deine Spielleitung sieht alles in diesen Ordnern/);
    await fireEvent.click(await screen.findByRole("button", { name: /^Brief( Neu)?$/ }));
    await screen.findByText("Komm um Mitternacht");
    for (const n of ["Text ändern", "Löschen", "Schriftstück", "An weitere Charaktere geben"]) expect(screen.queryByRole("button", { name: n })).toBeNull();
    await waitFor(() => expect(screen.queryByRole("tab", { name: /Neues/ })).toBeNull());
  });

  it("öffnet einen angepinnten Artikel daneben und sagt, wenn es ihn nicht mehr gibt", async () => {
    platte = rosa({ seiten: [{ id: "s1", art: "artikel", titel: "Altes Beet", ziel: "w1/a1" }, { id: "s2", art: "artikel", titel: "Kompost", ziel: "w1/a2" }] });
    render(Bogenseite, { id: ID });
    await hin();
    await fireEvent.click(await screen.findByRole("button", { name: "Das Beet" }));
    expect(seitenblick.ziel).toBe("w1/a1");
    await fireEvent.click(await screen.findByRole("button", { name: "Kompost" }));
    await screen.findByText(/gibt es im Wiki nicht mehr/);
  });

  it("legt Artikel aus dem Wiki in einen neuen Ordner", async () => {
    platte = rosa({ besitzer: "k1", mappen: [{ id: "m1", titel: "Orte" }], seiten: [{ id: "s1", art: "artikel", ziel: "w1/a1", mappe: "m1" }] });
    vi.mocked(kern.ladeBoegen).mockResolvedValue([{ id: ID, name: "Rosa", besitzer: "k1", problem: null } as kern.Karteikarte]);
    zuCharakter.frage("w1", [{ kennung: "a1", titel: "Das Beet" }, { kennung: "a2", titel: "Kompost" }]);
    render(ZuCharakterFenster);
    await screen.findByText("1 davon liegt schon dort.");
    await fireEvent.click(knopf("Hinzufügen"));
    await waitFor(() => expect(platte.seiten!.map((s) => [s.ziel, s.mappe, s.von])).toEqual([["w1/a1", "m1", undefined], ["w1/a2", "m1", "spielleitung"]]));
    expect(zuCharakter.auftrag).toBeNull();
  });
});

describe("Der volle Charakter", () => {
  const reiter = async (name: string) => fireEvent.click(await screen.findByRole("tab", { name }));
  it("stellt um, ohne einen Wert zu ändern, und merkt es sich", async () => {
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Darstellung" }));
    await fireEvent.click(screen.getByRole("radio", { name: /^Alles auf einmal/ }));
    await fireEvent.click(screen.getByRole("radio", { name: /^Klein/ }));
    expect(screen.queryByRole("tab")).toBeNull();
    for (const t of ["Proben", "Kampf", "Inventar", "Ordner und Notizen"]) expect(screen.getByRole("region", { name: t })).toBeTruthy();
    expect(kern.speichereBogen).not.toHaveBeenCalled();
    expect(liesBogenansicht()).toMatchObject({ ansicht: "alles", groesse: "klein" });
    await fireEvent.click(screen.getByRole("radio", { name: /^Schlicht/ }));
    await waitFor(() => expect(platte).toEqual({ ...rosa(), stil: "schlicht" }));
    expect(document.querySelector(".bogenstil.schlicht")).toBeTruthy();
  });

  it("zeigt den Kampf in vier Blöcken und zieht beim Einsetzen die Kosten ab", async () => {
    render(Bogenseite, { id: ID });
    await reiter("Kampf");
    expect(within(screen.getByRole("region", { name: "Nebenaktion" })).getByText("Gießkanne")).toBeTruthy();
    expect(within(screen.getByRole("region", { name: "Hauptaktion" })).getByRole("button", { name: /^Attacke mit Spaten: 11/ })).toBeTruthy();
    expect(within(screen.getByRole("region", { name: "Ohne Aktionsart" })).getByText("Träumen")).toBeTruthy();
    await fireEvent.click(knopf("Gießkanne einsetzen, kostet 3 Wasser"));
    await waitFor(() => expect(platte.vorraete).toMatchObject([{ id: "mana", aktuell: 2 }]));
    expect(platte.verbraucht).toMatchObject([{ id: "z1@kampf", anzahl: 1 }]);
    await fireEvent.click(knopf("Kampf beenden"));
    await waitFor(() => expect(platte.verbraucht ?? []).toEqual([]));
  });

  it("fragt nach, bevor fehlendes Wasser mit Leben bezahlt wird", async () => {
    const vorraete: kern.Regeleintrag[] = [{ id: "leben", liste: "vorrat", name: "Leben" }, { id: "mana", liste: "vorrat", name: "Wasser", bezug: ["leben"] }];
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, ...vorraete], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    const leer = kampf({ staende: [{ id: "leben", name: "Leben", hoechstens: 21, aktuell: 2, schlaf: 2 }, { id: "mana", name: "Wasser", hoechstens: 9, aktuell: 1, schlaf: 1 }] });
    vi.mocked(kern.liesBogen).mockImplementation(async () => ({ ...auf(platte), kampf: leer }));
    render(Bogenseite, { id: ID });
    await reiter("Kampf");
    await fireEvent.click(await screen.findByRole("button", { name: "Gießkanne einsetzen, kostet 1 Wasser und 2 Leben" }));
    expect((await screen.findByRole("alert")).textContent).toContain("Leben fällt auf 0");
    expect(kern.speichereBogen).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Doch nicht"));
    expect(screen.queryByRole("alert")).toBeNull();
    await fireEvent.click(knopf(/^Gießkanne einsetzen/));
    await fireEvent.click(knopf("Trotzdem einsetzen"));
    await waitFor(() => expect(platte.vorraete).toMatchObject([{ id: "mana", aktuell: 0 }, { id: "leben", aktuell: 0 }]));
  });

  it("führt Schildpunkte oben neben dem Leben, am Kampfende und im Schlaf verfallen sie", async () => {
    render(Bogenseite, { id: ID });
    const feld = await screen.findByLabelText("Schildpunkte, Stand");
    expect(feld.compareDocumentPosition(screen.getByLabelText("Leben, Stand")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    await fireEvent.change(feld, { target: { value: "+4" } });
    const schild = () => platte.vorraete?.find((v) => v.id === "kampf:schild")?.aktuell;
    await waitFor(() => expect(schild()).toBe(4));
    await reiter("Kampf");
    expect(screen.getAllByLabelText("Schildpunkte, Stand"), "nur einmal").toHaveLength(1);
    await fireEvent.click(knopf("Kampf beenden"));
    await waitFor(() => expect(schild()).toBe(0));
    await fireEvent.change(feld, { target: { value: "3" } });
    await waitFor(() => expect(schild()).toBe(3));
    await fireEvent.click(knopf("Geschlafen"));
    await waitFor(() => expect(schild()).toBe(0));
  });

  it("trägt einen Zauber erst ein, wenn das Nötige dasteht", async () => {
    render(Bogenseite, { id: ID });
    await reiter("Zauber und Inventar");
    await fireEvent.click(knopf("Zauber eintragen"));
    const f = screen.getByRole("dialog");
    await fireEvent.input(within(f).getByLabelText(/^Name/), { target: { value: "Regen" } });
    expect((within(f).getByRole("button", { name: /^(Eintragen|Speichern)$/ }) as HTMLButtonElement).disabled).toBe(true);
    expect(platte.faehigkeiten ?? []).toEqual([]);
  });

  it("führt eine eigene Waffe mit eigener Attacke und nimmt beides zusammen weg", async () => {
    render(Bogenseite, { id: ID });
    await reiter("Zauber und Inventar");
    await fireEvent.click(knopf("Gegenstand eintragen"));
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Harke" } });
    await fireEvent.change(screen.getByLabelText("Was ist es"), { target: { value: "waffe" } });
    await fireEvent.input(screen.getByLabelText("Schaden"), { target: { value: "1W8" } });
    await fireEvent.input(screen.getByLabelText("Attacke"), { target: { value: "13" } });
    await fireEvent.click(knopf("Eintragen"));
    await waitFor(() => expect(platte.gegenstaende).toMatchObject([{ name: "Harke", art: "waffe", anzahl: 1, felder: { Schaden: "1W8" } }]));
    const id = platte.gegenstaende![0].id;
    expect(platte.abweichungen).toMatchObject([{ ziel: `waffe:${id}`, art: "setzt", wert: 13 }]);
    await fireEvent.click(await screen.findByRole("button", { name: "Harke ändern" }));
    await fireEvent.click(knopf("Wegnehmen"));
    await waitFor(() => expect(platte.gegenstaende).toEqual([]));
    expect(platte.abweichungen).toEqual([]);
  });

  it("gibt nur Geld aus, das da ist, und sagt, was fehlt", async () => {
    platte = rosa({ vorraete: [{ id: "geld:schnalle", aktuell: 1 }] });
    render(Bogenseite, { id: ID });
    await reiter("Zauber und Inventar");
    await fireEvent.click(knopf("Ausgeben"));
    await fireEvent.input(screen.getByLabelText(/^Knopf/), { target: { value: "13" } });
    expect(screen.getByText(/Es fehlen 3 Knopf/)).toBeTruthy();
    await fireEvent.input(screen.getByLabelText(/^Knopf/), { target: { value: "4" } });
    await fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Ausgeben" }));
    await waitFor(() => expect(beutelVon(platte).knopf).toBe(6));
    expect(beutelVon(platte).schnalle ?? 0).toBe(0);
  });

  it("steigt auf und nimmt das Level wieder zurück", async () => {
    vi.mocked(kern.rechneAufstieg).mockResolvedValue({ angebot: { level: 1, text: "", zuwachs: [{ id: "leben", name: "Leben", zahl: 3 }, { id: "mana", name: "Wasser", zahl: 5 }], sonder: [], seiten: 0, wahlen: [{ id: "kampfkunst", anzahl: 1, nur: [] }], punkte: 0, nebenklasse: false, neues: [{ name: "Wuchs", vorher: "12", nachher: "13" }, { name: "Harken", vorher: "12/12/8, 3 Punkte, 45,5 %", nachher: "13/13/8, 3 Punkte, 50 %" }], gibt: [] }, rechnung: rechnung() });
    const vorher = structuredClone(platte);
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Aufsteigen" }));
    await screen.findByText("Noch offen: Leben oder Wasser, Kampfkünste");
    expect(screen.getByText("Eine Probe gelingt anders")).toBeTruthy();
    await fireEvent.click(screen.getByRole("radio", { name: "3 Leben" }));
    await fireEvent.change(screen.getByLabelText("Deine Wahl"), { target: { value: "jaeten" } });
    await waitFor(() => expect(screen.queryByText(/^Noch offen: Leben/)).toBeNull());
    await fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Aufsteigen" }));
    await waitFor(() => expect(platte.aufstiege).toMatchObject([{ level: 1, gewaehlt: ["zuwachs:leben"] }]));
    expect(B.gewaehlt(platte, "kampfkunst")).toEqual(["jaeten"]);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    await fireEvent.click(knopf("Aufsteigen"));
    await fireEvent.click(await screen.findByRole("button", { name: "Level 1 zurücknehmen" }));
    await waitFor(() => expect(platte.aufstiege).toEqual([]));
    expect(platte.wahl).toEqual(vorher.wahl);
  });
});

describe("Aufstieg (0.6.11)", () => {
  const angebot = (mehr: Partial<kern.Aufstiegsangebot> = {}): kern.Aufstiegsangebot => ({ level: 1, text: "", zuwachs: [], sonder: [], seiten: 0, wahlen: [], punkte: 0, nebenklasse: false, neues: [], gibt: [], ...mehr });

  it("lässt Punkte verteilen, die es ohne die Levelpunkte gibt", async () => {
    vi.mocked(kern.rechneAufstieg).mockResolvedValue({ angebot: angebot(), rechnung: rechnung({ budgets: [{ id: "draussen", name: "Draußen", hat: 7, ausgegeben: 5 }] }) });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Aufsteigen" }));
    const fenster = within(await screen.findByRole("dialog"));
    expect(await fenster.findByText("Proben: Draußen")).toBeTruthy();
    expect(fenster.getByText("Noch 2 zu verteilen")).toBeTruthy();
    expect(fenster.getByText("Noch offen: 2 Punkte für Proben")).toBeTruthy();
    const vorher = platte.proben?.find((p) => p.id === "harken")?.punkte ?? 0;
    await fireEvent.click(fenster.getByRole("button", { name: "Harken: einen Punkt mehr" }));
    await fireEvent.click(fenster.getByRole("button", { name: "Trotzdem aufsteigen" }));
    await waitFor(() => expect(platte.proben?.find((p) => p.id === "harken")?.punkte).toBe(vorher + 1));
    expect(platte.aufstiege?.at(-1)?.punkte).toEqual([{ id: "harken", punkte: 1 }]);
  });

  it("bietet einen offenen Tausch an und nennt, was geht und was kommt", async () => {
    vi.mocked(kern.rechneAufstieg).mockResolvedValue({ angebot: angebot({ wahlen: [{ id: "kampfkunsttausch", anzahl: 1, nur: [] }] }), rechnung: rechnung() });
    platte = { ...platte, wahl: [...(platte.wahl ?? []), { id: "kampfkunst-jaeten", art: "kampfkunst", vorlage: "jaeten" }] };
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Aufsteigen" }));
    const fenster = within(await screen.findByRole("dialog"));
    expect(await fenster.findByText("Tausch einer Kampfkunst (freiwillig)")).toBeTruthy();
    await fireEvent.change(fenster.getByLabelText("Weg"), { target: { value: "kampfkunst-jaeten" } });
    expect(fenster.getByText("Alles muss raus.")).toBeTruthy();
    expect(fenster.getByLabelText("Dafür")).toBeTruthy();
  });
});

describe("Korrekturen und Sonderfälle (0.6.21)", () => {
  const skills: kern.Regeleintrag[] = [
    { id: "hacke", liste: "skill", name: "Hackmeister", gruppe: "Beet", text: "Hackt." },
    { id: "sichel", liste: "skill", name: "Sichelheld", gruppe: "Beet" },
    { id: "ruhe", liste: "skill", name: "Ruhepol", gruppe: "Tisch" },
    { id: "geheim", liste: "skill", name: "Nur mit Freigabe", gruppe: "Tisch", nicht_waehlbar: true },
  ];
  const zeige = async (r: Partial<Rechnung>, k: Partial<kern.Kampf> = {}) => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, ...skills], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    vi.mocked(kern.liesBogen).mockImplementation(async () => ({ bogen: platte, rechnung: rechnung(r), kampf: kampf(k) }));
    vi.mocked(kern.speichereBogen).mockImplementation(async (_, neu) => ({ bogen: (platte = neu), rechnung: rechnung(r), kampf: kampf(k) }));
    render(Bogenseite, { id: ID });
    await screen.findByRole("tab", { name: "Proben" });
  };

  it("holt eine vergessene Probengruppe nach", async () => {
    platte = rosa({ aufstiege: [{ id: "stufe-3", level: 3, gewaehlt: ["zuwachs:leben"] }] });
    await zeige({ level: 3, nachholbar: [{ level: 3, was: "punkte", punkte: 3 }] });
    expect(screen.getByText("Level 3: Gruppe für 3 Punkte fehlt.")).toBeTruthy();
    await fireEvent.change(screen.getByLabelText("Gruppe für Level 3"), { target: { value: "draussen" } });
    await waitFor(() => expect(platte.aufstiege).toEqual([{ id: "stufe-3", level: 3, gewaehlt: ["zuwachs:leben", "punkte:draussen"] }]));
  });

  it("nimmt einen fehlenden Wurf nur an, wenn er möglich ist", async () => {
    platte = rosa({ aufstiege: [{ id: "stufe-1", level: 1 }] });
    await zeige({ level: 1, nachholbar: [{ level: 1, was: "wurf:mana", punkte: 0, wurf: { wofuer: "wurf:mana", name: "Wasser", anzahl: 2, seiten: 4, quelle: "Rüben" } }] });
    const feld = screen.getByLabelText("Wurf (2W4)");
    await fireEvent.input(feld, { target: { value: "9" } });
    await fireEvent.change(feld);
    expect(screen.getByRole("alert").textContent).toContain("2 bis 8");
    expect(kern.speichereBogen).not.toHaveBeenCalled();
    await fireEvent.input(feld, { target: { value: "7" } });
    await fireEvent.change(feld);
    await waitFor(() => expect(platte.aufstiege![0].wuerfe).toEqual([{ wofuer: "wurf:mana", ergebnis: 7 }]));
  });

  it("zeigt Schutz aus den Regeln mit Herkunft und Gleiches nur einmal", async () => {
    platte = rosa({ schutz: [{ id: "h", art: "immunitaet", name: "Giftimmunität" }] });
    await zeige({ schutz: [{ art: "immunitaet", name: "Gift", text: "", quellen: ["Rüben"] }] });
    const knoepfe = screen.getAllByRole("button", { name: /^Immunität:/ });
    expect(knoepfe).toHaveLength(1);
    await fireEvent.click(knoepfe[0]);
    expect(screen.getByText(/durch Rüben, auch selbst eingetragen/)).toBeTruthy();
    expect(platte.schutz).toHaveLength(1);
  });

  it("gibt den Schild erst auf Knopfdruck und füllt Vorräte um", async () => {
    const staende = [{ id: "mana", name: "Wasser", hoechstens: 9, aktuell: 5, schlaf: 1 }, { id: "fass", name: "Fass", hoechstens: 4, aktuell: 1, schlaf: 0, fuellt_aus: "mana" }];
    await zeige({}, { staende, beginn: [{ was: "schild", zahl: 6, quelle: "Frühaufsteher" }], hinweise: [{ was: "bonusschaden", zahl: 3, quelle: "Erntedank" }] });
    await fireEvent.click(screen.getByRole("tab", { name: "Kampf" }));
    expect(screen.getByText(/Bonusschaden \+3 \(Erntedank\)/)).toBeTruthy();
    expect(kern.speichereBogen).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Schild dazugeben"));
    await waitFor(() => expect(platte.vorraete).toEqual([{ id: "kampf:schild", aktuell: 6 }]));
    await fireEvent.input(screen.getByLabelText("Betrag"), { target: { value: "4" } });
    expect((knopf("Von Wasser in Fass") as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Betrag"), { target: { value: "3" } });
    await fireEvent.click(knopf("Von Wasser in Fass"));
    await waitFor(() => expect(platte.vorraete).toEqual([{ id: "kampf:schild", aktuell: 6 }, { id: "mana", aktuell: 2 }, { id: "fass", aktuell: 4 }]));
  });

  it("lässt Spieler einen Skill als Besonderheit eintragen, aber keinen nur mit Freigabe", async () => {
    z.darfRegeln = false;
    await zeige({ level: 2 });
    await fireEvent.click(screen.getByRole("tab", { name: "Besonderheiten" }));
    await fireEvent.click(knopf("Neue Besonderheit"));
    await fireEvent.input(screen.getByLabelText("Begründung (nötig)"), { target: { value: "Vom Mond geküsst" } });
    const wahl = screen.getByLabelText("Skill dazugeben (freiwillig)");
    expect(within(wahl).queryByText(/Nur mit Freigabe/)).toBeNull();
    await fireEvent.change(wahl, { target: { value: "hacke" } });
    await fireEvent.click(knopf("Eintragen"));
    await waitFor(() => expect(platte.wahl!.at(-1)).toMatchObject({ art: "skill", vorlage: "hacke", von_hand: true, text: "Vom Mond geküsst", seit_level: 2 }));
    await fireEvent.click(screen.getByRole("tab", { name: "Eigenschaften und Skills" }));
    expect(screen.getByText(/Besonderheit: Vom Mond geküsst/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("tab", { name: "Besonderheiten" }));
    await fireEvent.click(knopf("„Vom Mond geküsst“ ausschalten"));
    await waitFor(() => expect(platte.wahl).toEqual(rosa().wahl));
  });

  it("nennt Kampfkünste, die von selbst kommen, mit Herkunft", async () => {
    await zeige({}, { aktionen: [{ id: "jaeten", art: "kampfkunst", name: "Jäten", text: "", quelle: "Gärtner, Level 11", aktionsarten: ["haupt"], grenzen: [], kosten: [], element: "", felder: {}, angriff: null }] });
    await fireEvent.click(screen.getByRole("tab", { name: "Eigenschaften und Skills" }));
    expect(screen.getByText(/von selbst durch Gärtner, Level 11/)).toBeTruthy();
  });

  it("sperrt beim Aufstieg Skills über der Grenze und nennt den Grund", async () => {
    await zeige({});
    vi.mocked(kern.rechneAufstieg).mockResolvedValue({ angebot: { level: 1, text: "", zuwachs: [], sonder: [], seiten: 0, wahlen: [{ id: "skill", anzahl: 1, nur: [] }], punkte: 0, nebenklasse: false, neues: [], gibt: [] }, rechnung: rechnung({ grenzen: [{ art: "skill", gruppe: "Beet", name: "", hat: 1, hoechstens: 1 }] }) });
    await fireEvent.click(knopf("Aufsteigen"));
    const wahl = await screen.findByLabelText("Deine Wahl");
    const eintrag = (t: RegExp) => within(wahl).getByRole("option", { name: t }) as HTMLOptionElement;
    expect([eintrag(/Hackmeister.*1 von 1/).disabled, eintrag(/Ruhepol/).disabled]).toEqual([true, false]);
  });
});

describe("Teil 1 von 0.6.18", () => {
  const angebot = (mehr: Partial<kern.Aufstiegsangebot> = {}): kern.Aufstiegsangebot => ({ level: 1, text: "", zuwachs: [], sonder: [], seiten: 0, wahlen: [], punkte: 0, nebenklasse: false, neues: [], gibt: [], ...mehr });

  it("gibt einem leeren Charakter keinen einzigen Haken und einem fertigen überall einen Stand", () => {
    const nichts = rechnung({ budgets: [{ id: "kaufpunkte", name: "Punkte", hat: 5, ausgegeben: 0 }], wahlen: [], startwuerfe: [], preise: {} });
    const leer = B.schrittstaende(rosa({ name: "", wahl: [], grundwerte: [] }), nichts);
    expect(Object.values(leer).map((s) => s.stand)).toEqual(B.SCHRITTE.map(() => "unbegonnen"));
    // Auch ohne jede Forderung der Regeln ist nichts Unberührtes „fertig“.
    expect(Object.values(B.schrittstaende(rosa({ name: "", wahl: [], grundwerte: [] }), { ...nichts, budgets: [] })).some((s) => s.stand === "fertig")).toBe(false);
    const voll = rosa({ wahl: [{ id: "v", art: "volk", vorlage: "rueben" }, { id: "u", art: "unterklasse", vorlage: "rosen" }, { id: "h", art: "herkunft", vorlage: "x" }], proben: [{ id: "harken", punkte: 2 }], ausruestung: [{ id: "w", art: "waffe", vorlage: "spaten", name: "Spaten" }] } as never);
    const staende = B.schrittstaende(voll, { ...nichts, budgets: [{ id: "kaufpunkte", name: "Punkte", hat: 5, ausgegeben: 5 }] });
    expect([staende.volk.stand, staende.klasse.stand, staende.grundwerte.stand, staende.proben.stand, staende.name.stand]).toEqual(["fertig", "fertig", "fertig", "fertig", "fertig"]);
    expect([staende.eigenschaften.stand, staende.kampfkuenste.stand]).toEqual(["freiwillig", "freiwillig"]);
  });

  it("nennt am Schritt selbst, was zu viel verteilt ist, und lässt trotzdem weitergehen", async () => {
    vi.mocked(kern.liesBogen).mockImplementation(async () => auf(platte, rechnung({ budgets: [{ id: "kaufpunkte", name: "Punkte", hat: 5, ausgegeben: 7 }] })));
    render(Bogenassistent, { id: ID, anfang: "volk" });
    const schritt = await screen.findByRole("button", { name: "Grundwerte 2 zu viel" });
    await fireEvent.click(schritt);
    await fireEvent.click(knopf(/eiter: Proben$/));
    expect(screen.getByRole("heading", { level: 2 }).textContent).toContain("Proben");
    // Passt sonst etwas nicht, steht auch ohne Zahl kein Haken da.
    expect(B.schrittstaende(rosa({ wahl: [{ id: "e", art: "eigenschaft", vorlage: "tapfer" }] }), rechnung({ startwuerfe: [] }), ["eigenschaften"]).eigenschaften.stand).toBe("offen");
  });

  it("nimmt eine getippte Probenzahl als eine Änderung und bleibt in den Grenzen", async () => {
    const r = rechnung();
    r.preise.harken = { gekauft: 2, wert: 2, verfaellt: 0, naechster: 1, hoechstens: 8 };
    platte = rosa({ proben: [{ id: "harken", punkte: 2 }] });
    // Drei stehen da, einer davon ist geschenkt.
    vi.mocked(kern.liesBogen).mockImplementation(async () => auf(platte, r));
    vi.mocked(kern.speichereBogen).mockImplementation(async (_, neu) => {
      platte = neu;
      const n = neu.proben?.find((p) => p.id === "harken")?.punkte ?? 0;
      return auf(neu, { ...r, proben: [{ ...r.proben[0], punkte: n + 1 }], preise: { ...r.preise, harken: { ...r.preise.harken, gekauft: n, naechster: n < 8 ? 1 : null } } });
    });
    vi.mocked(kern.speichereBogen).mockClear();
    render(Bogenassistent, { id: ID, anfang: "proben" });
    const feld = (await screen.findByLabelText("Harken: Punkte")) as HTMLInputElement;
    expect(feld.value).toBe("3");
    const tippe = async (t: string) => fireEvent.change(feld, { target: { value: t } });
    await tippe("7");
    await waitFor(() => expect(platte.proben).toEqual([{ id: "harken", punkte: 6 }]));
    expect(kern.speichereBogen, "eine einzige Änderung").toHaveBeenCalledTimes(1);
    await waitFor(() => expect(feld.value).toBe("7"));
    await tippe("99");
    await waitFor(() => expect(platte.proben).toEqual([{ id: "harken", punkte: 8 }]));
    await waitFor(() => expect(feld.value).toBe("9"));
    await tippe("viel");
    expect(feld.value, "was keine Zahl ist, ändert nichts").toBe("9");
    await tippe("0");
    await waitFor(() => expect(platte.proben).toEqual([]));
    await waitFor(() => expect(feld.value, "das Geschenkte bleibt").toBe("1"));
  });

  it("lässt beim Aufstieg tippen und stellt die gewählte Gruppe nach oben", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, { id: "drinnen", liste: "probengruppe", name: "Drinnen" }], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    vi.mocked(kern.rechneAufstieg).mockResolvedValue({ angebot: angebot({ punkte: 3 }), rechnung: rechnung({ budgets: [{ id: "draussen", name: "Draußen", hat: 7, ausgegeben: 5 }, { id: "drinnen", name: "Drinnen", hat: 3, ausgegeben: 0 }] }) });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Aufsteigen" }));
    const fenster = within(await screen.findByRole("dialog"));
    const kopf = () => fenster.getAllByText(/^Proben: /).map((x) => x.textContent);
    await fenster.findByText("Proben: Drinnen");
    expect(kopf()).toEqual(["Proben: Draußen", "Proben: Drinnen"]);
    expect(fenster.getByRole("status").textContent).toContain("Noch offen: Probengruppe");
    await fireEvent.click(fenster.getByRole("radio", { name: "Drinnen" }));
    expect(kopf()).toEqual(["Proben: Drinnen", "Proben: Draußen"]);
    await fireEvent.change(fenster.getByLabelText("Harken: Punkte"), { target: { value: "5" } });
    const vorher = platte.proben?.find((p) => p.id === "harken")?.punkte ?? 0;
    await fireEvent.click(fenster.getByRole("button", { name: "Trotzdem aufsteigen" }));
    await waitFor(() => expect(platte.aufstiege?.at(-1)?.punkte).toEqual([{ id: "harken", punkte: 2 }]));
    expect(platte.proben?.find((p) => p.id === "harken")?.punkte).toBe(vorher + 2);
  });

  it("unterscheidet Charaktere ohne Namen in der Leiste", () => {
    const finde = (id: string) => eintraege.find((e) => e.id === id);
    const k = { name: " ", volk: "rueben", klasse: "", unterklasse: "rosen" };
    expect(B.leistenname(k, finde)).toBe("Rüben · Rosenfreund · Entwurf");
    expect(B.leistenname({ ...k, unterklasse: "", klasse: "gaertner" }, finde, "Bena")).toBe("Rüben · Gärtner · Entwurf · Bena");
    expect(B.leistenname({ ...k, volk: "=Nebelvolk", unterklasse: "" }, finde)).toBe("Nebelvolk · Entwurf");
    expect(B.leistenname({ ...k, volk: "", unterklasse: "" }, finde)).toBe("Entwurf");
    expect(B.leistenname({ ...k, name: "Rosa" }, finde, "Bena")).toBe("Rosa");
  });
});

describe("Assistent", () => {
  it("filtert Eigenschaften nach dem Grundwert und lässt Gewähltes stehen", async () => {
    render(Bogenassistent, { id: ID, anfang: "eigenschaften" });
    await fireEvent.click(await screen.findByRole("button", { name: /^Hastig/ }));
    await fireEvent.change(screen.getByLabelText("Ändert den Grundwert"), { target: { value: "wuchs" } });
    expect(screen.queryByRole("button", { name: /^Hastig/ })).toBeNull();
    expect(knopf(/^Kräftig/)).toBeTruthy();
    expect(screen.getByText("Hastig"), "gewählt bleibt es rechts stehen").toBeTruthy();
    await fireEvent.change(screen.getByLabelText("und zwar"), { target: { value: "runter" } });
    expect(screen.queryByRole("button", { name: /^Kräftig/ })).toBeNull();
  });

  it("lässt jeden Schritt überspringen und speichert jede Wahl sofort", async () => {
    render(Bogenassistent, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: /^Bohnen/ }));
    await waitFor(() => expect(B.gewaehlt(platte, "volk")).toEqual(["bohnen"]));
    for (const s of B.SCHRITTE.slice(1)) {
      await fireEvent.click(knopf(new RegExp(`eiter: ${s.titel}$`)));
      expect(screen.getByRole("heading", { level: 2 }).textContent).toContain(s.titel);
    }
    await fireEvent.click(knopf("Zum fertigen Bogen"));
    expect(z.flaeche.zeige).toHaveBeenCalledWith(`bogen:${ID}`);
  });

  it("leitet die Klasse aus der Unterklasse ab und behält sie beim Zurücknehmen", async () => {
    render(Bogenassistent, { id: ID, anfang: "klasse" });
    await fireEvent.click(await screen.findByRole("button", { name: /^Gärtner/ }));
    await waitFor(() => expect(B.gewaehlt(platte, "klasse")).toEqual(["gaertner"]));
    await fireEvent.click(await screen.findByRole("button", { name: /^Rosenfreund/ }));
    await waitFor(() => expect(B.gewaehlt(platte, "unterklasse")).toEqual(["rosen"]));
    expect(B.gewaehlt(platte, "klasse")).toEqual([]);
    await fireEvent.click(knopf(/^Rosenfreund/));
    await waitFor(() => expect(B.gewaehlt(platte, "klasse")).toEqual(["gaertner"]));
  });

  it("zählt Punkte, Würfe und freie Wahlen", async () => {
    render(Bogenassistent, { id: ID, anfang: "grundwerte" });
    await screen.findByText("Noch 2 von 5 Punkten");
    expect((knopf("Geduld: einen Punkt mehr") as HTMLButtonElement).disabled, "steht am Höchstwert").toBe(true);
    await fireEvent.click(knopf("Wuchs: einen Punkt mehr"));
    await fireEvent.click(knopf("Wuchs: einen Punkt mehr"));
    await waitFor(() => expect(platte.grundwerte).toEqual([{ id: "wuchs", punkte: 4 }]));
    await fireEvent.click(knopf(/eiter: Proben$/));
    expect(screen.getByText("1 zu viel ausgegeben (5 von 4)")).toBeTruthy();
    await fireEvent.change(screen.getByLabelText("Vorteile auf Proben aussuchen"), { target: { value: "harken" } });
    await waitFor(() => expect(platte.aufstiege?.[0].gewaehlt).toEqual(["vorteil:harken"]));
    await fireEvent.click(knopf(/eiter: Eigenschaften$/));
    await fireEvent.click(knopf("Würfeln"));
    await waitFor(() => expect(platte.aufstiege?.[0].wuerfe?.[0].ergebnis).toBeGreaterThan(0));
  });

  it("zeigt an Grundwerten, woraus sie bestehen, und warnt vor verfallenden Punkten", async () => {
    const r = rechnung();
    r.preise.wuchs = { gekauft: 2, wert: 17, verfaellt: 1, naechster: null };
    vi.mocked(kern.liesBogen).mockResolvedValue({ ...(await kern.liesBogen(ID)), rechnung: r });
    render(Bogenassistent, { id: ID, anfang: "grundwerte" });
    await screen.findByText(/^Wuchs: 1 Punkt verfällt/);
    // Antippen zeigt die Teile, noch einmal tippen räumt sie weg.
    const name = knopf("Wuchs: Herkunft zeigen");
    await fireEvent.click(name);
    const blick = await screen.findByRole("tooltip", { hidden: true });
    expect(blick.textContent).toContain(B.teilsatz(r.werte.find((w) => w.id === "wuchs")!.teile[0]));
    await fireEvent.click(name);
    await waitFor(() => expect(screen.queryByRole("tooltip", { hidden: true })).toBeNull());
  });

  it("zeigt eine lange Liste ganz in einem Fenster, mit Suche und Auswahl", async () => {
    const viele = Array.from({ length: 14 }, (_, i): kern.Regeleintrag => ({ id: `e${i}`, liste: "eigenschaft", name: `Marotte ${i}`, text: "Eigen." }));
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, ...viele], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    render(Bogenassistent, { id: ID, anfang: "eigenschaften" });
    await fireEvent.click(await screen.findByRole("button", { name: "Alle anzeigen: Eigenschaften" }));
    const fenster = within(screen.getByRole("dialog", { name: "Eigenschaften" }));
    expect(fenster.getAllByRole("button", { name: /^Marotte/ })).toHaveLength(14);
    await fireEvent.input(fenster.getByLabelText("Eigenschaften suchen"), { target: { value: "Marotte 7" } });
    await waitFor(() => expect(fenster.getAllByRole("button", { name: /^Marotte/ })).toHaveLength(1));
    await fireEvent.click(fenster.getByRole("button", { name: /^Marotte 7/ }));
    await waitFor(() => expect(B.gewaehlt(platte, "eigenschaft")).toContain("e7"));
    await fireEvent.click(fenster.getByRole("button", { name: "Fertig" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.queryByRole("button", { name: "Alle anzeigen: Herkunft" }), "kurze Listen brauchen keinen Knopf").toBeNull();
  });

  it("rechnet Werte auf einem späteren Level vor, ohne zu speichern", async () => {
    const mehr: kern.Regeleintrag[] = [{ id: "stufe-20", liste: "stufe", name: "Level 20" }, { id: "leben", liste: "vorrat", name: "Leben" }, { id: "leben_je_level", liste: "zahl", name: "Je Level" }, { id: "mana", liste: "vorrat", name: "Wasser" }, { id: "mana_je_level", liste: "zahl", name: "Je Level" }];
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, ...mehr], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } });
    const spaeter = rechnung({ level: 12 });
    spaeter.werte = spaeter.werte.map((w) => (w.id === "leben" ? { ...w, zahl: 80 } : w));
    vi.mocked(kern.rechneBeiLevel).mockResolvedValue({ rechnung: spaeter, geschaetzt: 1, nebenklasse: true });
    vi.mocked(kern.speichereBogen).mockClear();
    render(Bogenassistent, { id: ID, anfang: "volk" });
    const schau = within(await screen.findByRole("region", { name: "Werte bei Level" }));
    await waitFor(() => expect(schau.getAllByRole("option")).toHaveLength(21));
    await fireEvent.change(schau.getByLabelText("Werte bei Level"), { target: { value: "12" } });
    await waitFor(() => expect(kern.rechneBeiLevel).toHaveBeenLastCalledWith(expect.objectContaining({ id: ID }), 12, "leben"));
    const liste = await schau.findByLabelText("Werte bei Level 12");
    expect(liste.textContent).toContain("+59");
    schau.getByText(/Ein Wurf zählt mit dem Durchschnitt/);
    schau.getByText(/Noch offen und nicht mitgerechnet: Nebenklasse/);
    await fireEvent.change(schau.getByLabelText("Zuwachs geht in"), { target: { value: "mana" } });
    await waitFor(() => expect(kern.rechneBeiLevel).toHaveBeenLastCalledWith(expect.anything(), 12, "mana"));
    expect(kern.speichereBogen).not.toHaveBeenCalled();
  });

  it("zeigt, was eine Waffe braucht", async () => {
    render(Bogenassistent, { id: ID, anfang: "ausruestung" });
    const hand = await screen.findByRole("region", { name: "Waffe in der Hand" });
    expect(hand.textContent, "erst üben, dann führen").toContain("Wähle erst oben eine.");
    const spaten = within(screen.getByRole("region", { name: "Geübte Waffen" })).getByRole("button", { name: /^Spaten/ });
    expect(spaten.textContent, "die Attacke als Geübter").toContain("11 Attacke");
    // Beim Darüberfahren steht sie auch rechts, danach nicht mehr (W22).
    const rechts = within(screen.getByRole("complementary", { name: "Dein Charakter bisher" }));
    const zeile = () => rechts.queryByTitle(/^Vorschau/)?.textContent;
    await fireEvent.mouseEnter(spaten);
    expect(zeile()).toBe("Attacke (Spaten)11");
    await fireEvent.mouseLeave(spaten);
    expect(zeile()).toBeUndefined();
    await fireEvent.focus(spaten);
    expect(zeile()).toBe("Attacke (Spaten)11");
    await fireEvent.blur(spaten);
    await fireEvent.click(spaten);
    await waitFor(() => expect(B.gewaehlt(platte, "geuebt")).toEqual(["spaten"]));
    expect(within(hand).getByRole("button", { name: /^Spaten/ }).textContent).toContain("7 Attacke");
    await fireEvent.click(within(hand).getByRole("button", { name: /^Spaten/ }));
    await waitFor(() => expect(B.ausruestung(platte, "waffe")?.vorlage).toBe("spaten"));
    expect(hand.textContent).toContain("Braucht mindestens 12 Wuchs oder „Handschuhe“.");
    expect(hand.textContent).toContain("Schließt aus: alles aus „Schild“.");
  });
});

describe("Schilde", () => {
  const giessen = (zahl: number) => ({ id: "giessen", name: "Gießen", gruppe: "kampfwert", zahl, genau: String(zahl), teile: [], gedeckelt: null, uebernommen: false, vorteil: 0 });
  const regeln: kern.Regeleintrag[] = [
    { id: "deckel", liste: "schild", name: "Topfdeckel", felder: { Form: "rund", Kampftechnik: "Scheppern" } },
    { id: "t1", liste: "kampftechnik", name: "Scheppern", text: "Macht Krach.", bezug: ["deckel"], aktionsarten: ["reaktiv"] },
    { id: "regel-schildwechsel", liste: "regel", name: "Wechsel", aktionsarten: ["neben"] },
  ];
  beforeEach(() => void vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ listen: [], eintraege: [...eintraege, ...regeln], verlauf: [], vorhanden: [], verdraengt: [], entwurf: { eintraege: [], entfernt: [], notiz: "" } }));

  it("zeigen im Assistenten Kampftechnik und Wert, ohne und mit Schild", async () => {
    const o = await kern.liesBogen(ID);
    vi.mocked(kern.liesBogen).mockResolvedValue({ ...o, kampf: { ...o.kampf, schilde: { "": giessen(9), deckel: giessen(12) } } });
    render(Bogenassistent, { id: ID, anfang: "ausruestung" });
    const deckel = await screen.findByRole("button", { name: /^Topfdeckel/ });
    expect(deckel.textContent).toMatch(/Topfdeckel\s*Kampftechnik Scheppern · Form rund\s*12 Gießen/);
    const rechts = screen.getByRole("complementary", { name: "Dein Charakter bisher" });
    expect(rechts.textContent).toMatch(/Gießen ohne Schild\s*9\s*Gießen mit Schild\s*–/);
    await fireEvent.mouseEnter(deckel);
    expect(rechts.textContent).toMatch(/Gießen ohne Schild\s*9\s*Gießen mit Schild\s*12/);
    expect(screen.getByRole("group", { name: "Zu deiner Wahl: Schild" }).textContent).toMatch(/Scheppern \(.+\): Macht Krach\./);
    await fireEvent.mouseLeave(deckel);
    expect(rechts.textContent).toMatch(/Gießen mit Schild\s*–/);
  });

  it("legt man am Bogen mit einem Klick an und ab, ohne sie zu verlieren", async () => {
    platte.gegenstaende = [{ id: "a", art: "schild", vorlage: "deckel", name: "Topfdeckel", angelegt: true }, { id: "b", art: "schild", vorlage: "", name: "Brett" }];
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Topfdeckel ablegen" }));
    await waitFor(() => expect(platte.gegenstaende?.map((g) => !!g.angelegt)).toEqual([false, false]));
    expect(screen.getAllByText("im Kampf: Nebenaktion")).toHaveLength(2);
    await fireEvent.click(await screen.findByRole("button", { name: "Brett ausrüsten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Topfdeckel ausrüsten" }));
    await waitFor(() => expect(platte.gegenstaende?.map((g) => !!g.angelegt), "immer nur einer").toEqual([true, false]));
  });
});

describe("Resistenzen, Immunitäten und Schwächen (0.6.6)", () => {
  it("lassen sich eintragen, ändern und wegnehmen", async () => {
    platte = rosa({ schutz: [{ id: "s1", art: "schwaeche", name: "Hagel" }] });
    render(Bogenseite, { id: ID });
    await fireEvent.click(await screen.findByRole("button", { name: "Resistenz, Immunität oder Schwäche eintragen" }));
    await fireEvent.change(screen.getByLabelText("Was"), { target: { value: "immunitaet" } });
    await fireEvent.input(screen.getByLabelText("Wogegen"), { target: { value: " Läuse " } });
    await fireEvent.click(knopf("Eintragen"));
    await waitFor(() => expect(platte.schutz?.map((s) => [s.art, s.name])).toEqual([["schwaeche", "Hagel"], ["immunitaet", "Läuse"]]));
    await fireEvent.click(await screen.findByRole("button", { name: "Schwäche: Hagel. Ändern" }));
    await fireEvent.input(screen.getByLabelText("Woher oder wie genau (freiwillig)"), { target: { value: "nur im Mai" } });
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(platte.schutz?.[0].text).toBe("nur im Mai"));
    await fireEvent.click(await screen.findByRole("button", { name: "Schwäche: Hagel, nur im Mai. Ändern" }));
    await fireEvent.click(knopf("Wegnehmen"));
    await waitFor(() => expect(platte.schutz?.map((s) => s.name)).toEqual(["Läuse"]));
  });
});

describe("Die Abarbeitungsliste (0.6.6)", () => {
  const punkt = (id: string, mehr: Partial<kern.Bogenpruefpunkt> = {}): kern.Bogenpruefpunkt => ({ id, gruppe: "Zauber", name: "Gießguss", frage: "Element nur vermutet.", feld: "Q5", ...mehr });
  const karte: kern.Karteikarte = { id: ID, name: "Rosa", art: "charakter", bild: "", level: 0, volk: "", unterklasse: "", besitzer: "spielleitung", geaendert: 1, problem: null, offen: 3 };
  beforeEach(() => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte, { ...karte, id: "bogen00002", name: "Fertig", offen: 0 }]);
    platte = rosa({
      faehigkeiten: [{ id: "z1", art: "zauber", name: "Gießguss", text: "Macht nass", aktionsarten: ["haupt"], kosten: [{ vorrat: "mana", menge: 8 }] }, { id: "z2", art: "zauber", name: "Verwelkt", aktionsarten: ["neben"] }],
      pruefliste: [punkt("p1", { zu: "z1" }), punkt("p2", { zu: "z2", name: "Verwelkt", frage: "Durchgestrichen. Gilt er noch?" }), punkt("p3", { gruppe: "Volk", name: "Kürbisse", frage: "nicht in den Regeln" })],
    });
  });
  it("ändert das Vermutete, hakt ab und nimmt weg", async () => {
    render(Seite, { seite: "abarbeitungsliste" });
    await screen.findByText(/3 Punkte in einem Bogen/);
    await fireEvent.change((await screen.findAllByLabelText("Aktionsart"))[0], { target: { value: "neben" } });
    const kosten = screen.getAllByLabelText("Kosten")[0];
    await fireEvent.input(kosten, { target: { value: "viel" } });
    expect((knopf("Gießguss: passt so") as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.input(kosten, { target: { value: "6" } });
    await fireEvent.click(knopf("Gießguss: passt so"));
    await waitFor(() => expect(platte.pruefliste?.map((p) => p.id)).toEqual(["p2", "p3"]));
    expect(platte.faehigkeiten?.[0]).toMatchObject({ aktionsarten: ["neben"], kosten: [{ vorrat: "mana", menge: 6 }], text: "Macht nass" });
    await fireEvent.click(await screen.findByRole("button", { name: "Verwelkt vom Bogen nehmen" }));
    await waitFor(() => expect(platte.faehigkeiten?.map((f) => f.id)).toEqual(["z1"]));
    await fireEvent.click(await screen.findByRole("button", { name: "Kürbisse: erledigt" }));
    await waitFor(() => expect(platte.pruefliste).toEqual([]));
  });
  it("lässt alles auf einmal stehen, wie es ist", async () => {
    const vorher = platte.faehigkeiten;
    render(Seite, { seite: "abarbeitungsliste" });
    await fireEvent.click(await screen.findByRole("button", { name: "Alle passen so" }));
    await waitFor(() => expect(platte.pruefliste).toEqual([]));
    expect(platte.faehigkeiten).toEqual(vorher);
  });
});

describe("Ein alter Bogen", () => {
  const alt = () => rosa({ pruefliste: [{ id: "pruef-1", gruppe: "Volk", name: "Kürbisse", frage: "nicht in den Regeln", feld: "C4" }], seiten: [{ id: "s", art: "notiz", titel: "Nicht zugeordnet", text: "Gummistiefel" }], wahl: [{ id: "volk-C4", art: "volk", vorlage: "", name: "Kürbisse" }], uebernommen: [{ id: "alt-wuchs", ziel: "wuchs", zahl: 12, text: "12.0", quelle: "Rosa.xlsx, Feld H3" }] });
  it("wird erst gezeigt und dann angelegt", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([]);
    vi.mocked(kern.liesAltenBogen).mockResolvedValueOnce(null).mockResolvedValueOnce({ datei: "Rosa.xlsx", blatt: "Werte", bogen: alt(), erkannt: [{ gruppe: "Grundwerte", name: "Wuchs", wert: "12", feld: "H3" }], unklar: [{ gruppe: "Volk", name: "Kürbisse", wert: "nicht in den Regeln", feld: "C4" }], andere_blaetter: ["Regeln"] });
    vi.mocked(kern.legeAltenBogenAn).mockResolvedValue(auf(alt()));
    render(Charaktere);
    await waitFor(() => expect((knopf("Aus Excel einlesen") as HTMLButtonElement).disabled).toBe(false));
    await fireEvent.click(knopf("Aus Excel einlesen"));
    await waitFor(() => expect((knopf("Aus Excel einlesen") as HTMLButtonElement).disabled, "abgebrochen").toBe(false));
    expect(screen.queryByRole("dialog")).toBeNull();
    await fireEvent.click(knopf("Aus Excel einlesen"));
    const fenster = await screen.findByRole("dialog", { name: "Alter Bogen: Rosa" });
    expect(within(fenster).getByRole("region", { name: "Nicht eindeutig" }).textContent).toContain("Volk: Kürbisse");
    expect(within(fenster).getByRole("region", { name: "Notizen" }).textContent).toContain("Gummistiefel");
    expect(kern.legeAltenBogenAn).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Charakter anlegen"));
    await waitFor(() => expect(kern.legeAltenBogenAn).toHaveBeenCalledWith(alt()));
    await waitFor(() => expect(z.flaeche.zeige).toHaveBeenCalledWith(`bogen:${ID}`));
  });
  it("behält Namen, die die Regeln nicht kennen, und lässt jede Zahl ändern", async () => {
    platte = alt();
    render(Bogenseite, { id: ID });
    await screen.findByText(/Kürbisse, noch keine Klasse/);
    expect(screen.queryByText(/Noch offen/)).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Wuchs: 12. Herkunft zeigen" }));
    const fenster = within(screen.getByRole("dialog"));
    fenster.getByText(/Rosa.xlsx, Feld H3/);
    await fireEvent.input(fenster.getByLabelText("Neue Zahl"), { target: { value: "13" } });
    await fireEvent.click(fenster.getByRole("button", { name: "Ändern" }));
    await waitFor(() => expect(platte.uebernommen?.[0].zahl).toBe(13));
    await fireEvent.click(fenster.getByRole("button", { name: "Von der App rechnen lassen" }));
    await waitFor(() => expect(platte.uebernommen).toEqual([]));
  });
});

describe("Alle Charaktere", () => {
  const karte = (mehr: Partial<kern.Karteikarte> = {}): kern.Karteikarte => ({ id: ID, name: "Rosa", art: "charakter", bild: "", level: 0, volk: "rueben", unterklasse: "rosen", besitzer: "spielleitung", geaendert: 1, problem: null, ...mehr });
  it("trennt Charaktere und Baukasten, kopiert und fragt vor dem Papierkorb", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte(), karte({ id: "B2", name: "Probe", art: "baukasten" }), karte({ id: "B3", problem: "Kaputt." })]);
    vi.mocked(kern.kopiereBogen).mockResolvedValue(auf(rosa({ name: "Rosa (Kopie)" })));
    render(Charaktere);
    const kasten = await screen.findByRole("region", { name: "Baukasten" });
    await within(kasten).findByText("Probe");
    expect(await screen.findAllByText("Rüben, Gärtner · Rosenfreund")).toHaveLength(2);
    expect(screen.getByText(/Kaputt\./)).toBeTruthy();
    await fireEvent.click(knopf("Rosa kopieren"));
    await waitFor(() => expect(kern.kopiereBogen).toHaveBeenCalledWith(ID, "Rosa (Kopie)"));
    await waitFor(() => expect((knopf("Rosa kopieren") as HTMLButtonElement).disabled).toBe(false));
    await fireEvent.click(knopf("Rosa in den Papierkorb"));
    expect(kern.wirfBogenWeg).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Ja"));
    await waitFor(() => expect(kern.wirfBogenWeg).toHaveBeenCalledWith(ID));
  });

  it("nennt vor dem Löschen eines Spielercharakters Besitzer und Folge (0.6.16)", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte(), karte({ id: "B2", name: "Tinka", besitzer: "k1" })]);
    vi.mocked(kern.ladeKonten).mockResolvedValue({ konten: [{ kennung: "k1", name: "bena", anzeigename: "Bena", geloescht: null }], gruppen: [] } as never);
    render(Charaktere);
    await within(await screen.findByRole("region", { name: "Bena" })).findByText("Tinka");
    await fireEvent.click(knopf("Tinka in den Papierkorb"));
    screen.getByText("Er gehört Bena und verschwindet auch dort. In den Papierkorb?");
    await fireEvent.click(knopf("Nein"));
    await fireEvent.click(knopf("Rosa in den Papierkorb"));
    screen.getByText("In den Papierkorb?");
    expect(kern.wirfBogenWeg).not.toHaveBeenCalled();
  });

  it("trennt nach Spielern, hängt um und blendet in der Leiste aus", async () => {
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte(), karte({ id: "B2", name: "Tinka", besitzer: "k1" }), karte({ id: "B3", name: "Alt", besitzer: "weg" })]);
    vi.mocked(kern.ladeKonten).mockResolvedValue({ konten: [{ kennung: "k1", name: "bena", anzeigename: "Bena", geloescht: null }], gruppen: [] } as never);
    vi.mocked(kern.haengeBogenUm).mockResolvedValue(auf(rosa()));
    render(Charaktere);
    await within(await screen.findByRole("region", { name: "Bena" })).findByText("Tinka");
    within(screen.getByRole("region", { name: "Gelöschtes Konto" })).getByText("Alt");
    await fireEvent.change(screen.getByLabelText("Wem gehört Rosa"), { target: { value: "k1" } });
    await waitFor(() => expect(kern.haengeBogenUm).toHaveBeenCalledWith(ID, "k1"));
    render(PenPaperLeiste);
    const leiste = screen.getByRole("navigation");
    within(leiste).getByText(/Sterne setzt du unter/);
    await fireEvent.click(screen.getByRole("button", { name: "Stern für Tinka" }));
    expect(z.setzeBogenstern).toHaveBeenCalledWith("B2", true);
    cleanup();
    z.bogensterne = [ID];
    render(PenPaperLeiste);
    within(screen.getByRole("navigation")).getByRole("button", { name: "Rosa" });
    expect(screen.queryByRole("button", { name: "Tinka" })).toBeNull();
    expect(screen.queryByText(/Sterne setzt du unter/)).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Charaktere in der Leiste" }));
    expect(screen.queryByRole("button", { name: "Rosa" })).toBeNull();
    z.bogensterne = [];
  });
  it("blendet bei Spielern in der Leiste aus wie bisher", async () => {
    z.darfRegeln = false;
    setzeBogenansicht({ zu: false });
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte({ besitzer: "k1" }), karte({ id: "B2", name: "Tinka", besitzer: "k1" })]);
    render(PenPaperLeiste);
    await fireEvent.click(await screen.findByRole("button", { name: "Tinka in der Leiste ausblenden" }));
    expect(screen.queryByRole("button", { name: "Tinka" })).toBeNull();
    screen.getByText("1 ausgeblendet");
    expect(liesBogenansicht().versteckt).toEqual(["B2"]);
  });

  it("zeigt einem Spieler seine Charaktere ohne alles, was der Spielleitung gehört", async () => {
    z.darfRegeln = false;
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte({ besitzer: "k1" })]);
    render(Charaktere);
    render(PenPaperLeiste);
    await screen.findByRole("button", { name: "Rosa kopieren" });
    expect(screen.queryByLabelText("Wem gehört Rosa")).toBeNull();
    for (const n of ["Rechenprobe", "Regeln ändern"]) expect(screen.queryByRole("button", { name: n })).toBeNull();
    knopf("Regelbuch");
    knopf("Meine Regeln");
    expect(kern.ladeKonten).not.toHaveBeenCalled();
    for (const seite of ["regelwerk-probe", "regelwerk-aendern"]) {
      const { container, unmount } = render(Seite, { seite, titel: "" } as never);
      expect(container.textContent).not.toContain("Rübe");
      unmount();
    }
  });

  it("nennt einem Spieler nur, was gerade zur Wahl steht", async () => {
    z.darfRegeln = false;
    vi.mocked(kern.ladeBoegen).mockResolvedValue([karte()]);
    render(Spielerregeln);
    await fireEvent.click(await screen.findByRole("button", { name: "Was gerade zur Wahl steht" }));
    await screen.findByText("Gärtner");
    expect(screen.queryByText("Bohnen"), "das Volk ist schon gewählt").toBeNull();
    expect(screen.queryByText("Jäten"), "keine Kampfkunst frei").toBeNull();
    await fireEvent.click(knopf("Was mein Charakter kann"));
    await screen.findByText("Rüben");
  });

  it("zeigt niemandem etwas, der nicht hineindarf", () => {
    z.darfPenPaper = false;
    for (const seite of ["charaktere", `bogen:${ID}`, `bogenassistent:${ID}`]) {
      const { unmount } = render(Seite, { seite, titel: "" } as never);
      expect(document.querySelector(".bogenstil")).toBeNull();
      unmount();
    }
    expect(kern.liesBogen).not.toHaveBeenCalled();
    expect(kern.ladeBoegen).not.toHaveBeenCalled();
    z.darfPenPaper = true;
  });
});
