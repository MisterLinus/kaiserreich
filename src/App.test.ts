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
  ladeHauptmenue: vi.fn(),
  speichereHauptmenue: vi.fn(),
  fuegeMenueHintergruendeHinzu: vi.fn(),
  ladeSitzung: vi.fn(),
  speichereSitzung: vi.fn(),
  dateiUrl: vi.fn((pfad: string) => `asset://${pfad}`),
}));

import App from "./App.svelte";
import {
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
  allgemein: { eingerichtet: true, sprache: "de" },
  fenster: { modus: "fenster", breite: 1280, hoehe: 800, maximiert: false, seitenleiste: true, geloeste_merken: true },
  tastenkuerzel: {},
};

const plaetze: Speicherplatz[] = [1, 2, 3, 4, 5].map((platz) => ({ platz, name: null, gespeichert: null, problem: null }));

/** Wechselt in den Einstellungen die Kategorie. */
async function kategorie(name: string) {
  await fireEvent.click(within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" })).getByRole("button", { name }));
}

const geloestesFenster: Bedienung = {
  ...bedienung,
  fenstername: "fenster-1",
  hauptfenster: false,
  tabs: { formatversion: 1, bereiche: [{ tabs: ["einstellungen"], aktiv: 0 }], fokus: 0, anteil: 50 },
};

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
  vi.mocked(schliesseEinrichtungAb).mockResolvedValue({ eingerichtet: true, sprache: "de" });
  vi.mocked(ladeSpeicherplaetze).mockResolvedValue(plaetze);
  vi.mocked(dockeFensterAn).mockResolvedValue();
  vi.mocked(merkeSeitenleiste).mockResolvedValue();
  vi.mocked(speichereTastenkuerzel).mockImplementation(async (k) => k);
});

const seitenleiste = () => within(screen.getByRole("navigation", { name: "Seitenleiste" }));
const flaeche = () => within(screen.getByRole("main"));
const tabs = () => screen.getAllByRole("tab").map((t) => t.textContent?.trim());
/** Liefert, was das Hauptfenster auf eine Nachricht hin tut. */
const empfaenger = <T>(ereignis: string) => vi.mocked(hoere).mock.calls.find((c) => c[0] === ereignis)![1] as (n: Nachricht<T>) => void;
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
      "Fenster",
      "Hotkeys",
      "Daten",
      "Speicherplätze",
      "Sonstiges",
    ]);
    expect(nav.getByRole("button", { name: "Allgemeines" }).getAttribute("aria-current")).toBe("page");
    expect(inhalt()).toEqual(["Einstellungen", "Allgemeines", "Einstellungen je Arbeitsbereich"]);

    const erwartet: [string, string[]][] = [
      ["Darstellung", ["Aussehen"]],
      ["Performance", ["Leistung"]],
      ["Hauptmenü", ["Hauptmenü"]],
      ["Fenster", ["Fenster"]],
      ["Hotkeys", ["Tastenkürzel"]],
      ["Daten", ["Datenordner"]],
      ["Speicherplätze", ["Speicherplätze für Einstellungen"]],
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
    expect(ladeVonPlatz).toHaveBeenCalledWith(2);
    expect(await screen.findByText("„Spielabend“ ist geladen.")).toBeTruthy();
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
  const neu = { ...bedienung, allgemein: { eingerichtet: false, sprache: "de" } };
  const schritt = () => screen.getByTestId("einrichtung-schritt").textContent;
  const assistent = () => within(screen.getByRole("dialog", { name: "Kaiserreich einrichten" }));

  it("erscheint beim ersten Start und führt durch alle Schritte", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    vi.mocked(legeArbeitsbereichAn).mockResolvedValue(welt);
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
    expect(schritt()).toBe("Schritt 4 von 5: Erster Arbeitsbereich");
    await fireEvent.input(assistent().getByLabelText("Name"), { target: { value: "World of Empire" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await fireEvent.click(assistent().getByRole("button", { name: "Anlegen" }));
    expect(legeArbeitsbereichAn).toHaveBeenCalledWith("World of Empire", "welt");
    expect(await assistent().findByText("„World of Empire“ ist angelegt.")).toBeTruthy();
    expect(assistent().getByTestId("einrichtung-bereiche").textContent).toContain("World of Empire");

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
