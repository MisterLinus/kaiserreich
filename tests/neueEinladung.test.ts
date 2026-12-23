// 0.4.9: Nach einem Zwangs-Reset kommt ein Spieler mit einer neuen Einladung
// in seinem bisherigen Datenordner wieder hinein. Die App sagt, wenn alte
// Notizen verschlossen liegen oder die Anmeldung nur auf diesem PC gilt.
// Die Regeln selbst prüfen die Tests in Rust.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  pruefeEinladung: vi.fn(),
  nimmEinladungAn: vi.fn(),
  ladeSpielerserver: vi.fn(async () => null),
  ladePflichtversion: vi.fn(async () => null),
  ladeSpielerlage: vi.fn(),
  oeffneAlteDaten: vi.fn(),
}));

import { hoere, ladeSpielerlage, nimmEinladungAn, oeffneAlteDaten, pruefeEinladung, type Schutz, type Spielerlage } from "../src/lib/kern";
import Anmeldung from "../src/rahmen/Anmeldung.svelte";
import SpielerlageKarte from "../src/ansichten/SpielerlageKarte.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const gesperrt: Schutz = { eingerichtet: true, zweifaktor: false, verschluesselung: true, umstellung: false, notfallcodes: 0, gesperrt: true, problem: null, spielerordner: true };
const antwort = { schutz: { ...gesperrt, gesperrt: false, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } }, rueckholcode_benutzt: false };
const nichts: Spielerlage = { nur_hier: false, server_da: false, alte_daten: null };

function zustand(schutz: Schutz) {
  const z = new Zustand();
  z.schutz = schutz;
  z.nachAnmeldung = vi.fn(async () => {});
  z.sperre = vi.fn(async () => {});
  return z;
}

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(hoere).mockImplementation(async () => () => {});
  vi.mocked(pruefeEinladung).mockResolvedValue({ name: "bena", anzeigename: "Bena" });
  vi.mocked(ladeSpielerlage).mockResolvedValue(nichts);
});

const tippe = (feld: string | RegExp, wert: string) => fireEvent.input(screen.getByLabelText(feld), { target: { value: wert } });
const klicke = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

async function bisZumPasswort(z: Zustand) {
  render(MitKomponente, { zustand: z, komponente: Anmeldung });
  await klicke("Ich habe eine neue Einladung");
  await tippe("Code oder Link", " ABCD-EFGH ");
  await klicke("Weiter");
  expect(pruefeEinladung).toHaveBeenCalledWith("ABCD-EFGH");
  await screen.findByText(/Die Einladung gehört Bena/);
  await tippe("Neues Passwort (mindestens 8 Zeichen)", "Neues Passwort 2");
  await tippe("Neues Passwort wiederholen", "Neues Passwort 2");
}

describe("Neue Einladung auf der Anmeldeseite", () => {
  it("nimmt sie im vorhandenen Ordner an, mit dem alten Passwort", async () => {
    vi.mocked(nimmEinladungAn).mockResolvedValue(antwort as never);
    const z = zustand(gesperrt);
    await bisZumPasswort(z);
    await tippe(/Dein altes Passwort/, "Altes Passwort 1");
    await klicke("Passwort setzen und anmelden");
    await waitFor(() => expect(nimmEinladungAn).toHaveBeenCalledWith("Neues Passwort 2", "Altes Passwort 1"));
    expect(z.nachAnmeldung).toHaveBeenCalledWith(antwort);
  });

  it("geht auch ohne das alte Passwort", async () => {
    vi.mocked(nimmEinladungAn).mockResolvedValue(antwort as never);
    await bisZumPasswort(zustand(gesperrt));
    expect(screen.getByTestId("altes-hinweis").textContent).toContain("verschlossen liegen");
    await klicke("Passwort setzen und anmelden");
    await waitFor(() => expect(nimmEinladungAn).toHaveBeenCalledWith("Neues Passwort 2", null));
  });

  it("bleibt bei einem falschen alten Passwort im Formular", async () => {
    vi.mocked(nimmEinladungAn).mockRejectedValue({ art: "altes_passwort_falsch", meldung: "Das alte Passwort stimmt nicht." });
    const z = zustand(gesperrt);
    await bisZumPasswort(z);
    await tippe(/Dein altes Passwort/, "vertippt");
    await klicke("Passwort setzen und anmelden");
    await screen.findByText("Das alte Passwort stimmt nicht.");
    expect((screen.getByLabelText("Neues Passwort wiederholen") as HTMLInputElement).value).toBe("Neues Passwort 2");
    expect((screen.getByLabelText(/Dein altes Passwort/) as HTMLInputElement).value).toBe("");
    expect(z.nachAnmeldung).not.toHaveBeenCalled();
  });

  it("gibt es nur im Datenordner eines Spielers", () => {
    render(MitKomponente, { zustand: zustand({ ...gesperrt, spielerordner: false }), komponente: Anmeldung });
    expect(screen.queryByRole("button", { name: "Ich habe eine neue Einladung" })).toBeNull();
  });
});

describe("Was der Spieler wissen sollte", () => {
  const zeige = (z = zustand(antwort.schutz as Schutz)) => {
    render(MitKomponente, { zustand: z, komponente: SpielerlageKarte });
    return z;
  };

  it("öffnet alte Notizen mit dem alten Passwort", async () => {
    vi.mocked(ladeSpielerlage).mockResolvedValue({ ...nichts, alte_daten: { dateien: 1, oeffenbar: true } });
    vi.mocked(oeffneAlteDaten).mockResolvedValue(nichts);
    zeige();
    expect((await screen.findByTestId("alte-daten")).textContent).toContain("nicht gelöscht");
    await tippe("Dein altes Passwort", "Altes Passwort 1");
    await klicke("Öffnen");
    expect(oeffneAlteDaten).toHaveBeenCalledWith("Altes Passwort 1");
    await screen.findByText(/sind wieder da/);
    expect(screen.queryByTestId("alte-daten")).toBeNull();
  });

  it("sagt, dass die Anmeldung nur hier gilt und wann der Server wieder da ist", async () => {
    vi.mocked(ladeSpielerlage).mockResolvedValue({ ...nichts, nur_hier: true });
    let melde: (() => void) | undefined;
    vi.mocked(hoere).mockImplementation((async (name: string, wenn: () => void) => {
      if (name === "serverwieder") melde = wenn;
      return () => {};
    }) as never);
    const z = zeige();
    await screen.findByTestId("nur-hier");
    expect(screen.queryByRole("button", { name: "Neu anmelden" })).toBeNull();
    vi.mocked(ladeSpielerlage).mockResolvedValue({ ...nichts, nur_hier: true, server_da: true });
    melde?.();
    await fireEvent.click(await screen.findByRole("button", { name: "Neu anmelden" }));
    expect(z.sperre).toHaveBeenCalled();
  });
});
