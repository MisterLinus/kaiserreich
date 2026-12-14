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
  ladeHauptmenue: vi.fn(),
  speichereHauptmenue: vi.fn(),
  fuegeMenueHintergruendeHinzu: vi.fn(),
  ladeSitzung: vi.fn(),
  speichereSitzung: vi.fn(),
  dateiUrl: vi.fn((pfad: string) => `asset://${pfad}`),
}));

import App from "./App.svelte";
import {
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

const welt: Arbeitsbereich = { id: "abcdefgh12345", name: "World of Empire", art: "welt", ordner: "World of Empire", problem: null };
const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false };
const bedienung: Bedienung = {
  fenstername: "main",
  hauptfenster: true,
  seite: null,
  fenster: { modus: "fenster", breite: 1280, hoehe: 800, maximiert: false, seitenleiste: true },
  tastenkuerzel: {},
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
  vi.mocked(loeseFenster).mockResolvedValue();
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
      { id: null, name: "Kaputt", art: null, ordner: "Kaputt", problem: "Die Einstellungsdatei ist nicht lesbar." },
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
    expect(flaeche().getByRole("heading", { name: "Aussehen" })).toBeTruthy();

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

describe("Seitenleiste und Tabs", () => {
  it("führt über die Seitenleiste zu den Einstellungen und zurück", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    expect(screen.getByTestId("datenort").textContent).toBe("E:\\Kaiserreich-Daten");
    expect(screen.getByText(/Stick-Modus/)).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Aussehen" })).toBeTruthy();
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
    expect(screen.queryByRole("heading", { name: "Aussehen" }), "verdeckte Tabs sind nicht zu sehen").toBeNull();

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
    expect(within(screen.getByTestId("bereich-1")).getByRole("heading", { name: "Aussehen" })).toBeTruthy();

    await druecke("F6");
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    expect(within(screen.getByTestId("bereich-0")).getByRole("heading", { name: "Aussehen" }), "F6 wechselt die Hälfte").toBeTruthy();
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
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenstername: "fenster-1", hauptfenster: false, seite: "einstellungen" });
    render(App);
    expect(await screen.findByRole("heading", { name: "Aussehen" })).toBeTruthy();
    expect(tabs()).toEqual(["Einstellungen"]);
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
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenstername: "fenster-1", hauptfenster: false, seite: "einstellungen" });
    render(App);
    await screen.findByRole("heading", { name: "Aussehen" });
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
    expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("randlos");
    empfaenger<string>("fenstermodus")({ von: "app", inhalt: "fenster" });
    await waitFor(() => expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("fenster"));
  });

  it("stellt den Fenstermodus in den Einstellungen um", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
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
    expect(screen.getByRole("heading", { name: "Aussehen" })).toBeTruthy();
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
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Vollbild ein oder aus“ ändern" }));
    await druecke("Escape");
    expect(screen.queryByRole("status")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Vollbild ein oder aus“ entfernen" }));
    expect(speichereTastenkuerzel).toHaveBeenCalledWith({ "ansicht.vollbild": "" });
    await waitFor(() => expect(within(screen.getByTestId("kuerzel-ansicht.vollbild")).getByText("keine Taste")).toBeTruthy());
  });
});
