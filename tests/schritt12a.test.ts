// Abnahme Phase 3, Schritt 12a: Die Server-Übersicht zeigt, ob der Dienst
// läuft, belegten und freien Speicher und die letzte Rück-Sicherung. Den
// Zugang richtet die Spielleitung ein; Spieler sehen die Übersicht nicht.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeDienststand: vi.fn(),
  richteDienstEin: vi.fn(),
  entferneDienst: vi.fn(),
  sichereDienstZurueck: vi.fn(),
  spieleDienstZurueck: vi.fn(),
}));

import { ladeDienststand, richteDienstEin, sichereDienstZurueck, spieleDienstZurueck, type Dienststand } from "../src/lib/kern";
import ServerKarte from "../src/ansichten/ServerKarte.svelte";
import Einstellungen from "../src/seiten/Einstellungen.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const GB = 1024 ** 3;
const ohne: Dienststand = {
  eingerichtet: false,
  adresse: "https://kaiserreich-pen-and-paper.de",
  fingerabdruck: null,
  uebersicht: null,
  problem: null,
  ruecksicherungen: [],
  ruecksicherung_problem: null,
  ordner: null,
  pflicht: true,
};
const verbunden: Dienststand = {
  ...ohne,
  eingerichtet: true,
  fingerabdruck: "ab".repeat(32),
  uebersicht: {
    version: "0.3.1",
    gestartet: 1_797_000_000,
    belegt: 3 * 1024 ** 2,
    speicher_gesamt: 62 * GB,
    speicher_frei: 59 * GB,
    dateien: 2,
    letzte_rueck_sicherung: 1_797_050_000,
  },
  ruecksicherungen: [{ datei: "server-20261220-083000.krs", zeit: 1_797_050_000, groesse: 2048 }],
  ordner: "C:/Sicherungen/server-x",
};

beforeEach(() => vi.clearAllMocks());

describe("Server-Übersicht", () => {
  it("zeigt belegten und freien Speicher und die letzte Rück-Sicherung", async () => {
    vi.mocked(ladeDienststand).mockResolvedValue(verbunden);
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerKarte });
    const speicher = await screen.findByTestId("dienst-speicher");
    expect(speicher.textContent).toContain("3,0 GB belegt");
    expect(speicher.textContent).toContain("59,0 GB frei von 62,0 GB");
    expect(screen.getByTestId("dienst-letzte").textContent).not.toContain("noch keine");
    expect(screen.getByTestId("dienst-zustand").textContent).toContain("Der Dienst läuft");
    expect(screen.getByTestId("dienst-staende").textContent).toContain("0,0 MB");
  });

  it("sagt, wenn der Dienst nicht antwortet, und zeigt den Grund", async () => {
    vi.mocked(ladeDienststand).mockResolvedValue({ ...verbunden, uebersicht: null, problem: "Der Server ist nicht erreichbar." });
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerKarte });
    expect((await screen.findByTestId("dienst-zustand")).textContent).toContain("antwortet nicht");
    expect(screen.getByText("Der Server ist nicht erreichbar.")).toBeTruthy();
    expect(screen.queryByTestId("dienst-speicher")).toBeNull();
  });

  it("richtet den Zugang ein und zeigt nur den Fingerabdruck", async () => {
    vi.mocked(ladeDienststand).mockResolvedValue(ohne);
    vi.mocked(richteDienstEin).mockResolvedValue({ ...verbunden, uebersicht: null });
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerKarte });
    expect((await screen.findByTestId("dienst-zustand")).textContent).toContain("Noch nicht verbunden");
    await fireEvent.click(screen.getByText("Verbinden"));
    expect(richteDienstEin).toHaveBeenCalledWith("https://kaiserreich-pen-and-paper.de", false);
    expect((await screen.findByTestId("dienst-fingerabdruck")).textContent).toBe("ab".repeat(32));
  });

  it("sichert auf Knopfdruck und spielt erst nach Rückfrage zurück", async () => {
    const leer = { ...verbunden, uebersicht: { ...verbunden.uebersicht!, dateien: 0 } };
    vi.mocked(ladeDienststand).mockResolvedValue(leer);
    vi.mocked(sichereDienstZurueck).mockResolvedValue(leer);
    vi.mocked(spieleDienstZurueck).mockResolvedValue(verbunden);
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerKarte });
    await fireEvent.click(await screen.findByText("Jetzt sichern"));
    await waitFor(() => expect(sichereDienstZurueck).toHaveBeenCalled());
    await fireEvent.click(screen.getByText("Auf den Server zurückspielen"));
    expect(spieleDienstZurueck).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByText("Ja, zurückspielen"));
    expect(spieleDienstZurueck).toHaveBeenCalledWith("server-20261220-083000.krs", false);
  });

  it("legt vorhandene Daten auf dem Server nur nach Bestätigung beiseite", async () => {
    const gefuellt = { ...verbunden, uebersicht: { ...verbunden.uebersicht!, kann_ersetzen: true } };
    vi.mocked(ladeDienststand).mockResolvedValue(gefuellt);
    vi.mocked(spieleDienstZurueck).mockResolvedValue(gefuellt);
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerKarte });
    await fireEvent.click(await screen.findByText("Auf den Server zurückspielen"));
    expect(screen.queryByText("Ja, zurückspielen")).toBeNull();
    expect(screen.getByText(/liegen schon Daten/)).toBeTruthy();
    expect(spieleDienstZurueck).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByText("Ja, beiseitelegen und zurückspielen"));
    expect(spieleDienstZurueck).toHaveBeenCalledWith("server-20261220-083000.krs", true);
    expect(await screen.findByText(/30 Tage beiseitegelegt/)).toBeTruthy();
  });

  it("bietet bei einem älteren Dienst mit Daten kein Zurückspielen an", async () => {
    vi.mocked(ladeDienststand).mockResolvedValue(verbunden);
    render(MitKomponente, { zustand: new Zustand(), komponente: ServerKarte });
    await fireEvent.click(await screen.findByText("Auf den Server zurückspielen"));
    expect(screen.getByText(/erst den Dienst/)).toBeTruthy();
    expect(screen.queryByText(/^Ja,/)).toBeNull();
  });

  it("steht für die Spielleitung als eigene Kategorie in den Einstellungen", async () => {
    vi.mocked(ladeDienststand).mockResolvedValue(verbunden);
    render(MitKomponente, { zustand: new Zustand(), komponente: Einstellungen });
    await fireEvent.click(screen.getByRole("button", { name: "Server" }));
    expect(await screen.findByTestId("dienst-speicher")).toBeTruthy();
  });

  it("gibt es für Spieler nicht", async () => {
    const z = new Zustand();
    z.rolle = "spieler";
    render(MitKomponente, { zustand: z, komponente: Einstellungen });
    expect(screen.queryByText("Server")).toBeNull();
    expect(ladeDienststand).not.toHaveBeenCalled();
  });
});
