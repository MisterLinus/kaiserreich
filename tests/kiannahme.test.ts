// 0.5.0, Schritt 4: Vorschläge der KI annehmen, ablehnen und zurücknehmen, in
// der Oberfläche. Ob etwas in den Artikel darf, prüfen die Rust-Tests.
// Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  ladeKiakte: vi.fn(),
  ladeKistand: vi.fn(),
  ladeKivorschau: vi.fn(),
  ladeKiprotokoll: vi.fn(),
  ladeKipruefstand: vi.fn(async () => []),
  starteKiauftrag: vi.fn(),
  nimmKivorschlagAn: vi.fn(),
  nimmKiaenderungZurueck: vi.fn(),
  setzeKibescheid: vi.fn(),
}));

import Bericht from "../src/ansichten/ki/Bericht.svelte";
import { vergissKientwuerfe } from "../src/ansichten/ki/entwurf.svelte";
import Vergleich from "../src/ansichten/ki/Vergleich.svelte";
import Verlauf from "../src/ansichten/ki/Verlauf.svelte";
import * as kern from "../src/lib/kern";
import type { Kiakte, Kiaktenansicht, Kiauftragsnachricht, Kifund, Kiprotokollzeile, Kivorschlag } from "../src/lib/kern";
import { artikelseite, bearbeitungsseite, kiseite, textstaende } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const B = "bereich1";
const A = "akte00001";
const horcher = new Set<(n: kern.Nachricht<unknown>) => void>();
const sage = (n: Partial<Kiauftragsnachricht>) => horcher.forEach((h) => h({ von: "app", inhalt: { id: A, bereich: B, art: null, stufe: "fertig", ...n } }));

const vorschlag = (mehr: Partial<Kivorschlag> = {}): Kivorschlag => ({
  nr: 1, fund: 1, artikel: "muehle0001", titel: "Mühle", absatz: "st0001", alt: "Steht seit 1190.", neu: "Steht seit 1205.", grund: "Der Bach nennt 1205.", abdruck: "x", fassung: "f",
  offene_stelle: true, sah_geheimes: false, verdacht: [], verliert: 0, verliert_geheim: 0, bescheid: "offen", bescheid_am: null, ...mehr,
});
const fund = (mehr: Partial<Kifund> = {}): Kifund => ({ nr: 1, stufe: "widerspruch", titel: "Baujahr", erklaerung: "Zwei Jahre.", stellen: [], bescheid: "offen", bescheid_am: null, ...mehr });
type Lage = Kiaktenansicht["lagen"][number]["lage"];
const ansicht = (vorschlaege = [vorschlag()], lage: Lage = "offen", funde = [fund()]): Kiaktenansicht => ({
  akte: {
    id: A, wunsch: { bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: "bach000001" }, profil_name: "Wiki-Lektor", anbieter: "Claude", modell: "claude-sonnet-5-6", blick: "alles",
    begonnen: "2026-12-23T08:00:00Z", beendet: "2026-12-23T08:01:00Z", stand: "fertig", meldung: null, fehler: null, hoechstens: 1, kosten: 1, uebertragen: "gesendet", artikel: [], ausgelassen: [], entscheidungen: [],
    bericht: { modell: "claude-sonnet-5-6", zusammenfassung: "", funde, vorschlaege, bilder: [], bauauftrag: null, verworfen: { stellen: 0, funde: 0, vorschlaege: 0 } },
  } satisfies Kiakte,
  unterbrochen: false,
  lagen: vorschlaege.map((v) => ({ nr: v.nr, lage, eintrag: lage === "angenommen" ? "eintrag000001" : null })),
});
const zeile = (mehr: Partial<Kiprotokollzeile> = {}): Kiprotokollzeile => ({
  id: "eintrag000001", wann: "2026-12-23T09:00:00Z", artikel: "muehle0001", titel: "Mühle", absatz: "st0001", alt: "Steht seit 1190.", neu: "Steht seit 1205.", akte: A,
  profil_name: "Wiki-Lektor", modell: "claude-sonnet-5-6", bearbeitet: false, neuigkeit: false, zurueckgenommen: null, lage: "angenommen", ...mehr,
});

function zustand() {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  return z;
}
async function bericht(a = ansicht()) {
  vi.mocked(kern.ladeKiakte).mockResolvedValue(a);
  const z = zustand();
  const { container } = render(MitSeite, { zustand: z, seite: kiseite(B, `bericht-${A}`) });
  await screen.findByRole("heading", { level: 3 });
  if (!screen.queryByRole("region", { name: "Vorschlag für Mühle" })) await fireEvent.click(screen.getByRole("button", { expanded: false, name: /^Baujahr / }));
  await screen.findByRole("region", { name: "Vorschlag für Mühle" });
  return { z, container };
}
const V = "Vorschlag für „Mühle“";
const knopf = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const klick = (name: string | RegExp) => fireEvent.click(knopf(name));
/** Ein erledigter Fund ist eine Zeile (0.5.8). Erst aufgeklappt zeigt er wieder alles. */
const klappeAuf = async (ausgang: string) => fireEvent.click(await screen.findByRole("button", { name: `Baujahr ${ausgang}`, expanded: false }));

beforeEach(() => {
  vi.resetAllMocks();
  horcher.clear();
  vergissKientwuerfe();
  vi.mocked(kern.hoere).mockImplementation((async (ereignis: string, wenn: (n: kern.Nachricht<unknown>) => void) => {
    if (ereignis === "kiauftrag") horcher.add(wenn);
    return () => horcher.delete(wenn);
  }) as unknown as typeof kern.hoere);
  vi.mocked(kern.ladeKistand).mockResolvedValue({ schluessel: "WXYZ" } as kern.Kistand);
  vi.mocked(kern.ladeKivorschau).mockResolvedValue({ anbieter: "Claude", modell: "claude-sonnet-5-6", profil_name: "", blick: "nur_offenes", artikel: [], mit_geheimem: 0, bilder: 0, entscheidungen: 0, zurueckgehalten: [], unlesbar: 0, beschaedigt: 0, doppelt: 0, ausgelassen: [], hoechstens: 1, abdruck: "a", hindernis: null });
});

describe("Annehmen", () => {
  it("nimmt ohne Haken leise an, lädt den Bericht neu und führt zur Stelle", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "angenommen", eintrag: "eintrag000001" });
    const { z } = await bericht();
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(undefined, "angenommen"));
    expect(screen.getByRole<HTMLInputElement>("switch", { name: /Als Neuigkeit für die Spieler zeigen/ }).checked).toBe(false);
    await klick(`${V} annehmen`);
    expect(kern.nimmKivorschlagAn).toHaveBeenCalledExactlyOnceWith(B, A, 1, null, [], false);
    await klappeAuf("Vorschlag angenommen");
    screen.getByText("Angenommen");
    expect(screen.queryByRole("button", { name: `${V} annehmen` })).toBeNull();
    expect(z.notiz).toBe("Angenommen. „Mühle“ ist geändert.");
    z.notizZiel!.tu();
    expect([z.flaeche.aktiveSeite, z.absatzziel?.absatz]).toEqual([artikelseite(B, "muehle0001"), "st0001"]);
  });

  it("nennt die angenommene neue Fassung und führt zu ihrem Bericht", async () => {
    const a = ansicht(undefined, "neu_geschrieben");
    a.lagen[0].neuer_bericht = "akte00002";
    const { z } = await bericht(a);
    screen.getByText("Neu geschrieben und angenommen");
    screen.getByText("Fund erledigt");
    expect(screen.queryByText(/seit der Prüfung geändert/)).toBeNull();
    for (const weg of ["Neu prüfen", `${V} annehmen`, "Im Editor öffnen", "Fund ablehnen"]) expect(screen.queryByRole("button", { name: weg })).toBeNull();
    vi.mocked(kern.ladeKiakte).mockReturnValue(new Promise(() => {}));
    await klick("Neuen Bericht öffnen");
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00002"));
  });

  it("schickt den bearbeiteten Text und den Haken mit", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "angenommen", eintrag: "eintrag000001" });
    await bericht();
    await klick(`${V} bearbeiten`);
    await fireEvent.input(screen.getByLabelText("Dein Text für die ganze Stelle"), { target: { value: "Steht seit 1206." } });
    await fireEvent.click(screen.getByRole("switch"));
    await klick(`${V} annehmen`);
    expect(kern.nimmKivorschlagAn).toHaveBeenCalledWith(B, A, 1, "Steht seit 1206.", [], true);
  });

  it("warnt nach Geheimem, bestätigt nur auf eigenen Klick und merkt sich jede Bestätigung", async () => {
    vi.mocked(kern.nimmKivorschlagAn)
      .mockResolvedValueOnce({ art: "nachfragen", gruende: ["geheimes"], alt: "Alt.", neu: "Neu." })
      .mockResolvedValueOnce({ art: "nachfragen", gruende: ["artikel_geaendert"], alt: "Alt.", neu: "Neu." })
      .mockResolvedValueOnce({ art: "angenommen", eintrag: "eintrag000001" });
    await bericht();
    await klick(`${V} annehmen`);
    await screen.findByText(/Diese Stelle ist offen, aber der Auftrag kannte Geheimes\. Vergleiche beide Fassungen, bevor du annimmst\./);
    const frage = screen.getByRole("group", { name: "Rückfrage" });
    expect(document.activeElement, "ein zweiter Tastendruck nimmt nicht an").toBe(frage);
    expect(within(frage).getAllByRole("button").map((k) => k.textContent)).toEqual(["Neu schreiben lassen, nur mit Offenem", "Trotzdem annehmen", "Abbrechen"]);
    expect(within(frage).getAllByRole("region").map((r) => r.textContent!.trim())).toEqual(["Jetzt Alt.", "Vorschlag Neu."]);
    await klick("Trotzdem annehmen");
    await screen.findByText(/an anderer Stelle geändert/);
    await klick("Trotzdem annehmen");
    expect(vi.mocked(kern.nimmKivorschlagAn).mock.calls.map((c) => c[4])).toEqual([[], ["geheimes"], ["geheimes", "artikel_geaendert"]]);
  });

  it("vergisst Bestätigungen nach „Abbrechen“", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "nachfragen", gruende: ["geheimes"], alt: "Alt.", neu: "Neu." });
    await bericht();
    await klick(`${V} annehmen`);
    await screen.findByRole("group", { name: "Rückfrage" });
    await klick("Abbrechen");
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("region", { name: "Vorschlag für Mühle" })));
    await klick(`${V} annehmen`);
    expect(vi.mocked(kern.nimmKivorschlagAn).mock.calls.map((c) => c[4])).toEqual([[], []]);
  });

  it("lässt eine Abweisung nicht bestätigen und schreibt nur über die Vorschau neu", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "abgewiesen", grund: "verdacht", verdacht: [{ wort: "Mondkreis", grund: "geheimer_artikel" }] });
    const stelle = (kennung: string, ort: kern.Kifundstelle["ort"] = "absatz"): kern.Kifundstelle => ({ ort, kennung, titel: "Geheimtitel", absatz: null, zitat: "z", abdruck: "a", geheim: true });
    const stellen = [stelle("muehle0001"), stelle("bach000001"), stelle("bach000001", "angaben"), stelle("eintrag00001", "entscheidung")];
    const { container } = await bericht(ansicht([vorschlag({ neu: "Der Mondkreis baute sie." })], "offen", [fund({ stellen })]));
    await klick(`${V} annehmen`);
    await screen.findByText(/So nicht: „Mondkreis“ steht nur in Geheimem\. Ändere den Text oder lass ihn nur mit Offenem neu schreiben\./);
    expect(screen.queryByRole("button", { name: "Trotzdem annehmen" })).toBeNull();
    expect(container.querySelector("mark")!.textContent).toBe("Mondkreis");
    await klick("Neu schreiben lassen, nur mit Offenem");
    expect(knopf("Weiter zur Vorschau").disabled, "ohne Wunsch weiß Claude nicht, was anders werden soll").toBe(true);
    await fireEvent.input(screen.getByLabelText(/Was soll an der Stelle anders werden\?/), { target: { value: " Baujahr 1205 " } });
    await klick("Weiter zur Vorschau");
    await screen.findByText("Dieser Auftrag bekommt nur, was auch Spieler sehen dürfen.");
    expect(kern.ladeKivorschau).toHaveBeenCalledWith({ bereich: B, art: "korrektur", profil: "wiki-lektor", artikel: "muehle0001", absatz: "st0001", dazu: ["bach000001"], text: "Baujahr 1205", aus: { akte: A, was: "vorschlag", nr: 1 } });
  });

  it("lässt das Profil neu schreiben, das der Kern nennt", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "nachfragen", gruende: ["geheimes"], alt: "Steht seit 1190.", neu: "Steht seit 1205." });
    await bericht({ ...ansicht(), neuschreiber: "chronist" });
    await klick(`${V} annehmen`);
    await fireEvent.click(await screen.findByRole("button", { name: "Neu schreiben lassen, nur mit Offenem" }));
    await fireEvent.input(screen.getByLabelText(/Was soll an der Stelle anders werden\?/), { target: { value: "Baujahr 1205" } });
    await klick("Weiter zur Vorschau");
    await waitFor(() => expect(kern.ladeKivorschau).toHaveBeenCalledWith(expect.objectContaining({ art: "korrektur", profil: "chronist" })));
  });

  it("zeigt bei einem bearbeiteten Text, was daran geheim ist", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "abgewiesen", grund: "verdacht", verdacht: [{ wort: "Dolch", grund: "nur_im_geheimen" }, { wort: "611", grund: "nur_im_geheimen" }] });
    await bericht();
    await klick(`${V} bearbeiten`);
    await fireEvent.input(screen.getByLabelText("Dein Text für die ganze Stelle"), { target: { value: "Ein Dolch von 611." } });
    await klick(`${V} annehmen`);
    await screen.findByText(/So nicht: „Dolch“, „611“ stehen nur in Geheimem\./);
    expect(screen.getByRole("region", { name: "Dein Text" }).querySelectorAll("mark").length).toBe(2);
    // Wer weiterschreibt, sieht die alte Abweisung nicht mehr, sein Text bleibt.
    await fireEvent.input(screen.getByLabelText("Dein Text für die ganze Stelle"), { target: { value: "Ein Messer." } });
    expect(screen.queryByText(/So nicht/)).toBeNull();
    expect(screen.getByLabelText<HTMLTextAreaElement>("Dein Text für die ganze Stelle").value).toBe("Ein Messer.");
  });

  it("weist einen eigenen Auftrag mit Geheimem ohne Umweg ab", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "abgewiesen", grund: "nur_neu_schreiben", verdacht: [] });
    await bericht();
    await klick(`${V} annehmen`);
    const frage = await screen.findByRole("group", { name: "Abgewiesen" });
    expect(frage.textContent).toContain("Diese Stelle ist offen, und dein Auftrag durfte Geheimes sehen. Lass sie nur mit Offenem neu schreiben.");
    expect(within(frage).getAllByRole("button").map((k) => k.textContent)).toEqual(["Neu schreiben lassen, nur mit Offenem", "Abbrechen"]);
  });

  it("weist eigenen Text ab, wenn Geheimes zum Vergleichen fehlt", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "abgewiesen", grund: "geheimes_fehlt", verdacht: [] });
    await bericht();
    await klick(`${V} annehmen`);
    const frage = await screen.findByRole("group", { name: "Abgewiesen" });
    expect(frage.textContent).toContain("Deshalb kann die App deinen Text nicht auf Geheimes prüfen.");
    expect(within(frage).getAllByRole("button").map((k) => k.textContent)).toEqual(["Neu schreiben lassen, nur mit Offenem", "Abbrechen"]);
  });

  it("nimmt eine geänderte Stelle nicht an, zeigt den Stand und prüft mit Vorschau neu", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "geaendert", jetzt: "Steht seit 1300.", alt: "Steht seit 1190.", neu: "Steht seit 1205." });
    const { z } = await bericht();
    await klick(`${V} annehmen`);
    await screen.findByText("Diese Stelle hat sich seit der Prüfung geändert. Der Vorschlag passt nicht mehr. Lass sie neu prüfen.");
    expect(screen.getByRole("region", { name: "Steht jetzt da" }).textContent).toContain("Steht seit 1300.");
    expect(screen.queryByRole("button", { name: `${V} annehmen` })).toBeNull();
    await klick("Neu prüfen");
    await screen.findByTestId("kivorschau");
    expect(kern.ladeKivorschau).toHaveBeenCalledWith(expect.objectContaining({ art: "widerspruch", artikel: "bach000001" }));
    await fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Abbrechen" }));
    await klick("Im Editor öffnen");
    expect(z.flaeche.aktiveSeite).toBe(bearbeitungsseite(B, "muehle0001"));
  });

  it("sagt ohne Kennung, was zu tun ist, und nennt verlorene Verweise", async () => {
    await bericht(ansicht([vorschlag({ absatz: null, verliert: 2, verliert_geheim: 1 })], "ohne_kennung"));
    screen.getByText("Speichere den Artikel einmal im Editor, dann lässt sich der Vorschlag annehmen.");
    screen.getByText("2 Verweise fallen dabei weg. Davon führt einer zu einem geheimen Artikel.");
    expect(screen.queryByRole("button", { name: `${V} annehmen` })).toBeNull();
    knopf("Im Editor öffnen");
    knopf(`${V} ablehnen`);
  });

  it("zeigt einen Fehler und behält den bearbeiteten Text", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockRejectedValue("Der neue Text ist leer.");
    await bericht();
    await klick(`${V} bearbeiten`);
    await fireEvent.input(screen.getByLabelText("Dein Text für die ganze Stelle"), { target: { value: "" } });
    await klick(`${V} annehmen`);
    await screen.findByText(/Der neue Text ist leer\./);
    expect(vi.mocked(kern.nimmKivorschlagAn).mock.calls[0][3], "leer ist nicht dasselbe wie unverändert").toBe("");
    expect(screen.getByLabelText<HTMLTextAreaElement>("Dein Text für die ganze Stelle").value).toBe("");
  });

  it("lädt nach, wenn man aus dem Editor in den Tab zurückkommt", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht([vorschlag()], "ohne_kennung"));
    const z = zustand();
    const tab = z.flaeche.aktiverTab().nr;
    render(MitKomponente, { props: { zustand: z, komponente: Bericht, eigenschaften: { bereich: B, id: A } }, context: new Map([["tab", tab]]) });
    await screen.findByText(/Speichere den Artikel einmal im Editor/);
    expect(kern.ladeKiakte).toHaveBeenCalledTimes(1);
    z.flaeche.oeffne(bearbeitungsseite(B, "muehle0001"));
    await tick();
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht());
    z.flaeche.waehle(0, tab);
    await waitFor(() => knopf(`${V} annehmen`));
  });
});

describe("Eigener Text", () => {
  const DEIN = "Dein Text für die ganze Stelle";
  const feld = () => screen.getByLabelText<HTMLTextAreaElement>(DEIN);
  const schreibe = (value: string) => fireEvent.input(feld(), { target: { value } });
  const stelle = () => screen.getByRole("region", { name: "Vorschlag für Mühle" });

  it("übersteht den Wechsel der Seite, ebenso der Wunsch", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "abgewiesen", grund: "nur_neu_schreiben", verdacht: [] });
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht());
    const eins = render(MitSeite, { zustand: zustand(), seite: kiseite(B, `bericht-${A}`) });
    await screen.findByRole("region", { name: "Vorschlag für Mühle" });
    await klick(`${V} bearbeiten`);
    await waitFor(() => expect(document.activeElement).toBe(feld()));
    await schreibe("MEIN TEXT");
    await klick(`${V} annehmen`);
    await screen.findByRole("group", { name: "Abgewiesen" });
    await klick("Neu schreiben lassen, nur mit Offenem");
    await fireEvent.input(screen.getByLabelText(/Was soll an der Stelle anders werden\?/), { target: { value: "Kürzer." } });
    eins.unmount();
    await bericht();
    expect(feld().value).toBe("MEIN TEXT");
    expect(screen.getByLabelText<HTMLTextAreaElement>(/Was soll an der Stelle/).value).toBe("Kürzer.");
  });

  it("bleibt zu sehen, wenn sich die Stelle ändert", async () => {
    await bericht();
    await klick(`${V} bearbeiten`);
    await schreibe("MEIN [TEXT](artikel:bach000001)");
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(undefined, "geaendert"));
    sage({});
    const da = await screen.findByLabelText<HTMLTextAreaElement>("Dein Text, zum Kopieren");
    expect([da.value, da.readOnly]).toEqual(["MEIN [TEXT](artikel:bach000001)", true]);
  });

  it("heißt auch in der Antwort „geändert“ so", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "geaendert", jetzt: "Steht seit 1300.", alt: "Steht seit 1190.", neu: "MEIN TEXT" });
    await bericht();
    await klick(`${V} bearbeiten`);
    await schreibe("MEIN TEXT");
    await klick(`${V} annehmen`);
    expect((await screen.findByRole("region", { name: "Dein Text" })).textContent).toContain("MEIN TEXT");
    expect(screen.queryByRole("region", { name: "Vorschlag" })).toBeNull();
    await waitFor(() => expect(document.activeElement).toBe(stelle()));
  });

  it("steht nach dem Annehmen im Bericht, nicht der Vorschlag", async () => {
    const a = ansicht(undefined, "angenommen");
    a.lagen[0].eigener = "MEIN TEXT";
    await bericht(a);
    screen.getByText("Angenommen, von dir bearbeitet");
    expect(screen.getByRole("region", { name: "Dein Text" }).textContent).toContain("MEIN TEXT");
    expect(screen.queryByRole("region", { name: "Vorschlag" })).toBeNull();
  });

  it("geht nur nach einer Rückfrage weg", async () => {
    await bericht();
    await klick(`${V} bearbeiten`);
    await schreibe("MEIN TEXT");
    await klick("Bearbeitung verwerfen");
    const frage = screen.getByRole("alertdialog");
    await fireEvent.click(within(frage).getByRole("button", { name: "Abbrechen" }));
    expect(feld().value).toBe("MEIN TEXT");
    await klick("Bearbeitung verwerfen");
    await klick("Verwerfen");
    expect(screen.queryByLabelText(DEIN)).toBeNull();
    // Wer nichts geändert hat, wird nicht gefragt.
    await klick(`${V} bearbeiten`);
    await klick("Bearbeitung verwerfen");
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(screen.queryByLabelText(DEIN)).toBeNull();
  });

  it("nimmt eine alte Fehlermeldung beim Weiterschreiben weg", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockRejectedValue("Der neue Text ist derselbe wie der alte.");
    await bericht();
    await klick(`${V} annehmen`);
    await screen.findByText(/derselbe wie der alte/);
    await klick(`${V} bearbeiten`);
    expect(screen.queryByText(/derselbe wie der alte/)).toBeNull();
    await klick(`${V} annehmen`);
    await screen.findByText(/derselbe wie der alte/);
    await schreibe("Anders.");
    expect(screen.queryByText(/derselbe wie der alte/)).toBeNull();
  });

  it("lässt sich nicht ändern, während angenommen wird, und Ablehnen wartet auch", async () => {
    let fertig = (_: kern.Kiannahme) => {};
    vi.mocked(kern.nimmKivorschlagAn).mockReturnValue(new Promise((r) => (fertig = r)));
    await bericht();
    await klick(`${V} bearbeiten`);
    await klick(`${V} annehmen`);
    const gesperrt = () => [feld().readOnly, screen.getByRole<HTMLInputElement>("switch").disabled, knopf(`${V} ablehnen`).disabled, knopf(`${V} später entscheiden`).disabled];
    expect(gesperrt()).toEqual([true, true, true, true]);
    fertig({ art: "abgewiesen", grund: "nur_neu_schreiben", verdacht: [] });
    await waitFor(() => expect(gesperrt()).toEqual([false, false, false, false]));
  });

  it("behält den Wunsch, bis der Auftrag läuft", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "abgewiesen", grund: "nur_neu_schreiben", verdacht: [] });
    vi.mocked(kern.starteKiauftrag).mockResolvedValue("akte00002");
    await bericht();
    await klick(`${V} annehmen`);
    await screen.findByRole("group", { name: "Abgewiesen" });
    await klick("Neu schreiben lassen, nur mit Offenem");
    const wunsch = () => screen.queryByLabelText<HTMLTextAreaElement>(/Was soll an der Stelle anders werden\?/);
    await fireEvent.input(wunsch()!, { target: { value: "Kürzer." } });
    await klick("Weiter zur Vorschau");
    await screen.findByTestId("kivorschau");
    await fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Abbrechen" }));
    expect(wunsch()!.value).toBe("Kürzer.");
    await klick("Weiter zur Vorschau");
    await screen.findByTestId("kivorschau");
    await waitFor(() => expect(knopf("Starten").disabled).toBe(false));
    await klick("Starten");
    await waitFor(() => expect(wunsch()).toBeNull());
  });
});

describe("Nach dem Annehmen", () => {
  it("lädt einen offenen Artikel neu und hält den Fokus", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValue({ art: "angenommen", eintrag: "eintrag000001" });
    await bericht();
    const vorher = textstaende[`${B}:muehle0001`] ?? 0;
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(undefined, "angenommen"));
    await klick(`${V} annehmen`);
    const zeile = await screen.findByRole("button", { name: "Baujahr Vorschlag angenommen" });
    expect(textstaende[`${B}:muehle0001`]).toBe(vorher + 1);
    await waitFor(() => expect(document.activeElement).toBe(zeile));
  });

  it("gilt der neu geladene Stand und nicht die Antwort von vorhin", async () => {
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValueOnce({ art: "geaendert", jetzt: "Steht seit 1300.", alt: "Steht seit 1190.", neu: "Steht seit 1205." });
    await bericht();
    await klick(`${V} annehmen`);
    await screen.findByRole("region", { name: "Steht jetzt da" });
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht());
    sage({});
    await waitFor(() => knopf(`${V} annehmen`));
    // Ebenso bei einer Rückfrage, wenn er anderswo schon angenommen wurde.
    vi.mocked(kern.nimmKivorschlagAn).mockResolvedValueOnce({ art: "nachfragen", gruende: ["geheimes"], alt: "Alt.", neu: "Neu." });
    await klick(`${V} annehmen`);
    await screen.findByRole("group", { name: "Rückfrage" });
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(undefined, "angenommen"));
    sage({});
    await klappeAuf("Vorschlag angenommen");
    screen.getByText("Angenommen");
    expect(screen.queryByRole("group", { name: "Rückfrage" })).toBeNull();
  });
});

describe("Ablehnen", () => {
  it("unterscheidet sichtbar den Fund vom Vorschlag und stellt ihn ans Ende", async () => {
    await bericht();
    expect(screen.getAllByRole("button", { name: /ablehnen$|entscheiden$/ }).map((k) => k.textContent)).toEqual(["Ablehnen", "Später", "Fund ablehnen", "Fund später"]);
  });

  it("nimmt den zweiten Klick eines Doppelklicks nicht als Grund", async () => {
    await bericht();
    await klick(`${V} ablehnen`);
    await fireEvent.click(knopf("Falsch verstanden"), { detail: 2 });
    expect(kern.setzeKibescheid).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Falsch verstanden"), { detail: 1 });
    expect(kern.setzeKibescheid).toHaveBeenCalledTimes(1);
  });

  it("nennt einen Fund erledigt, wenn jeder Vorschlag entschieden ist", async () => {
    const a = ansicht([vorschlag(), vorschlag({ nr: 2 })], "angenommen");
    a.lagen[1].lage = "offen";
    vi.mocked(kern.ladeKiakte).mockResolvedValue(a);
    render(MitSeite, { zustand: zustand(), seite: kiseite(B, `bericht-${A}`) });
    await screen.findByRole("button", { name: "Fund „Baujahr“ ablehnen" });
    const b = ansicht([vorschlag(), vorschlag({ nr: 2, bescheid: "nicht_wichtig" })], "angenommen");
    b.lagen[1].lage = "offen";
    vi.mocked(kern.ladeKiakte).mockResolvedValue(b);
    sage({});
    await klappeAuf("1 von 2 Vorschlägen angenommen");
    screen.getByText("Fund erledigt");
    expect(screen.queryByRole("group", { name: "Fund „Baujahr“" })).toBeNull();
  });

  it("nimmt „Später“ wieder zurück", async () => {
    await bericht(ansicht([vorschlag({ bescheid: "zurueckgestellt" })]));
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht());
    await klick(`${V} wieder öffnen`);
    expect(kern.setzeKibescheid).toHaveBeenCalledWith(B, { akte: A, was: "vorschlag", nr: 1 }, "offen");
    await waitFor(() => knopf(`${V} später entscheiden`));
  });

  it("lehnt einen Fund mit einem von fünf Gründen ab, auch seine Vorschläge, und öffnet ihn wieder", async () => {
    await bericht();
    await klick("Fund „Baujahr“ ablehnen");
    const leiste = screen.getByRole("group", { name: "Fund „Baujahr“" });
    expect(within(leiste).getAllByRole("button").map((k) => k.textContent)).toEqual(["Das ist beabsichtigt", "Falsch verstanden", "Ändere ich selbst", "Nicht wichtig", "Als endgültige Entscheidung speichern", "Abbrechen"]);
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht(undefined, "offen", [fund({ bescheid: "nicht_wichtig" })]));
    await klick("Nicht wichtig");
    expect(kern.setzeKibescheid).toHaveBeenCalledWith(B, { akte: A, was: "fund", nr: 1 }, "nicht_wichtig");
    await klappeAuf("Abgelehnt: Nicht wichtig");
    expect(screen.queryByRole("button", { name: `${V} annehmen` })).toBeNull();
    expect(kern.nimmKivorschlagAn).not.toHaveBeenCalled();
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht());
    await klick("Fund „Baujahr“ wieder öffnen");
    expect(kern.setzeKibescheid).toHaveBeenLastCalledWith(B, expect.anything(), "offen");
    await waitFor(() => knopf(`${V} annehmen`));
  });

  it("stellt einen Vorschlag zurück, er bleibt annehmbar", async () => {
    await bericht();
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht([vorschlag({ bescheid: "zurueckgestellt" })]));
    await klick(`${V} später entscheiden`);
    expect(kern.setzeKibescheid).toHaveBeenCalledWith(B, { akte: A, was: "vorschlag", nr: 1 }, "zurueckgestellt");
    await screen.findByText("Zurückgestellt");
    knopf(`${V} annehmen`);
  });

  it("sagt, wenn es nicht ging", async () => {
    vi.mocked(kern.setzeKibescheid).mockRejectedValue("Die Platte ist voll.");
    await bericht();
    await klick(`${V} ablehnen`);
    await klick("Ändere ich selbst");
    await screen.findByText(/Die Platte ist voll\./);
    expect(screen.queryByText(/^Abgelehnt/)).toBeNull();
  });
});

describe("Vergleich", () => {
  it("hebt nur ganze Wörter hervor, sagt „geheim“ dazu und zeigt nie HTML", () => {
    const { container } = render(Vergleich, {
      links: { name: "Jetzt", text: "Alt." },
      rechts: { name: "Neu", text: "<b>Rabe</b> (C++) und Rabenau, siehe [Odila](artikel:odila0001)." },
      verdacht: [{ wort: "Rabe", grund: "geheimer_artikel" }, { wort: "1251", grund: "nur_im_geheimen" }, { wort: "Stiller Bund", grund: "verweis" }],
    });
    expect(container.querySelector("b")).toBeNull();
    const neu = screen.getByRole("region", { name: "Neu" });
    expect([...neu.querySelectorAll("mark")].map((m) => m.textContent)).toEqual(["Rabe"]);
    expect(neu.textContent).toContain("geheim");
    expect(container.textContent).toMatch(/Darin steckt „1251“ geheim/);
    expect(container.textContent).toMatch(/Ein Verweis führt zu „Stiller Bund“ geheim/);
    // Das Ziel eines Verweises steht nicht im Text, also wird ein neues genannt.
    screen.getByText("Ein neues Ziel hat der Verweis „Odila“.");
  });
});

describe("Verlauf", () => {
  const seite = kiseite(B, "verlauf");
  async function verlauf(...zeilen: Kiprotokollzeile[]) {
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen, unlesbar: [] });
    const z = zustand();
    render(MitSeite, { zustand: z, seite });
    if (zeilen.length) await screen.findAllByRole("link", { name: "Mühle" });
    return z;
  }
  const zuruecknehmen = /^Änderung an „Mühle“ vom .* zurücknehmen$/;

  it("nimmt zurück und lädt neu", async () => {
    vi.mocked(kern.nimmKiaenderungZurueck).mockResolvedValue({ art: "zurueckgenommen" });
    const z = await verlauf(zeile({ bearbeitet: true }));
    screen.getByText(/Wiki-Lektor, Sonnet 5\.6, von dir bearbeitet\./);
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [zeile({ zurueckgenommen: "2026-12-23T10:00:00Z", lage: "geaendert" })], unlesbar: [] });
    await klick(zuruecknehmen);
    expect(kern.nimmKiaenderungZurueck).toHaveBeenCalledExactlyOnceWith(B, "eintrag000001", false);
    await screen.findByText(/^Zurückgenommen am 23\.12\.2026/);
    expect(z.notiz).toBe("Die alte Fassung steht wieder da.");
    expect(screen.queryByRole("button", { name: zuruecknehmen })).toBeNull();
  });

  it("lädt nach dem Zurücknehmen einen offenen Artikel neu und hält den Fokus in der Zeile", async () => {
    vi.mocked(kern.nimmKiaenderungZurueck).mockResolvedValue({ art: "zurueckgenommen" });
    await verlauf(zeile());
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [zeile({ zurueckgenommen: "2026-12-23T10:00:00Z" })], unlesbar: [] });
    const vorher = textstaende[`${B}:muehle0001`] ?? 0;
    knopf(zuruecknehmen).focus();
    await klick(zuruecknehmen);
    await screen.findByText(/^Zurückgenommen am/);
    expect(textstaende[`${B}:muehle0001`]).toBe(vorher + 1);
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("listitem")));
  });

  it("sagt, wenn nur die Sichtbarkeit anders ist, und hält beim Schließen den Fokus", async () => {
    vi.mocked(kern.nimmKiaenderungZurueck).mockResolvedValue({ art: "geaendert", jetzt: "Steht seit 1205.", alt: "Steht seit 1190.", neu: "Steht seit 1205." });
    await verlauf(zeile({ lage: "geaendert" }));
    await klick(zuruecknehmen);
    await screen.findByText(/Der Text ist noch der angenommene, aber wer die Stelle sieht, hat sich seit dem Annehmen geändert\./);
    await klick("Schließen");
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("listitem")));
  });

  it("nennt unlesbare Einträge", async () => {
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [], unlesbar: ["eintrag000009.json"] });
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByText(/lassen sich nicht lesen und deshalb nicht zurücknehmen: eintrag000009\.json/);
    expect(screen.queryByText(/^Noch ist nichts angenommen/)).toBeNull();
    expect(screen.queryByText(/wird geladen/)).toBeNull();
  });

  it("zeigt beide Fassungen, wenn die Stelle von Hand geändert ist", async () => {
    vi.mocked(kern.nimmKiaenderungZurueck).mockResolvedValue({ art: "geaendert", jetzt: "Steht seit 1300.", alt: "Steht seit 1190.", neu: "Steht seit 1205." });
    const z = await verlauf(zeile({ lage: "geaendert" }));
    await klick(zuruecknehmen);
    await screen.findByText(/Die Stelle hat sich seit dem Annehmen geändert\. Es wurde nichts überschrieben\. Hier sind beide Fassungen\./);
    expect(screen.getByRole("region", { name: "Steht jetzt da" }).textContent).toContain("Steht seit 1300.");
    expect(screen.getByRole("region", { name: "Alte Fassung" }).textContent).toContain("Steht seit 1190.");
    expect(screen.queryByRole("button", { name: "Trotzdem zurücknehmen" })).toBeNull();
    expect(z.notiz).toBeNull();
  });

  it("fragt, wenn die alte Fassung inzwischen Geheimes nennt", async () => {
    vi.mocked(kern.nimmKiaenderungZurueck)
      .mockResolvedValueOnce({ art: "nachfragen", verdacht: [{ wort: "Rabe", grund: "geheimer_artikel" }], alt: "Der Rabe.", neu: "Ein Vogel." })
      .mockResolvedValueOnce({ art: "zurueckgenommen" });
    await verlauf(zeile());
    await klick(zuruecknehmen);
    await screen.findByText(/Die alte Fassung nennt „Rabe“\. Das ist inzwischen geheim, die Stelle ist offen\./);
    expect(screen.getByRole("region", { name: "Alte Fassung" }).querySelector("mark")!.textContent).toBe("Rabe");
    await klick("Trotzdem zurücknehmen");
    expect(kern.nimmKiaenderungZurueck).toHaveBeenLastCalledWith(B, "eintrag000001", true);
  });

  it("fragt auch, wenn Beschädigtes sich nicht vergleichen lässt", async () => {
    vi.mocked(kern.nimmKiaenderungZurueck)
      .mockResolvedValueOnce({ art: "nachfragen", verdacht: [], unvollstaendig: true, alt: "Der Rabe.", neu: "Ein Vogel." })
      .mockResolvedValueOnce({ art: "zurueckgenommen" });
    await verlauf(zeile());
    await klick(zuruecknehmen);
    await screen.findByText(/Ob die alte Fassung etwas Geheimes nennt, kann die App deshalb nicht sicher sagen\./);
    expect(screen.queryByText(/Die alte Fassung nennt/)).toBeNull();
    await klick("Trotzdem zurücknehmen");
    expect(kern.nimmKiaenderungZurueck).toHaveBeenLastCalledWith(B, "eintrag000001", true);
  });

  it("nennt eine abgebrochene Annahme so und bietet dort nichts an", async () => {
    await verlauf(zeile({ lage: "nicht_geschehen" }));
    screen.getByText("Nicht geschehen");
    screen.getByText(/Die App endete, bevor der Artikel geschrieben war\./);
    expect(screen.queryByRole("button", { name: zuruecknehmen })).toBeNull();
  });

  it("lädt nach, wenn anderswo etwas angenommen wird, aber nicht für fremde Bereiche", async () => {
    await verlauf();
    await screen.findByText(/^Noch ist nichts angenommen\./);
    sage({ bereich: "anderer01" });
    expect(kern.ladeKiprotokoll).toHaveBeenCalledTimes(1);
    vi.mocked(kern.ladeKiprotokoll).mockResolvedValue({ zeilen: [zeile()], unlesbar: [] });
    sage({});
    await screen.findByRole("link", { name: "Mühle" });
  });

  it("zeigt Spielern nichts", () => {
    const z = zustand();
    z.rolle = "spieler" as Zustand["rolle"];
    render(MitSeite, { zustand: z, seite });
    expect(kern.ladeKiprotokoll).not.toHaveBeenCalled();
    screen.getByText(/Diese Seite gibt es nur für die Spielleitung\./);
  });
});

it("Verlauf nennt einen Fehler beim Laden", async () => {
  vi.mocked(kern.ladeKiprotokoll).mockRejectedValue("Gesperrt.");
  render(MitKomponente, { zustand: zustand(), komponente: Verlauf, eigenschaften: { bereich: B } });
  await screen.findByText(/Gesperrt\./);
});
