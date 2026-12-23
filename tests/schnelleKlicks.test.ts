// Schnelle oder überholte Eingaben: Bildausschnitte, „Weitere anzeigen“ in
// der Suche, Wechsel zwischen Listen und der Schalter für das Pflicht-Update.
// Alle Namen sind erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  dateiUrl: (pfad: string) => `medien://${pfad}`,
  ladeWikiuebersicht: vi.fn(async () => ({ kategorien: [], ohne_kategorie: 0, gesamt: 0, staende: [], unlesbar: 0, kalender: [], standardkalender: null })),
  ladeBilderliste: vi.fn(),
  setzeBildmitte: vi.fn(),
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: vi.fn(),
  ladeListen: vi.fn(),
  ladeLebendeListe: vi.fn(),
  ladeMailstand: vi.fn(async () => ({ eingerichtet: false, host: "", port: 0, benutzer: "", absender: "" })),
  setzePflichtUpdate: vi.fn(),
}));

import { ladeBilderliste, ladeLebendeListe, ladeListen, setzeBildmitte, setzePflichtUpdate, sucheImWiki, type Kurz, type Listenergebnis, type Suchtreffer } from "../src/lib/kern";
import ServerMailKarte from "../src/ansichten/ServerMailKarte.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const kurz = (kennung: string, titel: string): Kurz => ({
  kennung,
  titel,
  typ: "welt",
  unter: null,
  bild: null,
  bildmitte: null,
  stand: null,
  nur_spielleitung: false,
  teils_geheim: false,
  geaendert: "2026-01-01T00:00:00Z",
  beginn: null,
  ende: null,
  untereintraege: 0,
});

/** Eine Antwort, die erst auf Zuruf kommt. */
function spaeter<T>() {
  let loese!: (wert: T) => void;
  const antwort = new Promise<T>((r) => (loese = r));
  return { antwort, loese };
}

function zustand(seite: string) {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.flaeche.zeige(seite);
  return z;
}

beforeEach(() => vi.clearAllMocks());

describe("Bildausschnitte", () => {
  it("speichern bei schnellem Enter jedes Bild einmal und überspringen keines", async () => {
    vi.mocked(ladeBilderliste).mockResolvedValue(["a", "b", "c"].map((k) => ({ ...kurz(k, `Bild ${k}`), bild: `${k}.png` })));
    const erstes = spaeter<void>();
    vi.mocked(setzeBildmitte).mockImplementationOnce(() => erstes.antwort as never).mockResolvedValue(undefined as never);
    render(MitSeite, { zustand: zustand("bildausschnitt:w"), seite: "bildausschnitt:w" });
    await screen.findByText(/Bild 1 von 3/);
    await fireEvent.keyDown(window, { key: "Enter" });
    await fireEvent.keyDown(window, { key: "Enter" });
    await fireEvent.keyDown(window, { key: "s" });
    erstes.loese();
    await screen.findByText(/Bild 2 von 3/);
    expect(vi.mocked(setzeBildmitte).mock.calls.map((c) => c[1])).toEqual(["a"]);
    expect(document.querySelector(".stand")!.textContent).toMatch(/1\s+von 3/);
    await fireEvent.keyDown(window, { key: "Enter" });
    await screen.findByText(/Bild 3 von 3/);
    expect(vi.mocked(setzeBildmitte).mock.calls.map((c) => c[1])).toEqual(["a", "b"]);
  });
});

describe("Suche: „Weitere anzeigen“", () => {
  const treffer = (ab: number, text: string): Suchtreffer[] =>
    Array.from({ length: 25 }, (_, i) => ({ bereich: "w", bereichsname: "W", artikel: kurz(`k${ab + i}`, `${text} ${ab + i}`), kategorie: null, im_titel: true, ausschnitt: null, ausschnitt_geheim: false }));
  const eintraege = () => document.querySelectorAll("ol.liste > li").length;

  it("fragt beim Doppelklick nur einmal", async () => {
    vi.mocked(sucheImWiki).mockImplementation(async (_b, a) => ({ treffer: treffer(a.ab ?? 0, "Turm"), gesamt: 80 }) as never);
    render(MitSeite, { zustand: zustand("suche:w:Turm"), seite: "suche:w:Turm" });
    const knopf = await screen.findByRole("button", { name: "Weitere anzeigen" });
    const vorher = vi.mocked(sucheImWiki).mock.calls.length;
    knopf.click();
    knopf.click();
    await waitFor(() => expect(eintraege()).toBe(50));
    expect(vi.mocked(sucheImWiki).mock.calls.length).toBe(vorher + 1);
    knopf.click();
    await waitFor(() => expect(eintraege(), "danach geht es weiter").toBe(75));
  });

  it("verwirft weitere Treffer einer Suche, die es nicht mehr gibt", async () => {
    const alt = spaeter<unknown>();
    vi.mocked(sucheImWiki).mockImplementation((async (_b: string, a: { ab?: number; text: string }) => (a.ab ? alt.antwort : { treffer: treffer(0, a.text), gesamt: 80 })) as never);
    render(MitSeite, { zustand: zustand("suche:w:Turm"), seite: "suche:w:Turm" });
    (await screen.findByRole("button", { name: "Weitere anzeigen" })).click();
    await fireEvent.input(screen.getByDisplayValue("Turm"), { target: { value: "Burg" } });
    await screen.findByText("Burg 0");
    alt.loese({ treffer: treffer(25, "Turm"), gesamt: 80 });
    await new Promise((r) => setTimeout(r, 20));
    expect(eintraege()).toBe(25);
    expect(screen.queryByText("Turm 25")).toBeNull();
  });
});

describe("Listen", () => {
  it("zeigen beim schnellen Wechsel das Ergebnis der gewählten Liste", async () => {
    const langsam = spaeter<Listenergebnis>();
    const ergebnis = (beschreibung: string): Listenergebnis => ({ abfrage: {}, beschreibung, spalten: [], zeilen: [], namen: {} });
    vi.mocked(ladeListen).mockResolvedValue([{ name: "Langsam" }, { name: "Schnell" }]);
    vi.mocked(ladeLebendeListe).mockImplementation(async (_b, l) => ((l as { name: string }).name === "Langsam" ? langsam.antwort : ergebnis("Ergebnis schnell")));
    render(MitSeite, { zustand: zustand("listen:w"), seite: "listen:w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Schnell" }));
    await screen.findByText(/Ergebnis schnell/);
    langsam.loese(ergebnis("Ergebnis langsam"));
    await new Promise((r) => setTimeout(r, 20));
    expect(within(screen.getByRole("region", { name: "Gewählte Liste" })).getByText(/Ergebnis schnell/)).toBeTruthy();
  });
});

describe("Pflicht-Update", () => {
  it("stellt den Schalter nach einem Fehler auf den gültigen Stand zurück", async () => {
    vi.mocked(setzePflichtUpdate).mockRejectedValueOnce({ art: "dienst", meldung: "Der Server antwortet nicht." }).mockResolvedValue(null);
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerMailKarte, eigenschaften: { pflicht: true } });
    const schalter = screen.getByRole("switch", { name: /Spieler müssen nachziehen/ }) as HTMLInputElement;
    await fireEvent.click(schalter);
    await screen.findByText("Der Server antwortet nicht.");
    expect(schalter.checked).toBe(true);
    await fireEvent.click(schalter);
    await screen.findByText(/dürfen vorerst mit älteren Versionen/);
    expect(schalter.checked).toBe(false);
  });
});
