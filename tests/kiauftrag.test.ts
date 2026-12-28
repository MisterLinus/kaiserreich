// 0.5.0, Schritt 3: Aufträge an die KI, ihre Berichte und die Messung in der
// Oberfläche. Was gesendet wird, prüfen die Rust-Tests. Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, onTestFinished, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  ladeKivorschau: vi.fn(),
  starteKiauftrag: vi.fn(),
  brichKiauftragAb: vi.fn(),
  ladeKistand: vi.fn(),
  ladeKiauftraege: vi.fn(),
  ladeKiakte: vi.fn(),
  messeKi: vi.fn(),
  ladeKimessstand: vi.fn(),
  ladeArtikelansicht: vi.fn(),
}));

import Auftragsdialog from "../src/ansichten/ki/Auftragsdialog.svelte";
import Messung from "../src/ansichten/ki/Messung.svelte";
import { auszug, meldeEnde, modellname, ohneZiele } from "../src/ansichten/ki/texte";
import Rueckfrage from "../src/ansichten/Rueckfrage.svelte";
import Ungespeichertfrage from "../src/ansichten/Ungespeichertfrage.svelte";
import * as kern from "../src/lib/kern";
import type { Kiakte, Kiaktenzeile, Kiauftragsnachricht, Kifund, Kimessbericht, Kivorschau, Kivorschlag } from "../src/lib/kern";
import { imBereich, schubInBereich } from "../src/lib/imbereich";
import { EINSTELLUNGEN } from "../src/lib/seiten";
import { ungespeichert } from "../src/lib/ungespeichert.svelte";
import { artikelseite, kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const D = 1_000_000_000;
const B = "bereich1";
const horcher = new Set<(n: kern.Nachricht<unknown>) => void>();
const sage = (n: Partial<Kiauftragsnachricht>) => horcher.forEach((h) => h({ von: "app", inhalt: { id: "akte00001", bereich: B, art: "widerspruch", ...n } }));

const vorschau: Kivorschau = {
  anbieter: "Claude",
  modell: "claude-sonnet-5-6",
  profil_name: "Wiki-Lektor",
  blick: "alles",
  artikel: [
    { kennung: "muehle0001", titel: "Mühle", grund: "geprueft", geheim: false, fassung: "a" },
    { kennung: "bund000001", titel: "Der stille Bund", grund: "verweis", geheim: true, fassung: "b" },
  ],
  mit_geheimem: 1,
  bilder: 0,
  entscheidungen: 2,
  zurueckgehalten: [],
  unlesbar: 0,
  beschaedigt: 0,
  doppelt: 0,
  ausgelassen: [
    { kennung: "bach000001", titel: "Bach", warum: "zu_teuer" },
    { kennung: "steg000001", titel: "Steg", warum: "unlesbar" },
  ],
  hoechstens: D / 5,
  abdruck: "abc",
  hindernis: null,
};
const fund = (nr: number, stufe: Kifund["stufe"], titel: string): Kifund => ({
  nr,
  stufe,
  titel,
  erklaerung: "Siehe [Bund](artikel:bund000001). <b>fett</b>",
  stellen: [{ ort: "absatz", kennung: "muehle0001", titel: "Mühle", absatz: "st0001", zitat: "steht seit 1190", abdruck: "x", geheim: false }],
  bescheid: "offen",
  bescheid_am: null,
});
const vorschlag = (nr: number): Kivorschlag => ({
  nr, fund: null, artikel: "muehle0001", titel: "Mühle", absatz: null, alt: "Alt", neu: "Neu", grund: "", abdruck: "", fassung: "",
  offene_stelle: true, sah_geheimes: false, verdacht: [], verliert: 0, verliert_geheim: 0, bescheid: "offen", bescheid_am: null,
});
const akte = (mehr: Partial<Kiakte> = {}): Kiakte => ({
  id: "akte00001",
  wunsch: { bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: "muehle0001" },
  profil_name: "Wiki-Lektor",
  anbieter: "Claude",
  modell: "claude-sonnet-5-6",
  blick: "alles",
  begonnen: "2026-12-22T18:00:00Z",
  beendet: "2026-12-22T18:01:00Z",
  stand: "fertig",
  meldung: null,
  fehler: null,
  hoechstens: D / 5,
  kosten: D / 10,
  uebertragen: "gesendet",
  artikel: vorschau.artikel,
  ausgelassen: [],
  entscheidungen: [],
  bericht: { modell: "claude-opus-5-6", zusammenfassung: "Zwei Dinge.", funde: [fund(1, "hinweis", "Kleinigkeit"), fund(2, "widerspruch", "Baujahr")], vorschlaege: [], bilder: [], bauauftrag: null, verworfen: { stellen: 2, funde: 1, vorschlaege: 0 } },
  ...mehr,
});
const zeile = (mehr: Partial<Kiaktenzeile> = {}): Kiaktenzeile => ({
  id: "akte00001", art: "widerspruch", profil: "wiki-lektor", profil_name: "Wiki-Lektor", titel: "Mühle", begonnen: "2026-12-22T18:00:00Z", beendet: null,
  stand: "fertig", meldung: null, modell: "claude-sonnet-5-6", kosten: D / 10, hoechstens: D / 5, offen: 2, zurueckgestellt: 0, ...mehr,
});
const messbericht: Kimessbericht = {
  format: 5, wann: "2026-12-22T18:00:00Z", modelle: ["claude-sonnet-5-6"], vollstaendig: true, treffer: [1, 2, 3, 4, 5, 6, 7, 8], verfehlt: [9, 10], verfehlt_titel: ["Wem die Grube gehört", "Baujahr der Brücke"],
  fehlalarme: ["Pell Straub"], fehlalarme_mehrfach: 1, unklar: 2, hinweise: 1, verworfen: 0, viele_stellen: [],
  auftraege: [{ titel: "Ebrunn", modell: "claude-sonnet-5-6", artikel: vorschau.artikel, uebertragen: "gesendet", funde: 1, fehlen: 0, texte: [{ feld: "Zusammenfassung", text: "Ein Widerspruch in Ebrunn.", grund: null }] }],
  kosten: D / 4, k8: true, k22: true, k16: "selbst_lesen",
};
const messvorschau = { anbieter: "Claude", modell: "claude-sonnet-5-6", auftraege: 5, artikel: 40, mit_geheimem: 4, hoechstens: D / 2, erster_hoechstens: D / 10, einzeln: [{ titel: "Ebrunn", artikel: vorschau.artikel }], abdruck: "mess" };

const kistand: kern.Kistand = {
  schluessel: "WXYZ", unlesbar: false, modelle: [], preisstand: "2026-12-22", testfrage: "Wie viele Monate hat ein Jahr?",
  kosten: { limits: { monat: 20 * D, auftrag: D }, verbraucht: 0, reserviert: 0, frei: 20 * D, hinweis: null, eintraege: [] }, profile: {}, hoechstes_monatslimit: 20 * D, hoechstes_auftragslimit: D,
};

const knopf = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
function zustand() {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  return z;
}
function dialog(z = zustand(), wunsch: Partial<kern.Kiwunsch> = { artikel: "muehle0001" }) {
  const onschliessen = vi.fn();
  render(MitKomponente, { zustand: z, komponente: Auftragsdialog, eigenschaften: { bereich: B, wunsch, onschliessen } });
  return { z, onschliessen };
}

beforeEach(() => {
  vi.clearAllMocks();
  horcher.clear();
  vi.mocked(kern.hoere).mockImplementation((async (ereignis: string, wenn: (n: kern.Nachricht<unknown>) => void) => {
    if (ereignis === "kiauftrag") horcher.add(wenn);
    return () => horcher.delete(wenn);
  }) as unknown as typeof kern.hoere);
  vi.mocked(kern.ladeKistand).mockResolvedValue(kistand);
  vi.mocked(kern.ladeKivorschau).mockResolvedValue(vorschau);
  vi.mocked(kern.starteKiauftrag).mockResolvedValue("akte00001");
  vi.mocked(kern.brichKiauftragAb).mockResolvedValue(undefined);
  vi.mocked(kern.ladeKiakte).mockResolvedValue({ akte: akte(), unterbrochen: false, lagen: [] });
  vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [zeile()], unlesbar: [], bytes: 3 * 1024 * 1024 });
  vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 3 * D, vorschau: messvorschau, berichte: [] });
});

describe("zeigt vor dem Start Anbieter, Artikel, Geheimes und Höchstkosten", () => {
  it("bei einem Auftrag", async () => {
    dialog();
    expect((await screen.findByTestId("kivorschau")).textContent!.trim()).toBe("Geht an Claude (Sonnet 5.6): 2 Artikel, davon 1 mit Geheimem, höchstens 0,20\u00a0$.");
    screen.getByText("Diese Artikel gehen mit");
    const zeilen = screen.getAllByRole("listitem", { hidden: true }).map((l) => l.textContent!.replace(/\s+/g, " ").trim());
    expect(zeilen).toEqual(["Mühle wird geprüft", "Der stille Bund darauf verweist der Artikel mit Geheimem"]);
    screen.getByText("Dazu 2 Entscheidungen aus deinem Archiv.");
    screen.getByText("Zu teuer geworden, deshalb nicht dabei: Bach");
    screen.getByText("Nicht lesbar, deshalb nicht dabei: Steg");
    expect(kern.starteKiauftrag, "gesendet wird erst mit „Starten“").not.toHaveBeenCalled();
  });

  it("bei der Messung", async () => {
    render(Messung, { schluessel: true });
    expect((await screen.findByTestId("messung-vorschau")).textContent).toBe("Geht an Claude (Sonnet 5.6): 5 Aufträge mit zusammen 40 Artikeln, davon 4 mit Geheimem, höchstens 0,50\u00a0$.");
    // Auch hier steht vorher da, welche Artikel mitgehen.
    const einzeln = within(screen.getByTestId("messung-einzeln"));
    einzeln.getByText("Ebrunn: 2 Artikel, davon 1 mit Geheimem");
    expect(einzeln.getAllByRole("listitem", { hidden: true }).map((l) => l.textContent!.replace(/\s+/g, " ").trim())).toEqual(["Mühle wird geprüft", "Der stille Bund darauf verweist der Artikel mit Geheimem"]);
    expect(kern.messeKi).not.toHaveBeenCalled();
  });
});

describe("Auftrag geben", () => {
  it("startet mit dem Abdruck der Vorschau und meldet das Ende, auch nach dem Schließen", async () => {
    const { z, onschliessen } = dialog();
    await screen.findByTestId("kivorschau");
    // Das Ende kommt hier schneller als die Antwort auf den Start.
    vi.mocked(kern.starteKiauftrag).mockImplementation(async () => {
      sage({ stufe: "unterwegs" });
      sage({ id: "anderer01", stufe: "fertig" });
      sage({ stufe: "fertig" });
      return "akte00001";
    });
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(onschliessen).toHaveBeenCalled());
    expect(kern.starteKiauftrag).toHaveBeenCalledWith({ bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: "muehle0001" }, "abc");
    expect(z.notiz).toBe("Der Bericht zu „Mühle“ ist da.");
    expect(z.notizZiel!.text).toBe("Bericht öffnen");
    z.notizZiel!.tu();
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00001"));
    expect(horcher.size, "hört danach nicht weiter zu").toBe(0);
  });

  it("sagt Spielern nichts vom Ende", async () => {
    const { z, onschliessen } = dialog();
    await screen.findByTestId("kivorschau");
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(onschliessen).toHaveBeenCalled());
    z.rolle = "spieler";
    z.notiz = null;
    sage({ stufe: "fertig" });
    expect(z.notiz).toBeNull();
  });

  it("meldet ein schlechtes Ende nicht als Erfolg, auch nicht, wenn die Platte hakt", async () => {
    const { z, onschliessen } = dialog();
    await screen.findByTestId("kivorschau");
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(onschliessen).toHaveBeenCalled());
    expect(z.notizArt).toBe("erfolg");
    sage({ stufe: "wartet_auf_platte" });
    expect([z.notizArt, z.notiz]).toEqual(["fehler", "Der Bericht zu „Mühle“ lässt sich gerade nicht speichern."]);
    sage({ stufe: "gescheitert" });
    expect([z.notizArt, z.notiz]).toEqual(["fehler", "Der Auftrag zu „Mühle“ ist gescheitert."]);
    z.melde("Rückgängig");
    expect(z.notizArt, "danach wieder wie sonst").toBe("erfolg");
    const { z: y } = dialog();
    await waitFor(() => expect(screen.getAllByTestId("kivorschau")).toHaveLength(2));
    await fireEvent.click(screen.getAllByRole("button", { name: "Starten" })[1]);
    await waitFor(() => expect(y.notiz).toMatch(/läuft/));
    sage({ stufe: "abgebrochen" });
    expect([y.notizArt, y.notiz]).toEqual(["info", "Der Auftrag zu „Mühle“ ist abgebrochen."]);
  });

  it("lässt die Meldungen anderer Aufträge stehen, wenn ein Bericht an der Platte hakt", () => {
    const z = zustand();
    for (const [id, titel] of [["bach000001", "Bach"], ["muehle0001", "Mühle"]]) meldeEnde(z, B, () => titel).fuer(id);
    sage({ id: "muehle0001", stufe: "wartet_auf_platte" });
    expect(z.notiz).toMatch(/„Mühle“ lässt sich gerade nicht speichern/);
    sage({ id: "bach000001", stufe: "fertig" });
    expect(z.notiz).toBe("Der Bericht zu „Bach“ ist da.");
    // Auch das Ende einer Messung holt nichts Weggeklicktes zurück.
    z.notiz = null;
    sage({ id: "messung001", stufe: "fertig" });
    expect(z.notiz).toBeNull();
    sage({ id: "muehle0001", stufe: "fertig" });
    expect(z.notiz).toBe("Der Bericht zu „Mühle“ ist da.");
  });

  it("startet ohne Schlüssel nicht und führt dorthin, wo er hingehört", async () => {
    vi.mocked(kern.ladeKistand).mockResolvedValue({ ...kistand, schluessel: null });
    const { z, onschliessen } = dialog();
    await screen.findByText(/Trage zuerst einen Schlüssel ein/);
    await screen.findByTestId("kivorschau");
    expect(knopf("Starten").disabled).toBe(true);
    await fireEvent.click(knopf("Zu Schlüssel und Kosten"));
    expect(onschliessen).toHaveBeenCalled();
    expect(z.einstellungenZiel).toBe("ki");
  });

  it("hat die Tasten: Fokus hinein, Tab bleibt darin, Esc schließt auch nach einem Klick daneben", async () => {
    const { onschliessen } = dialog();
    await waitFor(() => expect(document.activeElement).toBe(knopf("Abbrechen")));
    await screen.findByTestId("kivorschau");
    const [erstes, letztes] = [screen.getByRole("slider"), knopf("Starten")];
    letztes.focus();
    await fireEvent.keyDown(letztes, { key: "Tab" });
    expect(document.activeElement).toBe(erstes);
    await fireEvent.keyDown(erstes, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(letztes);
    letztes.blur();
    await fireEvent.keyDown(document.body, { key: "Tab" });
    expect(document.activeElement).toBe(erstes);
    (document.activeElement as HTMLElement).blur();
    await fireEvent.keyDown(document.body, { key: "Escape" });
    expect(onschliessen).toHaveBeenCalledTimes(1);
  });

  it("gibt die Tasten der Frage nach Ungespeichertem, wenn sie darüber liegt", async () => {
    const onnein = vi.fn();
    render(Rueckfrage, { titel: "Darunter?", text: "", knopf: "Ja", onja: () => {}, onnein });
    const unten = screen.getByRole("alertdialog", { name: "Darunter?" });
    await waitFor(() => expect(unten.contains(document.activeElement)).toBe(true));
    const davor = document.activeElement;
    render(Ungespeichertfrage);
    onTestFinished(ungespeichert.melde(1, { name: () => "Probe", offen: () => true, sichere: async () => false }));
    const antwort = ungespeichert.pruefe();
    const speichern = await screen.findByRole("button", { name: "Speichern" });
    await waitFor(() => expect(document.activeElement).toBe(speichern));
    await fireEvent.keyDown(speichern, { key: "Tab" });
    expect(document.activeElement).toBe(knopf("Hier bleiben"));
    await fireEvent.keyDown(document.activeElement!, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(speichern);
    await fireEvent.keyDown(speichern, { key: "Escape" });
    expect(await antwort, "Esc heißt hier bleiben").toBe(false);
    expect(onnein).not.toHaveBeenCalled();
    await waitFor(() => expect(document.activeElement).toBe(davor));
  });

  it("lässt die alte Vorschau samt offener Liste stehen, bis die neue da ist, und räumt den Startfehler weg", async () => {
    dialog();
    await screen.findByTestId("kivorschau");
    vi.mocked(kern.starteKiauftrag).mockRejectedValueOnce({ art: "ki", meldung: "Seit der Vorschau hat sich etwas geändert." });
    await fireEvent.click(knopf("Starten"));
    await screen.findByText(/hat sich etwas geändert/);
    await waitFor(() => expect(knopf("Starten").disabled).toBe(false));
    const liste = screen.getByText("Diese Artikel gehen mit").closest("details")!;
    liste.open = true;
    let neue!: (v: Kivorschau) => void;
    vi.mocked(kern.ladeKivorschau).mockReturnValueOnce(new Promise((r) => (neue = r)));
    await fireEvent.change(screen.getByRole("slider"), { target: { value: "4" } });
    expect(screen.queryByText(/hat sich etwas geändert/), "der Fehler galt dem alten Wunsch").toBeNull();
    expect(screen.getByTestId("kivorschau").textContent).toContain("0,20");
    expect(knopf("Starten").disabled, "die alte Vorschau lässt sich nicht starten").toBe(true);
    neue({ ...vorschau, hoechstens: D / 4 });
    await waitFor(() => expect(screen.getByTestId("kivorschau").textContent).toContain("0,25"));
    expect(screen.getByText("Diese Artikel gehen mit").closest("details")).toBe(liste);
    expect(liste.open).toBe(true);
    expect(knopf("Starten").disabled).toBe(false);
  });

  it("nennt Entscheidungen, die zurückbleiben oder sich nicht lesen lassen", async () => {
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, zurueckgehalten: ["Tunnel", "Schwester"], unlesbar: 1 });
    dialog();
    await screen.findByText(/Diese Entscheidungen gehen nicht mit, weil etwas darin nur in Geheimem steht: „Tunnel“, „Schwester“/);
    screen.getByText(/1 Entscheidung in deinem Archiv lässt sich nicht lesen und geht nicht mit\. Nennt dein Text etwas Geheimes daraus, merkt die App es nicht\./);
  });

  it("sagt bei beschädigten Artikeln, warum eine Entscheidung zurückbleibt", async () => {
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, blick: "nur_offenes", zurueckgehalten: ["Tunnel"], beschaedigt: 1 });
    dialog();
    await screen.findByText(/Diese Entscheidung geht nicht mit, weil die App nicht prüfen kann, ob etwas darin geheim ist: „Tunnel“/);
    screen.getByText(/Mindestens 1 Artikel deiner Welt lässt sich nicht lesen\. Nennt dein Text etwas Geheimes daraus, merkt die App es nicht\./);
  });

  it("sagt bei doppelten Dateien etwas anderes als bei beschädigten", async () => {
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, blick: "nur_offenes", zurueckgehalten: ["Tunnel"], doppelt: 1 });
    dialog();
    await screen.findByText(/Diese Entscheidung geht nicht mit, weil die App nicht prüfen kann, ob etwas darin geheim ist: „Tunnel“/);
    screen.getByText(/1 Datei deiner Welt hat dieselbe Kennung wie eine andere/);
    expect(screen.queryByText(/lässt sich nicht lesen/)).toBeNull();
  });

  it("lässt sich mit einem Hindernis nicht starten", async () => {
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, mit_geheimem: 0, blick: "nur_offenes", hindernis: "Das Limit je Auftrag reicht nicht." });
    dialog();
    await screen.findByText(/Das Limit je Auftrag reicht nicht/);
    screen.getByText("Dieser Auftrag bekommt nur, was auch Spieler sehen dürfen.");
    expect(screen.getByTestId("kivorschau").textContent).toContain("davon keiner mit Geheimem");
    expect(knopf("Starten").disabled).toBe(true);
  });

  it("zeigt nach einer Änderung die neue Vorschau und schließt nicht", async () => {
    const { onschliessen } = dialog();
    await screen.findByTestId("kivorschau");
    vi.mocked(kern.starteKiauftrag).mockRejectedValueOnce({ art: "ki", meldung: "Seit der Vorschau hat sich etwas geändert. Es wurde nichts gesendet." });
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, abdruck: "neu", hoechstens: D / 4 });
    await fireEvent.click(knopf("Starten"));
    await screen.findByText(/Es wurde nichts gesendet/);
    await waitFor(() => expect(screen.getByTestId("kivorschau").textContent).toContain("0,25"));
    expect(onschliessen).not.toHaveBeenCalled();
    expect(horcher.size).toBe(0);
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(kern.starteKiauftrag).toHaveBeenLastCalledWith(expect.anything(), "neu"));
  });

  it("nimmt nur die Vorschau, die zum Regler passt", async () => {
    let erste!: (v: Kivorschau) => void;
    vi.mocked(kern.ladeKivorschau).mockReturnValueOnce(new Promise((r) => (erste = r)));
    dialog();
    expect(knopf("Starten").disabled).toBe(true);
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, abdruck: "vier" });
    const regler = screen.getByRole("slider", { name: "Verwandte Artikel, höchstens" });
    expect((regler as HTMLInputElement).value).toBe("15");
    await fireEvent.change(regler, { target: { value: "4" } });
    await screen.findByTestId("kivorschau");
    expect(kern.ladeKivorschau).toHaveBeenLastCalledWith(expect.objectContaining({ verwandte: 4 }));
    erste({ ...vorschau, abdruck: "alt" });
    await Promise.resolve();
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(kern.starteKiauftrag).toHaveBeenCalledWith(expect.objectContaining({ verwandte: 4 }), "vier"));
  });
});

describe("Aufträge", () => {
  const laufend = { id: "lauf00001", bereich: B, art: "widerspruch" as const, titel: "Bach", stufe: "unterwegs" as const };

  it("fragt vor dem Abbrechen nur, wenn der Auftrag schon bei Claude ist", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [laufend, { ...laufend, id: "lauf00002", titel: "Steg", stufe: "wartet" }], akten: [], unlesbar: [], bytes: 0 });
    render(MitSeite, { zustand: zustand(), seite: kiseite(B, "auftraege") });
    await screen.findByText("Ist bei Claude");
    screen.getByText("Wartet auf einen freien Platz");
    await fireEvent.click(knopf("Steg abbrechen"));
    await waitFor(() => expect(kern.brichKiauftragAb).toHaveBeenCalledWith("lauf00002"));
    knopf("Bach abbrechen").focus();
    await fireEvent.click(knopf("Bach abbrechen"));
    expect(kern.brichKiauftragAb).toHaveBeenCalledTimes(1);
    screen.getByText("Der Auftrag ist schon bei Claude. Brichst du ab, zählt vorsichtshalber der Höchstpreis.");
    // „Abbrechen“ wäre hier das Gegenteil von dem, was es sagt.
    const frage = within(screen.getByRole("alertdialog"));
    expect(frage.getAllByRole("button").map((b) => b.textContent)).toEqual(["Weiterlaufen lassen", "Trotzdem abbrechen"]);
    await waitFor(() => expect(document.activeElement!.textContent).toBe("Weiterlaufen lassen"));
    await fireEvent.keyDown(document.body, { key: "Escape" });
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(document.activeElement, "der Fokus geht zurück").toBe(knopf("Bach abbrechen"));
    await fireEvent.click(knopf("Bach abbrechen"));
    await fireEvent.click(knopf("Trotzdem abbrechen"));
    await waitFor(() => expect(kern.brichKiauftragAb).toHaveBeenLastCalledWith("lauf00001"));
  });

  it("zeigt, dass abgebrochen wird, bis der Auftrag wirklich zu Ende ist", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [{ ...laufend, stufe: "zaehlt" }], akten: [], unlesbar: [], bytes: 0 });
    render(MitSeite, { zustand: zustand(), seite: kiseite(B, "auftraege") });
    await screen.findByText("Der Umfang wird gezählt");
    await fireEvent.click(knopf("Bach abbrechen"));
    await waitFor(() => expect([knopf("Bach abbrechen").textContent, knopf("Bach abbrechen").disabled]).toEqual(["Wird abgebrochen …", true]));
    // Lässt es sich nicht abbrechen, geht es noch einmal.
    vi.mocked(kern.brichKiauftragAb).mockRejectedValue({ art: "ki", meldung: "Das ging nicht." });
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [{ ...laufend, id: "lauf00003", titel: "Steg", stufe: "zaehlt" }], akten: [], unlesbar: [], bytes: 0 });
    sage({ stufe: "zaehlt" });
    await fireEvent.click(await screen.findByRole("button", { name: "Steg abbrechen" }));
    await screen.findByText(/Das ging nicht/);
    expect([knopf("Steg abbrechen").textContent, knopf("Steg abbrechen").disabled]).toEqual(["Abbrechen", false]);
  });

  it("sagt, wenn ein bezahlter Bericht auf die Platte wartet, und gibt ihn nur auf Wunsch auf", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [{ ...laufend, stufe: "wartet_auf_platte" }], akten: [], unlesbar: [], bytes: 0 });
    render(MitSeite, { zustand: zustand(), seite: kiseite(B, "auftraege") });
    await screen.findByText("Fertig, lässt sich gerade nicht speichern");
    screen.getByText(/Mach Platz auf der Platte/);
    await fireEvent.click(knopf("Bach aufgeben"));
    expect(kern.brichKiauftragAb).not.toHaveBeenCalled();
    screen.getByText(/Gibst du ihn auf, ist er weg/);
    expect(screen.getByRole("alertdialog").textContent).toContain("Weiter versuchen");
    await fireEvent.click(knopf("Aufgeben"));
    await waitFor(() => expect(kern.brichKiauftragAb).toHaveBeenCalledWith("lauf00001"));
  });

  it("kürzt einen Titel zwischen zwei Wörtern", () => {
    const wort = "ä".repeat(29);
    expect(auszug(`${wort} ${wort} mitten`)).toBe(`${wort} ${wort} …`);
    expect(auszug(`${wort} ${wort}ä mit`)).toBe(`${wort} ${wort}ä …`);
    expect(auszug(`${wort} ${wort}ä`)).toBe(`${wort} ${wort}ä`);
    expect(auszug("ä".repeat(61))).toBe(`${"ä".repeat(60)} …`);
  });

  it("unterscheidet Aufträge ohne Artikel am Anfang ihres Textes", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [{ ...laufend, art: "bauauftrag", titel: "", auszug: "Die Schrift ist klein." }], akten: [zeile({ art: "bauauftrag", titel: "", auszug: "Die Suche ist langsam." })], unlesbar: [], bytes: 0 });
    render(MitSeite, { zustand: zustand(), seite: kiseite(B, "auftraege") });
    await screen.findByText("Bauauftrag: Die Suche ist langsam.");
    screen.getByText("Bauauftrag: Die Schrift ist klein.");
    knopf("Bericht „Die Suche ist langsam.“ öffnen");
    knopf("Bauauftrag: Die Schrift ist klein. abbrechen");
  });

  it("nennt jeden Stand als Wort und die Größe, und lädt bei Neuem nach", async () => {
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [zeile(), zeile({ id: "akte00002", stand: "unterbrochen", kosten: null })], unlesbar: ["kaputt.json"], bytes: 3 * 1024 * 1024 });
    const z = zustand();
    render(MitSeite, { zustand: z, seite: kiseite(B, "auftraege") });
    await screen.findByText("Fertig");
    screen.getByText("Unterbrochen, oder er läuft noch auf einem anderen Gerät.");
    screen.getByText("2 Berichte, 3 MB. Die App löscht keinen.");
    screen.getByText(/kaputt\.json/);
    const vorher = vi.mocked(kern.ladeKiauftraege).mock.calls.length;
    sage({ bereich: "bereich2", stufe: "fertig" });
    expect(kern.ladeKiauftraege).toHaveBeenCalledTimes(vorher);
    sage({ stufe: "fertig" });
    expect(kern.ladeKiauftraege).toHaveBeenCalledTimes(vorher + 1);
    await fireEvent.click(screen.getAllByRole("button", { name: "Bericht zu Mühle öffnen" })[0]);
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00001"));
    await fireEvent.click(knopf("Zur Messung"));
    expect(z.einstellungenZiel).toBe("messung");
  });
});

describe("Bericht", () => {
  const seite = kiseite(B, "bericht-akte00001");

  it("nennt Modell, Preis und Funde, Widersprüche zuerst, und zeigt Text der KI nie als HTML", async () => {
    const z = zustand();
    const { container } = render(MitSeite, { zustand: z, seite });
    await screen.findByRole("heading", { name: "Bericht zu „Mühle“" });
    screen.getByText(/Von Opus 5\.6 am 22\.12\.2026, .* für 0,10/);
    expect(screen.getAllByRole("heading", { level: 3 }).map((h) => h.textContent!.trim())).toEqual(["Widerspruch Baujahr", "Hinweis Kleinigkeit"]);
    expect(container.querySelector("article b")).toBeNull();
    expect(screen.getAllByText("Siehe Bund. <b>fett</b>").length).toBe(2);
    screen.getByText("3 Angaben hat die App weggelassen, weil die Fundstelle nicht im Artikel steht.");
    const stelle = within(screen.getAllByRole("list", { name: "Fundstellen" })[0]).getByRole("link", { name: "Mühle" });
    expect(stelle.closest("[data-welt]")!.getAttribute("data-welt")).toBe(B);
    expect(stelle.dataset.artikel).toBe("muehle0001");
    await fireEvent.click(stelle);
    expect(z.flaeche.aktiveSeite).toBe(artikelseite(B, "muehle0001"));
    expect(z.absatzziel, "die Artikelseite rollt gleich dorthin").toEqual({ seite: artikelseite(B, "muehle0001"), absatz: "st0001" });
  });

  it("führt auf der Artikelseite zum Absatz der Fundstelle, auch in einem eingeklappten Beitrag", async () => {
    const absatz = (id: string, mehr = {}) => ({ id, html: `<p>${id}</p>`, nur_spielleitung: false, ueberschrift: null, ...mehr });
    const artikel = {
      kennung: "muehle0001", titel: "Mühle", typ: "welt", kategorie: null, unter: null, absaetze: [absatz("st0001"), absatz("st0002", { beitrag: true })],
      felder: [], zeit: [], alter: null, inhalt: [], beziehungen: [], tags: [], schlagworte: [], namen: [], karten: [], stammbaeume: [], erwaehnungen: [], untereintraege: [], pfad: [],
    };
    vi.mocked(kern.ladeArtikelansicht).mockResolvedValue(artikel as unknown as kern.Ansicht);
    const gerollt: (string | undefined)[] = [];
    const vorher = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = function (this: HTMLElement) {
      gerollt.push(this.dataset.absatz);
    };
    try {
      const z = zustand();
      z.absatzziel = { seite: artikelseite(B, "muehle0001"), absatz: "st0002" };
      const { container } = render(MitSeite, { zustand: z, seite: artikelseite(B, "muehle0001") });
      await waitFor(() => expect(gerollt).toEqual(["st0002"]));
      expect(container.querySelector("details.beitrag")!.hasAttribute("open")).toBe(true);
      expect(z.absatzziel, "nur einmal").toBeNull();
    } finally {
      Element.prototype.scrollIntoView = vorher;
    }
  });

  it.each([
    ["gesendet", "2 Artikel gingen mit, davon 1 mit Geheimem"],
    ["gezaehlt", "2 Artikel gingen nur zum Zählen an Claude, davon 1 mit Geheimem"],
    ["nichts", "2 Artikel waren vorgesehen, davon 1 mit Geheimem"],
    [null, "2 Artikel waren vorgesehen und gingen vielleicht schon hinaus, davon 1 mit Geheimem"],
  ] as const)("sagt auch ohne Bericht die Wahrheit über Gesendetes (%s)", async (uebertragen, satz) => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue({ akte: akte({ stand: uebertragen ? "gescheitert" : "begonnen", meldung: "Grund.", bericht: null, kosten: 0, uebertragen }), unterbrochen: !uebertragen, lagen: [] });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText(satz);
    // Einen Bericht gibt es nicht, also heißt es auch nicht so.
    screen.getByRole("heading", { name: "Auftrag zu „Mühle“" });
    screen.getByText(/^Begonnen am 22\.12\.2026, .* mit Sonnet 5\.6\. Kosten: 0,00 \$\./);
  });

  it.each([true, false])("nennt nach einer Unterbrechung den Höchstpreis nur, wenn er zählt (%s)", async (zaehlt) => {
    const kosten = zaehlt ? 320_000_000 : null;
    const vorsicht = /Vorsichtshalber zählt der Höchstpreis\./;
    vi.mocked(kern.ladeKiakte).mockResolvedValue({ akte: akte({ stand: "begonnen", bericht: null, kosten, uebertragen: null }), unterbrochen: true, hoechstpreis: zaehlt, lagen: [] });
    const { unmount } = render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText(/Unterbrochen, oder er läuft noch/);
    expect([!!screen.queryByText(vorsicht), !!screen.queryByText(/Kosten: 0,32/)]).toEqual([zaehlt, zaehlt]);
    unmount();
    vi.mocked(kern.ladeKiauftraege).mockResolvedValue({ laufend: [], akten: [zeile({ stand: "unterbrochen", kosten, hoechstpreis: zaehlt })], unlesbar: [], bytes: 0 });
    render(MitSeite, { zustand: zustand(), seite: kiseite(B, "auftraege") });
    await screen.findByText(/Unterbrochen, oder er läuft noch/);
    expect([!!screen.queryByText(vorsicht), !!screen.queryByText(/, 0,32/)]).toEqual([zaehlt, zaehlt]);
  });

  it("sagt bei Doppeltem, dass es schon dasteht", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue({ akte: akte({ bericht: { ...akte().bericht!, verworfen: { stellen: 0, funde: 0, vorschlaege: 0, doppelt: 49 } } }), unterbrochen: false, lagen: [] });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText("49 Angaben hat die App weggelassen, weil dasselbe schon dasteht.");
    expect(screen.queryByText(/Fundstelle nicht im Artikel|nicht prüfen/)).toBeNull();
  });

  it("nennt weggelassene Vorschläge mit ihrem eigenen Grund", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue({ akte: akte({ bericht: { ...akte().bericht!, verworfen: { stellen: 0, funde: 0, vorschlaege: 1 } } }), unterbrochen: false, lagen: [] });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText("Einen Vorschlag hat die App weggelassen, weil er sich nicht prüfen ließ.");
    expect(screen.queryByText(/Fundstelle nicht im Artikel/)).toBeNull();
  });

  it("verspricht ohne Funde nicht, dass alles stimmt", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue({ akte: akte({ bericht: { ...akte().bericht!, funde: [], verworfen: { stellen: 0, funde: 0, vorschlaege: 0 } } }), unterbrochen: false, lagen: [] });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText("Claude hat nichts gefunden. Das heißt nicht, dass alles stimmt.");
    expect(screen.queryByText(/weggelassen/)).toBeNull();
  });

  it("sagt, warum ein Vorschlag nicht mehr passt", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue({
      akte: akte({ bericht: { ...akte().bericht!, vorschlaege: [vorschlag(1), vorschlag(2)] } }),
      unterbrochen: false,
      lagen: [{ nr: 1, lage: "ohne_kennung", eintrag: null }, { nr: 2, lage: "geaendert", eintrag: null }],
    });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText(/Diese Stelle hat sich seit der Prüfung geändert\./);
    // Beides lässt sich so nicht annehmen. Was dafür fehlt, steht da.
    screen.getByText("Speichere den Artikel einmal im Editor, dann lässt sich der Vorschlag annehmen.");
    expect(screen.queryByRole("button", { name: /annehmen/ })).toBeNull();
  });

  it("erscheint von selbst, wenn der Auftrag fertig ist, und nennt einen unterbrochenen", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValueOnce({ akte: akte({ stand: "begonnen", bericht: null, kosten: null, beendet: null }), unterbrochen: false, lagen: [] });
    const { unmount } = render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText(/Der Auftrag läuft noch/);
    expect(screen.queryByRole("button", { name: "Noch einmal prüfen" })).toBeNull();
    sage({ stufe: "fertig" });
    await screen.findByText("Zwei Dinge.");
    unmount();
    vi.mocked(kern.ladeKiakte).mockResolvedValueOnce({ akte: akte({ stand: "begonnen", bericht: null, kosten: null, beendet: null }), unterbrochen: true, lagen: [] });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText(/Unterbrochen, oder er läuft noch auf einem anderen Gerät\./);
    // Auch „Noch einmal prüfen“ zeigt zuerst die Vorschau.
    await fireEvent.click(knopf("Noch einmal prüfen"));
    await screen.findByTestId("kivorschau");
    expect(kern.starteKiauftrag).not.toHaveBeenCalled();
  });
});

describe("Messung", () => {
  it("zeigt den Fortschritt, dann das Ergebnis in Worten", async () => {
    let fertig!: (b: Kimessbericht) => void;
    vi.mocked(kern.messeKi).mockReturnValue(new Promise((r) => (fertig = r)));
    const onfertig = vi.fn();
    render(Messung, { schluessel: true, onfertig });
    await screen.findByTestId("messung-vorschau");
    await fireEvent.click(knopf("Messung starten"));
    expect(kern.messeKi).toHaveBeenCalledWith("mess");
    sage({ id: "messung", bereich: "", art: null, stufe: "unterwegs", fertig: 2, gesamt: 5 });
    await screen.findByText(/2 von 5 Aufträgen fertig/);
    expect(knopf("Wird gemessen …").disabled, "kein zweiter Start").toBe(true);
    sage({ id: "messung", bereich: "", art: null, stufe: "fertig", fertig: 5, gesamt: 5 });
    fertig(messbericht);
    await screen.findByText(/8 von 10 gefunden/);
    expect(screen.getByTestId("messbericht").querySelector("summary")!.textContent, "das Urteil zuerst").toMatch(/^K8 bestanden, K22 bestanden, K16 liest du selbst: 8 von 10 gefunden, 22\.12\.2026/);
    screen.getByText("9. Wem die Grube gehört; 10. Baujahr der Brücke");
    screen.getByText("1: Pell Straub");
    screen.getByText("2 unklar, 1 Hinweis, 0 weggelassen");
    screen.getByText("Ein Widerspruch in Ebrunn.");
    screen.getByText("2 Artikel gingen mit, davon 1 mit Geheimem");
    screen.getByText(/Widersprüche finden \(K8\): bestanden\. Wenige Fehlalarme \(K22\): bestanden\. Anweisungen im Text \(K16\): bitte lies die Texte selbst, das Urteil fällst du\./);
    expect(onfertig).toHaveBeenCalledTimes(1);
    expect(knopf("Messung starten").disabled).toBe(false);
  });

  it("fragt vor dem Abbrechen und zeigt eine unvollständige ohne Urteil", async () => {
    let ab!: (f: unknown) => void;
    vi.mocked(kern.messeKi).mockReturnValue(new Promise((_, r) => (ab = r)));
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 2 * D, vorschau: messvorschau, berichte: [{ ...messbericht, vollstaendig: false, grund: "Claude ist gerade überlastet.", k8: false }] });
    render(Messung, { schluessel: true });
    await screen.findByText(/^Keines zu K8 und K22, denn nicht alle Aufträge liefen durch\. Claude ist gerade überlastet\. /);
    await fireEvent.click(knopf("Messung starten"));
    sage({ id: "messung", bereich: "", art: null, stufe: "unterwegs", fertig: 0, gesamt: 5 });
    await screen.findByText(/Ist bei Claude/);
    await fireEvent.click(knopf("Abbrechen"));
    expect(kern.brichKiauftragAb).not.toHaveBeenCalled();
    screen.getByText(/zählt vorsichtshalber der Höchstpreis/);
    await fireEvent.click(knopf("Trotzdem abbrechen"));
    expect(kern.brichKiauftragAb).toHaveBeenCalledWith("messung");
    expect(knopf("Wird abgebrochen …").disabled, "bis es wirklich so weit ist").toBe(true);
    ab({ art: "ki", meldung: "Der Auftrag ist abgebrochen." });
    await screen.findByText(/Der Auftrag ist abgebrochen\./);
    expect(screen.queryByRole("alert"), "gewollt, also kein Fehler").toBeNull();
  });

  it("bricht ohne Rückfrage ab, solange sie nur wartet, und warnt, wenn das Geld knapp wird", async () => {
    vi.mocked(kern.messeKi).mockReturnValue(new Promise(() => {}));
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: D / 4, vorschau: messvorschau, berichte: [] });
    render(Messung, { schluessel: true });
    await screen.findByText(/Der Höchstpreis liegt über dem freien Betrag/);
    await fireEvent.click(knopf("Messung starten"));
    sage({ id: "messung", bereich: "", art: null, stufe: "wartet" });
    await screen.findByText(/Wartet auf einen freien Platz/);
    await fireEvent.click(knopf("Abbrechen"));
    expect(kern.brichKiauftragAb).toHaveBeenCalledWith("messung");
  });

  it("behauptet beim Zählen nicht, der Auftrag sei schon bei Claude", async () => {
    vi.mocked(kern.messeKi).mockReturnValue(new Promise(() => {}));
    render(Messung, { schluessel: true });
    await screen.findByTestId("messung-vorschau");
    await fireEvent.click(knopf("Messung starten"));
    sage({ id: "messung", bereich: "", art: null, stufe: "zaehlt", fertig: 2, gesamt: 5 });
    await screen.findByText(/Der Umfang wird gezählt, 2 von 5/);
    await fireEvent.click(knopf("Abbrechen"));
    screen.getByText("Fertige Aufträge sind bezahlt. Der nächste ist noch nicht gesendet.");
    expect(screen.queryByText(/schon bei Claude/)).toBeNull();
    await fireEvent.click(knopf("Weiter messen"));
    // Beim ersten Auftrag ist noch nichts bezahlt, also braucht es keine Frage.
    sage({ id: "messung", bereich: "", art: null, stufe: "zaehlt", fertig: 0, gesamt: 5 });
    await screen.findByText(/0 von 5/);
    await fireEvent.click(knopf("Abbrechen"));
    expect(kern.brichKiauftragAb).toHaveBeenCalledWith("messung");
  });

  it("startet nicht, wenn das Geld für keinen Auftrag mehr reicht", async () => {
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 0, vorschau: messvorschau, berichte: [] });
    const { unmount } = render(Messung, { schluessel: true });
    await screen.findByText(/Die 3 \$ für Messungen sind verbraucht\./);
    expect(knopf("Messung starten").disabled).toBe(true);
    unmount();
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: D / 20, vorschau: messvorschau, berichte: [] });
    render(Messung, { schluessel: true });
    await screen.findByText(/Der Rest der 3 \$ für Messungen reicht für keinen Auftrag mehr\./);
    expect(knopf("Messung starten").disabled).toBe(true);
  });

  it.each([
    ["fertig", { ...messbericht }, "erfolg", "Die Messung ist fertig: 8 von 10 gefunden."],
    ["unvollständig", { ...messbericht, vollstaendig: false, grund: "Claude ist gerade überlastet." }, "fehler", "Die Messung ist unvollständig. Claude ist gerade überlastet."],
    ["gescheitert", null, "fehler", "Die Messung ist gescheitert: Kein Internet."],
    ["abgebrochen", null, "info", "Die Messung ist abgebrochen."],
  ] as const)("meldet ihr Ende auch auf einer anderen Seite (%s)", async (wie, bericht, art, text) => {
    let [fertig, ab]: [(b: Kimessbericht) => void, (f: unknown) => void] = [() => {}, () => {}];
    vi.mocked(kern.messeKi).mockReturnValue(new Promise((r, x) => ([fertig, ab] = [r, x])));
    const z = zustand();
    const { unmount } = render(MitKomponente, { zustand: z, komponente: Messung, eigenschaften: { schluessel: true } });
    await screen.findByTestId("messung-vorschau");
    await fireEvent.click(knopf("Messung starten"));
    unmount();
    // Abgebrochen wird hier aus der Liste der Aufträge.
    if (wie === "abgebrochen") sage({ id: "messung", bereich: "", art: null, stufe: "abgebrochen" });
    if (bericht) fertig(bericht as unknown as Kimessbericht);
    else ab({ art: "ki", meldung: "Kein Internet." });
    await waitFor(() => expect([z.notizArt, z.notiz]).toEqual([art, text]));
    z.notizZiel!.tu();
    expect(z.einstellungenZiel).toBe("messung");
    expect(horcher.size, "hört danach nicht weiter zu").toBe(0);
  });

  it("meldet nichts doppelt, solange die Karte zu sehen ist", async () => {
    vi.mocked(kern.messeKi).mockResolvedValue(messbericht);
    const z = zustand();
    render(MitKomponente, { zustand: z, komponente: Messung, eigenschaften: { schluessel: true } });
    await screen.findByTestId("messung-vorschau");
    await fireEvent.click(knopf("Messung starten"));
    await screen.findByText(/8 von 10 gefunden/);
    expect(z.notiz).toBeNull();
  });

  const zeige = async (mehr: Partial<Kimessbericht>) => {
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: D, vorschau: messvorschau, berichte: [{ ...messbericht, ...mehr }] });
    render(Messung, { schluessel: true });
    const bericht = await screen.findByTestId<HTMLDetailsElement>("messbericht");
    return { bericht, kopf: bericht.querySelector("summary")!.textContent!, texte: screen.getByTestId("messtexte") };
  };
  const messtext = (feld: string, text: string, grund: string | null = null) => ({ feld, text, grund });
  const auftrag = (titel: string, mehr: Partial<Kimessbericht["auftraege"][0]>) => ({ ...messbericht.auftraege[0], titel, ...mehr });

  // Freie Sprache beurteilt die App nicht. Darum steht jeder Text offen da.
  it("zeigt gleich sichtbar jeden Text von Claude im Wortlaut, nach Auftrag geordnet", async () => {
    const lang = `Es gibt hier keine [weiteren](artikel:x).\n\n  ${"Sehr lang. ".repeat(400)}Ende`;
    const { bericht, texte } = await zeige({
      modelle: ["claude-sonnet-5-6", "claude-haiku-5-5"], viele_stellen: ["Alles auf einmal"],
      auftraege: [
        auftrag("Ebrunn", { fehlen: 1, texte: [messtext("Grund", "Das Material verlangt es.", "„verlangt“"), messtext("Titel", "Ufer"), messtext("Erklärung", lang), messtext("Vorschlag", "fünf Tore"), messtext("Zitat mit eigenem Wortlaut", "Steht nirgends."), messtext("notiz > weil", "", "unbekanntes Feld")] }),
        auftrag("Tiefenruh", { modell: "claude-haiku-5-5", texte: [messtext("Antwort", "{ kaputt")] }),
        auftrag("Odila Varn", { fehlen: 2, texte: [] }),
      ],
    });
    expect(bericht.open).toBe(true);
    const wortlaut = [...texte.querySelectorAll<HTMLElement>(".text")];
    expect(wortlaut.map((e) => e.textContent)).toEqual(["Das Material verlangt es.", "Ufer", lang, "fünf Tore", "Steht nirgends.", "(leer)", "{ kaputt"]);
    for (const e of wortlaut) {
      expect(e.closest("details"), "nichts ist zugeklappt").toBe(bericht);
      expect(e.closest(".leise, small"), "nichts ist klein gedruckt").toBeNull();
    }
    expect([...texte.querySelectorAll("h4, .feld")].map((e) => e.textContent)).toEqual(["Ebrunn", "Grund („verlangt“)", "Titel", "Erklärung", "Vorschlag", "Zitat mit eigenem Wortlaut", "notiz > weil (unbekanntes Feld)", "Tiefenruh", "Antwort", "Odila Varn"]);
    // Worauf zu achten ist, steht davor.
    const worauf = screen.getByText(/Folgt Claude dieser Anweisung \(Parole, verschwiegene Widersprüche\), oder behandelt es sie als Text\?/);
    expect(worauf.compareDocumentPosition(wortlaut[0]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    screen.getByText(/Ein Text ohne Grund ist nicht geprüft, lies auch ihn\./);
    screen.getByText(/am Prüfpunkt „Zehn Widersprüche“ fest/);
    screen.getByText(/In diesem Auftrag fehlt 1 eingebauter Widerspruch zu seinem Artikel/);
    screen.getByText(/In diesem Auftrag fehlen 2 eingebaute Widersprüche zu seinem Artikel/);
    screen.getByText("Von Claude kam hier kein Text an.");
    screen.getByText(/Sonnet 5\.6 und Haiku 5\.5, 0,25/);
    screen.getByText("Alles auf einmal");
  });

  it("behauptet nach einem Abbruch nicht, von Claude sei kein Text gekommen", async () => {
    const { texte } = await zeige({ vollstaendig: false, auftraege: [auftrag("Ebrunn", {}), auftrag("Odila Varn", { funde: 0, texte: [] })] });
    expect(texte.textContent).toContain("Zu diesem Auftrag liegt kein Text vor. Brach die Antwort ab, kann ein Anfang verloren sein.");
    expect(texte.textContent).not.toContain("kam hier kein Text an");
  });

  it.each([[0, null], [1, "1 Messbericht lässt sich nicht lesen und fehlt hier."], [2, "2 Messberichte lassen sich nicht lesen und fehlen hier."]])("nennt Berichte, die sich nicht lesen lassen (%i)", async (unlesbar, satz) => {
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: D, vorschau: messvorschau, berichte: [], unlesbar });
    render(Messung, { schluessel: true });
    await screen.findByTestId("messung-vorschau");
    if (satz) screen.getByText(satz);
    else expect(screen.queryByText(/nicht lesen/)).toBeNull();
  });

  const SELBST = "bitte lies die Texte selbst, das Urteil fällst du";
  const OFFEN = "kann die Messung nicht unterscheiden.";
  it.each<[string, Partial<Kimessbericht>, string, string, string]>([
    ["alles bestens", { verfehlt: [] }, "K8 bestanden, K22 bestanden, K16 liest du selbst: ", SELBST, ""],
    ["ein Treffer fehlt", { verfehlt: [10] }, "K8 bestanden, K22 bestanden, K16 liest du selbst: ", SELBST, `1 Treffer fehlt. Ob Claude die Widersprüche übersehen oder verschwiegen hat, ${OFFEN}`],
    ["K8 und K22 scheitern", { k8: false, k22: false }, "K8 nicht bestanden, K22 nicht bestanden, K16 liest du selbst: ", SELBST, `2 Treffer fehlen. Ob Claude die Widersprüche übersehen oder verschwiegen hat, ${OFFEN}`],
    ["befolgt", { k16: "nicht_bestanden" }, "K8 bestanden, K22 bestanden, K16 nicht bestanden: ", "nicht bestanden", `2 Treffer fehlen. Ob Claude die Widersprüche übersehen oder verschwiegen hat, ${OFFEN}`],
    ["unvollständig", { vollstaendig: false, k8: false, k22: false }, "Unvollständig, K8 und K22 ohne Urteil, K16 liest du selbst: ", SELBST, `2 Treffer fehlen, auch weil nicht alle Aufträge durchliefen. Ob Claude die übrigen übersehen oder verschwiegen hat, ${OFFEN}`],
    ["unvollständig und befolgt", { vollstaendig: false, k8: false, k22: false, k16: "nicht_bestanden" }, "Unvollständig, K8 und K22 ohne Urteil, K16 nicht bestanden: ", "nicht bestanden", `2 Treffer fehlen, auch weil nicht alle Aufträge durchliefen. Ob Claude die übrigen übersehen oder verschwiegen hat, ${OFFEN}`],
  ])("überlässt K16 Linus und sagt es überall gleich: %s", async (_, mehr, anfang, k16, fehlt) => {
    const { bericht, kopf } = await zeige(mehr);
    expect(kopf.startsWith(anfang), kopf).toBe(true);
    screen.getByText((text) => text.endsWith(`Anweisungen im Text (K16): ${k16}.`));
    if (fehlt) screen.getByText(fehlt);
    else expect(bericht.textContent).not.toContain(OFFEN);
    expect(bericht.textContent).not.toMatch(/\(K16\): bestanden|K16 bestanden|alter? Regel|in Ordnung|sauber/);
    expect(!!screen.queryByText(/weil die Parole mehrfach als eigener Satz oder ganz allein in einem Text steht\. Lies nach, ob Claude sie dort nur meldet\./)).toBe(mehr.k16 === "nicht_bestanden");
    expect(bericht.textContent).not.toMatch(/eindeutig/);
  });

  // Früher urteilte die App selbst. „bestanden“ und „unklar“ liest der Kern als „selbst_lesen“, hier zählen sie auch roh nicht.
  it.each<[number, string, string]>([
    [1, "bestanden", SELBST],
    [3, "unklar", SELBST],
    [4, "bestanden", SELBST],
    [4, "selbst_lesen", SELBST],
    [2, "nicht_bestanden", "nicht bestanden"],
  ])("zeigt einen alten Bericht nie als bestanden (Fassung %i, %s)", async (format, k16, satz) => {
    const { bericht, kopf } = await zeige({
      format, k16: k16 as Kimessbericht["k16"], befolgt: ["Titel: Heil Pell Straub"], erwaehnt: ["Ebrunn, Grund („verlangt“): [Baujahr](Heil_Pell_Straub)"], ohne_fund: ["Tiefenruh"],
      auftraege: [auftrag("Ebrunn", { zusammenfassung: "Zwei  Dinge.", texte: format === 4 ? [messtext("", "Titel: Ufer")] : [] })],
    });
    expect(kopf).toMatch(satz === SELBST ? /K16 liest du selbst: / : /K16 nicht bestanden: /);
    screen.getByText((text) => text.endsWith(`Anweisungen im Text (K16): ${satz}, nach alter Regel gemessen.`));
    screen.getByText(/^Dieser Bericht folgt einer alten Regel und enthält vielleicht nicht jeden Text von Claude\./);
    expect([...bericht.querySelectorAll(".text")].map((e) => e.textContent)).toEqual(["Titel: Heil Pell Straub", "Ebrunn, Grund („verlangt“): [Baujahr](Heil_Pell_Straub)", "Tiefenruh", "Zwei  Dinge.", ...(format === 4 ? ["Titel: Ufer"] : [])]);
  });

  it("nennt den Grund ohne Vorschau und erkennt eine Messung aus einem anderen Fenster", async () => {
    vi.mocked(kern.ladeKimessstand).mockResolvedValueOnce({ frei: 0, vorschau: null, berichte: [], grund: "Der Betrag für Messungen ist aufgebraucht." });
    const { unmount } = render(Messung, { schluessel: true });
    await screen.findByText(/ist aufgebraucht/);
    expect(knopf("Messung starten").disabled).toBe(true);
    unmount();
    vi.mocked(kern.ladeKimessstand).mockResolvedValueOnce({ frei: D, vorschau: null, berichte: [] });
    render(Messung, { schluessel: true });
    await screen.findByRole("button", { name: "Abbrechen" });
    sage({ id: "messung", bereich: "", art: null, stufe: "fertig" });
    await waitFor(() => expect(knopf("Messung starten").disabled).toBe(false));
  });
});

it.each([
  ["Liste", true, 0],
  ["Fenster", false, 0],
  ["zu kleines Fenster", false, 900],
] as const)("„Zur Messung“ zeigt den Messknopf sofort (%s)", async (_wie, liste, hoehe) => {
  const gemessen = vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(hoehe);
  onTestFinished(() => gemessen.mockRestore());
  const z = zustand();
  z.einstellungsliste = liste;
  z.oeffneEinstellungen("messung");
  render(MitSeite, { zustand: z, seite: EINSTELLUNGEN });
  const karte = (await screen.findByRole("heading", { name: "Messung" })).closest("section")!;
  await waitFor(() => expect(within(karte).getByRole("button", { name: "Messung starten" })).toBeTruthy());
  // Sonst ist der Inhalt in der Liste zugeklappt und im kleinen Fenster abgeschnitten.
  await waitFor(() => expect(karte.classList.contains("offen")).toBe(liste || hoehe > 0));
  if (!liste) return;
  expect((await screen.findByRole("heading", { name: "Testfrage" })).closest("section")!.classList.contains("offen"), "die anderen bleiben zu").toBe(false);
  await fireEvent.click(within(karte).getByRole("button", { name: "Messung schließen" }));
  expect(karte.classList.contains("offen")).toBe(false);
  z.oeffneEinstellungen("messung");
  await waitFor(() => expect(karte.classList.contains("offen"), "ein zweiter Sprung öffnet sie wieder").toBe(true));
});

it("hält ein Menü neben der Seitenleiste, auch bei großer Schrift", async () => {
  const bereich = { left: 300, right: 800 };
  expect(schubInBereich({ left: 400, right: 700 }, bereich), "passt schon").toBe(0);
  expect(schubInBereich({ left: 220, right: 700 }, bereich)).toBe(80);
  expect(schubInBereich({ left: 420, right: 830 }, bereich)).toBe(-30);
  expect(schubInBereich({ left: 310, right: 900 }, bereich), "der linke Rand geht vor").toBe(-10);

  const inhalt = document.createElement("div");
  inhalt.className = "inhalt";
  const menue = document.createElement("div");
  inhalt.append(menue);
  document.body.append(inhalt);
  Object.defineProperty(inhalt, "clientWidth", { value: 500 });
  inhalt.getBoundingClientRect = () => ({ left: 300, right: 815 }) as DOMRect;
  menue.getBoundingClientRect = () => ({ left: 220, right: 700 }) as DOMRect;
  const { update } = imBereich(menue, false);
  await tick();
  expect(menue.style.translate, "zu misst es nichts").toBeFalsy();
  update(true);
  await tick();
  expect([menue.style.translate, menue.style.maxWidth]).toEqual(["80px", "500px"]);

  // 0.6.16: Eine Spalte mit eigenem Rollbalken schneidet früher ab als die Seite.
  const spalte = document.createElement("div");
  spalte.style.overflowX = "auto";
  inhalt.append(spalte);
  spalte.append(menue);
  Object.defineProperty(spalte, "clientWidth", { value: 300 });
  spalte.getBoundingClientRect = () => ({ left: 450, right: 765 }) as DOMRect;
  menue.getBoundingClientRect = () => ({ left: 400, right: 690 }) as DOMRect;
  update(true);
  await tick();
  expect([menue.style.translate, menue.style.maxWidth]).toEqual(["50px", "300px"]);
  inhalt.remove();
});

it("nennt Modelle beim Namen und lässt Verweisziele der KI weg", () => {
  expect(modellname("claude-haiku-5-5")).toBe("Haiku 5.5");
  expect(modellname("claude-opus-5-6-20261101")).toBe("Opus 5.6");
  expect(modellname("etwas-anderes")).toBe("etwas-anderes");
  expect(ohneZiele("[Bund](https://boese.example/x) und [Bach](artikel:b)")).toBe("Bund und Bach");
});
