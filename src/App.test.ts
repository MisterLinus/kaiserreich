import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("./lib/kern", async (original) => ({
  ...(await original<typeof import("./lib/kern")>()),
  ladeAppInfo: vi.fn(),
  ladeDatenort: vi.fn(),
  ladeArbeitsbereiche: vi.fn(),
  legeArbeitsbereichAn: vi.fn(),
  ladeAussehen: vi.fn(),
  hintergrundUrl: vi.fn(() => null),
  ladeBedienung: vi.fn(),
  setzeFenstermodus: vi.fn(),
  fensterAktion: vi.fn(),
  loeseFenster: vi.fn(),
  dockeFensterAn: vi.fn(),
  speichereTastenkuerzel: vi.fn(),
  merkeSeitenleiste: vi.fn(),
  hoere: vi.fn(),
  speichereAussehen: vi.fn(),
  stelleFensterWiederHer: vi.fn(),
  merkeGeloesteFenster: vi.fn(),
  schliesseEinrichtungAb: vi.fn(),
  waehleDatenordner: vi.fn(),
  nimmStandardordner: vi.fn(),
  aendereArbeitsbereich: vi.fn(),
  ladeSpeicherplaetze: vi.fn(),
  speichereAufPlatz: vi.fn(),
  leerePlatz: vi.fn(),
  ladeVonPlatz: vi.fn(),
  loescheArbeitsbereich: vi.fn(),
  ladePapierkorb: vi.fn(),
  holeAusPapierkorb: vi.fn(),
  loescheEndgueltig: vi.fn(),
  leerePapierkorb: vi.fn(),
  loescheMenueHintergrund: vi.fn(),
  ladeSicherung: vi.fn(),
  sichereJetzt: vi.fn(),
  stelleSicherungEin: vi.fn(),
  waehleSicherungsordner: vi.fn(),
  nimmStandardSicherungsordner: vi.fn(),
  loescheSicherung: vi.fn(),
  spieleSicherungZurueck: vi.fn(),
  ladeBereichsplaetze: vi.fn(),
  speichereBereichAufPlatz: vi.fn(),
  leereBereichsplatz: vi.fn(),
  ladeBereichVonPlatz: vi.fn(),
  ladeSchoner: vi.fn(),
  speichereSchoner: vi.fn(),
  fuegeSchonerBilderHinzu: vi.fn(),
  loescheSchonerBild: vi.fn(),
  ladeHauptmenue: vi.fn(),
  speichereHauptmenue: vi.fn(),
  fuegeMenueHintergruendeHinzu: vi.fn(),
  ladeSitzung: vi.fn(),
  speichereSitzung: vi.fn(),
  ladeSchutz: vi.fn(),
  richteSchutzEin: vi.fn(),
  meldeAn: vi.fn(),
  setzePasswortZurueck: vi.fn(),
  aenderePasswort: vi.fn(),
  beginneZweifaktor: vi.fn(),
  bestaetigeZweifaktor: vi.fn(),
  entferneZweifaktor: vi.fn(),
  erneuereNotfallcodes: vi.fn(),
  setzeVerschluesselung: vi.fn(),
  entferneSchutz: vi.fn(),
  sperreApp: vi.fn(),
  setzeRueckfrageLaden: vi.fn(),
  ladeExport: vi.fn(),
  waehleExportordner: vi.fn(),
  starteExport: vi.fn(),
  brecheExportAb: vi.fn(),
  dateiUrl: vi.fn((pfad: string) => `asset://${pfad}`),
}));

import App from "./App.svelte";
import {
  ladeSchutz,
  richteSchutzEin,
  meldeAn,
  setzePasswortZurueck,
  aenderePasswort,
  beginneZweifaktor,
  bestaetigeZweifaktor,
  entferneZweifaktor,
  erneuereNotfallcodes,
  setzeVerschluesselung,
  entferneSchutz,
  sperreApp,
  setzeRueckfrageLaden,
  ladeExport,
  waehleExportordner,
  starteExport,
  brecheExportAb,
  type Exportstand,
  type Schutz,
  loescheArbeitsbereich,
  ladePapierkorb,
  holeAusPapierkorb,
  loescheEndgueltig,
  leerePapierkorb,
  loescheMenueHintergrund,
  ladeSicherung,
  sichereJetzt,
  stelleSicherungEin,
  waehleSicherungsordner,
  nimmStandardSicherungsordner,
  loescheSicherung,
  spieleSicherungZurueck,
  ladeBereichsplaetze,
  speichereBereichAufPlatz,
  leereBereichsplatz,
  ladeBereichVonPlatz,
  ladeSchoner,
  speichereSchoner,
  fuegeSchonerBilderHinzu,
  loescheSchonerBild,
  type Bereichsplaetze,
  type Papierkorbeintrag,
  type SchonerAntwort,
  type Sicherungsstand,
  aendereArbeitsbereich,
  speichereAussehen,
  ladeSpeicherplaetze,
  ladeVonPlatz,
  leerePlatz,
  merkeGeloesteFenster,
  nimmStandardordner,
  schliesseEinrichtungAb,
  speichereAufPlatz,
  stelleFensterWiederHer,
  waehleDatenordner,
  type Speicherplatz,
  dateiUrl,
  dockeFensterAn,
  fuegeMenueHintergruendeHinzu,
  ladeHauptmenue,
  ladeSitzung,
  speichereHauptmenue,
  speichereSitzung,
  type MenueAntwort,
  fensterAktion,
  hoere,
  ladeAppInfo,
  ladeArbeitsbereiche,
  ladeAussehen,
  ladeBedienung,
  ladeDatenort,
  legeArbeitsbereichAn,
  loeseFenster,
  merkeSeitenleiste,
  setzeFenstermodus,
  speichereTastenkuerzel,
  type Arbeitsbereich,
  type Aussehen,
  type AussehenAntwort,
  type Bedienung,
  type Nachricht,
} from "./lib/kern";

const welt: Arbeitsbereich = { id: "abcdefgh12345", name: "World of Empire", art: "welt", ordner: "World of Empire", einstellungen: { menue_hintergruende: true }, problem: null };
const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false };
const bedienung: Bedienung = {
  fenstername: "main",
  hauptfenster: true,
  tabs: null,
  allgemein: { eingerichtet: true },
  fenster: { modus: "fenster", breite: 1280, hoehe: 800, maximiert: false, seitenleiste: true, geloeste_merken: true },
  tastenkuerzel: {},
};

const plaetze: Speicherplatz[] = [1, 2, 3, 4, 5].map((platz) => ({ platz, name: null, gespeichert: null, problem: null }));

/** Wechselt in den Einstellungen die Kategorie. */
async function kategorie(name: string) {
  await fireEvent.click(within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" })).getByRole("button", { name }));
}

/** Wie kategorie, wartet aber erst, bis die Einstellungen da sind. */
async function kategorieSpaeter(name: string) {
  await fireEvent.click(within(await screen.findByRole("navigation", { name: "Kategorien der Einstellungen" })).getByRole("button", { name }));
}

const geloestesFenster: Bedienung = {
  ...bedienung,
  fenstername: "fenster-1",
  hauptfenster: false,
  tabs: { formatversion: 1, bereiche: [{ tabs: ["einstellungen"], aktiv: 0 }], fokus: 0, anteil: 50 },
};

const sicherungsstand: Sicherungsstand = {
  einstellung: { beim_start: true, beim_schliessen: true, behalten: 30 },
  ordner: "E:\\Kaiserreich-Sicherungen",
  standard: true,
  sicherungen: [],
  problem: null,
};
const ohneSchutz: Schutz = { eingerichtet: false, zweifaktor: false, verschluesselung: false, umstellung: false, notfallcodes: 0, gesperrt: false, problem: null };
const mitSchutz: Schutz = { ...ohneSchutz, eingerichtet: true, notfallcodes: 10 };
const exportstand: Exportstand = { einstellung: {}, umfang: { dateien: 12, bytes: 5 * 1024 * 1024 }, laeuft: false };
const zehnCodes = Array.from({ length: 10 }, (_, i) => `AAAA-BBBB-CCCC-${String(i + 1).padStart(4, "0")}`);
const schoner: SchonerAntwort = { einstellung: { an: true, minuten: 15, quelle: "hauptmenue" }, eigene: [] };
const bereichsplaetze: Bereichsplaetze[] = [{ id: "abcdefgh12345", name: "World of Empire", plaetze }];

const menue: MenueAntwort = {
  einstellung: { wechsel: true, takt: 10, musik: true, lautstaerke: 40 },
  hintergruende: [],
  musik: [],
  musik_ordner: "E:\\Kaiserreich-Daten\\musik\\hauptmenue",
};

// Der Probe-Browser der Tests kennt weder Überblendungen noch Tonwiedergabe.
Element.prototype.animate = function () {
  const lauf = { cancel() {}, currentTime: 0, finished: Promise.resolve() } as unknown as Animation;
  let fertig: Animation["onfinish"] = null;
  Object.defineProperty(lauf, "onfinish", {
    get: () => fertig,
    set: (wenn: Animation["onfinish"]) => {
      fertig = wenn;
      queueMicrotask(() => wenn?.call(lauf, new Event("finish") as AnimationPlaybackEvent));
    },
  });
  return lauf;
};
const spiele = vi.fn(async () => {});
HTMLMediaElement.prototype.play = spiele;
HTMLMediaElement.prototype.pause = vi.fn();

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(dateiUrl).mockImplementation((pfad) => `asset://${pfad}`);
  vi.mocked(ladeHauptmenue).mockResolvedValue(menue);
  vi.mocked(speichereHauptmenue).mockImplementation(async (einstellung) => ({ ...menue, einstellung }));
  vi.mocked(fuegeMenueHintergruendeHinzu).mockResolvedValue(0);
  vi.mocked(ladeSitzung).mockResolvedValue(null);
  vi.mocked(speichereSitzung).mockResolvedValue();
  spiele.mockResolvedValue();
  document.documentElement.removeAttribute("data-design");
  vi.mocked(ladeAppInfo).mockResolvedValue({ name: "Kaiserreich", version: "9.9.9", formatversion: 1 });
  vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "E:\\Kaiserreich-Daten", art: "stick" });
  vi.mocked(ladeArbeitsbereiche).mockResolvedValue([]);
  vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: standard, hintergrund_pfad: null, warnung: null });
  vi.mocked(ladeBedienung).mockResolvedValue(bedienung);
  vi.mocked(hoere).mockResolvedValue(() => {});
  vi.mocked(setzeFenstermodus).mockImplementation(async (modus) => modus);
  vi.mocked(fensterAktion).mockResolvedValue();
  vi.mocked(loeseFenster).mockResolvedValue("neu");
  vi.mocked(stelleFensterWiederHer).mockResolvedValue(0);
  vi.mocked(merkeGeloesteFenster).mockImplementation(async (an) => an);
  vi.mocked(schliesseEinrichtungAb).mockResolvedValue({ eingerichtet: true });
  vi.mocked(ladeSpeicherplaetze).mockResolvedValue(plaetze);
  vi.mocked(ladePapierkorb).mockResolvedValue([]);
  vi.mocked(ladeSicherung).mockResolvedValue(sicherungsstand);
  vi.mocked(ladeBereichsplaetze).mockResolvedValue(bereichsplaetze);
  vi.mocked(ladeSchoner).mockResolvedValue(schoner);
  vi.mocked(ladeSchutz).mockResolvedValue(ohneSchutz);
  vi.mocked(ladeExport).mockResolvedValue(exportstand);
  vi.mocked(setzeRueckfrageLaden).mockImplementation(async (an) => ({ eingerichtet: true, rueckfrage_laden: an }));
  vi.mocked(speichereSchoner).mockImplementation(async (einstellung) => ({ ...schoner, einstellung }));
  vi.mocked(dockeFensterAn).mockResolvedValue();
  vi.mocked(merkeSeitenleiste).mockResolvedValue();
  vi.mocked(speichereTastenkuerzel).mockImplementation(async (k) => k);
});

const seitenleiste = () => within(screen.getByRole("navigation", { name: "Seitenleiste" }));
const flaeche = () => within(screen.getByRole("main"));
const tabs = () => screen.getAllByRole("tab").map((t) => t.textContent?.trim());
/** Liefert, was das Hauptfenster auf eine Nachricht hin tut. */
const empfaenger = <T>(ereignis: string) => vi.mocked(hoere).mock.calls.find((c) => c[0] === ereignis)![1] as (n: Nachricht<T>) => void;
/** Der Rückgängig-Knopf in der Fensterleiste. */
const rueckKnopf = () => screen.getByTitle(/^(Rückgängig: |Nichts zum Rückgängigmachen)/);
const druecke = (key: string, extra: KeyboardEventInit = {}) => fireEvent.keyDown(window, { key, ...extra });
/** Startet die App und geht vom Hauptmenü auf die Arbeitsfläche. */
async function bereit() {
  render(App);
  await fireEvent.click(await screen.findByRole("button", { name: /^Weiter/ }));
}

describe("Startseite", () => {
  it("zeigt Version und Arbeitsbereiche, aber keinen Datenordner", async () => {
    await bereit();
    expect(screen.getByText(/Noch keiner vorhanden. Lege/)).toBeTruthy();
    expect(screen.queryByTestId("datenort"), "der Datenordner steht nicht auf der Startseite").toBeNull();
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Übersicht");
  });

  it("erscheint im gespeicherten Design", async () => {
    vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, design: "hell" }, hintergrund_pfad: null, warnung: null });
    await bereit();
    expect(document.documentElement.dataset.design).toBe("hell");
  });

  it("meldet verständlich, wenn der Kern nicht antwortet", async () => {
    vi.mocked(ladeDatenort).mockRejectedValue({ art: "kein_datenort", meldung: "Es ließ sich kein Datenordner bestimmen." });
    render(App);
    const meldung = await screen.findByRole("alert");
    expect(meldung.textContent).toContain("kein Datenordner");
    expect(meldung.textContent).toContain("Fehler:");
    expect(screen.getByRole("button", { name: "Schließen" }), "das Fenster lässt sich trotzdem schließen").toBeTruthy();
  });

  it("listet Arbeitsbereiche und zeigt beschädigte mit Hinweis in Worten", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([
      welt,
      { id: null, name: "Kaputt", art: null, ordner: "Kaputt", einstellungen: null, problem: "Die Einstellungsdatei ist nicht lesbar." },
    ]);
    await bereit();
    const seite = within(screen.getByRole("tabpanel"));
    expect(seite.getByText("World of Empire")).toBeTruthy();
    expect(seite.getByText("Welt", { selector: ".marke" })).toBeTruthy();
    expect(seite.getByText(/Einstellungsdatei ist nicht lesbar/).textContent).toContain("Achtung:");
  });

  it("legt einen Arbeitsbereich an und zeigt ihn danach", async () => {
    vi.mocked(legeArbeitsbereichAn).mockResolvedValue(welt);
    await bereit();
    const knopf = screen.getByRole("button", { name: "Arbeitsbereich anlegen" }) as HTMLButtonElement;
    expect(knopf.disabled).toBe(true);

    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "World of Empire" } });
    await fireEvent.change(screen.getByLabelText("Art"), { target: { value: "kampagne" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await fireEvent.click(knopf);

    expect(legeArbeitsbereichAn).toHaveBeenCalledWith("World of Empire", "kampagne");
    expect(await screen.findByText("Ordner „World of Empire“")).toBeTruthy();
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("");
    expect(seitenleiste().getByRole("button", { name: /World of Empire/ }), "auch die Seitenleiste kennt ihn").toBeTruthy();
  });

  it("zeigt die Meldung des Kerns, wenn der Name vergeben ist", async () => {
    vi.mocked(legeArbeitsbereichAn).mockRejectedValue({
      art: "name_vergeben",
      meldung: "Es gibt bereits einen Arbeitsbereich mit dem Namen „Novel“.",
    });
    await bereit();
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Novel" } });
    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich anlegen" }));
    expect((await screen.findByRole("alert")).textContent).toContain("bereits einen Arbeitsbereich");
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Novel");
  });
});

describe("Hauptmenü", () => {
  const knoepfe = () => within(screen.getByRole("navigation", { name: "Hauptmenü" })).getAllByRole("button").map((k) => k.textContent?.trim());
  const sitzung = { formatversion: 1, bereiche: [{ tabs: ["start", "einstellungen"], aktiv: 1 }], fokus: 0, anteil: 50 };
  const bilder = [
    { bereich: "World of Empire", pfad: "E:\\d\\World of Empire\\hauptmenue\\burg.png", art: "bild" as const },
    { bereich: "Ashes of Crime", pfad: "E:\\d\\Ashes of Crime\\hauptmenue\\stadt.webm", art: "video" as const },
  ];

  it("ist das Erste, was die App zeigt, mit Logo, Version und großen Knöpfen", async () => {
    render(App);
    expect((await screen.findByTestId("version")).textContent).toBe("Version 9.9.9");
    expect(knoepfe()).toEqual(["Weiter", "Wiki", "Einstellungen", "App schließen"]);
    expect(screen.getByRole("img", { name: "Kaiserreich-Logo" })).toBeTruthy();
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Hauptmenü");
    expect(screen.queryAllByRole("tab"), "Tabs und Seitenleiste ruhen dahinter").toHaveLength(0);
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect(screen.queryByRole("button", { name: /Seitenleiste/ })).toBeNull();
  });

  it("stellt mit „Weiter“ die Tabs vom letzten Mal wieder her", async () => {
    vi.mocked(ladeSitzung).mockResolvedValue(sitzung);
    render(App);
    expect((await screen.findByRole("button", { name: /^Weiter/ })).textContent).toContain("Zuletzt: Einstellungen");
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
    expect(screen.getByRole("tab", { name: "Einstellungen" }).getAttribute("aria-selected")).toBe("true");
  });

  it("führt mit „Wiki“ zur einzigen Welt, sonst zur Übersicht", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeSitzung).mockResolvedValue(sitzung);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Wiki" }));
    expect(tabs(), "die Tabs vom letzten Mal bleiben, die Welt kommt dazu").toEqual(["Übersicht", "Einstellungen", "World of Empire"]);
    expect(screen.getByRole("heading", { name: "World of Empire", level: 2 })).toBeTruthy();
  });

  it("öffnet die Einstellungen und schließt die App", async () => {
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Einstellungen" }));
    expect(flaeche().getByRole("heading", { name: "Allgemeines" })).toBeTruthy();

    await fireEvent.click(seitenleiste().getByRole("button", { name: "Hauptmenü" }));
    await fireEvent.click(screen.getByRole("button", { name: "App schließen" }));
    await waitFor(() => expect(fensterAktion).toHaveBeenCalledWith("schliessen"));
    expect(speichereSitzung, "vorher werden die offenen Tabs gemerkt").toHaveBeenCalled();
  });

  it("kehrt per Taste zurück und behält dabei, was offen war", async () => {
    await bereit();
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Entwurf" } });
    await druecke("H", { ctrlKey: true, shiftKey: true });
    expect(screen.getByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
    expect(screen.getByRole("button", { name: /^Weiter/ }).textContent).toContain("Zuletzt: Übersicht");

    await druecke("t", { ctrlKey: true });
    await druecke("H", { ctrlKey: true, shiftKey: true });
    expect(tabs(), "im Hauptmenü ruhen die Tab-Tasten").toEqual(["Übersicht"]);
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Entwurf");
  });

  it("öffnet aus dem Hauptmenü heraus Seiten per eigener Taste", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    await druecke(",", { ctrlKey: true });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
  });

  it("merkt sich die offenen Tabs kurz nach jeder Änderung", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await waitFor(() =>
      expect(speichereSitzung).toHaveBeenLastCalledWith({ formatversion: 1, bereiche: [{ tabs: ["einstellungen"], aktiv: 0 }], fokus: 0, anteil: 50 }),
    );
  });

  it("zeigt ohne eigene Hintergründe das Wappen und nennt den fehlenden Soundtrack", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    expect(document.querySelector(".schicht.ersatz")).toBeTruthy();
    expect(screen.queryByTestId("hintergrund-von")).toBeNull();
    expect(screen.getByTestId("musikstand").textContent).toContain("Noch keine Menümusik");
    expect(screen.getByTestId("musikstand").title).toContain("musik\\hauptmenue");
  });

  it("wechselt im eingestellten Takt zwischen den Hintergründen der Arbeitsbereiche", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, einstellung: { ...menue.einstellung, takt: 5 }, hintergruende: bilder });
      render(App);
      expect((await screen.findByTestId("hintergrund-von")).textContent).toBe("World of Empire");
      expect(document.querySelector(".schicht img")?.getAttribute("src")).toBe(`asset://${bilder[0].pfad}`);
      await vi.advanceTimersByTimeAsync(4000);
      expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire");
      await vi.advanceTimersByTimeAsync(1500);
      await waitFor(() => expect(screen.getByTestId("hintergrund-von").textContent).toBe("Ashes of Crime"));
      await waitFor(() => expect(document.querySelector(".schicht video")?.getAttribute("src")).toBe(`asset://${bilder[1].pfad}`));
      await vi.advanceTimersByTimeAsync(5200);
      await waitFor(() => expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire"));
    } finally {
      vi.useRealTimers();
    }
  });

  it("bleibt im Sparmodus und bei ausgeschaltetem Wechsel bei einem ruhigen Bild", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, einstellung: { ...menue.einstellung, takt: 3 }, hintergruende: bilder });
      vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, sparmodus: true }, hintergrund_pfad: null, warnung: null });
      const { unmount } = render(App);
      await screen.findByTestId("hintergrund-von");
      await vi.advanceTimersByTimeAsync(7000);
      expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire");
      unmount();

      vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: standard, hintergrund_pfad: null, warnung: null });
      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, einstellung: { ...menue.einstellung, takt: 3, wechsel: false }, hintergruende: bilder });
      render(App);
      await screen.findByTestId("hintergrund-von");
      await vi.advanceTimersByTimeAsync(7000);
      expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire");
    } finally {
      vi.useRealTimers();
    }
  });

  it("spielt hinterlegte Musik in der eingestellten Lautstärke und lässt sie abschalten", async () => {
    const mitMusik = { ...menue, musik: ["E:\\d\\musik\\hauptmenue\\thema.mp3"] };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitMusik);
    vi.mocked(speichereHauptmenue).mockImplementation(async (einstellung) => ({ ...mitMusik, einstellung }));
    render(App);
    const knopf = await screen.findByRole("button", { name: "Musik an" });
    expect(knopf.getAttribute("aria-pressed")).toBe("true");
    const spieler = document.querySelector("audio")!;
    expect(spieler.getAttribute("src")).toBe("asset://E:\\d\\musik\\hauptmenue\\thema.mp3");
    expect(spieler.loop, "ein einzelnes Stück läuft in Schleife").toBe(true);
    await waitFor(() => expect(spiele).toHaveBeenCalled());
    expect(spieler.volume).toBeCloseTo(0.4);
    await fireEvent.playing(spieler);
    expect(screen.getByTestId("musikstand").textContent).toContain("läuft");

    await fireEvent.click(knopf);
    expect(speichereHauptmenue).toHaveBeenCalledWith({ ...menue.einstellung, musik: false });
    expect(await screen.findByRole("button", { name: "Musik aus" })).toBeTruthy();
    await waitFor(() => expect(HTMLMediaElement.prototype.pause).toHaveBeenCalled());
  });

  it("stellt Takt und Lautstärke in den Einstellungen ein", async () => {
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: bilder });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Hauptmenü");
    expect(screen.getByTestId("menue-hintergruende").textContent).toContain("2 Hintergründe");
    await fireEvent.change(screen.getByLabelText("Wechsel alle"), { target: { value: "30" } });
    expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, takt: 30 });
    await fireEvent.change(screen.getByLabelText("Lautstärke"), { target: { value: "70" } });
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, takt: 30, lautstaerke: 70 }));
    await fireEvent.click(screen.getByLabelText(/Hintergründe wechseln/));
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, takt: 30, lautstaerke: 70, wechsel: false }));
  });

  it("fügt einem Arbeitsbereich Hintergründe für das Hauptmenü hinzu", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Wiki" }));
    expect(screen.getByTestId("bereich-hintergruende").textContent).toContain("noch keine eigenen");

    vi.mocked(fuegeMenueHintergruendeHinzu).mockResolvedValue(1);
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: bilder });
    await fireEvent.click(screen.getByRole("button", { name: "Bilder oder Videos hinzufügen …" }));
    expect(fuegeMenueHintergruendeHinzu).toHaveBeenCalledWith("abcdefgh12345");
    expect(await screen.findByText("Ein Hintergrund ist dazugekommen.")).toBeTruthy();
    expect(screen.getByTestId("bereich-hintergruende").textContent).toContain("Ein Hintergrund dieses Arbeitsbereichs");
  });
});

describe("Einstellungen in Kategorien", () => {
  const inhalt = () => flaeche().getAllByRole("heading", { level: 2 }).map((h) => h.textContent?.trim());

  it("ordnet alles in Kategorien und zeigt immer nur eine", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await druecke(",", { ctrlKey: true });
    const nav = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    expect(nav.getAllByRole("button").map((k) => k.textContent?.trim())).toEqual([
      "Allgemeines",
      "Darstellung",
      "Performance",
      "Hauptmenü",
      "Bildschirmschoner",
      "Fenster",
      "Hotkeys",
      "Daten",
      "Sicherheit",
      "Sicherung",
      "Speicherplätze",
      "Sonstiges",
    ]);
    expect(screen.queryByLabelText("Sprache"), "die Einstellung „Sprache“ gibt es nicht mehr").toBeNull();
    expect(nav.getByRole("button", { name: "Allgemeines" }).getAttribute("aria-current")).toBe("page");
    expect(inhalt()).toEqual(["Einstellungen", "Allgemeines", "Einstellungen je Arbeitsbereich"]);

    const erwartet: [string, string[]][] = [
      ["Darstellung", ["Aussehen"]],
      ["Performance", ["Leistung"]],
      ["Hauptmenü", ["Hauptmenü"]],
      ["Fenster", ["Fenster"]],
      ["Hotkeys", ["Tastenkürzel"]],
      ["Daten", ["Datenordner"]],
      ["Sicherheit", ["Admin-Passwort"]],
      ["Speicherplätze", ["Rückfrage vor dem Laden", "Speicherplätze für Einstellungen", "Speicherplätze je Arbeitsbereich"]],
      ["Sonstiges", ["Über Kaiserreich", "Bausteine des Designs"]],
    ];
    for (const [name, karten] of erwartet) {
      await kategorie(name);
      expect(inhalt(), name).toEqual(["Einstellungen", ...karten]);
    }
    expect(nav.getByRole("button", { name: "Sonstiges" }).getAttribute("aria-current")).toBe("page");
    expect(nav.getByRole("button", { name: "Allgemeines" }).getAttribute("aria-current")).toBeNull();
  });

  it("trennt Darstellung und Performance, beide speichern dasselbe Aussehen", async () => {
    vi.mocked(speichereAussehen).mockImplementation(async (aussehen) => ({ aussehen, hintergrund_pfad: null, warnung: null }));
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Darstellung");
    expect(screen.queryByLabelText(/Sparmodus/)).toBeNull();
    await fireEvent.change(screen.getByLabelText("Schriftgröße"), { target: { value: "125" } });
    await waitFor(() => expect(speichereAussehen).toHaveBeenLastCalledWith({ ...standard, schriftgrad: 125 }));

    await kategorie("Performance");
    expect(screen.queryByLabelText("Schriftgröße")).toBeNull();
    await fireEvent.click(screen.getByLabelText(/Sparmodus/));
    await waitFor(() => expect(speichereAussehen).toHaveBeenLastCalledWith({ ...standard, schriftgrad: 125, sparmodus: true }));
  });

  it("wandert mit den Pfeiltasten durch die Kategorien", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    const nav = screen.getByRole("navigation", { name: "Kategorien der Einstellungen" });
    await fireEvent.keyDown(nav, { key: "ArrowLeft" });
    expect(inhalt()).toContain("Über Kaiserreich");
    await fireEvent.keyDown(nav, { key: "ArrowRight" });
    await fireEvent.keyDown(nav, { key: "ArrowRight" });
    expect(inhalt()).toEqual(["Einstellungen", "Aussehen"]);
  });

  it("führt von den allgemeinen Einstellungen zu denen eines Arbeitsbereichs", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await druecke(",", { ctrlKey: true });
    await fireEvent.click(flaeche().getByRole("button", { name: "World of Empire" }));
    expect(screen.getByRole("heading", { name: "Einstellungen dieses Arbeitsbereichs" })).toBeTruthy();
  });

  it("ändert Name, Art und den Schalter eines Arbeitsbereichs", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(aendereArbeitsbereich).mockResolvedValue(welt);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Wiki" }));
    const speichern = screen.getByRole("button", { name: "Speichern" }) as HTMLButtonElement;
    expect(speichern.disabled, "ohne Änderung gibt es nichts zu speichern").toBe(true);

    await fireEvent.input(screen.getByLabelText("Name des Arbeitsbereichs"), { target: { value: "Welt des Reichs" } });
    await fireEvent.change(screen.getByLabelText("Art des Arbeitsbereichs"), { target: { value: "kampagne" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([{ ...welt, name: "Welt des Reichs", art: "kampagne" }]);
    await fireEvent.click(speichern);
    expect(aendereArbeitsbereich).toHaveBeenCalledWith("abcdefgh12345", "Welt des Reichs", "kampagne", { menue_hintergruende: true });
    expect(await screen.findByText("Name und Art sind gespeichert.")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Welt des Reichs", level: 2 })).toBeTruthy();
    expect(tabs()).toContain("Welt des Reichs");

    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([
      { ...welt, name: "Welt des Reichs", art: "kampagne", einstellungen: { menue_hintergruende: false } },
    ]);
    await fireEvent.click(screen.getByLabelText(/Hintergründe dieses Arbeitsbereichs im Hauptmenü zeigen/));
    await waitFor(() =>
      expect(aendereArbeitsbereich).toHaveBeenLastCalledWith("abcdefgh12345", "Welt des Reichs", "kampagne", { menue_hintergruende: false }),
    );
    await waitFor(() => expect(screen.getByTestId("bereich-hintergruende").textContent).toContain("abgeschaltet"));

    vi.mocked(aendereArbeitsbereich).mockRejectedValue({ art: "name_vergeben", meldung: "Es gibt bereits einen Arbeitsbereich mit dem Namen „X“." });
    await fireEvent.input(screen.getByLabelText("Name des Arbeitsbereichs"), { target: { value: "X" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    expect(await screen.findByText(/Es gibt bereits einen Arbeitsbereich/)).toBeTruthy();
  });

  it("wechselt den Datenordner und beginnt dort frisch", async () => {
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Daten");
    expect(screen.queryByRole("button", { name: "Zurück zum Standardordner" }), "im Standardordner unnötig").toBeNull();

    vi.mocked(waehleDatenordner).mockResolvedValue(null);
    await fireEvent.click(screen.getByRole("button", { name: "Anderen Ordner wählen …" }));
    await waitFor(() => expect(waehleDatenordner).toHaveBeenCalledTimes(1));
    expect(ladeDatenort, "abgebrochen: alles bleibt").toHaveBeenCalledTimes(1);
    expect(tabs()).toEqual(["Einstellungen"]);

    const neu = { pfad: "D:\\Welten", art: "gewaehlt" as const };
    vi.mocked(waehleDatenordner).mockResolvedValue(neu);
    vi.mocked(ladeDatenort).mockResolvedValue(neu);
    await fireEvent.click(screen.getByRole("button", { name: "Anderen Ordner wählen …" }));
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(tabs(), "die Tabs des alten Ordners sind fort").toEqual(["Übersicht"]);
    await druecke(",", { ctrlKey: true });
    await kategorie("Daten");
    expect(screen.getByTestId("datenort").textContent).toBe("D:\\Welten");

    vi.mocked(nimmStandardordner).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zum Standardordner" }));
    await waitFor(() => expect(nimmStandardordner).toHaveBeenCalled());
  });

  it("lässt den Datenordner im Stick-Modus fest und meldet, wenn der Wechsel scheitert", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Daten");
    expect(screen.queryByRole("button", { name: "Anderen Ordner wählen …" })).toBeNull();
    expect(screen.getByText(/Dieser Ort ist fest/)).toBeTruthy();
  });

  it("meldet, wenn sich der gewählte Ordner nicht nutzen lässt", async () => {
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Daten", art: "gewaehlt" });
    vi.mocked(waehleDatenordner).mockRejectedValue({ art: "format_zu_neu", meldung: "Dieser Ordner stammt von einer neueren Version." });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Daten");
    await fireEvent.click(screen.getByRole("button", { name: "Anderen Ordner wählen …" }));
    expect(await screen.findByText(/neueren Version/)).toBeTruthy();
    expect(screen.getByTestId("datenort").textContent).toBe("C:\\Daten");
  });

  it("schaltet ab, dass gelöste Fenster wiederkommen", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Fenster");
    const schalter = screen.getByLabelText(/Gelöste Fenster beim nächsten Start wieder öffnen/) as HTMLInputElement;
    expect(schalter.checked).toBe(true);
    await fireEvent.click(schalter);
    expect(merkeGeloesteFenster).toHaveBeenCalledWith(false);
    await waitFor(() => expect((screen.getByLabelText(/Gelöste Fenster beim nächsten Start/) as HTMLInputElement).checked).toBe(false));
  });
});

describe("Speicherplätze für Einstellungen", () => {
  const belegt: Speicherplatz[] = plaetze.map((p) =>
    p.platz === 2 ? { ...p, name: "Spielabend", gespeichert: "2026-12-14T12:00:00Z" } : p,
  );
  async function oeffne() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Speicherplätze");
    await screen.findByTestId("speicherplatz-5");
  }
  const platz = (nr: number) => within(screen.getByTestId(`speicherplatz-${nr}`));

  it("zeigt fünf Plätze und legt den jetzigen Stand unter einem Namen ab", async () => {
    vi.mocked(speichereAufPlatz).mockResolvedValue(belegt);
    await oeffne();
    expect(screen.getAllByText(/^\d\. Leer$/)).toHaveLength(5);
    expect(platz(1).queryByRole("button", { name: "Laden" }), "ein leerer Platz lässt sich nicht laden").toBeNull();

    await fireEvent.input(platz(2).getByLabelText("Name für Platz 2"), { target: { value: "Spielabend" } });
    await fireEvent.click(platz(2).getByRole("button", { name: "Hier speichern" }));
    expect(speichereAufPlatz).toHaveBeenCalledWith(2, "Spielabend");
    expect(await platz(2).findByText("2. Spielabend")).toBeTruthy();
    expect(platz(2).getByText(/gespeichert am 14\.12\.2026/)).toBeTruthy();
    expect(screen.getByText("Die jetzigen Einstellungen liegen auf Speicherplatz 2.")).toBeTruthy();
  });

  it("lädt einen Platz", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(ladeVonPlatz).mockResolvedValue();
    await oeffne();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    expect(ladeVonPlatz, "geladen wird erst nach Rückfrage").not.toHaveBeenCalled();
    expect(platz(2).getByText("Die jetzigen Einstellungen werden ersetzt.")).toBeTruthy();
    await fireEvent.click(platz(2).getByRole("button", { name: "Abbrechen" }));
    expect(platz(2).queryByRole("button", { name: "Wirklich laden" })).toBeNull();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich laden" }));
    expect(ladeVonPlatz).toHaveBeenCalledWith(2);
    expect(await screen.findByText("„Spielabend“ ist geladen.")).toBeTruthy();
  });

  it("lädt ohne Rückfrage, wenn sie abgeschaltet ist, und lässt sie wieder einschalten", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, allgemein: { eingerichtet: true, rueckfrage_laden: false } });
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(ladeVonPlatz).mockResolvedValue();
    await oeffne();
    const schalter = screen.getByRole("switch", { name: /Vor dem Laden eines Speicherplatzes nachfragen/ }) as HTMLInputElement;
    expect(schalter.checked).toBe(false);
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    expect(ladeVonPlatz).toHaveBeenCalledWith(2);

    await fireEvent.click(schalter);
    expect(setzeRueckfrageLaden).toHaveBeenCalledWith(true);
    await waitFor(() => expect(platz(2).getByRole("button", { name: "Laden" })).toBeTruthy());
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    expect(ladeVonPlatz, "mit Rückfrage bleibt es bei dem einen Mal").toHaveBeenCalledTimes(1);
    expect(platz(2).getByRole("button", { name: "Wirklich laden" })).toBeTruthy();
  });

  it("übernimmt die Rückfrage, wenn ein anderes Fenster sie umstellt", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    await oeffne();
    empfaenger<unknown>("allgemein")({ von: "fenster-1", inhalt: { eingerichtet: true, rueckfrage_laden: false } });
    await waitFor(() => expect((screen.getByRole("switch", { name: /Vor dem Laden/ }) as HTMLInputElement).checked).toBe(false));
  });

  it("ersetzt und leert einen belegten Platz erst nach Rückfrage", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(speichereAufPlatz).mockResolvedValue(belegt);
    vi.mocked(leerePlatz).mockResolvedValue(plaetze);
    await oeffne();
    await fireEvent.click(platz(2).getByRole("button", { name: "Mit jetzigem Stand ersetzen" }));
    expect(speichereAufPlatz).not.toHaveBeenCalled();
    await fireEvent.click(platz(2).getByRole("button", { name: "Abbrechen" }));
    expect(platz(2).queryByRole("button", { name: "Wirklich ersetzen" })).toBeNull();

    await fireEvent.click(platz(2).getByRole("button", { name: "Mit jetzigem Stand ersetzen" }));
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich ersetzen" }));
    expect(speichereAufPlatz, "ohne neuen Namen bleibt der alte").toHaveBeenCalledWith(2, "Spielabend");

    await waitFor(() => expect(platz(2).getByRole("button", { name: "Leeren" })).toBeTruthy());
    await fireEvent.click(platz(2).getByRole("button", { name: "Leeren" }));
    expect(leerePlatz).not.toHaveBeenCalled();
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich leeren" }));
    expect(leerePlatz).toHaveBeenCalledWith(2);
    expect(await platz(2).findByText("2. Leer")).toBeTruthy();
  });

  it("meldet einen unlesbaren Platz und einen Fehler beim Laden", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(
      belegt.map((p) => (p.platz === 3 ? { ...p, problem: "Die Einstellungsdatei ist nicht lesbar." } : p)),
    );
    vi.mocked(ladeVonPlatz).mockRejectedValue({ art: "speicherplatz_fehlt", meldung: "Der Speicherplatz 2 ist leer oder es gibt ihn nicht." });
    await oeffne();
    expect(platz(3).getByText("3. Nicht lesbar")).toBeTruthy();
    expect(platz(3).getByRole("button", { name: "Leeren" })).toBeTruthy();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich laden" }));
    expect(await screen.findByText(/ist leer oder es gibt ihn nicht/)).toBeTruthy();
  });

  it("übernimmt nach dem Laden die Darstellung des Fensters", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Fenster");
    empfaenger<unknown>("bedienung")({ von: "app", inhalt: { ...bedienung.fenster, modus: "vollbild", seitenleiste: false, geloeste_merken: false } });
    await waitFor(() => expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("vollbild"));
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect((screen.getByLabelText(/Gelöste Fenster beim nächsten Start/) as HTMLInputElement).checked).toBe(false);
  });
});

describe("Einrichtungsassistent", () => {
  const neu = { ...bedienung, allgemein: { eingerichtet: false } };
  const schritt = () => screen.getByTestId("einrichtung-schritt").textContent;
  const assistent = () => within(screen.getByRole("dialog", { name: "Kaiserreich einrichten" }));

  it("erscheint beim ersten Start und führt durch alle Schritte", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    vi.mocked(richteSchutzEin).mockResolvedValue({ schutz: mitSchutz, codes: zehnCodes });
    render(App);
    await screen.findByRole("dialog", { name: "Kaiserreich einrichten" });
    expect(schritt()).toBe("Schritt 1 von 5: Willkommen");
    expect(assistent().queryByRole("button", { name: "Zurück" })).toBeNull();

    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Schritt 2 von 5: Datenordner");
    expect(assistent().getByTestId("datenort").textContent).toBe("C:\\Users\\l\\Documents\\Kaiserreich");
    expect(assistent().getByRole("button", { name: "Anderen Ordner wählen …" })).toBeTruthy();

    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Schritt 3 von 5: Aussehen");
    expect(assistent().getByLabelText("Design")).toBeTruthy();
    expect(assistent().getByLabelText(/Sparmodus/)).toBeTruthy();

    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Schritt 4 von 5: Admin-Passwort");
    expect(assistent().queryByLabelText("Name"), "Arbeitsbereiche legt der Assistent nicht mehr an").toBeNull();
    const einrichten = assistent().getByRole("button", { name: "Admin-Passwort einrichten" }) as HTMLButtonElement;
    await fireEvent.input(assistent().getByLabelText(/^Admin-Passwort \(/), { target: { value: "kurz" } });
    await fireEvent.input(assistent().getByLabelText("Passwort wiederholen"), { target: { value: "kurz" } });
    expect(einrichten.disabled, "unter acht Zeichen geht es nicht weiter").toBe(true);
    await fireEvent.input(assistent().getByLabelText(/^Admin-Passwort \(/), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(assistent().getByLabelText("Passwort wiederholen"), { target: { value: "ein anderes Passwort" } });
    expect(assistent().getByText("Die beiden Passwörter stimmen noch nicht überein.")).toBeTruthy();
    expect(einrichten.disabled).toBe(true);
    await fireEvent.input(assistent().getByLabelText("Passwort wiederholen"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(einrichten);
    expect(richteSchutzEin).toHaveBeenCalledWith("ein langes Passwort");
    const codes = within(await assistent().findByTestId("notfallcodes"));
    expect(codes.getAllByRole("listitem")).toHaveLength(10);
    expect(codes.getByText("AAAA-BBBB-CCCC-0001")).toBeTruthy();
    expect(assistent().getByTestId("schutz-stand").textContent).toContain("eingerichtet");

    await fireEvent.click(assistent().getByRole("button", { name: "Zurück" }));
    expect(schritt()).toBe("Schritt 3 von 5: Aussehen");
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Schritt 5 von 5: Fertig");
    expect(assistent().queryByRole("button", { name: "Einrichtung überspringen" })).toBeNull();
    expect(schliesseEinrichtungAb).not.toHaveBeenCalled();

    await fireEvent.click(assistent().getByRole("button", { name: "Fertig" }));
    expect(schliesseEinrichtungAb).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
  });

  it("lässt sich überspringen und hält währenddessen die Tastenkürzel an", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    render(App);
    await screen.findByRole("dialog");
    await druecke(",", { ctrlKey: true });
    expect(screen.queryAllByRole("tab")).toHaveLength(0);
    await fireEvent.click(assistent().getByRole("button", { name: "Einrichtung überspringen" }));
    expect(schliesseEinrichtungAb).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("schließt mit Esc", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    render(App);
    await fireEvent.keyDown(await screen.findByRole("dialog"), { key: "Escape" });
    expect(schliesseEinrichtungAb).toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("bleibt nach der Einrichtung fort und lässt sich aus den Einstellungen erneut starten", async () => {
    await bereit();
    expect(screen.queryByRole("dialog")).toBeNull();
    await druecke(",", { ctrlKey: true });
    await fireEvent.click(screen.getByRole("button", { name: "Einrichtungsassistent erneut starten" }));
    expect(schritt()).toBe("Schritt 1 von 5: Willkommen");
    expect(assistent().getByRole("button", { name: "Schließen" })).toBeTruthy();
  });

  it("erscheint nicht in gelösten Fenstern", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...geloestesFenster, allgemein: neu.allgemein });
    render(App);
    await screen.findByRole("heading", { name: "Allgemeines" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.queryByRole("button", { name: "Einrichtungsassistent erneut starten" })).toBeNull();
  });
});

describe("Fenster über einen Neustart hinweg", () => {
  it("holt beim ersten Betreten die gelösten Fenster vom letzten Mal zurück, genau einmal", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    expect(stelleFensterWiederHer, "im Hauptmenü noch nicht").not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(stelleFensterWiederHer).toHaveBeenCalledTimes(1);
    await druecke("H", { ctrlKey: true, shiftKey: true });
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(stelleFensterWiederHer).toHaveBeenCalledTimes(1);
  });

  it("beginnt als gelöstes Fenster mit allen Tabs von zuletzt und merkt sich Änderungen", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({
      ...geloestesFenster,
      tabs: { formatversion: 1, bereiche: [{ tabs: ["start"], aktiv: 0 }, { tabs: ["einstellungen", "start"], aktiv: 0 }], fokus: 1, anteil: 30 },
    });
    render(App);
    await screen.findByRole("heading", { name: "Allgemeines" });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen", "Übersicht"]);
    expect(stelleFensterWiederHer, "das ist Sache des Hauptfensters").not.toHaveBeenCalled();
    await druecke("w", { ctrlKey: true });
    await waitFor(() =>
      expect(speichereSitzung).toHaveBeenLastCalledWith({
        formatversion: 1,
        bereiche: [{ tabs: ["start"], aktiv: 0 }, { tabs: ["start"], aktiv: 0 }],
        fokus: 1,
        anteil: 30,
      }),
    );
  });

  it("nimmt einen Tab auf, der aus einem anderen Fenster herübergezogen wurde", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    empfaenger<unknown>("tabgabe")({ von: "fenster-2", inhalt: { an: "fenster-7", seite: "einstellungen" } });
    await Promise.resolve();
    expect(screen.queryAllByRole("tab"), "die Gabe galt einem anderen Fenster").toHaveLength(0);

    empfaenger<unknown>("tabgabe")({ von: "fenster-2", inhalt: { an: "main", seite: "einstellungen" } });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht", "Einstellungen"]));
    expect(screen.getByRole("tab", { name: "Einstellungen" }).getAttribute("aria-selected")).toBe("true");
  });

  it("behält sein Fenster, wenn der gezogene Tab in einem anderen Fenster landet", async () => {
    vi.mocked(loeseFenster).mockResolvedValue("fenster");
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    const tab = screen.getByRole("tab", { name: "Einstellungen" });
    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 300, clientY: -40 });
    await fireEvent.pointerUp(tab, { clientX: 300, clientY: -40, screenX: 2500, screenY: 300 });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht"]));
    expect(fensterAktion, "das Hauptfenster bleibt offen").not.toHaveBeenCalled();
  });

  it("schließt ein gelöstes Fenster, sobald sein letzter Tab hinausgezogen wurde", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    vi.mocked(loeseFenster).mockResolvedValue("fenster");
    render(App);
    await screen.findByRole("heading", { name: "Allgemeines" });
    const tab = screen.getByRole("tab", { name: "Einstellungen" });
    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 300, clientY: -40 });
    await fireEvent.pointerUp(tab, { clientX: 300, clientY: -40, screenX: 200, screenY: 300 });
    await waitFor(() => expect(fensterAktion).toHaveBeenCalledWith("schliessen"));
  });
});

describe("Seitenleiste und Tabs", () => {
  it("führt über die Seitenleiste zu den Einstellungen und zurück", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    await kategorie("Daten");
    expect(screen.getByTestId("datenort").textContent).toBe("E:\\Kaiserreich-Daten");
    expect(screen.getByText(/Stick-Modus/)).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Datenordner" })).toBeTruthy();
    expect(flaeche().queryByRole("heading", { name: "Arbeitsbereiche" })).toBeNull();
    expect(tabs(), "ein Klick bleibt im selben Tab").toEqual(["Einstellungen"]);
    expect(seitenleiste().getByRole("button", { name: "Einstellungen" }).getAttribute("aria-current")).toBe("page");
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Einstellungen");

    await fireEvent.click(seitenleiste().getByRole("button", { name: "Übersicht" }));
    expect(flaeche().getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(screen.queryByTestId("datenort")).toBeNull();
  });

  it("öffnet mit Strg+Klick einen neuen Tab und wechselt zwischen Tabs", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
    expect(screen.getByRole("tab", { name: "Einstellungen" }).getAttribute("aria-selected")).toBe("true");

    await fireEvent.click(screen.getByRole("tab", { name: "Übersicht" }));
    expect(flaeche().getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Allgemeines" }), "verdeckte Tabs sind nicht zu sehen").toBeNull();

    await fireEvent.click(screen.getByRole("button", { name: "Tab „Einstellungen“ schließen" }));
    expect(tabs()).toEqual(["Übersicht"]);
  });

  it("öffnet einen Arbeitsbereich als eigene Seite", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    expect(screen.getByRole("heading", { name: "World of Empire", level: 2 })).toBeTruthy();
    expect(screen.getByText(/noch leer/)).toBeTruthy();
    expect(tabs()).toEqual(["World of Empire"]);
  });

  it("blendet die Seitenleiste aus und merkt sich das", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Seitenleiste ausblenden" }));
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect(merkeSeitenleiste).toHaveBeenCalledWith(false);
    await druecke("b", { ctrlKey: true });
    expect(screen.getByRole("navigation", { name: "Seitenleiste" })).toBeTruthy();
    expect(merkeSeitenleiste).toHaveBeenLastCalledWith(true);
  });

  it("startet mit eingeklappter Seitenleiste, wenn das so gespeichert ist", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenster: { ...bedienung.fenster, seitenleiste: false } });
    await bereit();
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
  });
});

describe("Geteilte Ansicht und gelöste Fenster", () => {
  it("teilt die Ansicht, verschiebt den Teiler und führt wieder zusammen", async () => {
    await bereit();
    expect(screen.queryByRole("separator")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Ansicht teilen" }));
    expect(screen.getByTestId("bereich-1")).toBeTruthy();
    expect(screen.getAllByRole("tablist").map((l) => l.getAttribute("aria-label"))).toEqual(["Tabs links", "Tabs rechts"]);

    const teiler = screen.getByRole("separator");
    expect(teiler.getAttribute("aria-valuenow")).toBe("50");
    await fireEvent.keyDown(teiler, { key: "ArrowRight" });
    expect(teiler.getAttribute("aria-valuenow")).toBe("52");
    expect(screen.getByTestId("bereich-0").style.flexGrow).toBe("52");
    await fireEvent.keyDown(teiler, { key: "Home" });
    expect(teiler.getAttribute("aria-valuenow")).toBe("20");
    await fireEvent.dblClick(teiler);
    expect(teiler.getAttribute("aria-valuenow")).toBe("50");

    await fireEvent.click(within(screen.getByTestId("bereich-1")).getByRole("button", { name: "Ansicht zusammenführen" }));
    expect(screen.queryByTestId("bereich-1")).toBeNull();
    expect(tabs()).toEqual(["Übersicht", "Übersicht"]);
  });

  it("zeigt in jeder Hälfte eine andere Seite", async () => {
    await bereit();
    await druecke("S", { ctrlKey: true, shiftKey: true });
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    expect(within(screen.getByTestId("bereich-0")).getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(within(screen.getByTestId("bereich-1")).getByRole("heading", { name: "Allgemeines" })).toBeTruthy();

    await druecke("F6");
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    expect(within(screen.getByTestId("bereich-0")).getByRole("heading", { name: "Allgemeines" }), "F6 wechselt die Hälfte").toBeTruthy();
  });

  it("löst einen Tab in ein eigenes Fenster", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    await fireEvent.click(screen.getByRole("button", { name: "Tab in ein eigenes Fenster lösen" }));
    expect(loeseFenster).toHaveBeenCalledWith("einstellungen", undefined);
    await waitFor(() => expect(tabs()).toEqual(["Übersicht"]));
  });

  it("behält den Tab, wenn sich das Fenster nicht öffnen lässt", async () => {
    vi.mocked(loeseFenster).mockRejectedValue({ art: "fenster", meldung: "Das Fenster ließ sich nicht öffnen." });
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    await druecke("N", { ctrlKey: true, shiftKey: true });
    expect((await screen.findAllByRole("alert")).some((a) => a.textContent?.includes("nicht öffnen"))).toBe(true);
    expect(tabs()).toEqual(["Einstellungen"]);
  });

  it("beginnt als gelöstes Fenster mit der mitgegebenen Seite", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    render(App);
    expect(await screen.findByRole("heading", { name: "Allgemeines" })).toBeTruthy();
    expect(tabs()).toEqual(["Einstellungen"]);
    await kategorie("Fenster");
    expect(screen.getByText(/gelösten Fenster gilt die Wahl nur/)).toBeTruthy();
  });

  it("zieht einen Tab aus dem Fenster heraus und öffnet ihn dort als Fenster", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    const tab = screen.getByRole("tab", { name: "Einstellungen" });
    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 302, clientY: 21 });
    await fireEvent.pointerUp(tab, { clientX: 302, clientY: 21 });
    expect(loeseFenster, "ein kleiner Ruck ist noch kein Ziehen").not.toHaveBeenCalled();

    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 300, clientY: -40 });
    await fireEvent.pointerUp(tab, { clientX: 300, clientY: -40, screenX: 900, screenY: 150 });
    expect(loeseFenster).toHaveBeenCalledWith("einstellungen", { x: 900, y: 150 });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht"]));
  });

  it("rückt Tabs mit der Tastatur nach links und rechts", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    await druecke("PageUp", { ctrlKey: true, shiftKey: true });
    expect(tabs()).toEqual(["Einstellungen", "Übersicht"]);
    await druecke("PageUp", { ctrlKey: true, shiftKey: true });
    await druecke("PageDown", { ctrlKey: true, shiftKey: true });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
  });

  it("dockt ein gelöstes Fenster mit allen Tabs wieder an", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    render(App);
    await screen.findByRole("heading", { name: "Allgemeines" });
    await druecke("t", { ctrlKey: true });
    await fireEvent.click(screen.getByRole("button", { name: "Andocken" }));
    expect(dockeFensterAn).toHaveBeenCalledWith(["einstellungen", "start"]);
  });

  it("nimmt im Hauptfenster angedockte Tabs auf und hat selbst keinen Andocken-Knopf", async () => {
    await bereit();
    expect(screen.queryByRole("button", { name: "Andocken" })).toBeNull();
    empfaenger<string[]>("andocken")({ von: "fenster-1", inhalt: ["einstellungen"] });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht", "Einstellungen"]));
    await druecke("D", { ctrlKey: true, shiftKey: true });
    expect(dockeFensterAn).not.toHaveBeenCalled();
  });

  it("übernimmt Änderungen aus anderen Fenstern, aber nicht die eigenen", async () => {
    await bereit();
    const aufruf = vi.mocked(hoere).mock.calls.find((c) => c[0] === "aussehen")!;
    const melde = aufruf[1] as (n: Nachricht<AussehenAntwort>) => void;
    const dunkel = { aussehen: { ...standard, design: "dunkel" as const }, hintergrund_pfad: null, warnung: null };
    melde({ von: "main", inhalt: dunkel });
    expect(document.documentElement.dataset.design).toBeUndefined();
    melde({ von: "fenster-1", inhalt: dunkel });
    expect(document.documentElement.dataset.design).toBe("dunkel");
  });
});

describe("Fenster und Tasten", () => {
  it("bedient das Fenster über die eigene Leiste", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Minimieren" }));
    await fireEvent.click(screen.getByRole("button", { name: "Maximieren oder verkleinern" }));
    await fireEvent.click(screen.getByRole("button", { name: "Schließen" }));
    expect(vi.mocked(fensterAktion).mock.calls.map((c) => c[0])).toEqual(["minimieren", "maximieren", "schliessen"]);
  });

  it("behält in Randlos die Leiste und wechselt mit F11 ins Vollbild und zurück", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenster: { ...bedienung.fenster, modus: "randlos" } });
    await bereit();
    expect(screen.getByRole("button", { name: "Maximieren oder verkleinern" }), "Randlos hat die volle Leiste").toBeTruthy();
    expect(screen.queryByRole("button", { name: "Als Fenster" })).toBeNull();
    expect(screen.getByTestId("fenstertitel").hasAttribute("data-tauri-drag-region"), "an der Leiste lässt sich ziehen").toBe(true);

    await druecke("F11");
    expect(setzeFenstermodus).toHaveBeenLastCalledWith("vollbild");
    expect(await screen.findByRole("button", { name: "Als Fenster" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Maximieren oder verkleinern" })).toBeNull();
    await druecke("F11");
    await waitFor(() => expect(setzeFenstermodus).toHaveBeenLastCalledWith("randlos"));
  });

  it("gilt als Fenster, sobald es in Randlos verkleinert wurde", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenster: { ...bedienung.fenster, modus: "randlos" } });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Fenster");
    expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("randlos");
    empfaenger<string>("fenstermodus")({ von: "app", inhalt: "fenster" });
    await waitFor(() => expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("fenster"));
  });

  it("stellt den Fenstermodus in den Einstellungen um", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Fenster");
    await fireEvent.change(screen.getByLabelText("Darstellung"), { target: { value: "randlos" } });
    expect(setzeFenstermodus).toHaveBeenCalledWith("randlos");
    expect(await screen.findByText(/Taskleiste von Windows bleibt sichtbar/)).toBeTruthy();
  });

  it("öffnet und schließt Tabs mit den Tasten ab Werk", async () => {
    await bereit();
    await druecke("t", { ctrlKey: true });
    await druecke("t", { ctrlKey: true });
    expect(tabs()).toHaveLength(3);
    await druecke("Tab", { ctrlKey: true });
    expect(screen.getAllByRole("tab")[0].getAttribute("aria-selected")).toBe("true");
    await druecke("w", { ctrlKey: true });
    expect(tabs()).toHaveLength(2);
  });

  it("lädt mit F5 den Tab neu und holt frische Daten", async () => {
    await bereit();
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Entwurf" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    expect(await druecke("F5"), "der eingebaute Browser lädt dabei nicht neu").toBe(false);
    expect(await flaeche().findByText("Ordner „World of Empire“")).toBeTruthy();
    expect((screen.getByLabelText("Name") as HTMLInputElement).value, "die Seite beginnt frisch").toBe("");
    expect(tabs()).toEqual(["Übersicht"]);
  });

  it("öffnet Seiten mit selbst vergebenen F-Tasten", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeBedienung).mockResolvedValue({
      ...bedienung,
      tastenkuerzel: { "seite:einstellungen": "F2", "seite:bereich:abcdefgh12345": "F3", "tab.neu": "" },
    });
    await bereit();
    await druecke("F2");
    expect(screen.getByRole("heading", { name: "Allgemeines" })).toBeTruthy();
    await druecke("F3");
    expect(screen.getByRole("heading", { name: "World of Empire", level: 2 })).toBeTruthy();
    await druecke("t", { ctrlKey: true });
    expect(tabs(), "eine entfernte Taste tut nichts mehr").toHaveLength(1);
  });

  it("hält die Kürzel des eingebauten Browsers zurück, aber nicht das Schreiben", async () => {
    await bereit();
    expect(await druecke("F5"), "F5 lädt die App nicht neu").toBe(false);
    expect(await druecke("p", { ctrlKey: true })).toBe(false);
    expect(await druecke("a")).toBe(true);
    expect(await druecke("c", { ctrlKey: true })).toBe(true);
  });

  it("nimmt eine neue Taste auf, weist Unpassendes ab und speichert", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Hotkeys");
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Neuer Tab“ ändern" }));
    expect(screen.getByRole("status").textContent).toContain("Drücke jetzt");

    await druecke("w", { ctrlKey: true });
    expect(tabs(), "beim Aufnehmen löst die Taste nichts aus").toEqual(["Einstellungen"]);
    expect(screen.getByText(/Strg\+W ist schon für „Tab schließen“ vergeben/)).toBeTruthy();
    await druecke("k");
    expect(screen.getByText(/Strg oder Alt kombinieren/)).toBeTruthy();
    expect(speichereTastenkuerzel).not.toHaveBeenCalled();

    await druecke("F8");
    expect(speichereTastenkuerzel).toHaveBeenCalledWith({ "tab.neu": "F8" });
    const zeile = within(await screen.findByTestId("kuerzel-tab.neu"));
    await waitFor(() => expect(zeile.getByText("F8")).toBeTruthy());

    await druecke("F8");
    expect(tabs()).toHaveLength(2);
    await fireEvent.click(screen.getByRole("tab", { name: "Einstellungen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Neuer Tab“ zurücksetzen" }));
    expect(speichereTastenkuerzel).toHaveBeenLastCalledWith({});
  });

  it("bricht die Aufnahme mit Esc ab und entfernt Tasten", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Hotkeys");
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Vollbild ein oder aus“ ändern" }));
    await druecke("Escape");
    expect(screen.queryByRole("status")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Vollbild ein oder aus“ entfernen" }));
    expect(speichereTastenkuerzel).toHaveBeenCalledWith({ "ansicht.vollbild": "" });
    await waitFor(() => expect(within(screen.getByTestId("kuerzel-ansicht.vollbild")).getByText("keine Taste")).toBeTruthy());
  });
});

describe("Papierkorb und Rückgängig", () => {
  const korb: Papierkorbeintrag[] = [
    { id: "eintrag1", art: "arbeitsbereich", name: "Alte Welt", herkunft: "Alte Welt", geloescht: "2026-12-14T10:00:00Z", bereich: null, problem: null },
    { id: "eintrag2", art: "hintergrund", name: "Burg.png", herkunft: "hauptmenue/Burg.png", geloescht: "2026-12-13T10:00:00Z", bereich: "World of Empire", problem: null },
  ];

  async function aufBereichsseite() {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: /World of Empire/ }));
  }

  it("legt einen Arbeitsbereich erst nach Rückfrage in den Papierkorb und holt ihn mit Strg+Z zurück", async () => {
    vi.mocked(loescheArbeitsbereich).mockResolvedValueOnce("eintrag1").mockResolvedValueOnce("eintrag9");
    vi.mocked(holeAusPapierkorb).mockResolvedValue([]);
    await aufBereichsseite();

    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich löschen" }));
    expect(loescheArbeitsbereich, "der erste Klick fragt nur nach").not.toHaveBeenCalled();
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([]);
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich in den Papierkorb legen" }));
    await waitFor(() => expect(loescheArbeitsbereich).toHaveBeenCalledWith("abcdefgh12345"));
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("liegt jetzt im Papierkorb"));
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Übersicht");
    expect(rueckKnopf().getAttribute("title")).toContain("World of Empire");

    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await druecke("z", { ctrlKey: true });
    await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledWith("eintrag1"));
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Rückgängig gemacht: Arbeitsbereich „World of Empire“ gelöscht"));
    await waitFor(() => expect(seitenleiste().getByRole("button", { name: /World of Empire/ })).toBeTruthy());

    // Wiederholen löscht erneut; danach holt Rückgängig den neuen Eintrag zurück.
    await druecke("y", { ctrlKey: true });
    await waitFor(() => expect(loescheArbeitsbereich).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(rueckKnopf().hasAttribute("disabled")).toBe(false));
    await fireEvent.click(rueckKnopf());
    await waitFor(() => expect(holeAusPapierkorb).toHaveBeenLastCalledWith("eintrag9"));
  });

  it("lässt Strg+Z in Textfeldern beim Schreiben", async () => {
    vi.mocked(legeArbeitsbereichAn).mockResolvedValue(welt);
    vi.mocked(loescheArbeitsbereich).mockResolvedValue("eintrag1");
    await bereit();
    const feld = screen.getByLabelText("Name");
    await fireEvent.input(feld, { target: { value: "World of Empire" } });
    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich anlegen" }));
    await waitFor(() => expect(legeArbeitsbereichAn).toHaveBeenCalled());
    await waitFor(() => expect(rueckKnopf().hasAttribute("disabled")).toBe(false));

    await fireEvent.keyDown(feld, { key: "z", ctrlKey: true });
    expect(loescheArbeitsbereich, "im Textfeld gilt Strg+Z dem Text").not.toHaveBeenCalled();
    await druecke("z", { ctrlKey: true });
    await waitFor(() => expect(loescheArbeitsbereich, "sonst nimmt es das Anlegen zurück").toHaveBeenCalledWith("abcdefgh12345"));
  });

  it("macht das Umbenennen rückgängig und weist auf einen alten Ordnernamen hin", async () => {
    const umbenannt = { ...welt, name: "Neue Welt", ordner_passt: false, ordner_hinweis: "Zugriff verweigert" };
    vi.mocked(aendereArbeitsbereich).mockResolvedValue(umbenannt);
    await aufBereichsseite();
    expect(screen.getByText("Der Ordner des Arbeitsbereichs wird gleich mit umbenannt.")).toBeTruthy();
    await fireEvent.input(screen.getByLabelText("Name des Arbeitsbereichs"), { target: { value: "Neue Welt" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([umbenannt]);
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(aendereArbeitsbereich).toHaveBeenCalledWith("abcdefgh12345", "Neue Welt", "welt", { menue_hintergruende: true }));
    await waitFor(() => expect(screen.getByText(/Der Ordner trägt noch den alten Namen „World of Empire“/).textContent).toContain("Zugriff verweigert"));
    expect(screen.getByRole("button", { name: "Ordner jetzt umbenennen" })).toBeTruthy();

    await fireEvent.click(rueckKnopf());
    await waitFor(() => expect(aendereArbeitsbereich).toHaveBeenLastCalledWith("abcdefgh12345", "World of Empire", "welt", { menue_hintergruende: true }));
  });

  it("entfernt Hintergründe in den Papierkorb", async () => {
    const mitBild = { ...menue, hintergruende: [{ bereich: "World of Empire", pfad: "E:\\D\\World of Empire\\hauptmenue\\Burg.png", art: "bild" as const }] };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitBild);
    vi.mocked(loescheMenueHintergrund).mockResolvedValue("eintrag2");
    await aufBereichsseite();
    const liste = within(await screen.findByTestId("bereich-hintergrundliste"));
    vi.mocked(ladeHauptmenue).mockResolvedValue(menue);
    await fireEvent.click(liste.getByRole("button", { name: "Burg.png entfernen" }));
    await waitFor(() => expect(loescheMenueHintergrund).toHaveBeenCalledWith("E:\\D\\World of Empire\\hauptmenue\\Burg.png"));
    await waitFor(() => expect(screen.getByText("„Burg.png“ liegt jetzt im Papierkorb.")).toBeTruthy());
    expect(screen.queryByTestId("bereich-hintergrundliste")).toBeNull();
  });

  it("zeigt den Papierkorb, stellt wieder her und löscht endgültig nur nach Rückfrage", async () => {
    vi.mocked(ladePapierkorb).mockResolvedValue(korb);
    vi.mocked(holeAusPapierkorb).mockResolvedValue([korb[1]]);
    vi.mocked(loescheEndgueltig).mockResolvedValue([]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Papierkorb" }));
    const eintraege = await screen.findAllByTestId("papierkorb-eintrag");
    expect(eintraege).toHaveLength(2);
    expect(eintraege[0].textContent).toContain("Alte Welt");
    expect(eintraege[0].textContent).toContain("Arbeitsbereich");
    expect(eintraege[1].textContent).toContain("aus „World of Empire“");
    expect(screen.getByText(/leert sich nie von selbst/)).toBeTruthy();

    vi.mocked(ladePapierkorb).mockResolvedValue([korb[1]]);
    await fireEvent.click(within(eintraege[0]).getByRole("button", { name: "Wiederherstellen" }));
    await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledWith("eintrag1"));
    await waitFor(() => expect(screen.getAllByTestId("papierkorb-eintrag")).toHaveLength(1));
    expect(await screen.findByText("„Alte Welt“ ist wieder da.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Endgültig löschen" }));
    expect(loescheEndgueltig).not.toHaveBeenCalled();
    vi.mocked(ladePapierkorb).mockResolvedValue([]);
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich endgültig löschen" }));
    await waitFor(() => expect(loescheEndgueltig).toHaveBeenCalledWith("eintrag2"));
    expect(await screen.findByTestId("papierkorb-leer")).toBeTruthy();
  });

  it("leert den Papierkorb nur nach Rückfrage", async () => {
    vi.mocked(ladePapierkorb).mockResolvedValue(korb);
    vi.mocked(leerePapierkorb).mockResolvedValue([]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Papierkorb" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Papierkorb leeren" }));
    expect(leerePapierkorb).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Papierkorb leeren" }));
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich alles endgültig löschen" }));
    await waitFor(() => expect(leerePapierkorb).toHaveBeenCalled());
  });
});

describe("Gesichertes und Sicherung", () => {
  const mitSicherungen: Sicherungsstand = {
    ...sicherungsstand,
    sicherungen: [
      { datei: "sicherung-20261214-150322-hand.zip", erstellt: "2026-12-14T14:03:22Z", anlass: "hand", groesse: 4096, texte: 12, medien: 3, problem: null },
      { datei: "sicherung-20261213-090000-start.zip", erstellt: null, anlass: null, groesse: 10, texte: 0, medien: 0, problem: "Das Archiv ist nicht lesbar." },
    ],
  };

  it("führt über die Schatztruhe im Hauptmenü zu Sicherungen und Speicherplätzen", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeSicherung).mockResolvedValue(mitSicherungen);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Gesichertes" }));
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Gesichertes");
    const sicherungen = await screen.findAllByTestId("sicherung");
    expect(sicherungen).toHaveLength(2);
    expect(sicherungen[0].textContent).toContain("von Hand");
    expect(sicherungen[0].textContent).toContain("12 Textdateien, 3 Bilder und Medien, 4 KB");
    expect(sicherungen[1].textContent).toContain("Das Archiv ist nicht lesbar.");
    expect(within(sicherungen[1]).queryByRole("button", { name: "Zurückspielen" }), "eine kaputte Sicherung lässt sich nicht zurückspielen").toBeNull();
    expect(screen.getByText("E:\\Kaiserreich-Sicherungen")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Speicherplätze für Einstellungen" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Speicherplätze von „World of Empire“" })).toBeTruthy();
  });

  it("sichert auf Knopfdruck und spielt nur nach Rückfrage zurück", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(sicherungsstand);
    vi.mocked(sichereJetzt).mockResolvedValue(mitSicherungen);
    vi.mocked(spieleSicherungZurueck).mockResolvedValue();
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    expect(await screen.findByTestId("keine-sicherungen")).toBeTruthy();
    await fireEvent.click(flaeche().getByRole("button", { name: "Jetzt sichern" }));
    await waitFor(() => expect(screen.getAllByTestId("sicherung")).toHaveLength(2));
    expect(screen.getByText("Die Sicherung ist angelegt und geprüft.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Zurückspielen" }));
    expect(spieleSicherungZurueck).not.toHaveBeenCalled();
    expect(screen.getByText(/Alle Texte und Einstellungen werden auf diesen Stand gebracht/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich zurückspielen" }));
    await waitFor(() => expect(spieleSicherungZurueck).toHaveBeenCalledWith("sicherung-20261214-150322-hand.zip"));
  });

  it("beginnt frisch im Hauptmenü, wenn eine Sicherung zurückgespielt wurde", async () => {
    await bereit();
    await druecke("t", { ctrlKey: true });
    expect(tabs()).toHaveLength(2);
    empfaenger<null>("datenwechsel")({ von: "app", inhalt: null });
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(tabs(), "die alten Tabs gehören zum alten Stand").toEqual(["Übersicht"]);
  });

  it("sichert über den Knopf in der Fensterleiste und meldet Fehlschläge", async () => {
    vi.mocked(sichereJetzt).mockResolvedValueOnce(mitSicherungen).mockRejectedValueOnce({ art: "datei", meldung: "Der Sicherungsordner ist nicht erreichbar." });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt sichern" }));
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Gesichert nach E:\\Kaiserreich-Sicherungen"));
    await druecke("B", { ctrlKey: true, shiftKey: true });
    expect((await screen.findByRole("alert")).textContent).toContain("nicht erreichbar");
  });

  it("meldet beim Start, wenn die letzte Sicherung nicht geklappt hat", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue({ ...sicherungsstand, problem: "Der Ordner fehlt." });
    render(App);
    expect((await screen.findByRole("alert")).textContent).toContain("Die letzte Sicherung hat nicht geklappt: Der Ordner fehlt.");
  });

  it("stellt ein, wann gesichert wird, wie viel bleibt und wohin", async () => {
    vi.mocked(stelleSicherungEin).mockImplementation(async (einstellung) => ({ ...sicherungsstand, einstellung }));
    vi.mocked(waehleSicherungsordner).mockResolvedValue({ ...sicherungsstand, ordner: "D:\\Sicher", standard: false });
    vi.mocked(nimmStandardSicherungsordner).mockResolvedValue(sicherungsstand);
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung");
    await fireEvent.click(await screen.findByRole("switch", { name: /Beim Schließen sichern/ }));
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenCalledWith({ beim_start: true, beim_schliessen: false, behalten: 30 }));
    await fireEvent.change(screen.getByLabelText("So viele Sicherungen bleiben"), { target: { value: "50" } });
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenLastCalledWith({ beim_start: true, beim_schliessen: false, behalten: 50 }));
    const videos = screen.getByRole("switch", { name: /Videos mitsichern/ }) as HTMLInputElement;
    expect(videos.checked, "ab Werk werden Videos gesichert").toBe(true);
    await fireEvent.click(videos);
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenLastCalledWith({ beim_start: true, beim_schliessen: false, behalten: 50, videos: false }));

    expect(screen.queryByRole("button", { name: "Zurück zum Standardordner" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Anderen Ordner wählen …" }));
    await waitFor(() => expect(screen.getByTestId("sicherungsordner").textContent).toBe("D:\\Sicher"));
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zum Standardordner" }));
    await waitFor(() => expect(screen.getByTestId("sicherungsordner").textContent).toBe("E:\\Kaiserreich-Sicherungen"));
  });

  it("legt den Stand eines Arbeitsbereichs auf einen Speicherplatz und lädt ihn", async () => {
    const belegt: Bereichsplaetze[] = [
      { ...bereichsplaetze[0], plaetze: plaetze.map((p) => (p.platz === 1 ? { ...p, name: "Vor dem Umbau", gespeichert: "2026-12-14T10:00:00Z" } : p)) },
    ];
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(speichereBereichAufPlatz).mockResolvedValue(belegt);
    vi.mocked(ladeBereichVonPlatz).mockResolvedValue();
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    const platz = within(await screen.findByTestId("bereichsplatz-abcdefgh12345-1"));
    await fireEvent.input(platz.getByLabelText("Name für Platz 1 von World of Empire"), { target: { value: "Vor dem Umbau" } });
    await fireEvent.click(platz.getByRole("button", { name: "Hier speichern" }));
    await waitFor(() => expect(speichereBereichAufPlatz).toHaveBeenCalledWith("abcdefgh12345", 1, "Vor dem Umbau"));
    expect(await screen.findByText("Der jetzige Stand von „World of Empire“ liegt auf Speicherplatz 1.")).toBeTruthy();
    await fireEvent.click(await platz.findByRole("button", { name: "Laden" }));
    expect(ladeBereichVonPlatz).not.toHaveBeenCalled();
    expect(platz.getByText(/Der jetzige Stand dieses Arbeitsbereichs wird ersetzt/)).toBeTruthy();
    await fireEvent.click(platz.getByRole("button", { name: "Wirklich laden" }));
    await waitFor(() => expect(ladeBereichVonPlatz).toHaveBeenCalledWith("abcdefgh12345", 1));
    expect(speichereAufPlatz, "die Speicherplätze der Einstellungen bleiben unberührt").not.toHaveBeenCalled();
  });
});

describe("Bildschirmschoner", () => {
  const uhren = () => vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "Date"] });

  it("erscheint nach der eingestellten Zeit ohne Regung und endet mit der ersten Taste", async () => {
    const mitBildern = {
      ...menue,
      hintergruende: [
        { bereich: "Welt", pfad: "E:\\a.png", art: "bild" as const },
        { bereich: "Welt", pfad: "E:\\b.png", art: "bild" as const },
      ],
    };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitBildern);
    await bereit();
    uhren();
    try {
      // Eine Regung stellt die Uhr neu.
      await fireEvent.pointerMove(window);
      await vi.advanceTimersByTimeAsync(14 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner")).toBeNull();
      await fireEvent.pointerMove(window);
      await vi.advanceTimersByTimeAsync(14 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner"), "die Bewegung hat die Uhr neu gestellt").toBeNull();
      await vi.advanceTimersByTimeAsync(61_000);
      const schirm = screen.getByTestId("bildschirmschoner");
      expect(schirm.querySelector("img")?.getAttribute("src")).toBe("asset://E:\\a.png");
      expect(schirm.querySelector("audio"), "ohne Ton").toBeNull();

      // Die Bilder wechseln im Takt des Hauptmenüs.
      await vi.advanceTimersByTimeAsync(10_500);
      expect([...screen.getByTestId("bildschirmschoner").querySelectorAll("img")].some((b) => b.getAttribute("src") === "asset://E:\\b.png")).toBe(true);

      // Die erste Taste beendet ihn nur und löst keinen Befehl aus.
      await druecke("t", { ctrlKey: true });
      await vi.advanceTimersByTimeAsync(2000);
      expect(screen.queryByTestId("bildschirmschoner")).toBeNull();
      expect(tabs()).toEqual(["Übersicht"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("bleibt aus, wenn er abgeschaltet ist", async () => {
    vi.mocked(ladeSchoner).mockResolvedValue({ ...schoner, einstellung: { ...schoner.einstellung, an: false } });
    await bereit();
    uhren();
    try {
      await vi.advanceTimersByTimeAsync(60 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner")).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it("lässt Dauer und Quelle einstellen, eigene Bilder verwalten und ansehen", async () => {
    const mitEigenen: SchonerAntwort = { ...schoner, eigene: [{ bereich: "", pfad: "E:\\D\\bildschirmschoner\\Nacht.jpg", art: "bild" }] };
    vi.mocked(fuegeSchonerBilderHinzu).mockResolvedValue(mitEigenen);
    vi.mocked(loescheSchonerBild).mockResolvedValue("eintrag3");
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Bildschirmschoner");
    expect((screen.getByLabelText("Erscheint nach") as HTMLSelectElement).value).toBe("15");
    await fireEvent.change(screen.getByLabelText("Erscheint nach"), { target: { value: "5" } });
    await waitFor(() => expect(speichereSchoner).toHaveBeenCalledWith({ an: true, minuten: 5, quelle: "hauptmenue" }));
    await fireEvent.change(screen.getByLabelText("Zeigt"), { target: { value: "eigene" } });
    await waitFor(() => expect(speichereSchoner).toHaveBeenLastCalledWith({ an: true, minuten: 5, quelle: "eigene" }));
    expect(await screen.findByText(/Solange du keine eigenen Bilder hinterlegt hast/)).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Bilder oder Videos hinzufügen …" }));
    expect(await screen.findByText("Ein Bild ist dazugekommen.")).toBeTruthy();
    vi.mocked(ladeSchoner).mockResolvedValue(schoner);
    await fireEvent.click(screen.getByRole("button", { name: "Nacht.jpg entfernen" }));
    await waitFor(() => expect(loescheSchonerBild).toHaveBeenCalledWith("E:\\D\\bildschirmschoner\\Nacht.jpg"));
    expect(await screen.findByText("„Nacht.jpg“ liegt jetzt im Papierkorb.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Jetzt ansehen" }));
    expect(await screen.findByTestId("bildschirmschoner")).toBeTruthy();
  });

  it("hält im Hauptmenü die Musik an, solange er läuft", async () => {
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, musik: ["E:\\musik\\a.mp3"] });
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    uhren();
    try {
      // Eine Regung stellt die Uhr, ab jetzt läuft die Probezeit.
      await fireEvent.pointerMove(window);
      vi.mocked(HTMLMediaElement.prototype.pause).mockClear();
      await vi.advanceTimersByTimeAsync(15 * 60_000 + 500);
      expect(screen.getByTestId("bildschirmschoner")).toBeTruthy();
      expect(HTMLMediaElement.prototype.pause).toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("Admin-Schutz", () => {
  const gesperrt: Schutz = { ...mitSchutz, gesperrt: true };
  const feld = (name: string | RegExp) => screen.getByLabelText(name) as HTMLInputElement;
  async function sicherheit() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherheit");
  }
  /** Gibt in der offenen Rückfrage das Passwort ein und bestätigt. */
  async function bestaetige(knopf: string) {
    await fireEvent.input(feld("Zur Bestätigung dein Admin-Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: knopf }));
  }

  it("zeigt gesperrt nur die Anmeldung und holt nichts aus den Welten", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    render(App);
    expect(await screen.findByRole("heading", { name: "Kaiserreich ist gesperrt" })).toBeTruthy();
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Anmeldung");
    expect(ladeArbeitsbereiche, "gesperrt fragt das Fenster nicht nach Arbeitsbereichen").not.toHaveBeenCalled();
    expect(ladeHauptmenue).not.toHaveBeenCalled();
    expect(ladeSicherung).not.toHaveBeenCalled();
    expect(screen.queryByRole("navigation", { name: "Hauptmenü" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Jetzt sichern" }), "die Leiste zeigt nur die Fensterknöpfe").toBeNull();
    expect(screen.getByRole("button", { name: "Schließen" })).toBeTruthy();
    expect(screen.queryByLabelText(/Code aus der Authenticator-App/), "ohne zweiten Faktor kein Feld für den Code").toBeNull();

    // Tastenkürzel ruhen, solange gesperrt ist.
    await druecke(",", { ctrlKey: true });
    expect(screen.queryByRole("navigation", { name: "Kategorien der Einstellungen" })).toBeNull();

    const anmelden = screen.getByRole("button", { name: "Anmelden" }) as HTMLButtonElement;
    expect(anmelden.disabled).toBe(true);
    vi.mocked(meldeAn).mockRejectedValue({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." });
    await fireEvent.input(feld("Admin-Passwort"), { target: { value: "falsch" } });
    await fireEvent.click(anmelden);
    expect((await screen.findByRole("alert")).textContent).toContain("Das Passwort stimmt nicht.");
    expect(feld("Admin-Passwort").value, "das falsche Passwort bleibt nicht stehen").toBe("");

    vi.mocked(meldeAn).mockResolvedValue({ schutz: mitSchutz, notfallcode_benutzt: false });
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    await fireEvent.input(feld("Admin-Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(meldeAn).toHaveBeenLastCalledWith("ein langes Passwort", null);
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
    expect(ladeArbeitsbereiche).toHaveBeenCalled();
    expect(screen.queryByRole("heading", { name: "Kaiserreich ist gesperrt" })).toBeNull();
  });

  it("nennt die Wartezeit nach zu vielen Fehlversuchen", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    vi.mocked(meldeAn).mockRejectedValue({ art: "zu_viele_versuche", meldung: "Zu viele Fehlversuche. Bitte warte 30 Sekunden." });
    render(App);
    await fireEvent.input(await screen.findByLabelText("Admin-Passwort"), { target: { value: "geraten" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect((await screen.findByRole("alert")).textContent).toContain("warte 30 Sekunden");
  });

  it("verlangt mit zweitem Faktor einen Code und meldet einen verbrauchten Notfall-Code", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...gesperrt, zweifaktor: true });
    vi.mocked(meldeAn).mockRejectedValueOnce({ art: "code_noetig", meldung: "Es fehlt der Code." });
    render(App);
    await fireEvent.input(await screen.findByLabelText("Admin-Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect((await screen.findByRole("alert")).textContent).toContain("Code aus deiner Authenticator-App");

    vi.mocked(meldeAn).mockResolvedValue({ schutz: { ...mitSchutz, zweifaktor: true, notfallcodes: 9 }, notfallcode_benutzt: true });
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, zweifaktor: true, notfallcodes: 9 });
    await fireEvent.input(feld("Admin-Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld("Code aus der Authenticator-App"), { target: { value: " AAAA-BBBB-CCCC-0001 " } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(meldeAn).toHaveBeenLastCalledWith("ein langes Passwort", "AAAA-BBBB-CCCC-0001");
    expect(await screen.findByText(/Ein Notfall-Code wurde verbraucht. Es sind noch 9 übrig./)).toBeTruthy();
  });

  it("setzt mit einem Notfall-Code ein neues Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Passwort vergessen" }));
    expect(screen.getByRole("heading", { name: "Passwort vergessen" })).toBeTruthy();
    const setzen = screen.getByRole("button", { name: "Neues Passwort setzen" }) as HTMLButtonElement;
    await fireEvent.input(feld("Notfall-Code"), { target: { value: "AAAA-BBBB-CCCC-0002" } });
    await fireEvent.input(feld(/^Neues Passwort \(/), { target: { value: "ganz neues Passwort" } });
    expect(setzen.disabled, "erst mit der Wiederholung geht es weiter").toBe(true);
    await fireEvent.input(feld("Neues Passwort wiederholen"), { target: { value: "ganz neues Passwort" } });

    vi.mocked(setzePasswortZurueck).mockResolvedValue({ schutz: { ...mitSchutz, notfallcodes: 9 }, notfallcode_benutzt: true });
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, notfallcodes: 9 });
    await fireEvent.click(setzen);
    expect(setzePasswortZurueck).toHaveBeenCalledWith("AAAA-BBBB-CCCC-0002", null, "ganz neues Passwort");
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();

    // Der Weg zurück zur Anmeldung.
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    empfaenger<null>("datenwechsel")({ von: "app", inhalt: null });
    await fireEvent.click(await screen.findByRole("button", { name: "Passwort vergessen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zur Anmeldung" }));
    expect(screen.getByRole("heading", { name: "Kaiserreich ist gesperrt" })).toBeTruthy();
  });

  it("sperrt über das Schloss und mit Strg+L, ohne Schutz gibt es nichts zu sperren", async () => {
    await bereit();
    expect(screen.queryByRole("button", { name: "App sperren" }), "ohne Admin-Passwort kein Schloss").toBeNull();
    await druecke("l", { ctrlKey: true });
    expect(await screen.findByText(/richte zuerst unter Einstellungen › Sicherheit ein Admin-Passwort ein/)).toBeTruthy();
    expect(sperreApp).not.toHaveBeenCalled();
  });

  it("zeigt nach dem Sperren die Anmeldung", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(sperreApp).mockImplementation(async () => {
      vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
      return gesperrt;
    });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "App sperren" }));
    expect(await screen.findByRole("heading", { name: "Kaiserreich ist gesperrt" })).toBeTruthy();
    expect(sperreApp).toHaveBeenCalledTimes(1);
    expect(speichereSitzung, "vor dem Sperren merkt sich die App die offenen Tabs").toHaveBeenCalled();
    expect(screen.queryByRole("main")?.textContent ?? "").not.toContain("Arbeitsbereiche");

    vi.mocked(meldeAn).mockResolvedValue({ schutz: mitSchutz, notfallcode_benutzt: false });
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    await fireEvent.input(feld("Admin-Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await fireEvent.click(await screen.findByRole("button", { name: /^Weiter/ }));
    vi.mocked(sperreApp).mockClear();
    await druecke("l", { ctrlKey: true });
    await waitFor(() => expect(sperreApp).toHaveBeenCalledTimes(1));
  });

  it("richtet in den Einstellungen das Passwort ein und zeigt die Notfall-Codes genau einmal", async () => {
    vi.mocked(richteSchutzEin).mockResolvedValue({ schutz: mitSchutz, codes: zehnCodes });
    const schreibe = vi.fn(async () => {});
    Object.defineProperty(navigator, "clipboard", { value: { writeText: schreibe }, configurable: true });
    await sicherheit();
    await fireEvent.input(feld(/^Admin-Passwort \(/), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld("Passwort wiederholen"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Admin-Passwort einrichten" }));
    const codes = within(await screen.findByTestId("notfallcodes"));
    expect(codes.getAllByRole("listitem")).toHaveLength(10);
    await fireEvent.click(codes.getByRole("button", { name: "In die Zwischenablage kopieren" }));
    expect(schreibe).toHaveBeenCalledWith(zehnCodes.join("\n"));
    expect(await codes.findByRole("button", { name: "Kopiert" })).toBeTruthy();
    await fireEvent.click(codes.getByRole("button", { name: "Ich habe sie notiert" }));
    expect(screen.queryByTestId("notfallcodes")).toBeNull();

    expect(screen.getByTestId("schutz-stand").textContent).toContain("mit dem Passwort");
    expect(screen.getByTestId("notfallcodes-stand").textContent).toBe("Noch 10 Notfall-Codes sind gültig.");
    expect(screen.getByTestId("verschluesselung-stand").textContent).toContain("Die Verschlüsselung ist aus.");
    expect(screen.getByRole("button", { name: "App sperren" }), "jetzt gibt es das Schloss in der Leiste").toBeTruthy();
  });

  it("meldet, wenn das Einrichten scheitert", async () => {
    vi.mocked(richteSchutzEin).mockRejectedValue({ art: "schutz_vorhanden", meldung: "Es gibt schon einen Admin-Schutz." });
    await sicherheit();
    await fireEvent.input(feld(/^Admin-Passwort \(/), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld("Passwort wiederholen"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Admin-Passwort einrichten" }));
    expect(await screen.findByText(/Es gibt schon einen Admin-Schutz/)).toBeTruthy();
  });

  it("ändert das Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(aenderePasswort).mockResolvedValue();
    await sicherheit();
    const aendern = screen.getByRole("button", { name: "Passwort ändern" }) as HTMLButtonElement;
    await fireEvent.input(feld("Jetziges Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld(/^Neues Passwort \(/), { target: { value: "noch ein Passwort" } });
    expect(aendern.disabled).toBe(true);
    await fireEvent.input(feld("Neues Passwort wiederholen"), { target: { value: "noch ein Passwort" } });
    await fireEvent.click(aendern);
    expect(aenderePasswort).toHaveBeenCalledWith("ein langes Passwort", "noch ein Passwort");
    expect(await screen.findByText("Das Passwort ist geändert.")).toBeTruthy();
    expect(feld("Jetziges Passwort").value).toBe("");
  });

  it("richtet die Authenticator-App mit QR-Code ein und entfernt sie wieder", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(beginneZweifaktor).mockResolvedValue({
      geheimnis: "ABCD EFGH IJKL MNOP",
      adresse: "otpauth://totp/Kaiserreich:Admin?secret=ABCDEFGHIJKLMNOP",
      qr_breite: 3,
      qr: [true, false, true, false, true, false, true, false, true],
    });
    vi.mocked(bestaetigeZweifaktor).mockResolvedValue({ ...mitSchutz, zweifaktor: true });
    await sicherheit();
    await fireEvent.click(screen.getByRole("button", { name: "Authenticator-App einrichten" }));
    const qr = await screen.findByRole("img", { name: "QR-Code für die Authenticator-App" });
    expect(qr.getAttribute("viewBox"), "ringsum bleibt ein heller Rand von vier Feldern").toBe("0 0 11 11");
    expect(qr.querySelector("path")?.getAttribute("d")).toBe("M4 4h1v1h-1zM6 4h1v1h-1zM5 5h1v1h-1zM4 6h1v1h-1zM6 6h1v1h-1z");
    expect(screen.getByTestId("geheimnis").textContent).toBe("ABCD EFGH IJKL MNOP");

    const bestaetigen = screen.getByRole("button", { name: "Bestätigen" }) as HTMLButtonElement;
    expect(bestaetigen.disabled).toBe(true);
    await fireEvent.input(feld("Code aus der App"), { target: { value: "123456" } });
    await fireEvent.click(bestaetigen);
    expect(bestaetigeZweifaktor).toHaveBeenCalledWith("123456");
    expect(await screen.findByText(/Die Anmeldung verlangt zusätzlich einen Code/)).toBeTruthy();
    expect(screen.getByTestId("schutz-stand").textContent).toContain("mit Passwort und Code aus der Authenticator-App");

    vi.mocked(entferneZweifaktor).mockResolvedValue(mitSchutz);
    await fireEvent.click(screen.getByRole("button", { name: "Authenticator-App entfernen" }));
    expect(entferneZweifaktor, "erst nach dem Passwort").not.toHaveBeenCalled();
    await bestaetige("Entfernen");
    expect(entferneZweifaktor).toHaveBeenCalledWith("ein langes Passwort");
    expect(await screen.findByRole("button", { name: "Authenticator-App einrichten" })).toBeTruthy();
  });

  it("erzeugt neue Notfall-Codes nur mit Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, notfallcodes: 1 });
    vi.mocked(erneuereNotfallcodes).mockRejectedValueOnce({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." });
    await sicherheit();
    expect(screen.getByTestId("notfallcodes-stand").textContent).toBe("Noch 1 Notfall-Code ist gültig.");
    await fireEvent.click(screen.getByRole("button", { name: "Neue Notfall-Codes erzeugen" }));
    await bestaetige("Neue erzeugen");
    expect(await screen.findByText(/Das Passwort stimmt nicht/)).toBeTruthy();
    expect(screen.queryByTestId("notfallcodes")).toBeNull();

    vi.mocked(erneuereNotfallcodes).mockResolvedValue(zehnCodes);
    await bestaetige("Neue erzeugen");
    expect(within(await screen.findByTestId("notfallcodes")).getAllByRole("listitem")).toHaveLength(10);
    expect(screen.getByTestId("notfallcodes-stand").textContent).toBe("Noch 10 Notfall-Codes sind gültig.");
  });

  it("schaltet die Verschlüsselung mit Passwort ein und zeigt den Fortschritt", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    let fertig: (s: Schutz) => void = () => {};
    vi.mocked(setzeVerschluesselung).mockImplementation(() => new Promise((r) => (fertig = r)));
    await sicherheit();
    await fireEvent.click(screen.getByRole("button", { name: "Verschlüsselung einschalten" }));
    await bestaetige("Einschalten");
    expect(setzeVerschluesselung).toHaveBeenCalledWith(true, "ein langes Passwort");
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === "verschluesselung").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt: { fertig: 40, gesamt: 100 } }));
    const balken = (await screen.findByRole("progressbar", { name: "Fortschritt der Umstellung" })) as HTMLProgressElement;
    await waitFor(() => expect(balken.value).toBe(40));

    fertig({ ...mitSchutz, verschluesselung: true });
    expect(await screen.findByText("Deine Daten sind jetzt verschlüsselt.")).toBeTruthy();
    expect(screen.getByTestId("verschluesselung-stand").textContent).toContain("Die Verschlüsselung ist an.");
    expect((screen.getByRole("button", { name: "Admin-Schutz entfernen" }) as HTMLButtonElement).disabled, "verschlüsselt lässt sich der Schutz nicht entfernen").toBe(true);
    expect(screen.getByRole("button", { name: "Verschlüsselung ausschalten" })).toBeTruthy();
  });

  it("entfernt den Schutz nur mit Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(entferneSchutz).mockResolvedValue(ohneSchutz);
    await sicherheit();
    await fireEvent.click(screen.getByRole("button", { name: "Admin-Schutz entfernen" }));
    expect(entferneSchutz).not.toHaveBeenCalled();
    await bestaetige("Wirklich entfernen");
    expect(entferneSchutz).toHaveBeenCalledWith("ein langes Passwort");
    expect(await screen.findByRole("button", { name: "Admin-Passwort einrichten" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "App sperren" })).toBeNull();
  });

  it("lässt den Schutz in gelösten Fenstern nur ansehen", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    render(App);
    await kategorieSpaeter("Sicherheit");
    expect(await screen.findByText("Den Admin-Schutz stellst du im Hauptfenster ein.")).toBeTruthy();
  });
});

describe("Komplett-Export", () => {
  const mitOrdner: Exportstand = { ...exportstand, einstellung: { ordner: "F:\\Export" } };
  const melde = (inhalt: unknown) =>
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === "export").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt }));
  async function oeffne() {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    await screen.findByTestId("export-umfang");
  }

  it("verlangt zuerst einen Zielordner und nennt Umfang und geschätzte Dauer", async () => {
    vi.mocked(waehleExportordner).mockResolvedValueOnce(null).mockResolvedValue(mitOrdner);
    await oeffne();
    expect(screen.getByTestId("export-zuletzt").textContent).toBe("Bisher wurde noch nicht exportiert.");
    expect(screen.getByTestId("export-umfang").textContent).toContain("12 Dateien, 5,0 MB");
    expect(screen.getByTestId("export-umfang").textContent).toContain("Geschätzte Dauer: wenige Sekunden.");
    const start = screen.getByRole("button", { name: "Jetzt exportieren" }) as HTMLButtonElement;
    expect(start.disabled).toBe(true);

    await fireEvent.click(screen.getByRole("button", { name: "Zielordner wählen …" }));
    await waitFor(() => expect(waehleExportordner).toHaveBeenCalledTimes(1));
    expect(screen.queryByTestId("export-ordner"), "abgebrochene Auswahl ändert nichts").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Zielordner wählen …" }));
    expect((await screen.findByTestId("export-ordner")).textContent).toBe("F:\\Export");
    expect((screen.getByRole("button", { name: "Jetzt exportieren" }) as HTMLButtonElement).disabled).toBe(false);
  });

  it("zeigt Fortschritt und Restzeit, danach Datei und Datum", async () => {
    vi.mocked(ladeExport).mockResolvedValue(mitOrdner);
    vi.mocked(starteExport).mockResolvedValue();
    await oeffne();
    vi.useFakeTimers({ toFake: ["Date"] });
    try {
      vi.setSystemTime(new Date("2026-12-14T12:00:00Z"));
      await fireEvent.click(screen.getByRole("button", { name: "Jetzt exportieren" }));
      expect(starteExport).toHaveBeenCalledTimes(1);
      const balken = (await screen.findByRole("progressbar", { name: "Fortschritt des Exports" })) as HTMLProgressElement;
      expect(screen.queryByRole("button", { name: "Jetzt exportieren" }), "während des Exports gibt es nur Abbrechen").toBeNull();

      vi.setSystemTime(new Date("2026-12-14T12:00:10Z"));
      melde({ fertig: 1024 * 1024, gesamt: 5 * 1024 * 1024, laeuft: true, datei: null, fehler: null, abgebrochen: false });
      await waitFor(() => expect(balken.value).toBe(20));
      expect(screen.getByTestId("export-lauf").textContent).toContain("20 %, 1,0 MB von 5,0 MB.");
      expect(screen.getByTestId("export-lauf").textContent, "10 Sekunden für ein Fünftel, also noch 40").toContain("Noch etwa 40 Sekunden.");
    } finally {
      vi.useRealTimers();
    }

    vi.mocked(ladeExport).mockResolvedValue({
      ...mitOrdner,
      einstellung: { ordner: "F:\\Export", zuletzt: "2026-12-14T12:00:50Z", dauer_sekunden: 50, umfang: 5 * 1024 * 1024 },
      umfang: { dateien: 24, bytes: 10 * 1024 * 1024 },
    });
    melde({ fertig: 5, gesamt: 5, laeuft: false, datei: "F:\\Export\\Kaiserreich-Export-2026-12-14.zip", fehler: null, abgebrochen: false });
    expect(await screen.findByText(/Der Export ist fertig: F:\\Export\\Kaiserreich-Export-2026-12-14.zip/)).toBeTruthy();
    await waitFor(() => expect(screen.getByTestId("export-zuletzt").textContent).toMatch(/^Letzter Export: 14\.12\.2026/));
    expect(screen.getByTestId("export-umfang").textContent, "doppelter Umfang, doppelte Dauer").toContain("Geschätzte Dauer: etwa 2 Minuten.");
    expect(screen.queryByRole("progressbar", { name: "Fortschritt des Exports" })).toBeNull();
  });

  it("bricht ab und meldet Fehler", async () => {
    vi.mocked(ladeExport).mockResolvedValue({ ...mitOrdner, laeuft: true });
    vi.mocked(brecheExportAb).mockResolvedValue();
    await oeffne();
    expect(screen.getByRole("progressbar", { name: "Fortschritt des Exports" }), "ein laufender Export ist auch nach dem Öffnen der Seite zu sehen").toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Export abbrechen" }));
    expect(brecheExportAb).toHaveBeenCalledTimes(1);
    vi.mocked(ladeExport).mockResolvedValue(mitOrdner);
    melde({ fertig: 0, gesamt: 0, laeuft: false, datei: null, fehler: null, abgebrochen: true });
    expect(await screen.findByText(/Der Export wurde abgebrochen/)).toBeTruthy();

    vi.mocked(starteExport).mockRejectedValue({ art: "ein_ausgabe", meldung: "Der Ordner F:\\Export ist nicht erreichbar." });
    await fireEvent.click(await screen.findByRole("button", { name: "Jetzt exportieren" }));
    expect(await screen.findByText(/ist nicht erreichbar/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Jetzt exportieren" })).toBeTruthy();

    melde({ fertig: 0, gesamt: 0, laeuft: false, datei: null, fehler: "Der Datenträger ist voll.", abgebrochen: false });
    expect(await screen.findByText(/Der Datenträger ist voll/)).toBeTruthy();
  });

  it("sagt bei eingeschalteter Verschlüsselung, dass der Export verschlüsselt bleibt", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, verschluesselung: true });
    await oeffne();
    expect(screen.getByText(/Der Export enthält die Daten so, wie sie auf der Platte liegen, also verschlüsselt/)).toBeTruthy();
  });
});
