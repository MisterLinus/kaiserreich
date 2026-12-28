// Der Arbeitsbereich „Pen & Paper“ (0.6.1). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(),
  speichereRegelentwurf: vi.fn(() => Promise.resolve()),
  pruefeRegeln: vi.fn(),
  sichereRegeldatei: vi.fn(),
  uebernimmRegeln: vi.fn(),
  liesRegeldatei: vi.fn(),
  holeRegelfassung: vi.fn(),
  erledigeVerdraengte: vi.fn(),
  rechneProbefigur: vi.fn(),
  setzeOeffentlich: vi.fn(),
  verbindeArtikel: vi.fn(),
  sucheImWiki: vi.fn(),
}));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: true, bereiche: [] as unknown[], flaeche: { zeige: vi.fn(), aktiveSeite: "regelwerk" }, verlassePenPaper: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import PenPaperLeiste from "../src/rahmen/PenPaperLeiste.svelte";
import Regelprobe from "../src/seiten/Regelprobe.svelte";
import Regelseite from "../src/seiten/Regelseite.svelte";
import Regelverwaltung from "../src/seiten/Regelverwaltung.svelte";
import Seite from "../src/seiten/Seite.svelte";
import * as kern from "../src/lib/kern";
import { regelbuch } from "../src/lib/regelbuch.svelte";
import { Zustand } from "../src/lib/zustand.svelte";

const leer = { eintraege: [], entfernt: [], notiz: "" };
const stand = (mehr: Partial<kern.Regelstand> = {}): kern.Regelstand => ({
  listen: [{ id: "grundwert", titel: "Grundwerte" }, { id: "volk", titel: "Völker" }, { id: "kampfkunst", titel: "Kampfkünste" }],
  eintraege: [
    { id: "wuchs", liste: "grundwert", name: "Wuchs" },
    { id: "rueben", liste: "volk", name: "Rüben", text: "Leben im Beet", wirkungen: [{ art: "plus", ziel: "wuchs", wert: 2, ab_level: 5 }] },
    { id: "bohnen", liste: "volk", name: "Bohnen", nicht_waehlbar: true },
    { id: "ranke", liste: "kampfkunst", name: "Ranke", bezug: ["rueben"], text: "Hält im Beet fest" },
  ],
  verlauf: [{ id: "f2", am: 2000, geaendert: 1, notiz: "Zweite" }, { id: "f1", am: 1000, geaendert: 4 }],
  vorhanden: ["f1", "f2"],
  verdraengt: [],
  entwurf: leer,
  ...mehr,
});
const pruefung = (mehr: Partial<kern.Regelpruefung> = {}): kern.Regelpruefung => ({ befunde: [], aenderungen: [], betroffen: [], charaktere: 0, unlesbar: 0, stand: "abc", ...mehr });
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });

beforeEach(() => {
  vi.clearAllMocks();
  regelbuch.vergiss();
  regelbuch.liste = "volk";
  z.darfPenPaper = true;
  z.darfRegeln = true;
  z.bereiche = [];
  z.flaeche.aktiveSeite = "regelwerk";
  vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand());
  vi.mocked(kern.speichereRegelentwurf).mockResolvedValue();
});

describe("Regelwerk", () => {
  it("zeigt einen Eintrag mit allem, was dazugehört, und sucht über die Listen", async () => {
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: /^Rüben/ }));
    expect(screen.getAllByText("Leben im Beet").length).toBeTruthy();
    expect(screen.getByText("Ab Level 5: Wuchs +2")).toBeTruthy();
    await fireEvent.click(knopf("Ranke"));
    expect(regelbuch.liste).toBe("kampfkunst");
    expect(screen.getByRole("heading", { name: "Ranke" })).toBeTruthy();
    await fireEvent.input(screen.getByLabelText("Suchen"), { target: { value: "beet" } });
    expect(knopf("Völker (1)")).toBeTruthy();
  });

  it("legt Änderungen nur in den Entwurf", async () => {
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: /^Rüben/ }));
    await fireEvent.click(knopf("Ändern"));
    const merken = () => knopf("In den Entwurf") as HTMLButtonElement;
    expect(merken().disabled, "ohne Änderung gibt es nichts zu merken").toBe(true);
    await fireEvent.input(screen.getByLabelText("Zahl"), { target: { value: "2,5" } });
    await fireEvent.click(merken());
    await waitFor(() => expect(kern.speichereRegelentwurf).toHaveBeenCalledOnce());
    const [entwurf] = vi.mocked(kern.speichereRegelentwurf).mock.calls[0];
    expect(entwurf.eintraege).toEqual([{ ...stand().eintraege[1], wirkungen: [{ art: "plus", ziel: "wuchs", wert: "5/2", ab_level: 5 }] }]);
    expect(kern.uebernimmRegeln).not.toHaveBeenCalled();
    expect(await screen.findByText("Ab Level 5: Wuchs +2,5")).toBeTruthy();
    expect(screen.getByText("geändert")).toBeTruthy();
  });

  it("ist für Spieler ein Regelbuch mit allen Kapiteln, aber ohne Knöpfe zum Ändern", async () => {
    z.darfRegeln = false;
    regelbuch.liste = "";
    const mehr: kern.Regeleintrag[] = [
      { id: "s1", liste: "sammelseite", name: "Im Beet", bezug: ["r1", "r2"] },
      { id: "r1", liste: "regel", name: "Gießen", text: "Hacke: Lockert den Boden", aktionsarten: ["haupt"], felder: { Farben: "Hacke: haupt" } },
      { id: "r2", liste: "regel", name: "Ernten", text: "Erst im Herbst" },
      { id: "f1", liste: "faehigkeit", name: "Tiefe Wurzeln", bezug: ["rueben"], text: "Halten bei Sturm" },
    ];
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand({ eintraege: [...stand().eintraege, ...mehr], listen: [...stand().listen, { id: "sammelseite", titel: "Sammelseiten" }, { id: "regel", titel: "Regeln" }, { id: "faehigkeit", titel: "Fähigkeiten" }] }));
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: /^Im Beet/ }));
    const begriff = await screen.findByText("Hacke");
    expect(begriff.dataset.ton).toBe("haupt");
    screen.getByText("Erst im Herbst");
    expect(screen.queryByText("Hacke: haupt"), "die Farbangabe selbst steht nirgends").toBeNull();
    for (const n of ["Ändern", "Löschen", "Mit Wikiartikeln verbinden", /^Neuer Eintrag/]) expect(screen.queryByRole("button", { name: n })).toBeNull();
    await fireEvent.click(knopf("Alle Kapitel"));
    await fireEvent.click(await screen.findByRole("button", { name: /^Völker/ }));
    await fireEvent.click(await screen.findByRole("button", { name: /^Rüben/ }));
    screen.getByText("Halten bei Sturm");
    await fireEvent.click(knopf("Alle Kapitel"));
    await fireEvent.input(screen.getByLabelText("Suchen"), { target: { value: "sturm" } });
    await screen.findByRole("button", { name: /^Tiefe Wurzeln/ });
  });

  it("macht Zauber erst auf Wunsch öffentlich", async () => {
    regelbuch.liste = "zauber";
    const zauber = (mehr = {}) => stand({ listen: [{ id: "zauber", titel: "Zauber" }], eintraege: [{ id: "z1", liste: "zauber", name: "Regenguss", text: "Alles wird nass", ...mehr }] });
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(zauber());
    vi.mocked(kern.setzeOeffentlich).mockResolvedValue(zauber({ oeffentlich: true }));
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: /^Regenguss/ }));
    screen.getByText("nur du");
    await fireEvent.click(screen.getByRole("switch", { name: /^Öffentlich/ }));
    expect(kern.setzeOeffentlich).toHaveBeenCalledWith(["z1"], true);
    await waitFor(() => expect(screen.queryByText("nur du")).toBeNull());
  });

  it("verbindet, was genau so heißt, schlägt Ähnliches vor und braucht immer die Bestätigung", async () => {
    z.bereiche = [{ id: "w1", art: "welt", name: "Garten" }];
    const kurz = (kennung: string, titel: string) => ({ artikel: { kennung, titel, unter: null } });
    vi.mocked(kern.sucheImWiki).mockImplementation(async (_, a) => ({ treffer: a.text === "Rüben" ? [kurz("a1", "Rüben"), kurz("a2", "Rübenkrieg"), kurz("a3", "rüben")] : [], gesamt: 0 }) as never);
    vi.mocked(kern.verbindeArtikel).mockResolvedValue(stand());
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: "Mit Wikiartikeln verbinden" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Einen verbinden" }));
    expect(kern.verbindeArtikel).toHaveBeenCalledWith({ rueben: "w1/a1" });
  });

  it("schlägt Mehrzahl mit Haken und Namensteile ohne Haken vor (0.6.6)", async () => {
    z.bereiche = [{ id: "w1", art: "welt", name: "Garten" }];
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ ...stand(), eintraege: [{ id: "rabe", liste: "volk", name: "Rabe" }, { id: "moor", liste: "volk", name: "Moorwicht" }, { id: "x", liste: "volk", name: "Unbekannt" }] } as never);
    const titel = ["Raben", "Rabenkrieg", "Wichte"];
    vi.mocked(kern.sucheImWiki).mockImplementation(async (_, a) => ({ treffer: titel.filter((t) => t.toLowerCase().includes(a.text.toLowerCase())).map((t) => ({ artikel: { kennung: t, titel: t, unter: null } })), gesamt: 0 }) as never);
    vi.mocked(kern.verbindeArtikel).mockResolvedValue(stand());
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: "Mit Wikiartikeln verbinden" }));
    const teil = (await screen.findByText("zu „Wichte“")).closest("label")!.querySelector("input")!;
    expect(teil.checked).toBe(false);
    await screen.findByText("Ohne passenden Artikel: 1");
    await fireEvent.click(await screen.findByRole("button", { name: "Einen verbinden" }));
    expect(kern.verbindeArtikel).toHaveBeenCalledWith({ rabe: "w1/Raben" });
  });

  it("filtert Zauber nach Element und Aktionsart und Klassenkombinationen nach Klasse (0.6.11)", async () => {
    const mehr = [
      { id: "tau", liste: "element", name: "Tau" },
      { id: "reif", liste: "element", name: "Reif", bezug: ["tau"] },
      { id: "staub", liste: "element", name: "Staub" },
      { id: "z1", liste: "zauber", name: "Regenguss", element: "tau", aktionsarten: ["haupt"], oeffentlich: true },
      { id: "z2", liste: "zauber", name: "Raureif", element: "reif", aktionsarten: ["neben"], oeffentlich: true },
      { id: "z3", liste: "zauber", name: "Staubwolke", element: "staub", aktionsarten: ["haupt", "reaktiv"], oeffentlich: true },
      { id: "kl1", liste: "klasse", name: "Gärtner" },
      { id: "kl2", liste: "klasse", name: "Imker" },
      { id: "kl3", liste: "klasse", name: "Müller" },
      { id: "ko1", liste: "kombination", name: "Honiggarten", bezug: ["kl1", "kl2"] },
      { id: "ko2", liste: "kombination", name: "Mehlbeet", bezug: ["kl1", "kl3"] },
      { id: "ko3", liste: "kombination", name: "Wabenmühle", bezug: ["kl2", "kl3"] },
    ];
    const listen = [...stand().listen, { id: "zauber", titel: "Zauber" }, { id: "kombination", titel: "Klassenkombinationen" }, { id: "element", titel: "Elemente" }];
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ ...stand(), listen, eintraege: [...stand().eintraege, ...mehr] } as never);
    render(Regelseite);
    await screen.findByRole("button", { name: "Zurück zur vorherigen Seite" });
    const namen = (liste: string) => within(screen.getByRole("region", { name: liste })).getAllByRole("button").map((k) => k.querySelector(".name")?.textContent);
    regelbuch.liste = "zauber";
    await waitFor(() => expect(namen("Zauber")).toEqual(["Regenguss", "Raureif", "Staubwolke"]));
    // Ein Unterelement zählt zu seinem Element.
    await fireEvent.change(screen.getByLabelText("Element"), { target: { value: "tau" } });
    expect(namen("Zauber")).toEqual(["Regenguss", "Raureif"]);
    const filter = within(screen.getByRole("group", { name: "Nach Aktionsart filtern" }));
    await fireEvent.click(filter.getByRole("button", { name: "Nebenaktion" }));
    expect(namen("Zauber"), "Element und Aktionsart zusammen").toEqual(["Raureif"]);
    await fireEvent.change(screen.getByLabelText("Element"), { target: { value: "" } });
    await fireEvent.click(filter.getByRole("button", { name: "Reaktivaktion" }));
    expect(namen("Zauber"), "mehrere Aktionsarten zeigen alles, was eine davon ist").toEqual(["Raureif", "Staubwolke"]);

    regelbuch.liste = "kombination";
    await waitFor(() => expect(namen("Klassenkombinationen")).toHaveLength(3));
    expect(screen.queryByRole("group", { name: "Nach Aktionsart filtern" })).toBeNull();
    await fireEvent.change(screen.getByLabelText("Klasse"), { target: { value: "kl2" } });
    expect(namen("Klassenkombinationen")).toEqual(["Honiggarten", "Wabenmühle"]);
    await fireEvent.change(screen.getByLabelText("mit"), { target: { value: "kl3" } });
    expect(namen("Klassenkombinationen")).toEqual(["Wabenmühle"]);
  });

  it("geht Schritt für Schritt zurück und trennt generische Kampfkünste (0.6.6)", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue({ ...stand(), eintraege: [...stand().eintraege, { id: "jaeten", liste: "kampfkunst", name: "Jäten", text: "Für jeden" }] } as never);
    render(Regelseite);
    const zurueck = await screen.findByRole("button", { name: "Zurück zur vorherigen Seite" });
    const orte = () => [regelbuch.liste, regelbuch.gewaehlt];
    const start = orte();
    await fireEvent.click(await screen.findByRole("button", { name: /^Rüben/ }));
    const zwei = orte();
    await fireEvent.click(knopf("Ranke"));
    expect(orte()).toEqual(["kampfkunst", "ranke"]);
    const rechts = screen.getByRole("region", { name: "Generische Kampfkünste" });
    expect(within(rechts).getAllByRole("button").map((k) => k.textContent)).toHaveLength(1);
    expect(within(screen.getByRole("region", { name: "Kampfkünste" })).queryByText("Jäten")).toBeNull();
    await fireEvent.click(within(rechts).getByRole("button"));
    expect(screen.getByRole("heading", { name: "Jäten" })).toBeTruthy();
    await fireEvent.click(zurueck);
    expect(orte()).toEqual(["kampfkunst", "ranke"]);
    await fireEvent.click(zurueck);
    expect(orte()).toEqual(zwei);
    await fireEvent.click(zurueck);
    expect(orte()).toEqual(start);
  });

  it("nimmt keine unlesbare Zahl an", async () => {
    render(Regelseite);
    await fireEvent.click(await screen.findByRole("button", { name: /^Rüben/ }));
    await fireEvent.click(knopf("Ändern"));
    await fireEvent.input(screen.getByLabelText("Zahl"), { target: { value: "viel" } });
    await fireEvent.click(knopf("In den Entwurf"));
    expect((await screen.findByRole("alert")).textContent).toContain("nicht lesen");
    expect(kern.speichereRegelentwurf).not.toHaveBeenCalled();
  });

  it("legt in jeder Liste einen neuen Eintrag an", async () => {
    render(Regelseite);
    await screen.findByRole("button", { name: /^Rüben/ });
    for (const liste of ["grundwert", "volk", "kampfkunst"]) {
      regelbuch.liste = liste;
      await fireEvent.click(await screen.findByRole("button", { name: `Neuer Eintrag in „${regelbuch.listentitel(liste)}“` }));
      await fireEvent.input(await screen.findByLabelText("Name"), { target: { value: `Neu ${liste}` } });
      await fireEvent.click(knopf("In den Entwurf"));
      await screen.findByRole("heading", { name: `Neu ${liste}` });
    }
    expect(regelbuch.entwurf.eintraege.map((e) => e.liste)).toEqual(["grundwert", "volk", "kampfkunst"]);
  });
});

describe("Regeln ändern", () => {
  const entwurf = { eintraege: [{ id: "rueben", liste: "volk", name: "Rüben", text: "Neu" }], entfernt: ["bohnen"], notiz: "" };

  it("übernimmt erst nach dem Prüfen und zeigt, wer betroffen ist", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand({ entwurf }));
    vi.mocked(kern.pruefeRegeln).mockResolvedValue(pruefung({ charaktere: 2, betroffen: [{ bogen: "b1", name: "Gärtnerin", kampagne: "", ruhestand: false, hinweise: [], probefigur: false, werte: [{ id: "wuchs", name: "Wuchs", alt: "10", neu: "8" }] }] }));
    vi.mocked(kern.uebernimmRegeln).mockResolvedValue(stand());
    render(Regelverwaltung);
    await screen.findByText("gelöscht");
    expect(screen.queryByRole("button", { name: "Übernehmen" })).toBeNull();
    await fireEvent.click(knopf("Prüfen"));
    expect(await screen.findByText("Gärtnerin")).toBeTruthy();
    expect(screen.getByText("Bei 1 von 2 ändert sich etwas:")).toBeTruthy();
    await fireEvent.click(knopf("Übernehmen"));
    expect(kern.uebernimmRegeln).toHaveBeenCalledWith(entwurf, "abc");
    expect(await screen.findByText(/Die Regeln gelten jetzt/)).toBeTruthy();
  });

  it("gruppiert nach Kampagne, nennt neue Hinweise und klappt den Ruhestand zu (0.6.16)", async () => {
    const wer = (name: string, mehr = {}) => ({ bogen: name, name, kampagne: "", ruhestand: false, hinweise: [] as string[], probefigur: false, werte: [{ id: "wuchs", name: "Wuchs", alt: "10", neu: "8" }], ...mehr });
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand({ entwurf }));
    vi.mocked(kern.pruefeRegeln).mockResolvedValue(pruefung({ charaktere: 9, betroffen: [wer("Frei"), wer("Zwei", { kampagne: "Wiese" }), wer("Eins", { kampagne: "Hochbeet", werte: [], hinweise: ["„Rüben“ ist nicht wählbar."] }), wer("Alt", { ruhestand: true, kampagne: "Wiese" })] }));
    render(Regelverwaltung);
    await fireEvent.click(await screen.findByRole("button", { name: "Prüfen" }));
    await screen.findByText("Eins");
    expect(screen.getAllByRole("heading", { level: 4 }).map((h) => h.textContent)).toEqual(["Kampagne Hochbeet", "Kampagne Wiese", "Ohne Kampagne"]);
    expect(screen.getByText(/Neu nach der Änderung: „Rüben“ ist nicht wählbar/)).toBeTruthy();
    expect(screen.getByText("Alt").closest("details")!.parentElement!.closest("details")!.open).toBe(false);
  });

  it("speichert den Entwurf als Regeldatei und meldet nichts, wenn man abbricht (0.6.16)", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand({ entwurf }));
    vi.mocked(kern.sichereRegeldatei).mockResolvedValueOnce(null).mockResolvedValueOnce("C:/x.json");
    render(Regelverwaltung);
    await fireEvent.click(await screen.findByRole("button", { name: "Als Regeldatei speichern …" }));
    await waitFor(() => expect((knopf("Prüfen") as HTMLButtonElement).disabled).toBe(false));
    expect(screen.queryByText(/ist gespeichert/)).toBeNull();
    await fireEvent.click(knopf("Als Regeldatei speichern …"));
    expect(await screen.findByText(/ist gespeichert/)).toBeTruthy();
    expect(kern.sichereRegeldatei).toHaveBeenLastCalledWith(entwurf);
  });

  it("sperrt das Übernehmen bei Fehlern und vergisst die Prüfung nach einer Änderung", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand({ entwurf }));
    vi.mocked(kern.pruefeRegeln).mockResolvedValue(pruefung({ befunde: [{ eintrag: "bohnen", name: "Bohnen", fehler: true, text: "Ein Charakter spielt noch damit." }] }));
    render(Regelverwaltung);
    await fireEvent.click(await screen.findByRole("button", { name: "Prüfen" }));
    expect(((await screen.findByRole("button", { name: "Übernehmen" })) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(knopf("Änderung an Bohnen verwerfen"));
    await waitFor(() => expect(screen.queryByRole("button", { name: "Übernehmen" })).toBeNull());
  });

  it("fragt, bevor eine frühere Fassung den Entwurf ersetzt", async () => {
    vi.mocked(kern.ladeRegelwerk).mockResolvedValue(stand({ entwurf }));
    vi.mocked(kern.holeRegelfassung).mockResolvedValue(stand());
    render(Regelverwaltung);
    await fireEvent.click(await screen.findByRole("button", { name: "Zurückholen" }));
    expect(kern.holeRegelfassung).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Trotzdem zurückholen"));
    expect(kern.holeRegelfassung).toHaveBeenCalledWith("f1");
  });
});

describe("Rechenprobe und Leiste", () => {
  it("nennt zu jeder Zahl ihre Teile", async () => {
    vi.mocked(kern.rechneProbefigur).mockResolvedValue({ level: 1, werte: [{ id: "wuchs", name: "Wuchs", gruppe: "", zahl: 12, genau: "11,5", teile: [{ text: "", quelle: "Rüben", zahl: "+2" }], gedeckelt: null, uebernommen: false, vorteil: 0 }], proben: [], budgets: [], merkmale: [], wahlen: [], startwuerfe: [], preise: {} });
    render(Regelprobe);
    const zeile = (await screen.findByText("Wuchs")).closest("li")!;
    expect(within(zeile).getByText("12")).toBeTruthy();
    expect(zeile.textContent).toContain("Rüben +2, genau 11,5");
  });

  it("führt mit einem Klick zurück ins Wiki", async () => {
    render(PenPaperLeiste);
    await fireEvent.click(knopf("Zurück zum Wiki"));
    expect(z.verlassePenPaper).toHaveBeenCalledOnce();
  });

  it("ein Spieler sieht auch in einem gemerkten Tab nichts davon", () => {
    z.darfPenPaper = false;
    for (const seite of ["regelwerk", "regelwerk-probe", "regelwerk-aendern", "regelwerk-vergleich"]) {
      const { unmount, container } = render(Seite, { seite });
      expect(container.textContent).toContain("Diese Seite gibt es nicht");
      unmount();
    }
    expect(kern.ladeRegelwerk).not.toHaveBeenCalled();
  });

  it("kehrt zu der Seite zurück, von der man kam", () => {
    const echt = new Zustand();
    echt.flaeche.zeige("a");
    echt.flaeche.oeffne("b");
    echt.flaeche.waehle(0, echt.flaeche.bereiche[0].tabs[0].nr);
    echt.oeffnePenPaper();
    echt.flaeche.zeige("regelwerk-probe");
    echt.verlassePenPaper();
    expect(echt.flaeche.aktiveSeite).toBe("a");
  });
});
