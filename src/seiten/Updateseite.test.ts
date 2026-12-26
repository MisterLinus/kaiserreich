import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

const hoerer: Record<string, (n: { inhalt: unknown }) => void> = {};
vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn((name: string, tu: (n: { inhalt: unknown }) => void) => ((hoerer[name] = tu), Promise.resolve(() => {}))),
  ladeUpdate: vi.fn(),
  pruefeUpdate: vi.fn(),
  ladeDienststand: vi.fn(),
  ladeGeraetestand: vi.fn(),
  ladeLivestand: vi.fn(),
  ladeSicherung: vi.fn(),
  sichereJetzt: vi.fn(),
  stelleLiveEin: vi.fn(),
  setzePflichtUpdate: vi.fn(),
  gleicheGeraeteAb: vi.fn(),
}));
const { z } = vi.hoisted(() => ({ z: { rolle: "admin", gesperrt: false, gesichertesStand: 0, update: null as unknown, info: { version: "0.6.0" } } }));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Updateseite from "./Updateseite.svelte";
import * as kern from "../lib/kern";

const vor = (stunden: number) => Date.now() - stunden * 3_600_000;
const live = (erst_auf_klick: boolean) => ({ erst_auf_klick, offen: 2, wartet: false, sendet: false, problem: null });
const dienst = (mehr = {}) => ({ eingerichtet: true, adresse: "https://x", fingerabdruck: null, uebersicht: { version: "0.5.0" }, problem: null, ruecksicherungen: [], ruecksicherung_problem: null, ordner: null, pflicht: true, ...mehr });
const geraete = (mehr = {}) => ({ moeglich: true, grund: null, eingerichtet: true, zuletzt: vor(1) / 1000, problem: null, laeuft: false, fertig: 0, gesamt: 0, konflikte: 0, ersetzt: 0, kasten_passwort: true, kasten_codes: 1, letztes: null, ...mehr });
const sicherung = (stunden: number, mehr = {}) => ({ einstellung: {}, ordner: "x", standard: true, problem: null, sicherungen: [{ datei: "a", erstellt: new Date(vor(stunden)).toISOString(), anlass: "hand", groesse: 1, texte: 1, medien: 0, problem: null, ...mehr }] });
const update = (mehr = {}) => ({ version: "0.6.0", beim_start: true, geprueft: new Date().toISOString(), angebot: null, fehler: null, prueft: false, laeuft: false, moeglich: true, eingespielt: false, ...mehr });
const stand = (kennung: string) => screen.getByTestId(`schritt-${kennung}`).dataset.stand;
const alles = ["version", "sicherung", "server", "geraete"];

function stelle(teile: { update?: unknown; dienst?: unknown; geraete?: unknown; live?: unknown; sicherung?: unknown } = {}) {
  z.update = teile.update ?? update();
  vi.mocked(kern.ladeUpdate).mockResolvedValue(z.update as never);
  vi.mocked(kern.ladeDienststand).mockResolvedValue((teile.dienst ?? dienst()) as never);
  vi.mocked(kern.ladeGeraetestand).mockResolvedValue((teile.geraete ?? geraete()) as never);
  vi.mocked(kern.ladeLivestand).mockResolvedValue((teile.live ?? live(false)) as never);
  vi.mocked(kern.ladeSicherung).mockResolvedValue((teile.sicherung ?? sicherung(1)) as never);
}

beforeEach(() => {
  vi.clearAllMocks();
  localStorage.clear();
  z.rolle = "admin";
  z.gesperrt = false;
  stelle();
});

describe("Seite „Update“ (0.6.0)", () => {
  it("ein Haken steht nur, wo die App nachgesehen hat und es stimmt", async () => {
    render(Updateseite);
    await waitFor(() => expect(alles.map(stand)).toEqual(alles.map(() => "gut")));
    // Nichts pausiert, nichts veröffentlicht: Diese Schritte sind nicht erledigt.
    expect(["pause", "release", "pcs", "senden", "pflicht"].map(stand)).toEqual(["offen", "selbst", "selbst", "offen", "wahl"]);
  });

  it("ohne Antwort, mit Fehler oder zu alt gibt es keinen Haken", async () => {
    stelle({
      update: update({ geprueft: null }),
      dienst: dienst({ uebersicht: null, problem: "aus" }),
      geraete: geraete({ konflikte: 1 }),
      sicherung: sicherung(30),
    });
    const { unmount } = render(Updateseite);
    await screen.findByText(/Ein Artikel wartet/);
    await screen.findByText(/vor mehr als einem Tag/);
    expect(alles.map(stand)).toEqual(alles.map(() => "offen"));
    unmount();

    stelle({ update: update({ angebot: { version: "0.6.1" } }), geraete: geraete({ zuletzt: vor(48) / 1000 }), sicherung: sicherung(1, { problem: "kaputt" }) });
    vi.mocked(kern.ladeDienststand).mockRejectedValue("weg");
    render(Updateseite);
    await screen.findByText(/liegt schon 0.6.1/);
    await screen.findByText(/noch keine Sicherung/);
    expect(alles.map(stand)).toEqual(alles.map(() => "offen"));
  });

  it("pausieren, veröffentlichen, wieder senden", async () => {
    vi.mocked(kern.stelleLiveEin).mockImplementation(async (an) => live(an) as never);
    render(Updateseite);
    const pause = await screen.findByRole("switch", { name: /Erst nach Klick/ });
    await waitFor(() => expect((pause as HTMLInputElement).disabled).toBe(false));
    await fireEvent.click(pause);
    expect(kern.stelleLiveEin).toHaveBeenLastCalledWith(true);
    await waitFor(() => expect(stand("pause")).toBe("gut"));
    expect(stand("senden")).toBe("offen");
    await fireEvent.click(screen.getByRole("switch", { name: /Release ist/ }));
    expect(stand("senden"), "noch pausiert").toBe("offen");
    await fireEvent.click(within(screen.getByTestId("schritt-senden")).getByRole("button"));
    expect(kern.stelleLiveEin).toHaveBeenLastCalledWith(false);
    await waitFor(() => expect(["pause", "senden"].map(stand)).toEqual(["gut", "gut"]));
  });

  it("die Haken gelten für eine Version und überstehen das Schließen", async () => {
    const { unmount } = render(Updateseite);
    await fireEvent.click(await screen.findByRole("switch", { name: /Release ist/ }));
    unmount();
    const zweite = render(Updateseite);
    expect((screen.getByRole("switch", { name: /Release ist/ }) as HTMLInputElement).checked).toBe(true);
    zweite.unmount();
    stelle({ update: update({ version: "0.6.1" }) });
    render(Updateseite);
    expect((screen.getByRole("switch", { name: /Release ist/ }) as HTMLInputElement).checked).toBe(false);
  });

  it("ein Schalter, der anderswo umgelegt wird, springt hier mit", async () => {
    render(Updateseite);
    const pflicht = (await screen.findByRole("switch", { name: /nachziehen/ })) as HTMLInputElement;
    await waitFor(() => expect(pflicht.disabled).toBe(false));
    expect(pflicht.checked).toBe(true);
    hoerer.pflicht({ inhalt: false });
    hoerer.livestand({ inhalt: live(true) });
    await waitFor(() => expect(pflicht.checked).toBe(false));
    expect((screen.getByRole("switch", { name: /Erst nach Klick/ }) as HTMLInputElement).checked).toBe(true);
  });

  it("klappt das Umlegen nicht, zeigt der Schalter wieder, was gilt", async () => {
    vi.mocked(kern.stelleLiveEin).mockRejectedValue("geht nicht");
    render(Updateseite);
    const pause = (await screen.findByRole("switch", { name: /Erst nach Klick/ })) as HTMLInputElement;
    await waitFor(() => expect(pause.disabled).toBe(false));
    await fireEvent.click(pause);
    await screen.findByText("geht nicht");
    expect(pause.checked).toBe(false);
    expect(stand("pause")).toBe("offen");
  });

  it("Spieler, die Spieleransicht und die gesperrte App sehen und laden nichts", () => {
    for (const [rolle, gesperrt] of [["spieler", false], ["admin", true]] as const) {
      Object.assign(z, { rolle, gesperrt });
      const { unmount } = render(Updateseite);
      expect(screen.queryByRole("switch")).toBeNull();
      unmount();
    }
    for (const lade of [kern.ladeUpdate, kern.ladeDienststand, kern.ladeGeraetestand, kern.ladeLivestand, kern.ladeSicherung]) expect(lade).not.toHaveBeenCalled();
  });
});
