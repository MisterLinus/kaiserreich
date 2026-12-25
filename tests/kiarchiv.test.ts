// 0.5.0, Schritt 5: Posteingang und Archiv der Entscheidungen, in der
// Oberfläche. Was ins Archiv kommt und dort bleibt, prüfen die Rust-Tests.
// Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  ladeKiakte: vi.fn(),
  ladeKiauftraege: vi.fn(),
  ladeKientscheidungen: vi.fn(),
  nimmKivorschlagAn: vi.fn(),
  setzeKibescheid: vi.fn(),
  speichereKientscheidung: vi.fn(),
  sucheImWiki: vi.fn(),
}));

import { angefangene } from "../src/ansichten/ki/Entscheidungsformular.svelte";
import { vergissKientwuerfe } from "../src/ansichten/ki/entwurf.svelte";
import Posteingang from "../src/ansichten/ki/Posteingang.svelte";
import * as kern from "../src/lib/kern";
import type { Kiaktenansicht, Kiaktenzeile, Kiauftragsnachricht, Kibescheid, Kientscheidung, Kifund, Kifundstelle, Kivorschlag } from "../src/lib/kern";
import { artikelseite, kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const B = "bereich1";
const horcher = new Set<(n: kern.Nachricht<unknown>) => void>();
const sage = (n: Partial<Kiauftragsnachricht>) => horcher.forEach((h) => h({ von: "app", inhalt: { id: "akte00001", bereich: B, art: null, stufe: "fertig", ...n } }));

const stelle = (kennung: string, titel: string, ort: Kifundstelle["ort"] = "absatz"): Kifundstelle => ({ ort, kennung, titel, absatz: null, zitat: `Zitat aus ${titel}.`, abdruck: "x", geheim: false });
const fund = (nr: number, titel: string, mehr: Partial<Kifund> = {}): Kifund => ({
  nr, stufe: "widerspruch", titel, erklaerung: `Zwei Angaben zu ${titel}.`, stellen: [stelle("muehle0001", "Mühle"), stelle("bach000001", "Bach"), stelle("bach000001", "Bach", "angaben")], bescheid: "offen", bescheid_am: null, ...mehr,
});
const vorschlag = (nr: number, mehr: Partial<Kivorschlag> = {}): Kivorschlag => ({
  nr, fund: null, artikel: "muehle0001", titel: "Mühle", absatz: "st0001", alt: "Steht seit 1190.", neu: "Steht seit 1205.", grund: "Der Bach nennt 1205.", abdruck: "x", fassung: "f",
  offene_stelle: true, sah_geheimes: true, verdacht: [], verliert: 0, verliert_geheim: 0, bescheid: "offen", bescheid_am: null, ...mehr,
});
type Punkte = NonNullable<Kiaktenansicht["punkte"]>;
/** `punkte` kommt vom Kern. Ohne Angabe gilt der Bescheid am Fund oder am losen Vorschlag. */
const ansicht = (id: string, funde: Kifund[], vorschlaege: Kivorschlag[] = [], punkte?: Punkte): Kiaktenansicht => ({
  akte: {
    id, wunsch: { bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: "muehle0001" }, profil_name: "Wiki-Lektor", anbieter: "Claude", modell: "claude-sonnet-5-6", blick: "alles",
    begonnen: "2026-12-23T08:00:00Z", beendet: "2026-12-23T08:01:00Z", stand: "fertig", meldung: null, fehler: null, hoechstens: 1, kosten: 1, uebertragen: "gesendet",
    artikel: [{ kennung: "muehle0001", titel: "Mühle", grund: "geprueft", geheim: false, fassung: "f" }], ausgelassen: [], entscheidungen: [],
    bericht: { modell: "claude-sonnet-5-6", zusammenfassung: "", funde, vorschlaege, bilder: [], bauauftrag: null, verworfen: { stellen: 0, funde: 0, vorschlaege: 0 } },
  },
  unterbrochen: false,
  lagen: vorschlaege.map((v) => ({ nr: v.nr, lage: "offen", eintrag: null })),
  punkte: punkte ?? [...funde.map((f) => ({ was: "fund" as const, nr: f.nr, bescheid: f.bescheid })), ...vorschlaege.filter((v) => v.fund === null).map((v) => ({ was: "vorschlag" as const, nr: v.nr, bescheid: v.bescheid }))],
});
const zahl = (a: Kiaktenansicht, b: Kibescheid) => a.punkte!.filter((p) => p.bescheid === b).length;
const aktenzeile = (a: Kiaktenansicht, titel: string): Kiaktenzeile => ({
  id: a.akte.id, art: "widerspruch", profil: "wiki-lektor", profil_name: "Wiki-Lektor", titel, begonnen: a.akte.begonnen, beendet: a.akte.beendet, stand: "fertig", meldung: null, modell: "claude-sonnet-5-6", kosten: 1, hoechstens: 1,
  offen: zahl(a, "offen"), zurueckgestellt: zahl(a, "zurueckgestellt"),
});
/** Was im Kern liegt. */
let akten: Record<string, Kiaktenansicht> = {};
const lege = (...a: Kiaktenansicht[]) => (akten = { ...akten, ...Object.fromEntries(a.map((x) => [x.akte.id, x])) });

const entscheidung = (id: string, mehr: Partial<Kientscheidung> = {}): Kientscheidung => ({
  id, thema: "Baujahr der Mühle", entscheidung: "Sie steht seit 1190.", begruendung: "", weltjahr: null, artikel: ["muehle0001"], status: "gilt", sicht: "spielleiter", aus: null,
  erstellt: "2026-12-23T08:00:00Z", geaendert: "2026-12-23T08:00:00Z", ...mehr,
});
const archiviert = (...eintraege: Kientscheidung[]) => vi.mocked(kern.ladeKientscheidungen).mockResolvedValue({ eintraege, titel: { muehle0001: "Mühle", bach000001: "Bach" }, unlesbar: [] });

function zustand() {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  return z;
}
function oeffne(unter: string) {
  const z = zustand();
  return { z, ...render(MitSeite, { zustand: z, seite: kiseite(B, unter) }) };
}
const knopf = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const klick = (name: string | RegExp) => fireEvent.click(knopf(name));
const feld = (name: string) => screen.getByLabelText<HTMLInputElement>(name);
const schreibe = (name: string, value: string) => fireEvent.input(feld(name), { target: { value } });
const funde = () => screen.queryAllByRole("heading", { level: 3 }).map((h) => h.textContent!.replace(/^\s*Widerspruch\s*/, ""));

beforeEach(() => {
  vi.resetAllMocks();
  horcher.clear();
  angefangene.clear();
  vergissKientwuerfe();
  akten = {};
  vi.mocked(kern.hoere).mockImplementation((async (ereignis: string, wenn: (n: kern.Nachricht<unknown>) => void) => {
    if (ereignis === "kiauftrag") horcher.add(wenn);
    return () => horcher.delete(wenn);
  }) as unknown as typeof kern.hoere);
  vi.mocked(kern.ladeKiakte).mockImplementation(async (_, id) => akten[id]);
  vi.mocked(kern.ladeKiauftraege).mockImplementation(async () => ({ laufend: [], akten: Object.values(akten).map((a) => aktenzeile(a, `Titel ${a.akte.id}`)), unlesbar: [], bytes: 0 }));
  vi.mocked(kern.sucheImWiki).mockResolvedValue({ treffer: [], gesamt: 0 } as unknown as Awaited<ReturnType<typeof kern.sucheImWiki>>);
  archiviert();
});

describe("Posteingang", () => {
  it("sammelt offene Punkte aus allen Berichten und filtert Zurückgestelltes", async () => {
    lege(
      ansicht("akte00001", [fund(1, "Baujahr"), fund(2, "Besitzer", { bescheid: "zurueckgestellt" }), fund(3, "Name", { bescheid: "nicht_wichtig" })]),
      ansicht("akte00002", [], [vorschlag(1)]),
      ansicht("akte00003", [fund(1, "Erledigtes", { bescheid: "falsch_verstanden" })]),
    );
    const { z } = oeffne("posteingang");
    await screen.findByRole("region", { name: "Vorschlag für Mühle" });
    expect(funde()).toEqual(["Baujahr"]);
    expect(knopf("Offen (2)").getAttribute("aria-pressed")).toBe("true");
    expect(kern.ladeKiakte, "ein erledigter Bericht wird nicht geladen").not.toHaveBeenCalledWith(B, "akte00003");
    expect(screen.getAllByText(/Wiki-Lektor, Sonnet 5\.6, 23\.12\.2026/).length, "jeder nennt sein Modell").toBe(2);
    await klick("Zurückgestellt (1)");
    expect(funde()).toEqual(["Besitzer"]);
    await fireEvent.click(screen.getByRole("link", { name: "Zum Bericht" }));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00001"));
  });

  it("zeigt, was der Kern zählt, und rechnet nicht selbst", async () => {
    // Am Fund steht „offen“, zurückgestellt sind seine Vorschläge.
    lege(ansicht("akte00001", [fund(1, "Baujahr")], [vorschlag(1, { fund: 1, bescheid: "zurueckgestellt" })], [{ was: "fund", nr: 1, bescheid: "zurueckgestellt" }]));
    oeffne("posteingang");
    await waitFor(() => knopf("Offen (0)"));
    screen.getByText("Nichts offen.");
    await klick("Zurückgestellt (1)");
    expect(funde()).toEqual(["Baujahr"]);
    screen.getByRole("region", { name: "Vorschlag für Mühle" });
  });

  it("zeigt Widersprüche zuerst und Hinweise zuletzt, wie der Bericht", async () => {
    lege(ansicht("akte00001", [fund(1, "Kleinkram", { stufe: "hinweis" }), fund(2, "Offenes", { stufe: "unklar" }), fund(3, "Baujahr"), fund(4, "Besitzer")]));
    oeffne("posteingang");
    await screen.findByText(/Zwei Angaben zu Besitzer/);
    expect(screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent!.trim().split(/\s+/).join(" "))).toEqual(["Widerspruch Baujahr", "Widerspruch Besitzer", "Unklar Offenes", "Hinweis Kleinkram"]);
  });

  it("behält den Filter, wenn man einen Bericht öffnet und zurückgeht", async () => {
    lege(ansicht("akte00001", [fund(1, "Baujahr"), fund(2, "Besitzer", { bescheid: "zurueckgestellt" })]));
    const { unmount } = oeffne("posteingang");
    await screen.findByText(/Zwei Angaben zu Baujahr/);
    await klick("Zurückgestellt (1)");
    unmount();
    oeffne("posteingang");
    await screen.findByText(/Zwei Angaben zu Besitzer/);
    expect(knopf("Zurückgestellt (1)").getAttribute("aria-pressed")).toBe("true");
  });

  it("behält eine angefangene Entscheidung, wenn der Fund nebenbei erledigt wird", async () => {
    const [f, v] = [fund(1, "Baujahr"), vorschlag(1, { fund: 1 })];
    lege(ansicht("akte00001", [f], [v]));
    vi.mocked(kern.nimmKivorschlagAn).mockImplementation(async () => {
      const neu = ansicht("akte00001", [f], [v], [{ was: "fund", nr: 1, bescheid: "entschieden" }]);
      lege({ ...neu, lagen: [{ nr: 1, lage: "angenommen", eintrag: "eintrag000001" }] });
      return { art: "angenommen", eintrag: "eintrag000001" };
    });
    const { unmount } = oeffne("posteingang");
    await screen.findByRole("heading", { level: 3 });
    await klick("Fund „Baujahr“ ablehnen");
    await klick("Als endgültige Entscheidung speichern");
    await waitFor(() => feld("Entscheidung"));
    await schreibe("Entscheidung", "MEIN TEXT");
    await klick("Vorschlag für „Mühle“ annehmen");
    await waitFor(() => knopf("Offen (0)"));
    screen.getByText("Fund erledigt");
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
    // Auch wenn man die Seite verlässt und wiederkommt.
    unmount();
    const { unmount: weg } = oeffne("posteingang");
    await waitFor(() => expect(feld("Entscheidung").value).toBe("MEIN TEXT"));
    weg();
    oeffne("bericht-akte00001");
    await waitFor(() => expect(feld("Entscheidung").value).toBe("MEIN TEXT"));
    await klick("Abbrechen");
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Verwerfen" }));
    expect(screen.queryByRole("group", { name: "Eintrag für das Archiv" })).toBeNull();
    // Ohne Formular bleibt davon eine Zeile (0.5.8).
    screen.getByRole("button", { name: "Baujahr Vorschlag angenommen", expanded: false });
  });

  it("behält eine angefangene Entscheidung zum Vorschlag, wenn der ganze Fund abgelehnt wird", async () => {
    lege(ansicht("akte00001", [fund(1, "Baujahr")], [vorschlag(1, { fund: 1 })]));
    oeffne("posteingang");
    await screen.findByRole("heading", { level: 3 });
    await klick("Vorschlag für „Mühle“ ablehnen");
    await klick("Als endgültige Entscheidung speichern");
    await waitFor(() => feld("Entscheidung"));
    await schreibe("Entscheidung", "MEIN TEXT");
    vi.mocked(kern.setzeKibescheid).mockImplementation(async () => (lege(ansicht("akte00001", [fund(1, "Baujahr", { bescheid: "nicht_wichtig" })], [vorschlag(1, { fund: 1 })])), akten.akte00001));
    await klick("Fund „Baujahr“ ablehnen");
    await klick("Nicht wichtig");
    await waitFor(() => knopf("Offen (0)"));
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
  });

  it("nimmt Erledigtes heraus und gibt den Fokus an den nächsten Punkt, am Ende an die Überschrift", async () => {
    lege(ansicht("akte00001", [fund(1, "Baujahr"), fund(2, "Besitzer")]));
    oeffne("posteingang");
    await screen.findByText(/Zwei Angaben zu Besitzer/);
    for (const [titel, rest] of [["Baujahr", 1], ["Besitzer", 0]] as const) {
      const jetzt = akten.akte00001.akte.bericht!.funde.map((f) => (f.titel === titel ? { ...f, bescheid: "nicht_wichtig" as const } : f));
      vi.mocked(kern.setzeKibescheid).mockImplementation(async () => (lege(ansicht("akte00001", jetzt)), akten.akte00001));
      knopf(`Fund „${titel}“ ablehnen`).focus();
      await klick(`Fund „${titel}“ ablehnen`);
      await waitFor(() => expect(document.activeElement?.textContent).toBe("Das ist beabsichtigt"));
      knopf("Nicht wichtig").focus();
      await klick("Nicht wichtig");
      await waitFor(() => knopf(`Offen (${rest})`));
      await waitFor(() => expect(document.activeElement).toBe(rest ? document.querySelector("[data-punkt]") : screen.getByRole("heading", { level: 1 })));
    }
    screen.getByText("Nichts offen.");
  });

  it("nimmt einen Vorschlag an Ort und Stelle an und lädt alle Berichte neu", async () => {
    lege(ansicht("akte00001", [], [vorschlag(1)]), ansicht("akte00002", [fund(1, "Baujahr")]));
    vi.mocked(kern.nimmKivorschlagAn).mockImplementation(async () => {
      lege(ansicht("akte00001", [], [vorschlag(1)], [{ was: "vorschlag", nr: 1, bescheid: "entschieden" }]));
      return { art: "angenommen", eintrag: "eintrag000001" };
    });
    oeffne("posteingang");
    await screen.findByRole("heading", { level: 3 });
    vi.mocked(kern.ladeKiakte).mockClear();
    await klick("Vorschlag für „Mühle“ annehmen");
    await waitFor(() => knopf("Offen (1)"));
    expect(screen.queryByRole("region", { name: "Vorschlag für Mühle" })).toBeNull();
    // Dieselbe Stelle kann in einem anderen Bericht vorkommen.
    await waitFor(() => expect(vi.mocked(kern.ladeKiakte).mock.calls.map((c) => c[1])).toEqual(["akte00001", "akte00002"]));
  });

  it("lädt nach einer Nachricht nur, was neu ist, und behält angefangenen Text", async () => {
    lege(ansicht("akte00001", [], [vorschlag(1)]));
    oeffne("posteingang");
    await screen.findByRole("region", { name: "Vorschlag für Mühle" });
    await klick("Vorschlag für „Mühle“ bearbeiten");
    await schreibe("Dein Text für die ganze Stelle", "MEIN TEXT");
    vi.mocked(kern.ladeKiakte).mockClear();
    sage({ id: "akte00009", bereich: "fremd0001" });
    lege(ansicht("akte00002", [fund(1, "Baujahr")]));
    sage({ id: "akte00002" });
    await screen.findByRole("heading", { level: 3 });
    expect(vi.mocked(kern.ladeKiakte).mock.calls).toEqual([[B, "akte00002"]]);
    expect(feld("Dein Text für die ganze Stelle").value).toBe("MEIN TEXT");
  });

  it("verliert keinen Bericht, wenn mitten im Laden eine Nachricht kommt", async () => {
    lege(ansicht("akte00001", [fund(1, "Baujahr")]), ansicht("akte00002", [fund(1, "Besitzer")]), ansicht("akte00003", [fund(1, "Name")]));
    let los = () => {};
    vi.mocked(kern.ladeKiakte).mockImplementationOnce((_, id) => new Promise((r) => (los = () => r(akten[id]))));
    oeffne("posteingang");
    await waitFor(() => expect(kern.ladeKiakte).toHaveBeenCalledTimes(1));
    screen.getByText("Die Berichte werden geladen …");
    sage({ id: "akte00003" });
    await waitFor(() => expect(funde()).toEqual(["Baujahr", "Besitzer", "Name"]));
    // Die ältere Antwort kommt nach einem neuen Bescheid an und zählt nicht mehr.
    los();
    await tick();
    expect(funde()).toEqual(["Baujahr", "Besitzer", "Name"]);
  });

  it("nennt Berichte, die sich nicht laden lassen, und zeigt die übrigen", async () => {
    lege(ansicht("akte00001", [fund(1, "Baujahr")]), ansicht("akte00002", [fund(1, "Besitzer")]));
    vi.mocked(kern.ladeKiakte).mockImplementation(async (_, id) => (id === "akte00001" ? Promise.reject("Datei beschädigt.") : akten[id]));
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: Object.values(akten).map((a) => aktenzeile(a, "Mühle")), unlesbar: ["kaputt.json"], bytes: 0 });
    oeffne("posteingang");
    await screen.findByText(/Widersprüche suchen: Mühle lässt sich nicht laden\. Datei beschädigt\./);
    await waitFor(() => expect(funde()).toEqual(["Besitzer"]));
    screen.getByText(/Diese Berichte lassen sich nicht lesen: kaputt\.json/);
  });

  it("lädt nach, wenn man in den Tab zurückkommt, und zeigt einen Fehler der Liste", async () => {
    vi.mocked(kern.ladeKiauftraege).mockRejectedValueOnce("Gesperrt.");
    const z = zustand();
    const tab = z.flaeche.aktiverTab().nr;
    render(MitKomponente, { props: { zustand: z, komponente: Posteingang, eigenschaften: { bereich: B } }, context: new Map([["tab", tab]]) });
    await screen.findByText(/Gesperrt\./);
    z.flaeche.oeffne(artikelseite(B, "muehle0001"));
    await tick();
    lege(ansicht("akte00001", [fund(1, "Baujahr")]));
    z.flaeche.waehle(0, tab);
    await waitFor(() => expect(funde()).toEqual(["Baujahr"]));
    expect(screen.queryByText(/Gesperrt\./)).toBeNull();
  });
});

describe("Ablehnen mit Entscheidung", () => {
  const F = "Fund „Baujahr“";
  const punkt = { akte: "akte00001", was: "fund", nr: 1 } as const;
  async function bericht(f = fund(1, "Baujahr"), v: Kivorschlag[] = []) {
    lege(ansicht("akte00001", [f], v));
    const da = oeffne("bericht-akte00001");
    await screen.findByRole("heading", { level: 3 });
    return da;
  }

  it("schlägt bei „Das ist beabsichtigt“ einen geheimen Eintrag vor, der sofort gespeichert werden kann", async () => {
    const { z } = await bericht();
    await klick(`${F} ablehnen`);
    await klick("Das ist beabsichtigt");
    expect(kern.setzeKibescheid, "erst das Formular").not.toHaveBeenCalled();
    expect(document.activeElement).toBe(feld("Entscheidung"));
    expect(screen.getByRole<HTMLInputElement>("switch", { name: /In der Welt öffentlich bekannt/ }).checked).toBe(false);
    screen.getByText("Nur dann darf sie in Aufträge für offene Stellen.");
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht("akte00001", [fund(1, "Baujahr", { bescheid: "beabsichtigt" })]));
    await klick("Entscheidung speichern");
    expect(kern.setzeKibescheid).toHaveBeenCalledExactlyOnceWith(B, punkt, "beabsichtigt", {
      id: null, thema: "Baujahr", entscheidung: "Das ist beabsichtigt: Zwei Angaben zu Baujahr.", begruendung: "", weltjahr: null, artikel: ["muehle0001", "bach000001"], status: "gilt", sicht: "spielleiter", aus: punkt,
    });
    await fireEvent.click(await screen.findByRole("button", { name: "Baujahr Abgelehnt: Das ist beabsichtigt" }));
    expect(angefangene.size).toBe(0);
    expect(z.notiz).toBe("Die Entscheidung steht im Archiv.");
    await klick("Zum Archiv");
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "entscheidungen"));
  });

  it("verlangt bei der endgültigen Entscheidung einen eigenen Text und schickt alle Angaben mit", async () => {
    await bericht();
    await klick(`${F} ablehnen`);
    await klick("Als endgültige Entscheidung speichern");
    const speichern = () => knopf("Entscheidung speichern");
    expect(speichern().disabled).toBe(true);
    await schreibe("Entscheidung", "  Es gilt 1190. ");
    expect(speichern().disabled).toBe(false);
    await schreibe("Thema", " ");
    expect(speichern().disabled).toBe(true);
    await schreibe("Thema", "Alter der Mühle");
    await schreibe("Weltjahr", "bald");
    screen.getByText("Das Weltjahr ist eine ganze Zahl, zum Beispiel 1252.");
    expect(speichern().disabled).toBe(true);
    await schreibe("Weltjahr", "-12");
    await schreibe("Begründung", "Steht in der Chronik.");
    await klick("„Bach“ weglassen");
    expect(screen.queryByText("Ohne Artikel geht diese Entscheidung nie mit.")).toBeNull();
    await klick("„Mühle“ weglassen");
    screen.getByText("Ohne Artikel geht diese Entscheidung nie mit.");
    vi.mocked(kern.sucheImWiki).mockResolvedValue({ treffer: [{ artikel: { kennung: "turm000001", titel: "Turm" } }], gesamt: 1 } as unknown as Awaited<ReturnType<typeof kern.sucheImWiki>>);
    await schreibe("Artikel dazunehmen", "Tu");
    await fireEvent.click(await screen.findByRole("option", { name: "Turm" }));
    await fireEvent.click(screen.getByRole("switch"));
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht("akte00001", [fund(1, "Baujahr", { bescheid: "entschieden" })]));
    await klick("Entscheidung speichern");
    expect(kern.setzeKibescheid).toHaveBeenCalledExactlyOnceWith(B, punkt, "entschieden", {
      id: null, thema: "Alter der Mühle", entscheidung: "Es gilt 1190.", begruendung: "Steht in der Chronik.", weltjahr: -12, artikel: ["turm000001"], status: "gilt", sicht: "alle", aus: punkt,
    });
    await screen.findByText("Abgelehnt: Als endgültige Entscheidung gespeichert");
  });

  it("legt mit den anderen Gründen nie einen Eintrag an", async () => {
    await bericht();
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht("akte00001", [fund(1, "Baujahr")]));
    for (const [wort, grund] of [["Falsch verstanden", "falsch_verstanden"], ["Ändere ich selbst", "aendere_selbst"], ["Nicht wichtig", "nicht_wichtig"]]) {
      await klick(`${F} ablehnen`);
      await klick(wort);
      expect(vi.mocked(kern.setzeKibescheid).mock.lastCall, "ohne Entwurf").toEqual([B, punkt, grund]);
      await waitFor(() => knopf(`${F} ablehnen`));
    }
    await klick(`${F} später entscheiden`);
    expect(vi.mocked(kern.setzeKibescheid).mock.lastCall).toEqual([B, punkt, "zurueckgestellt"]);
    expect(screen.queryByRole("group", { name: "Eintrag für das Archiv" })).toBeNull();
  });

  it("nimmt bei einem Vorschlag den Fund als Thema und seinen Artikel zuerst", async () => {
    await bericht(fund(1, "Baujahr", { stellen: [stelle("bach000001", "Bach"), stelle("eintrag00001", "Tore", "entscheidung")] }), [vorschlag(4, { fund: 1 })]);
    await klick("Vorschlag für „Mühle“ ablehnen");
    await klick("Das ist beabsichtigt");
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(akten.akte00001);
    await klick("Entscheidung speichern");
    const [, was, , entwurf] = vi.mocked(kern.setzeKibescheid).mock.lastCall!;
    expect([was.was, was.nr, entwurf!.thema, entwurf!.artikel], "eine Entscheidung ist kein Artikel").toEqual(["vorschlag", 4, "Baujahr", ["muehle0001", "bach000001"]]);
  });

  it("behält den Text nach einem Fehler und beim Wechsel der Seite, verwirft ihn nur nach Rückfrage", async () => {
    vi.mocked(kern.setzeKibescheid).mockRejectedValue("Die Platte ist voll.");
    const { unmount } = await bericht();
    await klick(`${F} ablehnen`);
    await klick("Als endgültige Entscheidung speichern");
    await schreibe("Entscheidung", "MEIN TEXT");
    await klick("Entscheidung speichern");
    await screen.findByText(/Die Platte ist voll\./);
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
    unmount();
    await bericht();
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
    await klick("Abbrechen");
    const frage = () => screen.getByRole("alertdialog");
    await fireEvent.click(within(frage()).getByRole("button", { name: "Weiter bearbeiten" }));
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
    await klick("Abbrechen");
    await fireEvent.click(within(frage()).getByRole("button", { name: "Verwerfen" }));
    // Wieder bei den Gründen. Ohne eigenen Text fragt niemand.
    await klick("Als endgültige Entscheidung speichern");
    expect(feld("Entscheidung").value).toBe("");
    await klick("Abbrechen");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    knopf("Nicht wichtig");
  });

  it("füllt das Formular mit der Entscheidung, die zu dem Punkt schon gilt", async () => {
    const alt = entscheidung("eintrag00001", { thema: "Alter", entscheidung: "MEIN TEXT", begruendung: "Chronik.", weltjahr: 1190, artikel: ["muehle0001", "weg0000001"], sicht: "alle", aus: punkt });
    archiviert(entscheidung("eintrag00003", { aus: { ...punkt, nr: 2 } }), entscheidung("eintrag00002", { status: "aufgehoben", aus: punkt }), alt);
    await bericht();
    await klick(`${F} ablehnen`);
    await klick("Das ist beabsichtigt");
    await screen.findByText("Zu diesem Punkt gilt schon eine Entscheidung im Archiv. Du änderst sie hier.");
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
    screen.getByText(/Gelöschter Artikel/);
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht("akte00001", [fund(1, "Baujahr", { bescheid: "beabsichtigt" })]));
    await klick("Entscheidung speichern");
    const { erstellt: _e, geaendert, ...entwurf } = alt;
    expect(kern.setzeKibescheid).toHaveBeenCalledExactlyOnceWith(B, punkt, "beabsichtigt", { ...entwurf, fassung: geaendert });
  });

  it("öffnet kein leeres Formular, wenn sich das Archiv nicht laden lässt", async () => {
    vi.mocked(kern.ladeKientscheidungen).mockRejectedValue("Gesperrt.");
    await bericht();
    await klick(`${F} ablehnen`);
    await klick("Das ist beabsichtigt");
    await screen.findByText(/Gesperrt\./);
    expect(screen.queryByRole("group", { name: "Eintrag für das Archiv" })).toBeNull();
  });

  it("klappt die Angaben auf, solange das Weltjahr nicht stimmt, und beschriftet die Artikel", async () => {
    const { unmount } = await bericht();
    await klick(`${F} ablehnen`);
    await klick("Das ist beabsichtigt");
    const angaben = () => screen.getByText(/^Begründung, Weltjahr, Artikel/).closest("details")!;
    await waitFor(() => expect(angaben().open).toBe(false));
    for (const t of ["Artikel", "Artikel dazunehmen"]) expect(within(angaben()).getByText(t).tagName).toBe("SPAN");
    await schreibe("Weltjahr", "1252 n. Chr.");
    unmount();
    await bericht();
    await waitFor(() => expect(angaben().open).toBe(true));
  });

  it("sagt beim Wiederöffnen, dass die Entscheidung weiter gilt", async () => {
    const { z } = await bericht(fund(1, "Baujahr", { bescheid: "beabsichtigt" }));
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht("akte00001", [fund(1, "Baujahr")]));
    await klick("Baujahr Abgelehnt: Das ist beabsichtigt");
    await klick(`${F} wieder öffnen`);
    await waitFor(() => knopf(`${F} ablehnen`));
    expect(z.notiz).toBe("Wieder offen. Die Entscheidung im Archiv gilt weiter.");
  });

  it("führt von einer Entscheidung als Fundstelle ins Archiv", async () => {
    const { z } = await bericht(fund(1, "Tore", { stellen: [stelle("eintrag00001", "Tore von Ebrunn", "entscheidung"), stelle("muehle0001", "Mühle")] }));
    await fireEvent.click(screen.getByRole("link", { name: "„Tore von Ebrunn“" }));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "entscheidungen"));
  });
});

describe("Archiv", () => {
  const themen = () => screen.queryAllByRole("heading", { level: 3 }).map((h) => h.textContent);

  it("zeigt Geltendes und Aufgehobenes getrennt, mit Artikeln und Bericht", async () => {
    archiviert(
      entscheidung("eintrag00001", { weltjahr: 1190, begruendung: "Chronik.", artikel: ["muehle0001", "weg0000001"], aus: { akte: "akte00001", was: "fund", nr: 1 } }),
      entscheidung("eintrag00002", { thema: "Tore", status: "aufgehoben", sicht: "alle", artikel: [] }),
    );
    const { z } = oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    const [eins, zwei] = screen.getAllByRole("listitem");
    for (const t of ["Geheim", "Sie steht seit 1190.", "Begründung: Chronik.", "Weltjahr 1190.", "Gelöschter Artikel"]) expect(eins.textContent).toContain(t);
    expect(within(screen.getByRole("region", { name: "Aufgehoben" })).getByRole("listitem")).toBe(zwei);
    for (const t of ["Öffentlich bekannt", "Ohne Artikel geht diese Entscheidung nie mit."]) expect(zwei.textContent).toContain(t);
    await fireEvent.click(screen.getByRole("link", { name: "Zum Bericht" }));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00001"));
  });

  it("sucht in Text und Titeln der Artikel", async () => {
    archiviert(entscheidung("eintrag00001"), entscheidung("eintrag00002", { thema: "Tore", entscheidung: "Es sind drei.", artikel: ["bach000001"] }));
    oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    for (const [suche, soll] of [["BACH", ["Tore"]], ["steht  mühle", ["Baujahr der Mühle"]], ["steht bach", []], ["", ["Baujahr der Mühle", "Tore"]]] as const) {
      await schreibe("Suchen", suche);
      expect(themen(), suche).toEqual(soll);
      expect(!!screen.queryByText("Keine Entscheidung passt zu deiner Suche.")).toBe(!soll.length);
    }
  });

  it("bearbeitet einen Eintrag und behält, was das Formular nicht zeigt", async () => {
    const aus = { akte: "akte00001", was: "fund", nr: 1 } as const;
    const alt = entscheidung("eintrag00001", { status: "aufgehoben", sicht: "alle", weltjahr: 1190, aus });
    archiviert(alt);
    oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Aufgehoben" });
    await klick("„Baujahr der Mühle“ bearbeiten");
    expect(document.activeElement).toBe(feld("Entscheidung"));
    await schreibe("Entscheidung", "Sie steht seit 1191.");
    const { erstellt: _e, geaendert: _g, ...entwurf } = { ...alt, entscheidung: "Sie steht seit 1191." };
    vi.mocked(kern.speichereKientscheidung).mockRejectedValueOnce("Die Platte ist voll.");
    await klick("Entscheidung speichern");
    await screen.findByText(/Die Platte ist voll\./);
    expect(feld("Entscheidung").value).toBe("Sie steht seit 1191.");
    vi.mocked(kern.speichereKientscheidung).mockResolvedValue({ ...alt, ...entwurf });
    archiviert({ ...alt, ...entwurf, geaendert: "2026-12-23T09:00:00Z" });
    await klick("Entscheidung speichern");
    expect(kern.speichereKientscheidung).toHaveBeenLastCalledWith(B, { ...entwurf, fassung: alt.geaendert });
    await screen.findByText("Sie steht seit 1191.");
    expect(screen.queryByRole("group", { name: "Eintrag für das Archiv" })).toBeNull();
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("listitem")));
  });

  it("hebt auf und lässt wieder gelten, gelöscht wird nichts", async () => {
    const alt = entscheidung("eintrag00001");
    archiviert(alt);
    oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    archiviert({ ...alt, status: "aufgehoben" });
    await klick("„Baujahr der Mühle“ aufheben");
    const { erstellt: _e, geaendert: _g, ...entwurf } = alt;
    expect(kern.speichereKientscheidung).toHaveBeenLastCalledWith(B, { ...entwurf, status: "aufgehoben", fassung: alt.geaendert });
    await screen.findByRole("region", { name: "Aufgehoben" });
    await klick("„Baujahr der Mühle“ wieder gelten lassen");
    expect(kern.speichereKientscheidung).toHaveBeenLastCalledWith(B, { ...entwurf, fassung: alt.geaendert });
    expect(screen.queryByRole("button", { name: /löschen/i })).toBeNull();
  });

  it("lädt neu, wenn „Aufheben“ auf einer veralteten Liste stand", async () => {
    archiviert(entscheidung("eintrag00001"));
    oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    archiviert(entscheidung("eintrag00001", { entscheidung: "Anders.", geaendert: "2026-12-23T09:00:00Z" }));
    vi.mocked(kern.speichereKientscheidung).mockRejectedValueOnce("Inzwischen anderswo geändert.");
    await klick("„Baujahr der Mühle“ aufheben");
    await screen.findByText("Anders.");
    screen.getByText(/Inzwischen anderswo geändert\./);
  });

  it("behält die Suche, wenn man einen Artikel öffnet und zurückgeht", async () => {
    archiviert(entscheidung("eintrag00001"), entscheidung("eintrag00002", { thema: "Tore", entscheidung: "Es sind drei.", artikel: [] }));
    const { unmount } = oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    await schreibe("Suchen", "Tore");
    unmount();
    oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    expect([feld("Suchen").value, themen()]).toEqual(["Tore", ["Tore"]]);
  });

  it("warnt, wenn der Eintrag beim Bearbeiten anderswo geändert wurde, und behält den Text", async () => {
    archiviert(entscheidung("eintrag00001"));
    oeffne("entscheidungen");
    await screen.findByRole("region", { name: "Gilt" });
    await klick("„Baujahr der Mühle“ bearbeiten");
    await schreibe("Entscheidung", "MEIN TEXT");
    await schreibe("Suchen", "passt nirgends");
    archiviert(entscheidung("eintrag00001", { entscheidung: "Anders.", geaendert: "2026-12-23T09:00:00Z" }));
    sage({ id: "entscheidungen", bereich: "fremd0001" });
    expect(kern.ladeKientscheidungen).toHaveBeenCalledTimes(1);
    sage({ id: "entscheidungen" });
    await screen.findByText(/inzwischen anderswo geändert\. Speicherst du, gilt dein Text\./);
    expect(feld("Entscheidung").value).toBe("MEIN TEXT");
  });

  it("sagt, was leer, unlesbar oder gescheitert ist", async () => {
    const leer = oeffne("entscheidungen");
    await screen.findByText(/^Noch gibt es keine Entscheidung\./);
    leer.unmount();
    vi.mocked(kern.ladeKientscheidungen).mockResolvedValue({ eintraege: [], titel: {}, unlesbar: ["kaputt.json"] });
    const kaputt = oeffne("entscheidungen");
    await screen.findByText(/Diese Einträge lassen sich nicht lesen: kaputt\.json/);
    expect(screen.queryByText(/^Noch gibt es keine/)).toBeNull();
    kaputt.unmount();
    vi.mocked(kern.ladeKientscheidungen).mockRejectedValue("Gesperrt.");
    oeffne("entscheidungen");
    await screen.findByText(/Gesperrt\./);
  });
});

it("zeigt Spielern weder Posteingang noch Archiv", () => {
  for (const unter of ["posteingang", "entscheidungen"]) {
    const z = zustand();
    z.rolle = "spieler" as Zustand["rolle"];
    const { unmount } = render(MitSeite, { zustand: z, seite: kiseite(B, unter) });
    screen.getByText("Diese Seite gibt es nur für die Spielleitung.");
    unmount();
  }
  expect(kern.ladeKiauftraege).not.toHaveBeenCalled();
  expect(kern.ladeKientscheidungen).not.toHaveBeenCalled();
});
