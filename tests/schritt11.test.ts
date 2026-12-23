// Abnahme Phase 3, Schritt 11: Präsentationen für Spieler. Ein Spieler sieht
// nur seine Präsentationen und ändert nichts, speichert sie als PDF und
// schreibt Notizen zu Folien in seine Lese-Ecke. „Weiter“ im Hauptmenü
// wartet, bis das Wiki vorgelesen ist.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladePraesentationen: vi.fn(),
  ladePraesentation: vi.fn(),
  speicherePraesentationAlsPdf: vi.fn(),
  speicherePraesentationsordnung: vi.fn(async (_b: string, o: unknown) => o),
  ladeLeseEcke: vi.fn(),
  speichereLeseEcke: vi.fn(),
  waermeWikiVor: vi.fn(),
  dateiUrl: (pfad: string) => `medien://${pfad}`,
}));

import {
  ladeLeseEcke,
  ladePraesentation,
  ladePraesentationen,
  speichereLeseEcke,
  speicherePraesentationAlsPdf,
  speicherePraesentationsordnung,
  type LeseEcke,
  type Leseansicht,
  type Praesentation,
  type Schutz,
} from "../src/lib/kern";
import Praesentationen from "../src/seiten/Praesentationen.svelte";
import Praesentationsseite from "../src/seiten/Praesentationsseite.svelte";
import Leseeckeinhalt from "../src/ansichten/Leseeckeinhalt.svelte";
import Hauptmenue from "../src/rahmen/Hauptmenue.svelte";
import { leseecken } from "../src/lib/leseecke.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const spielerschutz: Schutz = {
  eingerichtet: true,
  zweifaktor: false,
  verschluesselung: true,
  umstellung: false,
  notfallcodes: 0,
  gesperrt: false,
  problem: null,
  spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" },
};

function zustand(rolle: "admin" | "spieler") {
  const z = new Zustand();
  z.schutz = rolle === "spieler" ? spielerschutz : null;
  z.rolle = rolle;
  return z;
}

const praesentation = (id: string, name: string, extra: Partial<Praesentation> = {}): Praesentation => ({
  id,
  name,
  art: "pdf",
  nur_spielleitung: false,
  datei: `D:/Welt/praesentationen/${id}/praesentation.pdf`,
  groesse: 1_500_000,
  hinzugefuegt: "2026-12-16T10:00:00Z",
  geaendert: "2026-12-16T10:00:00Z",
  verweise: [],
  ...extra,
});
const karte = praesentation("karte001", "Karte von Verltria");

beforeEach(() => {
  vi.clearAllMocks();
  for (const k of Object.keys(leseecken)) delete leseecken[k];
  vi.mocked(ladePraesentationen).mockResolvedValue({ ordner: [{ name: "Sitzungen", praesentationen: [karte] }], ohne_ordner: [] });
  vi.mocked(ladePraesentation).mockResolvedValue({ ...karte, artikel: {} });
  vi.mocked(ladeLeseEcke).mockResolvedValue({ artikel: {} });
  vi.mocked(speichereLeseEcke).mockImplementation(async (_b, e: LeseEcke) => ({ ...e, artikel: {} }) as Leseansicht);
});

describe("Präsentationen für Spieler", () => {
  it("zeigt dem Spieler nur das Ansehen, ohne Hinzufügen, Ordner, Ordnen und Papierkorb", async () => {
    render(MitKomponente, { zustand: zustand("spieler"), komponente: Praesentationen, eigenschaften: { bereich: "welt" } });
    expect(await screen.findByText("Karte von Verltria")).toBeTruthy();
    expect(screen.getByText("Sitzungen")).toBeTruthy();
    expect(screen.queryByRole("textbox", { name: /Name des Ordners/ }), "Ordnername ist nur Text").toBeNull();
    expect(screen.queryByRole("button", { name: /hinzufügen/i })).toBeNull();
    expect(screen.queryByRole("button", { name: /Ordner anlegen|Ordner auflösen|nach oben|nach unten|Papierkorb/ })).toBeNull();
    expect(screen.getByText(/ändern nicht/)).toBeTruthy();
  });

  it("zeigt der Spielleitung weiter alles zum Verwalten", async () => {
    render(MitKomponente, { zustand: zustand("admin"), komponente: Praesentationen, eigenschaften: { bereich: "welt" } });
    expect(await screen.findByText("Karte von Verltria")).toBeTruthy();
    expect(screen.getByRole("textbox", { name: /Name des Ordners Sitzungen/ })).toBeTruthy();
    expect(screen.getByRole("button", { name: /Karte von Verltria in den Papierkorb/ })).toBeTruthy();
  });

  it("meldet einen vergebenen Ordnernamen, statt Ordner zusammenzuwerfen (0.4.9)", async () => {
    vi.mocked(ladePraesentationen).mockResolvedValue({ ordner: [{ name: "Sitzungen", praesentationen: [karte] }, { name: "Karten", praesentationen: [] }], ohne_ordner: [] });
    const z = zustand("admin");
    render(MitKomponente, { zustand: z, komponente: Praesentationen, eigenschaften: { bereich: "welt" } });
    const feld = (await screen.findByRole("textbox", { name: "Name des Ordners Karten" })) as HTMLInputElement;
    await fireEvent.change(feld, { target: { value: " sitzungen " } });
    expect(z.notiz).toContain("gibt es schon");
    expect(feld.value).toBe("Karten");
    expect(speicherePraesentationsordnung).not.toHaveBeenCalled();
    // Der Kern hält auch Umlaute und Akzente für gleich.
    await fireEvent.change(feld, { target: { value: "Sítzüngen" } });
    expect(feld.value).toBe("Karten");
    expect(speicherePraesentationsordnung).not.toHaveBeenCalled();
    const neu = screen.getByRole("textbox", { name: "Name des neuen Ordners" });
    await fireEvent.input(neu, { target: { value: "Kärten" } });
    await fireEvent.click(screen.getByRole("button", { name: "Ordner anlegen" }));
    expect(z.notiz).toContain("„Kärten“ gibt es schon");
    expect(speicherePraesentationsordnung).not.toHaveBeenCalled();
    await fireEvent.change(feld, { target: { value: "Pläne" } });
    await waitFor(() => expect(speicherePraesentationsordnung).toHaveBeenCalledTimes(1));
    expect(vi.mocked(speicherePraesentationsordnung).mock.calls[0][1].ordner.map((o) => o.name)).toEqual(["Sitzungen", "Pläne"]);
  });

  it("speichert eine PDF für den Spieler und versteckt Name und Sichtbarkeit", async () => {
    vi.mocked(speicherePraesentationAlsPdf).mockResolvedValue("C:/Users/bena/Karte von Verltria.pdf");
    const z = zustand("spieler");
    render(MitKomponente, { zustand: z, komponente: Praesentationsseite, eigenschaften: { bereich: "welt", kennung: "karte001" } });
    const knopf = await screen.findByRole("button", { name: "Als PDF speichern" });
    await waitFor(() => expect((knopf as HTMLButtonElement).disabled).toBe(false));
    expect(screen.queryByRole("button", { name: "Name und Sichtbarkeit" })).toBeNull();
    expect(screen.queryByRole("button", { name: /Sprecheransicht|Verweis setzen/ })).toBeNull();
    await fireEvent.click(knopf);
    await waitFor(() => expect(speicherePraesentationAlsPdf).toHaveBeenCalledWith("welt", "karte001"));
    await waitFor(() => expect(z.notiz).toContain("Karte von Verltria.pdf"));
  });

  it("legt eine Notiz zur Präsentation in die Lese-Ecke, ab Werk nur für den Spieler", async () => {
    render(MitKomponente, { zustand: zustand("spieler"), komponente: Praesentationsseite, eigenschaften: { bereich: "welt", kennung: "karte001" } });
    await fireEvent.click(await screen.findByRole("button", { name: /Notiz/ }));
    const form = screen.getByRole("form", { name: "Notiz zur Folie" });
    expect((within(form).getByRole("checkbox", { name: "Nur für mich" }) as HTMLInputElement).checked).toBe(true);
    await fireEvent.input(within(form).getByRole("textbox"), { target: { value: "Der Fluss ist falsch eingezeichnet" } });
    await fireEvent.click(within(form).getByRole("button", { name: "In die Lese-Ecke" }));
    await waitFor(() => expect(speichereLeseEcke).toHaveBeenCalled());
    const gespeichert = vi.mocked(speichereLeseEcke).mock.calls.at(-1)![1];
    expect(gespeichert.notiz).toEqual([
      expect.objectContaining({ praesentation: "karte001", folie: null, artikel: "", text: "Der Fluss ist falsch eingezeichnet", fuer_admin: false }),
    ]);
  });
});

describe("Notizen zu Folien in der Lese-Ecke", () => {
  it("stehen unter ihrer Präsentation, mit der Folie, und bleiben beim Bearbeiten an ihr", async () => {
    vi.mocked(ladeLeseEcke).mockResolvedValue({
      artikel: {},
      praesentationen: { abend001: "Spielabend 12" },
      notiz: [{ id: "n1", artikel: "", praesentation: "abend001", folie: 2, text: "Wer ist der Mann am Tor?", fuer_admin: false, geaendert: "2026-12-19T10:00:00Z" }],
    });
    render(MitKomponente, { zustand: zustand("spieler"), komponente: Leseeckeinhalt, eigenschaften: { bereich: "welt" } });
    expect(await screen.findByRole("link", { name: "Spielabend 12" })).toBeTruthy();
    expect(screen.getByText("Folie 3:")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Bearbeiten" }));
    const feld = screen.getByDisplayValue("Wer ist der Mann am Tor?");
    await fireEvent.input(feld, { target: { value: "Der Mann am Tor ist Arvid" } });
    await fireEvent.submit(feld.closest("form")!);
    await waitFor(() => expect(speichereLeseEcke).toHaveBeenCalled());
    const notiz = vi.mocked(speichereLeseEcke).mock.calls.at(-1)![1].notiz![0];
    expect(notiz).toMatchObject({ praesentation: "abend001", folie: 2, text: "Der Mann am Tor ist Arvid" });
    expect(vi.mocked(speichereLeseEcke).mock.calls.at(-1)![1], "Namen der Präsentationen werden nicht gespeichert").not.toHaveProperty("praesentationen");
  });

  it("zeigt eine Präsentation, die fehlt, ohne Verweis", async () => {
    vi.mocked(ladeLeseEcke).mockResolvedValue({
      artikel: {},
      notiz: [{ id: "n1", artikel: "", praesentation: "weg00001", folie: 0, text: "Alt", fuer_admin: false, geaendert: "2026-12-19T10:00:00Z" }],
    });
    render(MitKomponente, { zustand: zustand("spieler"), komponente: Leseeckeinhalt, eigenschaften: { bereich: "welt" } });
    expect(await screen.findByText("Präsentation, die fehlt")).toBeTruthy();
    expect(screen.queryByRole("link", { name: /weg00001/ })).toBeNull();
  });
});

describe("„Weiter“ wartet auf das Wiki", () => {
  it("ist grau mit Fortschritt, solange das Wiki gelesen wird, und danach klickbar", async () => {
    const z = zustand("spieler");
    z.wikiVorgelesen = "laeuft";
    z.wikiLaden = { fertig: 1200, gesamt: 3400 };
    render(MitKomponente, { zustand: z, komponente: Hauptmenue });
    const weiter = screen.getByRole("button", { name: /Weiter/ }) as HTMLButtonElement;
    expect(weiter.disabled).toBe(true);
    expect(screen.getByTestId("weiter-wartet").textContent).toContain("1.200 von 3.400");
    z.wikiVorgelesen = "fertig";
    await waitFor(() => expect(weiter.disabled).toBe(false));
  });

  it("wird klickbar mit Hinweis, wenn das Vorlesen scheitert", async () => {
    const z = zustand("admin");
    z.wikiVorgelesen = "fehler";
    render(MitKomponente, { zustand: z, komponente: Hauptmenue });
    expect((screen.getByRole("button", { name: /Weiter/ }) as HTMLButtonElement).disabled).toBe(false);
    expect(screen.getByRole("status").textContent).toContain("ließ sich beim Start nicht vorlesen");
  });
});
