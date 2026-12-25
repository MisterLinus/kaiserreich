// Abnahme Phase 3, Schritt 12c: das gemeinsame Archiv in der Oberfläche.
// Die Spielleitung lädt das Wiki auf Knopfdruck hoch und sieht, was
// geschah; der Spieler sieht, wann zuletzt nachgesehen wurde, und kann
// selbst nachsehen. Was auf den Server darf und was nicht, prüfen die
// Tests in Rust gegen einen echten Dienst.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeArchivlage: vi.fn(),
  ladeWikiHoch: vi.fn(),
  gleicheWikiAb: vi.fn(),
}));

import { gleicheWikiAb, ladeArchivlage, ladeWikiHoch, type Archivlage } from "../src/lib/kern";
import WikiHochladenKarte from "../src/ansichten/WikiHochladenKarte.svelte";
import WikiStandKarte from "../src/ansichten/WikiStandKarte.svelte";

const ruhe: Archivlage = { laeuft: null, fertig: 0, gesamt: 0, problem: null, zuletzt: null };

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeArchivlage).mockResolvedValue(ruhe);
});

describe("Wiki für Spieler hochladen", () => {
  it("lädt auf Knopfdruck hoch und sagt, was geschah", async () => {
    vi.mocked(ladeWikiHoch).mockResolvedValue({
      konten: 2,
      unveraendert: 1,
      neue_teile: 14,
      bytes: 3 * 1024 * 1024,
      entfernte_teile: 2,
      zu_gross: [],
      ohne_schluessel: [],
    });
    render(WikiHochladenKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Wiki für Spieler hochladen" }));
    await waitFor(() => expect(ladeWikiHoch).toHaveBeenCalledTimes(1));
    const text = (await screen.findByText(/Hochgeladen:/)).textContent ?? "";
    expect(text).toContain("2 Spieler bekommen einen neuen Stand");
    expect(text).toContain("14 neue Teile");
    expect(text).toContain("3 MB");
    expect(text).toContain("2 nicht mehr gebrauchte Teile entfernt");
  });

  it("meldet, wenn alles schon aktuell war, und warnt bei zu großen Dateien und alten Konten", async () => {
    vi.mocked(ladeWikiHoch).mockResolvedValue({
      konten: 0,
      unveraendert: 3,
      neue_teile: 0,
      bytes: 0,
      entfernte_teile: 0,
      zu_gross: ["karten/riesig.png"],
      ohne_schluessel: ["alt"],
    });
    render(WikiHochladenKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Wiki für Spieler hochladen" }));
    expect(await screen.findByText("Auf dem Server war schon alles aktuell.")).toBeTruthy();
    expect(screen.getByText(/karten\/riesig\.png/)).toBeTruthy();
    expect(screen.getByText(/Passwort zurücksetzen/)).toBeTruthy();
  });

  it("sagt ohne Spielerkonten, warum nichts hochging", async () => {
    vi.mocked(ladeWikiHoch).mockResolvedValue({ konten: 0, unveraendert: 0, neue_teile: 0, bytes: 0, entfernte_teile: 0, zu_gross: [], ohne_schluessel: [] });
    render(WikiHochladenKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Wiki für Spieler hochladen" }));
    expect(await screen.findByText(/noch kein Spielerkonto gibt/)).toBeTruthy();
    expect(screen.queryByText(/schon alles aktuell/)).toBeNull();
  });

  it("zeigt eine Absage des Servers", async () => {
    vi.mocked(ladeWikiHoch).mockRejectedValue({ art: "server_weg", grund: "keine Verbindung" });
    render(WikiHochladenKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Wiki für Spieler hochladen" }));
    await waitFor(() => expect(screen.queryByText(/Hochgeladen:/)).toBeNull());
    expect((screen.getByRole("button", { name: "Wiki für Spieler hochladen" }) as HTMLButtonElement).disabled).toBe(false);
  });
});

describe("Senden, solange dieser PC nicht abgeglichen ist", () => {
  const zuerst = { art: "geraete_zuerst", meldung: "Dieser PC ist noch nicht abgeglichen." };
  const knopf = (name: string) => screen.getByRole("button", { name });

  it("fragt erst und sendet nur nach „Trotzdem senden“", async () => {
    vi.mocked(ladeWikiHoch).mockRejectedValueOnce(zuerst);
    vi.mocked(ladeWikiHoch).mockResolvedValue({ konten: 1, unveraendert: 0, neue_teile: 1, bytes: 10, entfernte_teile: 0, zu_gross: [], ohne_schluessel: [] });
    render(WikiHochladenKarte);
    await fireEvent.click(knopf("Wiki für Spieler hochladen"));
    expect((await screen.findByRole("alertdialog")).textContent).toContain("inzwischen geheim");
    expect(ladeWikiHoch).toHaveBeenCalledTimes(1);
    expect(vi.mocked(ladeWikiHoch).mock.calls[0]).toEqual([]);
    await fireEvent.click(knopf("Trotzdem senden"));
    expect(await screen.findByText(/Hochgeladen:/)).toBeTruthy();
    expect(vi.mocked(ladeWikiHoch).mock.calls[1]).toEqual([true]);
    expect(screen.queryByRole("alertdialog")).toBeNull();
  });

  it("sendet nichts, wer auf den Abgleich wartet", async () => {
    vi.mocked(ladeWikiHoch).mockRejectedValue(zuerst);
    render(WikiHochladenKarte);
    await fireEvent.click(knopf("Wiki für Spieler hochladen"));
    await screen.findByRole("alertdialog");
    await fireEvent.click(knopf("Auf den Abgleich warten"));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(ladeWikiHoch).toHaveBeenCalledTimes(1);
  });
});

describe("Wiki vom Server beim Spieler", () => {
  it("sieht auf Wunsch nach und sagt, was neu ist", async () => {
    vi.mocked(ladeArchivlage).mockResolvedValue({ ...ruhe, zuletzt: 1_797_750_000 });
    vi.mocked(gleicheWikiAb).mockResolvedValue({ stand: "s2", welten: ["w"], neu: 3, geaendert: 1, entfernt: 0 });
    render(WikiStandKarte);
    expect(await screen.findByText(/Zuletzt nachgesehen/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt nachsehen" }));
    expect(await screen.findByText("Neuer Stand geladen: 3 neu, 1 geändert.")).toBeTruthy();
  });

  it("sagt, wenn es nichts Neues gibt", async () => {
    vi.mocked(gleicheWikiAb).mockResolvedValue(null);
    vi.mocked(ladeArchivlage).mockResolvedValue({ ...ruhe, zuletzt: 1_797_750_000, ohne_stand: false });
    render(WikiStandKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt nachsehen" }));
    expect(await screen.findByText("Du hast schon den neuesten Stand.")).toBeTruthy();
  });

  it("sagt ehrlich, wenn für das Konto noch kein Wiki bereitliegt oder der Server fehlt (0.5.8)", async () => {
    vi.mocked(gleicheWikiAb).mockResolvedValue(null);
    vi.mocked(ladeArchivlage).mockResolvedValue({ ...ruhe, zuletzt: 1_797_750_000, ohne_stand: true });
    const { unmount } = render(WikiStandKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt nachsehen" }));
    expect(await screen.findByText(/Für dich liegt noch kein Wiki auf dem Server/)).toBeTruthy();
    expect(screen.queryByText(/neuesten Stand/)).toBeNull();
    unmount();
    vi.mocked(ladeArchivlage).mockResolvedValue(ruhe);
    render(WikiStandKarte);
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt nachsehen" }));
    expect(await screen.findByText(/nicht mit dem Server verbunden/)).toBeTruthy();
  });

  it("zeigt, wie weit ein laufender Download ist", async () => {
    vi.mocked(ladeArchivlage).mockResolvedValue({ ...ruhe, laeuft: "laden", fertig: 40, gesamt: 120 });
    render(WikiStandKarte);
    expect((await screen.findByTestId("laden-fortschritt")).textContent).toContain("40 von 120");
    expect((screen.getByRole("button", { name: "Jetzt nachsehen" }) as HTMLButtonElement).disabled).toBe(true);
  });
});
