// Abnahme Phase 3, Schritt 10: Spielerpaket und Spielerversion. Die
// Spielleitung erstellt je Konto ein Paket und sieht, wie alt es ist. Ein
// Spieler wählt beim ersten Start einen Ort, liest sein Paket mit dem
// Startkennwort ein und sieht danach „Neu für dich“. Notizen sind ab Werk
// „Nur für mich“.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeKonten: vi.fn(),
  ladePaketstand: vi.fn(),
  erstelleSpielerpaket: vi.fn(),
  richteSpielerordnerEin: vi.fn(),
  oeffneSpielerpaket: vi.fn(),
  lieseSpielerpaketEin: vi.fn(),
  ladeNeuFuerDich: vi.fn(),
  ladeEigenesKonto: vi.fn(async () => ({ name: "bena", anzeigename: "Bena", email: null, zweifaktor: false, rueckhol_codes: 0 })),
  ladeLeseEcke: vi.fn(),
  speichereLeseEcke: vi.fn(),
}));

import {
  erstelleSpielerpaket,
  ladeKonten,
  ladeLeseEcke,
  ladeNeuFuerDich,
  ladePaketstand,
  lieseSpielerpaketEin,
  oeffneSpielerpaket,
  richteSpielerordnerEin,
  speichereLeseEcke,
  type Kontoansicht,
  type LeseEcke,
  type Schutz,
} from "../src/lib/kern";
import SpielerkontenKarte from "../src/ansichten/SpielerkontenKarte.svelte";
import Spielereinrichtung from "../src/ansichten/Spielereinrichtung.svelte";
import NeuFuerDich from "../src/ansichten/NeuFuerDich.svelte";
import LeseeckeArtikel from "../src/ansichten/LeseeckeArtikel.svelte";
import { leseecken } from "../src/lib/leseecke.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const offen: Schutz = { eingerichtet: true, zweifaktor: false, verschluesselung: true, umstellung: false, notfallcodes: 10, gesperrt: false, problem: null };
const bena = { konto: "konto00001", name: "bena", anzeigename: "Bena" };

function zustand(schutz: Schutz | null) {
  const z = new Zustand();
  z.schutz = schutz;
  z.nachAnmeldung = vi.fn(async () => {});
  z.wechsleNachSpielerordner = vi.fn(async () => {});
  return z;
}

function konto(teil: Partial<Kontoansicht>): Kontoansicht {
  return {
    kennung: "konto00001",
    name: "bena",
    anzeigename: "Bena",
    gruppen: [],
    email: false,
    status: "aktiv",
    zweifaktor: false,
    rueckhol_codes: 0,
    angelegt: 1_800_000_000,
    letzte_anmeldung: null,
    startkennwort_bis: null,
    geloescht: null,
    ...teil,
  } as Kontoansicht;
}

const feld = (name: string | RegExp) => screen.getByLabelText(name) as HTMLInputElement;
const tippe = (name: string | RegExp, wert: string) => fireEvent.input(feld(name), { target: { value: wert } });

beforeEach(() => vi.clearAllMocks());

describe("Spielerpaket in der Kontenübersicht", () => {
  it("erstellt je Konto ein Paket und zeigt, wie alt es ist und was sich seitdem geändert hat", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({
      konten: [konto({}), konto({ kennung: "konto00002", name: "carl", anzeigename: "Carl" }), konto({ kennung: "konto00003", name: "dora", anzeigename: "Dora" }), konto({ kennung: "konto00004", name: "emil", anzeigename: "Emil" })],
      gruppen: [],
    });
    vi.mocked(ladePaketstand).mockImplementation(async (k) =>
      ({
        konto00001: { letztes: null, geaendert: 0, braucht_neues: false, moeglich: true },
        konto00002: { letztes: 1_800_000_000, geaendert: 3, braucht_neues: false, moeglich: true },
        konto00003: { letztes: 1_800_000_000, geaendert: 0, braucht_neues: true, moeglich: true },
        konto00004: { letztes: null, geaendert: 0, braucht_neues: false, moeglich: false },
      })[k]!,
    );
    render(MitKomponente, { zustand: zustand(offen), komponente: SpielerkontenKarte });
    const zeile = async (name: RegExp) => within(await screen.findByRole("listitem", { name }));
    expect((await zeile(/Bena/)).getByTestId("paketstand").textContent).toContain("noch keins");
    await waitFor(async () => expect((await zeile(/Carl/)).getByTestId("paketstand").textContent).toContain("3 Artikel seitdem geändert"));
    expect((await zeile(/Dora/)).getByTestId("paketstand").textContent, "nach einem Zwangs-Reset").toContain("braucht ein neues Paket");
    const emil = await zeile(/Emil/);
    expect(emil.getByTestId("paketstand").textContent, "ein altes Konto ohne Paketschlüssel").toContain("erst nach „Passwort zurücksetzen“");
    expect((emil.getByRole("button", { name: "Spielerpaket erstellen …" }) as HTMLButtonElement).disabled).toBe(true);

    vi.mocked(erstelleSpielerpaket).mockResolvedValue({ datei: "E:\\Pakete\\Bena.kaiserreich-paket", ganz: true, welten: 1, artikel: 40, bilder: 12, gesperrte_bilder: 5, freigegebene_bilder: 0, entfernt: 0, bytes: 2_100_000_000 });
    await fireEvent.click((await zeile(/Bena/)).getByRole("button", { name: "Spielerpaket erstellen …" }));
    expect(erstelleSpielerpaket).toHaveBeenCalledWith("konto00001");
    const meldung = await screen.findByText(/Das Paket für „Bena“ liegt unter/);
    expect(meldung.textContent).toContain("E:\\Pakete\\Bena.kaiserreich-paket");
    expect(meldung.textContent).toContain("40 Artikel, 12 Bilder, 5 davon noch verschlossen, 2,1 GB");
  });
});

describe("Erster Start beim Spieler", () => {
  it("wählt einen Ort, liest das Paket mit Startkennwort ein und wählt dabei das eigene Passwort", async () => {
    const z = zustand(null);
    z.ort = { pfad: "C:\\Users\\Bena\\Documents", art: "standard" } as never;
    const { rerender } = render(MitKomponente, { zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig: () => {} } });
    vi.mocked(richteSpielerordnerEin).mockResolvedValue({ pfad: "C:\\Users\\Bena\\Documents\\Kaiserreich-Daten", art: "gewaehlt" } as never);
    await fireEvent.click(screen.getByRole("button", { name: "Ort wählen …" }));
    await waitFor(() => expect(z.wechsleNachSpielerordner).toHaveBeenCalled());

    z.ort = { pfad: "C:\\Users\\Bena\\Documents\\Kaiserreich-Daten", art: "gewaehlt" } as never;
    await rerender({ zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig: () => {} } });
    vi.mocked(oeffneSpielerpaket).mockResolvedValue({ pfad: "D:\\Bena.kaiserreich-paket", anzeigename: "Bena", name: "bena" });
    // Seit Schritt 12b kommt zuerst die Einladung; das Paket ist der zweite Weg.
    await fireEvent.click(await screen.findByRole("button", { name: "Ich habe stattdessen ein Spielerpaket" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Paket wählen …" }));
    expect(await screen.findByText(/Das Paket gehört/)).toBeTruthy();

    const knopf = () => screen.getByRole("button", { name: "Einlesen und anmelden" }) as HTMLButtonElement;
    await tippe("Startkennwort", "ABCD-EFGH-JKMN-PQRS");
    await tippe(/Dein neues Passwort/, "Mein Passwort 1");
    await tippe("Neues Passwort wiederholen", "Mein Passwort 2");
    expect(screen.getByText("Die beiden Passwörter sind nicht gleich.")).toBeTruthy();
    expect(knopf().disabled).toBe(true);
    await tippe("Neues Passwort wiederholen", "Mein Passwort 1");
    expect(knopf().disabled).toBe(false);

    const schutz = { ...offen, spieler: bena, spielerordner: true };
    vi.mocked(lieseSpielerpaketEin).mockResolvedValue({ eingelesen: { anzeigename: "Bena", name: "bena", welten: ["Testwelt"], neu: 40, geaendert: 0, entfernt: 0 }, schutz, anmelden: false });
    await fireEvent.click(knopf());
    await waitFor(() => expect(lieseSpielerpaketEin).toHaveBeenCalledWith("D:\\Bena.kaiserreich-paket", "ABCD-EFGH-JKMN-PQRS", "Mein Passwort 1"));
    expect(z.nachAnmeldung).toHaveBeenCalledWith({ schutz, rueckholcode_benutzt: false });
    expect(z.einrichtung, "der Assistent bietet danach die Authenticator-App an").toBe(true);
  });

  it("fragt nicht nach einem Ort, wenn er festliegt, und bleibt nach dem frischen Aufbau beim nächsten Schritt", async () => {
    const z = zustand(null);
    z.ort = { pfad: "C:\\Probe\\Testwelt", art: "vorgabe" } as never;
    const erste = render(MitKomponente, { zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig: () => {} } });
    expect(screen.queryByRole("button", { name: "Ort wählen …" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(z.wechsleNachSpielerordner).toHaveBeenCalled());
    expect(richteSpielerordnerEin).not.toHaveBeenCalled();
    erste.unmount();
    z.spielerort = true;
    render(MitKomponente, { zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig: () => {} } });
    expect(await screen.findByLabelText("Code oder Link")).toBeTruthy();
  });

  it("bietet nach dem Einlesen die Authenticator-App an", async () => {
    const z = zustand({ ...offen, spieler: bena, spielerordner: true });
    const fertig = vi.fn();
    render(MitKomponente, { zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig } });
    expect(await screen.findByText("Fast fertig")).toBeTruthy();
    expect(await screen.findByText("Zweiter Faktor: Authenticator-App")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Neues Spielerpaket einlesen …" }), "spätere Pakete liest er unter „Mein Konto“ ein").toBeTruthy();
    // Schritt 15: Danach geht es mit der Stufenwahl des Spieler-Assistenten weiter.
    await fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
    expect(fertig).toHaveBeenCalled();
  });
});

describe("Neu für dich", () => {
  it("listet neue und geänderte Artikel des letzten Pakets und öffnet sie", async () => {
    vi.mocked(ladeNeuFuerDich).mockResolvedValue({
      erstellt: 1_800_000_000,
      eintraege: [
        { bereich: "welt0001", kennung: "anna00001", titel: "Anna", art: "neu" },
        { bereich: "welt0001", kennung: "bert00001", titel: "Bert", art: "geaendert" },
      ],
    });
    const z = zustand({ ...offen, spieler: bena, spielerordner: true });
    z.oeffneSeite = vi.fn();
    render(MitKomponente, { zustand: z, komponente: NeuFuerDich });
    const liste = within(await screen.findByTestId("neu-fuer-dich"));
    expect(liste.getByText("neu")).toBeTruthy();
    expect(liste.getByText("geändert")).toBeTruthy();
    await fireEvent.click(liste.getByRole("button", { name: "Anna" }));
    expect(z.oeffneSeite).toHaveBeenCalledWith("artikel:welt0001:anna00001");
  });

  it("zeigt nichts, solange das Paket nichts Neues brachte", async () => {
    vi.mocked(ladeNeuFuerDich).mockResolvedValue({ erstellt: 0, eintraege: [] });
    render(MitKomponente, { zustand: zustand({ ...offen, spieler: bena }), komponente: NeuFuerDich });
    await waitFor(() => expect(ladeNeuFuerDich).toHaveBeenCalled());
    expect(screen.queryByTestId("neu-fuer-dich")).toBeNull();
  });
});

describe("Notizen eines Spielers", () => {
  it("sind ab Werk „Nur für mich“; ohne Haken sieht sie später auch die Spielleitung", async () => {
    for (const k of Object.keys(leseecken)) delete leseecken[k];
    let gespeichert: LeseEcke = {};
    vi.mocked(ladeLeseEcke).mockImplementation(async () => ({ ...gespeichert, artikel: {} }));
    vi.mocked(speichereLeseEcke).mockImplementation(async (_id, e) => {
      let n = 0;
      gespeichert = { ...e, notiz: e.notiz?.map((x) => (x.id ? x : { ...x, id: `neu${Date.now()}${++n}` })) };
      return { ...gespeichert, artikel: {} };
    });
    render(MitKomponente, { zustand: zustand({ ...offen, spieler: bena, spielerordner: true }), komponente: LeseeckeArtikel, eigenschaften: { bereich: "welt0001", kennung: "anna00001", titel: "Anna" } });
    for (const [text, privat] of [["Nur meins", true], ["Für die Spielleitung", false]] as const) {
      await fireEvent.click(await screen.findByRole("button", { name: "Neue Notiz" }));
      await fireEvent.input(screen.getByRole("textbox", { name: "Meine Notiz" }), { target: { value: text } });
      const haken = screen.getByRole("checkbox", { name: "Nur für mich" }) as HTMLInputElement;
      expect(haken.checked, "ab Werk an").toBe(true);
      if (!privat) await fireEvent.click(haken);
      await fireEvent.click(screen.getByRole("button", { name: "Notiz speichern" }));
      await waitFor(() => expect(gespeichert.notiz?.map((n) => n.text)).toContain(text));
    }
    expect(gespeichert.notiz?.map((n) => [n.text, n.fuer_admin])).toEqual([
      ["Nur meins", false],
      ["Für die Spielleitung", true],
    ]);
  });
});

it("steht im Lesemodus als eine Zeile da und merkt sich das Aufklappen (0.6.17)", async () => {
  localStorage.clear();
  for (const k of Object.keys(leseecken)) delete leseecken[k];
  vi.mocked(ladeLeseEcke).mockImplementation(async () => ({ notiz: [{ id: "n1", artikel: "anna00001", text: "Meine Notiz", geaendert: "2026-01-01T00:00:00Z" }], artikel: {} }));
  const zeige = () => render(MitKomponente, { zustand: zustand({ ...offen, spieler: bena, spielerordner: true }), komponente: LeseeckeArtikel, eigenschaften: { bereich: "welt0001", kennung: "anna00001", titel: "Anna", knapp: true } });
  const { unmount } = zeige();
  const knopf = await screen.findByRole("button", { name: /Meine Lese-Ecke/ });
  await waitFor(() => expect(knopf.textContent).toContain("1 Notiz"));
  expect(screen.queryByText("Meine Notiz")).toBeNull();
  await fireEvent.click(knopf);
  expect(await screen.findByText("Meine Notiz")).toBeTruthy();
  // Eine angefangene Notiz geht nicht verloren.
  await fireEvent.click(screen.getByRole("button", { name: "Neue Notiz" }));
  expect((screen.getByRole("button", { name: /Meine Lese-Ecke/ }) as HTMLButtonElement).disabled).toBe(true);
  await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
  unmount();
  zeige();
  expect(await screen.findByText("Meine Notiz"), "bleibt offen").toBeTruthy();
  await fireEvent.click(screen.getByRole("button", { name: /Meine Lese-Ecke/ }));
  expect(screen.queryByText("Meine Notiz")).toBeNull();
  localStorage.clear();
});
