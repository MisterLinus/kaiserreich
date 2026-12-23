// 0.5.0, Schritt 6: Profile, Vorlagen, Zielstelle, Bilder und Bauauftrag in
// der Oberfläche. Was gesendet und gespeichert wird, prüfen die Rust-Tests.
// Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  dateiUrl: vi.fn((pfad: string) => `bild:${pfad}`),
  ladeKivorschau: vi.fn(),
  starteKiauftrag: vi.fn(),
  ladeKistand: vi.fn(),
  ladeKiakte: vi.fn(),
  ladeKiuebersicht: vi.fn(),
  ladeKiprofile: vi.fn(),
  speichereKiprofil: vi.fn(),
  entferneKiprofil: vi.fn(),
  holeKiprofilAusDatei: vi.fn(),
  ladeKivorlagen: vi.fn(),
  speichereKivorlage: vi.fn(),
  entferneKivorlage: vi.fn(),
  ladeEntwurf: vi.fn(),
  ladeKiartikelbilder: vi.fn(),
  ladeKibildangaben: vi.fn(),
  nimmKibildAn: vi.fn(),
  entferneKibildangabe: vi.fn(),
  legeKibildangabenBeiseite: vi.fn(),
  setzeKibescheid: vi.fn(),
}));

import Auftragsdialog from "../src/ansichten/ki/Auftragsdialog.svelte";
import { gemerkt } from "../src/ansichten/ki/entwurf.svelte";
import * as kern from "../src/lib/kern";
import type { Kiakte, Kiart, Kibericht, Kibildangabenzeile, Kibildvorschlag, Kiprofilanzeige, Kivorlage, Kivorschau, Kivorschlag, Kiwunsch } from "../src/lib/kern";
import { ungespeichert } from "../src/lib/ungespeichert.svelte";
import { kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const B = "bereich1";
const A = "muehle0001";
const D = 1_000_000_000;

const figur: kern.Kifigur = {
  name: "", portraet: null, hintergrund: null, farbe: null, emblem: "feder", persoenlichkeit: "", sprachstil: "", begruessungen: [], reaktionen: {}, ausfuehrlichkeit: "normal", tonfall: "sachlich",
};
const profil = (id: string, name: string, funktionen: Kiart[], mehr: Partial<Kiprofilanzeige> = {}): Kiprofilanzeige => ({
  profil: { format: 1, id, name, beschreibung: `Das ist ${name}.`, funktionen, modell: "claude-sonnet-5-6", verwandte: 15, figur }, standard: true, geaendert: false, portraet_pfad: null, hintergrund_pfad: null, ...mehr,
});
const VIER = [
  profil("wiki-lektor", "Wiki-Lektor", ["widerspruch", "korrektur", "eigener"]),
  profil("bildarchivar", "Bildarchivar", ["bildbeschreibung", "eigener"]),
  profil("kreativ-lektor", "Kreativ-Lektor", ["kreativ", "eigener"]),
  profil("entwicklungsassistent", "Entwicklungsassistent", ["bauauftrag", "eigener"]),
];
const CHRONIST = profil("chronist", "Chronist", ["widerspruch", "korrektur", "eigener"], { standard: false });
CHRONIST.profil.verwandte = 10;

const vorlage = (mehr: Partial<Kivorlage> = {}): Kivorlage => ({ format: 1, id: "vorlage000001", name: "Kürzen", profil: "entwicklungsassistent", text: "Fasse zusammen.", geaendert: "2026-12-23T09:00:00Z", ...mehr });
const liste = (vorlagen: Kivorlage[], unlesbar: string[] = []): kern.Kivorlagenliste => ({ vorlagen, unlesbar });
const vorschau: Kivorschau = {
  anbieter: "Claude", modell: "claude-sonnet-5-6", profil_name: "Wiki-Lektor", blick: "alles",
  artikel: [{ kennung: A, titel: "Mühle", grund: "geprueft", geheim: false, fassung: "a" }],
  mit_geheimem: 0, bilder: 0, entscheidungen: 0, zurueckgehalten: [], unlesbar: 0, beschaedigt: 0, doppelt: 0, ausgelassen: [], hoechstens: D / 5, abdruck: "abc", hindernis: null,
};
const absatz = (id: string | null, text: string, mehr = {}) => ({ id, text, nur_spielleitung: false, ...mehr });
const entwurf = (mehr = {}) =>
  ({
    kennung: A, titel: "Mühle", nur_spielleitung: false,
    absaetze: [
      absatz("st0001", "Die [Mühle](artikel:muehle0001) steht am Bach."),
      absatz("st0002", "Im Keller liegt der Dolch.", { nur_spielleitung: true }),
      absatz("st0003", '```liste\nkategorie = "welt"\n```'),
      absatz(null, "Ein alter Absatz."),
      absatz("st0005", "Nur Anna weiß es.", { nur_spielleitung: true, freigabe: { spieler: ["anna"], gruppen: [] } }),
      absatz("st0006", "  "),
    ],
    ...mehr,
  }) as unknown as kern.Entwurf;
const bild = (nr: number, mehr = {}) => ({ pfad: `karten/bild${nr}.png`, datei: `C:/welt/medien/karten/bild${nr}.png`, lesbar: true, beschrieben: false, ...mehr });

const bildvorschlag = (nr: number, mehr: Partial<Kibildvorschlag> = {}): Kibildvorschlag => ({
  nr, pfad: `karten/bild${nr}.png`, pruefwert: "aa", beschreibung: "Eine Mühle am [Bach](artikel:bach000001). <b>fett</b>", schlagworte: ["Mühle", "Bach"], artikel: [A], bescheid: "offen", bescheid_am: null, ...mehr,
});
const angabe = (mehr: Partial<Kibildangabenzeile> = {}): Kibildangabenzeile => ({
  pfad: "karten/bild1.png", datei: "C:/welt/medien/karten/bild1.png", beschreibung: "Eine Mühle.", schlagworte: ["Mühle"], artikel: [{ kennung: A, titel: "Mühle" }], modell: "claude-sonnet-5-6", akte: "akte00001",
  geaendert: "2026-12-23T09:00:00Z", ausgetauscht: false, ...mehr,
});
const akte = (art: Kiart, bericht: Partial<Kibericht>, wunsch: Partial<Kiwunsch> = { artikel: A }): Kiakte => ({
  id: "akte00001", wunsch: { bereich: B, art, profil: "bildarchivar", ...wunsch }, profil_name: "Bildarchivar", anbieter: "Claude", modell: "claude-sonnet-5-6", blick: "alles",
  begonnen: "2026-12-23T08:00:00Z", beendet: "2026-12-23T08:01:00Z", stand: "fertig", meldung: null, fehler: null, hoechstens: D / 5, kosten: D / 10, uebertragen: "gesendet",
  artikel: wunsch.artikel ? vorschau.artikel : [], ausgelassen: [], entscheidungen: [],
  bericht: { modell: "claude-sonnet-5-6", zusammenfassung: "", funde: [], vorschlaege: [], bilder: [], bauauftrag: null, verworfen: { stellen: 0, funde: 0, vorschlaege: 0 }, ...bericht },
});
const ansicht = (a: Kiakte) => ({ akte: a, unterbrochen: false, lagen: [] });

const knopf = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const feld = (name: string | RegExp) => screen.getByRole<HTMLInputElement>("textbox", { name });
const wahl = (name: string) => screen.getByRole<HTMLSelectElement>("combobox", { name });
const auswahl = (name: string) => [...wahl(name).options].map((o) => o.textContent);
const waehle = (name: string, wert: string) => fireEvent.change(wahl(name), { target: { value: wert } });
const schreibe = (name: string | RegExp, value: string) => fireEvent.input(feld(name), { target: { value } });
const letzterWunsch = () => vi.mocked(kern.ladeKivorschau).mock.lastCall?.[0];

function zustand(rolle = "admin") {
  const z = new Zustand();
  z.rolle = rolle as Zustand["rolle"];
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  return z;
}
function dialog(wunsch: Partial<Kiwunsch> = { artikel: A }) {
  const [z, onschliessen] = [zustand(), vi.fn()];
  return { z, onschliessen, ...render(MitKomponente, { zustand: z, komponente: Auftragsdialog, eigenschaften: { bereich: B, wunsch, onschliessen } }) };
}
function zeige(unter?: string, z = zustand()) {
  return { z, ...render(MitSeite, { zustand: z, seite: kiseite(B, unter) }) };
}

beforeEach(() => {
  vi.resetAllMocks();
  gemerkt.clear();
  vi.mocked(kern.dateiUrl).mockImplementation((pfad) => `bild:${pfad}`);
  vi.mocked(kern.hoere).mockResolvedValue((() => {}) as never);
  vi.mocked(kern.ladeKistand).mockResolvedValue({
    schluessel: "WXYZ", modelle: [{ id: "claude-sonnet-5-6", name: "Sonnet 5.6", eingabe: "", ausgabe: "" }, { id: "claude-opus-5-6", name: "Opus 5.6", eingabe: "", ausgabe: "" }],
  } as unknown as kern.Kistand);
  vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [...VIER, CHRONIST], unlesbar: [] });
  vi.mocked(kern.ladeKivorlagen).mockResolvedValue(liste([]));
  vi.mocked(kern.ladeKivorschau).mockResolvedValue(vorschau);
  vi.mocked(kern.starteKiauftrag).mockResolvedValue("akte00001");
  vi.mocked(kern.ladeEntwurf).mockResolvedValue(entwurf());
  vi.mocked(kern.ladeKiartikelbilder).mockResolvedValue([bild(1), bild(2)]);
  vi.mocked(kern.ladeKibildangaben).mockResolvedValue([]);
  vi.mocked(kern.ladeKiuebersicht).mockResolvedValue({ profile: [], modelle: [], verbraucht: 0, reserviert: 0, frei: D, offen: 0, berichte: { anzahl: 0, bytes: 0, unlesbar: 0 } });
});

describe("Auftrag an einem Artikel", () => {
  it("beginnt mit dem Wiki-Lektor, nennt nur, was am Artikel geht, und fragt nur einmal nach der Vorschau", async () => {
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    // Der Entwicklungsassistent kann hier nur einen eigenen Auftrag.
    expect(auswahl("Profil")).toEqual(["Wiki-Lektor", "Bildarchivar", "Kreativ-Lektor", "Entwicklungsassistent", "Chronist"]);
    expect(auswahl("Auftrag")).toEqual(["Widersprüche suchen", "Eigener Auftrag"]);
    await screen.findByTestId("kivorschau");
    expect(kern.ladeKivorschau).toHaveBeenCalledExactlyOnceWith({ bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: A });
    await waehle("Profil", "entwicklungsassistent");
    expect(screen.queryByRole("combobox", { name: "Auftrag" })).toBeNull();
    screen.getByText("Schreibe zuerst, was Claude tun soll.");
  });

  it("gibt dem fünften Profil den Auftrag und zeigt dessen Zahl der Verwandten", async () => {
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "chronist");
    expect(screen.getByRole<HTMLInputElement>("slider").value).toBe("10");
    await waitFor(() => expect(letzterWunsch()).toEqual({ bereich: B, art: "widerspruch", profil: "chronist", artikel: A }));
  });

  it("eine Stelle wählen", async () => {
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await screen.findByTestId("kivorschau");
    await waehle("Profil", "kreativ-lektor");
    const stellen = within(await screen.findByRole("group", { name: "Stelle im Artikel" }));
    expect(kern.ladeEntwurf).toHaveBeenCalledExactlyOnceWith(B, A);
    // Eingebettete Listen und Leeres fehlen, Verweisziele stehen nicht da.
    expect(stellen.getAllByRole("radio").map((r) => r.closest("label")!.textContent!.replace(/\s+/g, " ").trim())).toEqual([
      "Die Mühle steht am Bach. offen", "Im Keller liegt der Dolch. geheim", "Ein alter Absatz. Ohne Kennung", "Nur Anna weiß es. offen",
    ]);
    expect(stellen.getAllByRole<HTMLInputElement>("radio").map((r) => r.disabled)).toEqual([false, false, true, false]);
    // Ohne Stelle geht nichts an den Kern, und die alte Vorschau ist weg.
    screen.getByText("Wähle zuerst die Stelle, an der Claude arbeiten soll.");
    expect(screen.queryByTestId("kivorschau")).toBeNull();
    expect(knopf("Starten").disabled).toBe(true);
    expect(kern.ladeKivorschau).toHaveBeenCalledTimes(1);
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, blick: "nur_offenes" });
    await fireEvent.click(stellen.getByRole("radio", { name: /steht am Bach/ }));
    await screen.findByText("Dieser Auftrag bekommt nur, was auch Spieler sehen dürfen.");
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(kern.starteKiauftrag).toHaveBeenCalledWith({ bereich: B, art: "kreativ", profil: "kreativ-lektor", artikel: A, absatz: "st0001" }, "abc"));
  });

  it("nennt in einem geheimen Artikel jede Stelle geheim", async () => {
    vi.mocked(kern.ladeEntwurf).mockResolvedValue(entwurf({ nur_spielleitung: true }));
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "kreativ-lektor");
    const gruppe = await screen.findByRole("group", { name: "Stelle im Artikel" });
    expect([...gruppe.querySelectorAll(".marke")].map((m) => m.textContent)).toEqual(["geheim", "geheim", "Ohne Kennung", "geheim"]);
  });

  it("bietet beim eigenen Auftrag den ganzen Artikel an und schickt Bilder nur ohne Stelle", async () => {
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Auftrag", "eigener");
    const ganz = await screen.findByRole<HTMLInputElement>("radio", { name: "Ganzer Artikel" });
    expect(ganz.checked).toBe(true);
    await fireEvent.click(await screen.findByRole("checkbox", { name: /bild1\.png/ }));
    await schreibe("Was soll Claude tun?", "  Fasse zusammen. ");
    expect(knopf("Starten").disabled, "die neue Vorschau fehlt noch").toBe(true);
    await waitFor(() => expect(letzterWunsch()).toEqual({ bereich: B, art: "eigener", profil: "wiki-lektor", artikel: A, bilder: ["karten/bild1.png"], text: "Fasse zusammen." }), { timeout: 2000 });
    await fireEvent.click(screen.getByRole("radio", { name: /Dolch/ }));
    expect(screen.queryByRole("checkbox")).toBeNull();
    await waitFor(() => expect(letzterWunsch()).toEqual({ bereich: B, art: "eigener", profil: "wiki-lektor", artikel: A, absatz: "st0002", text: "Fasse zusammen." }));
    // Zurück beim Prüfauftrag geht der Text nicht mit.
    await waehle("Auftrag", "widerspruch");
    await waitFor(() => expect(letzterWunsch()).toEqual({ bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: A }));
  });

  it("fragt beim Tippen nicht nach jedem Buchstaben", async () => {
    dialog({ profil: "entwicklungsassistent" });
    await screen.findByRole("combobox", { name: "Auftrag" });
    for (const t of ["D", "Di", "Die Suche"]) await schreibe(/aufgefallen/, t);
    await screen.findByTestId("kivorschau", undefined, { timeout: 2000 });
    expect(kern.ladeKivorschau).toHaveBeenCalledExactlyOnceWith({ bereich: B, art: "bauauftrag", profil: "entwicklungsassistent", text: "Die Suche" });
  });

  it("wählt Bilder, höchstens zehn, und keines, das die App nicht öffnen kann", async () => {
    vi.mocked(kern.ladeKiartikelbilder).mockResolvedValue([...Array.from({ length: 11 }, (_, i) => bild(i + 1, { beschrieben: i === 0 })), bild(12, { pfad: "karten/neu.avif", lesbar: false })]);
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "bildarchivar");
    await screen.findByText("Wähle zuerst mindestens ein Bild.");
    await waitFor(() => expect(screen.getAllByRole("checkbox")).toHaveLength(12));
    const haken = screen.getAllByRole<HTMLInputElement>("checkbox");
    expect(haken[11].disabled).toBe(true);
    expect(haken[11].closest("label")!.textContent).toContain("Dieses Format kann die App nicht öffnen");
    expect(haken[11].closest("label")!.querySelector("img")).toBeNull();
    expect(haken[0].closest("label")!.textContent).toContain("schon beschrieben");
    for (const h of haken.slice(0, 10)) await fireEvent.click(h);
    expect(haken[10].disabled, "das elfte").toBe(true);
    screen.getByText("Bilder (10 von höchstens 10)");
    await fireEvent.click(haken[0]);
    expect(haken[10].disabled).toBe(false);
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, bilder: 9 });
    await fireEvent.click(haken[1]);
    await waitFor(() => expect(letzterWunsch()!.bilder).toEqual([3, 4, 5, 6, 7, 8, 9, 10].map((n) => `karten/bild${n}.png`)));
    await waitFor(() => expect(screen.getByTestId("kivorschau").textContent).toContain("1 Artikel, davon keiner mit Geheimem, und 9 Bilder"));
  });

  it("sagt, wenn der Artikel kein Bild hat oder sich die Stellen nicht laden lassen", async () => {
    vi.mocked(kern.ladeKiartikelbilder).mockResolvedValue([]);
    vi.mocked(kern.ladeEntwurf).mockRejectedValue("Nicht lesbar.");
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "bildarchivar");
    await screen.findByText("In diesem Artikel steht kein Bild.");
    await waehle("Profil", "kreativ-lektor");
    await screen.findByText(/Nicht lesbar\./);
    expect(knopf("Starten").disabled).toBe(true);
  });

  it("nimmt bei einer Wiederholung nur, was es noch gibt", async () => {
    vi.mocked(kern.ladeKiartikelbilder).mockResolvedValue([bild(2)]);
    dialog({ bereich: B, art: "bildbeschreibung", profil: "bildarchivar", artikel: A, absatz: null, dazu: [], verwandte: null, text: "", bilder: ["karten/bild1.png", "karten/bild2.png"], aus: null });
    await waitFor(() => expect(letzterWunsch()!.bilder).toEqual(["karten/bild2.png"]));
    expect(screen.queryByRole("combobox"), "Profil und Auftrag stehen fest").toBeNull();
  });

  it("lässt eine Stelle, die es nicht mehr gibt, neu wählen", async () => {
    dialog({ art: "kreativ", profil: "kreativ-lektor", artikel: A, absatz: "weg0001" });
    await screen.findByText("Wähle zuerst die Stelle, an der Claude arbeiten soll.");
    expect(screen.getAllByRole<HTMLInputElement>("radio").some((r) => r.checked)).toBe(false);
  });

  it("geht auch weiter, wenn sich die Profile nicht laden lassen", async () => {
    vi.mocked(kern.ladeKiprofile).mockRejectedValue("Gesperrt.");
    dialog();
    await screen.findByText(/Die Profile lassen sich nicht laden\. Gesperrt\./);
    await screen.findByTestId("kivorschau");
    expect(knopf("Starten").disabled).toBe(false);
  });

  it("weicht aus, wenn dem Wiki-Lektor das Prüfen fehlt", async () => {
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [profil("wiki-lektor", "Wiki-Lektor", ["korrektur"]), CHRONIST], unlesbar: [] });
    dialog();
    await waitFor(() => expect(letzterWunsch()).toEqual({ bereich: B, art: "widerspruch", profil: "chronist", artikel: A }));
  });
});

describe("Auftrag geben ohne Artikel", () => {
  it("vom Profil aus, mit Bauauftrag oder eigenem Text", async () => {
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, artikel: [] });
    const { z } = zeige("profil-entwicklungsassistent");
    await fireEvent.click(await screen.findByRole("button", { name: "Auftrag geben" }));
    await screen.findByRole("combobox", { name: "Auftrag" });
    expect(screen.queryByRole("combobox", { name: "Profil" }), "das Profil steht fest").toBeNull();
    expect(auswahl("Auftrag")).toEqual(["Bauauftrag", "Eigener Auftrag"]);
    screen.getByText("Schreibe zuerst, was dir aufgefallen ist.");
    expect(within(screen.getByRole("dialog")).queryByRole("slider"), "ohne Artikel gibt es keine Verwandten").toBeNull();
    await schreibe("Was ist dir an der App aufgefallen?", "Die Suche ist langsam.");
    const satz = await screen.findByTestId("kivorschau", undefined, { timeout: 2000 });
    expect(satz.textContent!.trim()).toBe("Geht an Claude (Sonnet 5.6): kein Artikel, höchstens 0,20\u00a0$.");
    expect(screen.queryByText("Diese Artikel gehen mit")).toBeNull();
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(kern.starteKiauftrag).toHaveBeenCalledWith({ bereich: B, art: "bauauftrag", profil: "entwicklungsassistent", text: "Die Suche ist langsam." }, "abc"));
    await waitFor(() => expect(z.notiz).toMatch(/läuft/));
    expect(gemerkt.size, "der Text ist abgeschickt").toBe(0);
    expect(kern.ladeEntwurf).not.toHaveBeenCalled();
    expect(kern.ladeKiartikelbilder).not.toHaveBeenCalled();
  });

  it("behält angefangenen Text nach Esc", async () => {
    const { unmount } = dialog({ profil: "entwicklungsassistent" });
    await screen.findByRole("combobox", { name: "Auftrag" });
    await schreibe(/aufgefallen/, "Halb fertig");
    unmount();
    dialog({ profil: "entwicklungsassistent" });
    await waitFor(() => expect(feld(/aufgefallen/).value).toBe("Halb fertig"));
  });

  it("lässt angefangenen Text liegen, wenn ein Auftrag aus einer Vorlage startet", async () => {
    const { unmount } = dialog({ profil: "entwicklungsassistent" });
    await screen.findByRole("combobox", { name: "Auftrag" });
    await schreibe(/aufgefallen/, "Halb fertig");
    unmount();
    const { onschliessen } = dialog({ profil: "entwicklungsassistent", text: "Fasse zusammen." });
    await screen.findByTestId("kivorschau");
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(onschliessen).toHaveBeenCalled());
    expect([...gemerkt.values()]).toEqual(["Halb fertig"]);
  });

  it("speichert einen eigenen Auftrag als Vorlage und setzt eine ein", async () => {
    vi.mocked(kern.ladeKivorlagen).mockResolvedValue(liste([vorlage(), vorlage({ id: "vorlage000002", name: "Fremd", profil: "wiki-lektor", text: "Anderes." })]));
    const { z } = dialog({ profil: "entwicklungsassistent" });
    await screen.findByRole("combobox", { name: "Auftrag" });
    await waehle("Auftrag", "eigener");
    await screen.findByRole("combobox", { name: "Vorlage" });
    expect(auswahl("Vorlage"), "nur die dieses Profils").toEqual(["Keine", "Kürzen"]);
    await waehle("Vorlage", "vorlage000001");
    expect(feld("Was soll Claude tun?").value).toBe("Fasse zusammen.");
    expect(screen.queryByRole("button", { name: "Als Vorlage speichern" })).toBeNull();
    await schreibe("Was soll Claude tun?", "Fasse kurz zusammen.");
    expect(screen.queryByRole("combobox", { name: "Vorlage" }), "eigener Text lässt sich nicht aus Versehen ersetzen").toBeNull();
    await fireEvent.click(knopf("Als Vorlage speichern"));
    await schreibe("Name der Vorlage", " Kurz ");
    vi.mocked(kern.speichereKivorlage).mockRejectedValueOnce("Kein Platz.");
    await fireEvent.click(knopf("Vorlage speichern"));
    await screen.findByText(/Kein Platz\./);
    vi.mocked(kern.speichereKivorlage).mockResolvedValue(liste([vorlage(), vorlage({ id: "vorlage000003", name: "Kurz", text: "Fasse kurz zusammen." })]));
    await fireEvent.click(knopf("Vorlage speichern"));
    await waitFor(() => expect(kern.speichereKivorlage).toHaveBeenLastCalledWith({ name: "Kurz", profil: "entwicklungsassistent", text: "Fasse kurz zusammen." }));
    await waitFor(() => expect(wahl("Vorlage").value).toBe("vorlage000003"));
    expect(z.notiz).toBe("Die Vorlage ist gespeichert.");
    expect(kern.starteKiauftrag).not.toHaveBeenCalled();
  });
});

describe("Dialog, zweite Runde", () => {
  const esc = () => fireEvent.keyDown(document.body, { key: "Escape" });
  const eigener = { bereich: B, art: "bauauftrag", profil: "entwicklungsassistent", artikel: null, text: "Die Suche ist langsam." } as Partial<Kiwunsch>;
  const fokus = () => document.activeElement;

  it("lässt sich beim Starten nicht schließen", async () => {
    let fertig!: (id: string) => void;
    vi.mocked(kern.starteKiauftrag).mockReturnValue(new Promise((f) => (fertig = f)));
    const { onschliessen } = dialog();
    await screen.findByTestId("kivorschau");
    await fireEvent.click(knopf("Starten"));
    await screen.findByRole("button", { name: "Wird gestartet …" });
    expect([knopf("Abbrechen").disabled, knopf("Frühere Aufträge").disabled]).toEqual([true, true]);
    await esc();
    expect(onschliessen).not.toHaveBeenCalled();
    fertig("akte00001");
    await waitFor(() => expect(onschliessen).toHaveBeenCalledOnce());
  });

  it("meldet einen gescheiterten Start auch, wenn die Seite darunter fort ist", async () => {
    let scheitere!: (f: unknown) => void;
    vi.mocked(kern.starteKiauftrag).mockReturnValue(new Promise((_, f) => (scheitere = f)));
    const { z, unmount } = dialog();
    await screen.findByTestId("kivorschau");
    await fireEvent.click(knopf("Starten"));
    unmount();
    scheitere("Dafür reicht das Monatslimit nicht.");
    await waitFor(() => expect(z.notiz).toBe("Dafür reicht das Monatslimit nicht."));
  });

  it("gibt Vorlage und Wiederholung einen eigenen Platz für angefangenen Text", async () => {
    const zeigeText = async (wunsch: Partial<Kiwunsch>, erwartet: string, neu?: string) => {
      const { unmount } = dialog(wunsch);
      await waitFor(() => expect(feld(/aufgefallen|Was soll Claude tun/).value).toBe(erwartet));
      if (neu) await schreibe(/aufgefallen|Was soll Claude tun/, neu);
      unmount();
    };
    const [gewoehnlich, ausVorlage] = [{ profil: "entwicklungsassistent" }, { profil: "entwicklungsassistent", text: "Fasse zusammen." }];
    await zeigeText(gewoehnlich, "", "Mein langer Entwurf");
    await zeigeText(ausVorlage, "Fasse zusammen.", "Fasse kürzer zusammen.");
    await zeigeText(eigener, "Die Suche ist langsam.", "Ganz neuer Text");
    await zeigeText(gewoehnlich, "Mein langer Entwurf");
    await zeigeText(ausVorlage, "Fasse kürzer zusammen.");
    await zeigeText(eigener, "Ganz neuer Text", "Die Suche ist langsam.");
    await zeigeText(eigener, "Die Suche ist langsam.");
  });

  it("merkt sich nach Esc auch Profil, Auftrag, Stelle und Bilder", async () => {
    const { unmount } = dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Auftrag", "eigener");
    await schreibe("Was soll Claude tun?", "Mein Text");
    await fireEvent.click(await screen.findByRole("checkbox", { name: /bild1\.png/ }));
    unmount();
    const { unmount: zu } = dialog();
    await waitFor(() => expect(wahl("Auftrag").value).toBe("eigener"));
    expect(feld("Was soll Claude tun?").value).toBe("Mein Text");
    expect((await screen.findByRole<HTMLInputElement>("checkbox", { name: /bild1\.png/ })).checked).toBe(true);
    await waehle("Profil", "kreativ-lektor");
    await waehle("Auftrag", "kreativ");
    await fireEvent.click(await screen.findByRole("radio", { name: /Dolch/ }));
    zu();
    const { onschliessen } = dialog();
    await waitFor(() => expect(wahl("Profil").value).toBe("kreativ-lektor"));
    expect((await screen.findByRole<HTMLInputElement>("radio", { name: /Dolch/ })).checked).toBe(true);
    await waitFor(() => expect(knopf("Starten").disabled).toBe(false), { timeout: 2000 });
    await fireEvent.click(knopf("Starten"));
    await waitFor(() => expect(onschliessen).toHaveBeenCalled());
    expect([...gemerkt.keys()].filter((k) => k.endsWith(":wahl")), "abgeschickt").toEqual([]);
  });

  it("sagt, warum Bilder an einer Stelle nicht mitgehen, und vergisst die Stelle beim Wechsel des Profils", async () => {
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "kreativ-lektor");
    await fireEvent.click(await screen.findByRole("radio", { name: /steht am Bach/ }));
    await waehle("Profil", "bildarchivar");
    await fireEvent.click(await screen.findByRole("checkbox", { name: /bild1\.png/ }));
    await waehle("Auftrag", "eigener");
    expect(screen.getByRole<HTMLInputElement>("radio", { name: "Ganzer Artikel" }).checked).toBe(true);
    expect(screen.getByRole<HTMLInputElement>("checkbox", { name: /bild1\.png/ }).checked).toBe(true);
    await fireEvent.click(screen.getByRole("radio", { name: /Dolch/ }));
    screen.getByText("Bilder gehen nur mit, wenn du den ganzen Artikel wählst.");
  });

  it("fragt auch beim Anhaken erst, wenn die Finger ruhen", async () => {
    dialog();
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "bildarchivar");
    await screen.findByRole("checkbox", { name: /bild1\.png/ });
    vi.mocked(kern.ladeKivorschau).mockClear();
    for (const h of screen.getAllByRole("checkbox")) await fireEvent.click(h);
    expect(kern.ladeKivorschau).not.toHaveBeenCalled();
    await waitFor(() => expect(kern.ladeKivorschau).toHaveBeenCalledOnce(), { timeout: 2000 });
    expect(letzterWunsch()!.bilder).toHaveLength(2);
  });

  it("schickt ohne Artikel niemanden auf die Suche nach einer Stelle", async () => {
    vi.mocked(kern.ladeKivorschau).mockResolvedValue({ ...vorschau, artikel: [] });
    const { unmount } = dialog({ profil: "entwicklungsassistent", text: "Fasse zusammen." });
    await screen.findByText(/gib den Auftrag auf dessen Seite\./);
    expect(screen.queryByText(/Wähle dafür eine offene Stelle/)).toBeNull();
    unmount();
    dialog({ artikel: A, art: "eigener", profil: "wiki-lektor", text: "Fasse zusammen." });
    await screen.findByText(/Wähle dafür eine offene Stelle als Ziel\./);
  });

  it("nennt den Artikel, auch bevor ein Bild gewählt ist", async () => {
    render(MitKomponente, { zustand: zustand(), komponente: Auftragsdialog, eigenschaften: { bereich: B, wunsch: { artikel: A }, artikeltitel: "Mühle", onschliessen: vi.fn() } });
    await screen.findByRole("combobox", { name: "Profil" });
    await waehle("Profil", "bildarchivar");
    expect(screen.getByRole("dialog").textContent).toContain("Bilder beschreiben in „Mühle“");
  });

  it("lässt den Preis und „Starten“ zusammen unten stehen", async () => {
    dialog();
    const fuss = (await screen.findByTestId("kivorschau")).closest(".fuss")!;
    expect(fuss.contains(knopf("Starten"))).toBe(true);
  });

  it("setzt den Fokus, wenn der gedrückte Knopf verschwindet", async () => {
    vi.mocked(kern.speichereKivorlage).mockResolvedValue(liste([vorlage({ text: "Etwas." })]));
    dialog({ profil: "entwicklungsassistent" });
    await screen.findByRole("combobox", { name: "Auftrag" });
    await waehle("Auftrag", "eigener");
    await schreibe("Was soll Claude tun?", "Etwas.");
    await fireEvent.click(knopf("Als Vorlage speichern"));
    await waitFor(() => expect(fokus()).toBe(feld("Name der Vorlage")));
    await fireEvent.click(knopf("Keine Vorlage"));
    await waitFor(() => expect(fokus()).toBe(knopf("Als Vorlage speichern")));
    await fireEvent.click(knopf("Als Vorlage speichern"));
    await schreibe("Name der Vorlage", "Kürzen");
    await fireEvent.click(knopf("Vorlage speichern"));
    await waitFor(() => expect(fokus()).toBe(wahl("Vorlage")));
  });

  it("bietet bei einer Wiederholung ein anderes Profil an, wenn das alte fehlt", async () => {
    const pruefung = { bereich: B, art: "widerspruch", profil: "geloescht", artikel: A } as Partial<Kiwunsch>;
    const { unmount } = dialog(pruefung);
    await screen.findByText(/Das Profil dieses Auftrags gibt es nicht mehr/);
    expect(auswahl("Profil")).toEqual(["Wiki-Lektor", "Chronist"]);
    expect(screen.queryByRole("combobox", { name: "Auftrag" })).toBeNull();
    await waehle("Profil", "chronist");
    await waitFor(() => expect(letzterWunsch()).toMatchObject({ art: "widerspruch", profil: "chronist" }));
    await waitFor(() => expect(knopf("Starten").disabled).toBe(false));
    unmount();
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [VIER[1]], unlesbar: [] });
    dialog(pruefung);
    await screen.findByText("Kein Profil kann diesen Auftrag noch übernehmen.");
  });
});

describe("Profilseite", () => {
  it("zeigt einen Fehler dort, wo gedrückt wurde, und fragt vor dem Verwerfen einer Vorlage", async () => {
    vi.mocked(kern.ladeKivorlagen).mockResolvedValue(liste([vorlage()]));
    vi.mocked(kern.speichereKivorlage).mockRejectedValue("Die Platte ist voll.");
    zeige("profil-entwicklungsassistent");
    await fireEvent.click(await screen.findByRole("button", { name: "„Kürzen“ bearbeiten" }));
    await waitFor(() => expect(document.activeElement).toBe(feld("Name der Vorlage")));
    await fireEvent.click(knopf("Verwerfen"));
    await waitFor(() => expect(document.activeElement, "ohne Änderung keine Frage").toBe(knopf("Neue Vorlage")));
    await fireEvent.click(knopf("Neue Vorlage"));
    await waitFor(() => expect(document.activeElement).toBe(feld("Name der Vorlage")));
    await schreibe("Name der Vorlage", "Neu");
    await schreibe("Was soll Claude tun?", "Etwas.");
    await fireEvent.click(knopf("Vorlage speichern"));
    const formular = screen.getByRole("form", { name: "Neue Vorlage" });
    await within(formular).findByText(/Die Platte ist voll\./);
    await fireEvent.click(within(formular).getByRole("button", { name: "Verwerfen" }));
    const frage = within(screen.getByRole("alertdialog"));
    await fireEvent.click(frage.getByRole("button", { name: "Abbrechen" }));
    expect(feld("Name der Vorlage").value).toBe("Neu");
    await fireEvent.click(within(formular).getByRole("button", { name: "Verwerfen" }));
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Verwerfen" }));
    await waitFor(() => expect(document.activeElement).toBe(knopf("Neue Vorlage")));
    vi.mocked(kern.speichereKiprofil).mockRejectedValueOnce("Gesperrt.");
    await schreibe("Name", "Werkstatt");
    await fireEvent.click(knopf("Speichern"));
    await within(screen.getByRole("region", { name: "Einstellungen" })).findByText(/Gesperrt\./);
    await waitFor(() => expect(document.activeElement).toBe(knopf("Speichern")));
    vi.mocked(kern.speichereKiprofil).mockImplementation(async (p) => ({ ...VIER[3], profil: p }));
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("heading", { name: "Einstellungen" })));
  });

  it("ändert Name, Modell und Zahl der Verwandten und lässt den Rest, wie er ist", async () => {
    const fremd = { ...VIER[3], profil: { ...VIER[3].profil, von_morgen: 7 } } as Kiprofilanzeige;
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [fremd], unlesbar: [] });
    vi.mocked(kern.speichereKiprofil).mockImplementation(async (p) => ({ ...fremd, profil: p, geaendert: true }));
    const { z } = zeige("profil-entwicklungsassistent");
    await screen.findByRole("heading", { level: 1, name: "KI-Profil „Entwicklungsassistent“" });
    screen.getByText("Kann: Bauauftrag, Eigener Auftrag");
    expect(knopf("Speichern").disabled).toBe(true);
    expect(screen.queryByRole("button", { name: /zurücksetzen|löschen/ })).toBeNull();
    await waitFor(() => expect(auswahl("Modell")).toEqual(["Sonnet 5.6", "Opus 5.6"]));
    await schreibe("Name", "Werkstatt ");
    await waehle("Modell", "claude-opus-5-6");
    await fireEvent.change(screen.getByRole("slider"), { target: { value: "3" } });
    expect(knopf("Auftrag geben").disabled, "er ginge noch mit dem alten Modell hinaus").toBe(true);
    expect(ungespeichert.offen().map((w) => w.name())).toEqual(["das Profil „Entwicklungsassistent“"]);
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalledWith({ ...fremd.profil, name: "Werkstatt", modell: "claude-opus-5-6", verwandte: 3 }));
    await screen.findByRole("heading", { level: 1, name: "KI-Profil „Werkstatt“" });
    expect(z.notiz).toBe("Das Profil ist gespeichert.");
    expect(ungespeichert.offen()).toEqual([]);
    knopf("Auf Standard zurücksetzen");
  });

  it("setzt ein mitgeliefertes erst nach einer Rückfrage zurück", async () => {
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [{ ...VIER[0], geaendert: true, profil: { ...VIER[0].profil, name: "Anders" } }], unlesbar: [] });
    vi.mocked(kern.entferneKiprofil).mockResolvedValue({ profile: VIER, unlesbar: [] });
    zeige("profil-wiki-lektor");
    await fireEvent.click(await screen.findByRole("button", { name: "Auf Standard zurücksetzen" }));
    expect(kern.entferneKiprofil).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Zurücksetzen"));
    await screen.findByRole("heading", { level: 1, name: "KI-Profil „Wiki-Lektor“" });
    expect(kern.entferneKiprofil).toHaveBeenCalledExactlyOnceWith("wiki-lektor");
    expect(feld("Name").value).toBe("Wiki-Lektor");
  });

  it("löscht ein eigenes und geht zur Übersicht", async () => {
    vi.mocked(kern.entferneKiprofil).mockResolvedValue({ profile: VIER, unlesbar: [] });
    const { z } = zeige("profil-chronist");
    await fireEvent.click(await screen.findByRole("button", { name: "Profil löschen" }));
    screen.getByText("Das Profil ist danach weg, und seine Vorlagen sind nicht mehr zu sehen. Seine Berichte bleiben.");
    await fireEvent.click(knopf("Löschen"));
    await waitFor(() => expect(z.flaeche.aktiveSeite).toBe(kiseite(B)));
    expect(kern.entferneKiprofil).toHaveBeenCalledWith("chronist");
  });

  it("legt Vorlagen an, ändert und löscht sie und gibt damit einen Auftrag", async () => {
    const alt = { ...vorlage(), von_morgen: 7 } as Kivorlage;
    vi.mocked(kern.ladeKivorlagen).mockResolvedValue(liste([alt, vorlage({ id: "vorlage000002", name: "Fremd", profil: "wiki-lektor" })], ["kaputt.json"]));
    vi.mocked(kern.speichereKivorlage).mockResolvedValue(liste([alt]));
    vi.mocked(kern.entferneKivorlage).mockResolvedValue(liste([]));
    zeige("profil-entwicklungsassistent");
    await screen.findByText("Kürzen");
    expect(screen.queryByText("Fremd")).toBeNull();
    screen.getByText("Diese Vorlagen lassen sich nicht lesen: kaputt.json");
    await fireEvent.click(knopf("„Kürzen“ bearbeiten"));
    await schreibe("Was soll Claude tun?", "Fasse sehr kurz zusammen.");
    expect(ungespeichert.offen()).toHaveLength(1);
    await fireEvent.click(knopf("Vorlage speichern"));
    await waitFor(() => expect(kern.speichereKivorlage).toHaveBeenCalledWith({ ...alt, text: "Fasse sehr kurz zusammen." }));
    await fireEvent.click(await screen.findByRole("button", { name: "Neue Vorlage" }));
    await schreibe("Name der Vorlage", "Neu");
    await schreibe("Was soll Claude tun?", "Etwas.");
    await fireEvent.click(knopf("Vorlage speichern"));
    await waitFor(() => expect(kern.speichereKivorlage).toHaveBeenLastCalledWith({ name: "Neu", text: "Etwas.", profil: "entwicklungsassistent" }));
    await fireEvent.click(knopf("Auftrag mit „Kürzen“ geben"));
    await waitFor(() => expect(letzterWunsch()).toEqual({ bereich: B, art: "eigener", profil: "entwicklungsassistent", text: "Fasse zusammen." }));
    await waitFor(() => expect(wahl("Auftrag").value, "eine Vorlage ist nie ein Bauauftrag").toBe("eigener"));
    await fireEvent.keyDown(document.body, { key: "Escape" });
    await fireEvent.click(knopf("„Kürzen“ löschen"));
    expect(kern.entferneKivorlage).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Löschen"));
    await screen.findByText("Noch gibt es keine Vorlage.");
    expect(kern.entferneKivorlage).toHaveBeenCalledExactlyOnceWith("vorlage000001");
  });

  it("nennt ein fehlendes Profil und einen Fehler beim Speichern", async () => {
    const { unmount } = zeige("profil-gibt-es-nicht");
    await screen.findByText(/Dieses Profil gibt es nicht \(mehr\)/);
    unmount();
    vi.mocked(kern.speichereKiprofil).mockRejectedValue("Das ging nicht.");
    zeige("profil-wiki-lektor");
    await screen.findByRole("heading", { level: 1, name: "KI-Profil „Wiki-Lektor“" });
    await schreibe("Name", "Neu");
    await fireEvent.click(knopf("Speichern"));
    await screen.findByText(/Das ging nicht\./);
    expect(feld("Name").value, "das Eingetippte bleibt").toBe("Neu");
  });
});

describe("Übersicht", () => {
  it("führt zu jedem Profil, nennt Unlesbares und holt ein Profil aus einer Datei", async () => {
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [{ ...VIER[0], geaendert: true }, ...VIER.slice(1)], unlesbar: ["kaputt.json"] });
    const { z } = zeige();
    const bereich = within(screen.queryByRole("region", { name: "Profile" }) ?? (await screen.findByRole("region", { name: "Profile" })));
    await bereich.findByRole("link", { name: "Wiki-Lektor" });
    expect(bereich.getAllByRole("link").map((l) => l.textContent)).toEqual(["Wiki-Lektor", "Bildarchivar", "Kreativ-Lektor", "Entwicklungsassistent"]);
    bereich.getByText(/\(geändert\)/);
    bereich.getByText(/kaputt\.json/);
    bereich.getByText(/Gemeint ist eine Datei mit der Endung „\.json“/);
    bereich.getByRole("heading", { name: "Kosten je Profil" });
    bereich.getByText("Noch kein Auftrag in diesem Monat.");
    vi.mocked(kern.holeKiprofilAusDatei).mockResolvedValueOnce(null);
    await fireEvent.click(knopf("Profil aus Datei"));
    expect(z.notiz, "abgebrochen").toBeNull();
    vi.mocked(kern.holeKiprofilAusDatei).mockRejectedValueOnce("Diese Kennung gibt es schon.");
    await waitFor(() => expect(knopf("Profil aus Datei").disabled).toBe(false));
    await fireEvent.click(knopf("Profil aus Datei"));
    await screen.findByText(/Diese Kennung gibt es schon\./);
    vi.mocked(kern.holeKiprofilAusDatei).mockResolvedValueOnce(CHRONIST);
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [...VIER, CHRONIST], unlesbar: [] });
    await fireEvent.click(knopf("Profil aus Datei"));
    await bereich.findByRole("link", { name: "Chronist" });
    expect(z.notiz).toBe("Das Profil „Chronist“ ist da.");
    await fireEvent.click(bereich.getByRole("link", { name: "Chronist" }));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "profil-chronist"));
  });
});

describe("Bericht zu Bildern", () => {
  const oeffne = async (bilder: Kibildvorschlag[]) => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(akte("bildbeschreibung", { bilder })));
    const r = zeige("bericht-akte00001");
    return { ...r, erstes: within(await screen.findByRole("article", { name: "Bild bild1.png" })) };
  };

  it("nimmt Angaben unverändert an und zeigt Text der KI nie als HTML", async () => {
    const { container, erstes, z } = await oeffne([bildvorschlag(1)]);
    screen.getByText(/Spieler bekommen sie nie/);
    erstes.getByText("Eine Mühle am Bach. <b>fett</b>");
    expect(container.querySelector("article b")).toBeNull();
    erstes.getByText("Schlagworte: Mühle, Bach");
    erstes.getByRole("link", { name: "Mühle" });
    await waitFor(() => expect(container.querySelector("article img")!.getAttribute("src")).toBe("bild:C:/welt/medien/karten/bild1.png"));
    vi.mocked(kern.nimmKibildAn).mockResolvedValue(ansicht(akte("bildbeschreibung", { bilder: [bildvorschlag(1, { bescheid: "entschieden" })] })));
    vi.mocked(kern.ladeKibildangaben).mockResolvedValue([angabe()]);
    await fireEvent.click(erstes.getByRole("button", { name: "Annehmen" }));
    await erstes.findByText("Angenommen");
    expect(kern.nimmKibildAn).toHaveBeenCalledExactlyOnceWith(B, "akte00001", 1, "Eine Mühle am [Bach](artikel:bach000001). <b>fett</b>", ["Mühle", "Bach"], [A]);
    expect(erstes.queryByRole("button", { name: "Annehmen" })).toBeNull();
    z.notizZiel!.tu();
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bildangaben"));
  });

  it("nimmt sie bearbeitet an, und Angefangenes übersteht den Wechsel der Seite", async () => {
    const { erstes, unmount } = await oeffne([bildvorschlag(1)]);
    await fireEvent.click(erstes.getByRole("button", { name: "Bearbeiten" }));
    await schreibe("Beschreibung", "Meine Mühle.");
    unmount();
    const { erstes: wieder } = await oeffne([bildvorschlag(1)]);
    expect(feld("Beschreibung").value).toBe("Meine Mühle.");
    await schreibe("Schlagworte, mit Komma getrennt", "Mühle, , Rad,Mühle ");
    await fireEvent.click(wieder.getByRole("checkbox", { name: "Zeigt „Mühle“" }));
    vi.mocked(kern.nimmKibildAn).mockRejectedValueOnce("Das Bild ist nicht mehr das.");
    await fireEvent.click(wieder.getByRole("button", { name: "Annehmen" }));
    await wieder.findByText(/Das Bild ist nicht mehr das\./);
    expect(feld("Beschreibung").value).toBe("Meine Mühle.");
    vi.mocked(kern.nimmKibildAn).mockResolvedValue(ansicht(akte("bildbeschreibung", { bilder: [bildvorschlag(1, { bescheid: "entschieden" })] })));
    vi.mocked(kern.ladeKibildangaben).mockResolvedValue([angabe({ beschreibung: "Meine Mühle.", artikel: [] })]);
    await fireEvent.click(wieder.getByRole("button", { name: "Annehmen" }));
    await wieder.findByText("Meine Mühle.");
    expect(kern.nimmKibildAn).toHaveBeenLastCalledWith(B, "akte00001", 1, "Meine Mühle.", ["Mühle", "Rad"], []);
    expect(gemerkt.size).toBe(0);
    // Auch danach lässt sich die Angabe noch ändern.
    await fireEvent.click(wieder.getByRole("button", { name: "Bearbeiten" }));
    expect(feld("Beschreibung").value).toBe("Meine Mühle.");
    wieder.getByRole("button", { name: "Speichern" });
  });

  it("fragt, bevor geänderte Angaben weg sind", async () => {
    const { erstes } = await oeffne([bildvorschlag(1)]);
    const verwirf = async () => fireEvent.click(erstes.getByRole("button", { name: "Bearbeitung verwerfen" }));
    await fireEvent.click(erstes.getByRole("button", { name: "Bearbeiten" }));
    await verwirf();
    erstes.getByRole("button", { name: "Annehmen" });
    expect(screen.queryByRole("textbox"), "ohne Änderung keine Frage").toBeNull();
    await fireEvent.click(erstes.getByRole("button", { name: "Bearbeiten" }));
    await schreibe("Beschreibung", "Meine Mühle.");
    await verwirf();
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Abbrechen" }));
    expect(feld("Beschreibung").value).toBe("Meine Mühle.");
    await verwirf();
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Verwerfen" }));
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("article", { name: "Bild bild1.png" })));
    expect(gemerkt.size).toBe(0);
  });

  it("nennt mitgeschickte Bilder, zu denen nichts kam", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(akte("bildbeschreibung", { bilder: [bildvorschlag(1)] }, { artikel: A, bilder: ["karten/bild1.png", "karten/bild2.png"] })));
    zeige("bericht-akte00001");
    await screen.findByText("Dazu hat Claude nichts Brauchbares geliefert: bild2.png");
  });

  it("lehnt ab, stellt zurück und öffnet wieder, ohne etwas ins Archiv zu schreiben", async () => {
    const { erstes } = await oeffne([bildvorschlag(1), bildvorschlag(2)]);
    await fireEvent.click(erstes.getByRole("button", { name: "Ablehnen" }));
    expect(within(erstes.getByRole("group")).getAllByRole("button").map((b) => b.textContent)).toEqual(["Falsch verstanden", "Ändere ich selbst", "Nicht wichtig", "Abbrechen"]);
    vi.mocked(kern.setzeKibescheid).mockResolvedValue(ansicht(akte("bildbeschreibung", { bilder: [bildvorschlag(1, { bescheid: "nicht_wichtig" }), bildvorschlag(2)] })));
    await fireEvent.click(erstes.getByRole("button", { name: "Nicht wichtig" }));
    await erstes.findByText("Abgelehnt: Nicht wichtig");
    expect(kern.setzeKibescheid).toHaveBeenLastCalledWith(B, { akte: "akte00001", was: "bild", nr: 1 }, "nicht_wichtig");
    await fireEvent.click(erstes.getByRole("button", { name: "Wieder öffnen" }));
    await waitFor(() => expect(kern.setzeKibescheid).toHaveBeenLastCalledWith(B, { akte: "akte00001", was: "bild", nr: 1 }, "offen"));
    const zweites = within(screen.getByRole("article", { name: "Bild bild2.png" }));
    await waitFor(() => expect(zweites.getByRole<HTMLButtonElement>("button", { name: "Später" }).disabled).toBe(false));
    await fireEvent.click(zweites.getByRole("button", { name: "Später" }));
    await waitFor(() => expect(kern.setzeKibescheid).toHaveBeenLastCalledWith(B, { akte: "akte00001", was: "bild", nr: 2 }, "zurueckgestellt"));
  });

  it("sagt, ob schon andere Angaben gelten oder die angenommenen weg sind", async () => {
    vi.mocked(kern.ladeKibildangaben).mockResolvedValue([angabe({ akte: "akte00002" }), angabe({ pfad: "karten/bild2.png", akte: "akte00002" })]);
    const { erstes } = await oeffne([bildvorschlag(1), bildvorschlag(2, { bescheid: "entschieden" }), bildvorschlag(3, { bescheid: "entschieden" })]);
    await erstes.findByText(/Zu diesem Bild gibt es schon Angaben\. Nimmst du an, ersetzt das sie\./);
    const text = (n: number) => screen.getByRole("article", { name: `Bild bild${n}.png` }).textContent;
    expect(text(2)).toContain("durch andere Angaben ersetzt");
    expect(text(3)).toContain("ist inzwischen entfernt");
  });

  it("behauptet ohne die Liste der Angaben nicht, sie seien entfernt", async () => {
    vi.mocked(kern.ladeKibildangaben).mockRejectedValue("Gesperrt.");
    const { erstes } = await oeffne([bildvorschlag(1, { bescheid: "entschieden" })]);
    await screen.findByText(/lässt sich nicht laden\. Gesperrt\./);
    erstes.getByText("Angenommen");
    expect(erstes.queryByRole("button", { name: "Annehmen" })).toBeNull();
  });
});

describe("Bericht der übrigen Profile", () => {
  it("zeigt den Bauauftrag im Wortlaut und kopiert ihn", async () => {
    const text = "# Schnellere Suche\n\nSiehe [Suche](https://beispiel.test).\n\n## Kriterien\n\n- Unter 1 s";
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(akte("bauauftrag", { zusammenfassung: "Schnellere Suche", bauauftrag: text }, { text: "Die Suche ist langsam." })));
    const kopiert = vi.fn(async () => {});
    Object.defineProperty(navigator, "clipboard", { value: { writeText: kopiert }, configurable: true });
    const { z, container } = zeige("bericht-akte00001");
    await fireEvent.click(await screen.findByRole("button", { name: "Kopieren" }));
    await waitFor(() => expect(kopiert).toHaveBeenCalledWith(text));
    expect(container.querySelector(".bauauftrag")!.textContent).toBe(text);
    screen.getByRole("heading", { level: 1, name: "Bericht: Die Suche ist langsam." });
    expect(screen.queryByText("Schnellere Suche"), "der Titel steht schon im Auftrag").toBeNull();
    expect(screen.queryByText(/nichts gefunden/)).toBeNull();
    await waitFor(() => expect(z.notiz).toBe("Der Bauauftrag liegt in der Zwischenablage."));
    // Noch einmal geben zeigt wieder zuerst die Vorschau, mit dem alten Text.
    await fireEvent.click(knopf("Auftrag noch einmal geben"));
    await waitFor(() => expect(letzterWunsch()).toMatchObject({ art: "bauauftrag", text: "Die Suche ist langsam." }));
    expect(kern.starteKiauftrag).not.toHaveBeenCalled();
  });

  it("stellt die Fassungen des Kreativ-Lektors zum Vergleich", async () => {
    const fassung = (nr: number): Kivorschlag => ({
      nr, fund: null, artikel: A, titel: "Mühle", absatz: "st0001", alt: "Alt.", neu: `Fassung ${nr}.`, grund: "", abdruck: "", fassung: "", offene_stelle: true, sah_geheimes: false, verdacht: [], verliert: 0, verliert_geheim: 0, bescheid: "offen", bescheid_am: null,
    });
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(akte("kreativ", { vorschlaege: [fassung(1), fassung(2), fassung(3)] })));
    const { unmount } = zeige("bericht-akte00001");
    await screen.findByRole("heading", { name: "3 Fassungen zum Vergleichen" });
    for (const n of [1, 2, 3]) screen.getByText(`Fassung ${n}.`);
    expect(screen.getAllByRole("region", { name: /^Fassung/ }).map((r) => r.querySelector(".ort")!.textContent)).toEqual(["Fassung 1 für Mühle", "Fassung 2 für Mühle", "Fassung 3 für Mühle"]);
    expect(screen.getAllByRole("separator")).toHaveLength(2);
    knopf("Fassung 2 für „Mühle“ annehmen");
    unmount();
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(akte("kreativ", {})));
    zeige("bericht-akte00001");
    await screen.findByText("Claude hat keine Fassung geliefert, die sich verwenden lässt.");
  });

  it("nennt beim eigenen Auftrag die Antwort und sonst nichts Falsches", async () => {
    vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht(akte("eigener", { zusammenfassung: "Die Mühle ist alt." }, { text: "Wie alt?" })));
    zeige("bericht-akte00001");
    await screen.findByText("Die Mühle ist alt.");
    expect(screen.queryByText(/nichts gefunden/)).toBeNull();
  });
});

describe("Bildangaben", () => {
  it("zeigt sie mit Bild, warnt bei einem ausgetauschten und entfernt nach Rückfrage", async () => {
    vi.mocked(kern.ladeKibildangaben).mockResolvedValue([angabe(), angabe({ pfad: "karten/bild2.png", ausgetauscht: true, akte: null, modell: null })]);
    const { container, z } = zeige("bildangaben");
    await screen.findByRole("heading", { name: "bild1.png" });
    screen.getByText(/Das siehst nur du\./);
    expect(container.querySelector("li img")!.getAttribute("src")).toBe("bild:C:/welt/medien/karten/bild1.png");
    expect(screen.getAllByText(/Das Bild wurde seitdem ausgetauscht/)).toHaveLength(1);
    vi.mocked(kern.entferneKibildangabe).mockResolvedValue([]);
    await fireEvent.click(knopf("Angaben zu „bild2.png“ entfernen"));
    expect(kern.entferneKibildangabe).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Entfernen"));
    await screen.findByText("Noch gibt es keine Angaben.");
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("heading", { level: 1 })));
    expect(kern.entferneKibildangabe).toHaveBeenCalledExactlyOnceWith(B, "karten/bild2.png");
    expect(z.flaeche).toBeDefined();
  });

  it("legt eine beschädigte Datei nach Rückfrage beiseite", async () => {
    vi.mocked(kern.ladeKibildangaben).mockRejectedValue({ art: "bildangaben_beschaedigt", meldung: "Kaputt." });
    vi.mocked(kern.legeKibildangabenBeiseite).mockResolvedValue([]);
    const { unmount } = zeige("bildangaben");
    await screen.findByText(/Die Datei mit den Bildangaben ist beschädigt\./);
    await fireEvent.click(knopf("Datei beiseitelegen"));
    expect(kern.legeKibildangabenBeiseite).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Beiseitelegen"));
    await screen.findByText("Noch gibt es keine Angaben.");
    expect(kern.legeKibildangabenBeiseite).toHaveBeenCalledExactlyOnceWith(B);
    expect(screen.queryByRole("button", { name: "Datei beiseitelegen" })).toBeNull();
    unmount();
    vi.mocked(kern.ladeKibildangaben).mockRejectedValue({ art: "gesperrt", meldung: "Gesperrt." });
    zeige("bildangaben");
    await screen.findByText(/Gesperrt\./);
    expect(screen.queryByRole("button", { name: "Datei beiseitelegen" })).toBeNull();
  });

  it("führt zum Bericht, in dem sich eine Angabe bearbeiten lässt", async () => {
    vi.mocked(kern.ladeKibildangaben).mockResolvedValue([angabe()]);
    const { z } = zeige("bildangaben");
    await fireEvent.click(await screen.findByRole("button", { name: "Bericht zu „bild1.png“ öffnen" }));
    expect(z.flaeche.aktiveSeite).toBe(kiseite(B, "bericht-akte00001"));
  });
});

it("zeigt Spielern weder Profile noch Bildangaben und fragt gar nicht erst danach", async () => {
  for (const unter of ["bildangaben", "profil-wiki-lektor", "bericht-akte00001", undefined]) {
    const { unmount } = zeige(unter, zustand("spieler"));
    await screen.findByText("Diese Seite gibt es nur für die Spielleitung.");
    unmount();
  }
  for (const f of [kern.ladeKibildangaben, kern.ladeKiprofile, kern.ladeKivorlagen, kern.ladeKiakte, kern.ladeKiuebersicht]) expect(f).not.toHaveBeenCalled();
});
