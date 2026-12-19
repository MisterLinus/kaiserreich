// Abnahme Phase 3, Schritt 8: die Anmelde-Szene „Graugraben“. Sie steht
// hinter der Anmeldung; nach einer gelungenen Anmeldung öffnet sich das Tor
// und erst danach erscheint die App. Esc überspringt das, der Ton ist ab Werk
// an und lässt sich ausschalten, im Sparmodus gibt es nur Standbild und Blende.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  meldeAn: vi.fn(),
  meldeSpielerAn: vi.fn(),
  istSpielleitung: vi.fn(async (name: string) => name.trim() === ""),
}));

import { meldeSpielerAn, type AussehenAntwort, type Schutz } from "../src/lib/kern";
import { setzeSzene, tor, type SzenenOptionen } from "../src/lib/tor.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitTorszene from "./hilfen/MitTorszene.svelte";

const gesperrt: Schutz = {
  eingerichtet: true,
  zweifaktor: false,
  verschluesselung: false,
  umstellung: false,
  notfallcodes: 10,
  gesperrt: true,
  problem: null,
  spielerkonten: true,
};

function zustand(sparmodus = false) {
  const z = new Zustand();
  z.schutz = gesperrt;
  z.aussehen = { aussehen: { sparmodus } } as unknown as AussehenAntwort;
  z.nachAnmeldung = vi.fn(async () => {});
  return z;
}

let optionen: SzenenOptionen | undefined;
const szene = { audio: vi.fn(), music: vi.fn(), open: vi.fn(), reset: vi.fn(), destroy: vi.fn() };

async function melde_an() {
  vi.mocked(meldeSpielerAn).mockResolvedValueOnce({
    schutz: { ...gesperrt, gesperrt: false, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } },
    rueckholcode_benutzt: false,
  });
  await fireEvent.input(screen.getByLabelText("Spieler"), { target: { value: "bena" } });
  await fireEvent.input(screen.getByLabelText("Passwort"), { target: { value: "Mein Passwort" } });
  await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
}

beforeEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
  optionen = undefined;
  tor.laeuft = false;
  setzeSzene(null);
  window.Graugraben = vi.fn(async (_leinwand: HTMLCanvasElement, o?: SzenenOptionen) => {
    optionen = o;
    return szene;
  });
});

afterEach(() => {
  delete window.Graugraben;
});

describe("Anmelde-Szene", () => {
  it("steht hinter der Anmeldung, mit Ton ab Werk", async () => {
    render(MitTorszene, { zustand: zustand() });
    await waitFor(() => expect(tor.bereit).toBe(true));
    expect(window.Graugraben).toHaveBeenCalledWith(expect.any(HTMLCanvasElement), expect.objectContaining({ reduced: false }));
    expect(szene.audio).toHaveBeenCalledWith(true);
    expect(screen.getByRole("button", { name: "Ton an" })).toBeTruthy();
    expect(screen.getByLabelText("Spieler")).toBeTruthy();
    expect(screen.getByTestId("torszene").querySelector(".anmeldung.buehne"), "das Formular steht vor dem Bild").toBeTruthy();
  });

  it("öffnet nach der Anmeldung das Tor und endet, wenn das Bild schwarz ist", async () => {
    const z = zustand();
    render(MitTorszene, { zustand: z });
    await waitFor(() => expect(tor.bereit).toBe(true));
    await melde_an();
    await waitFor(() => expect(z.nachAnmeldung).toHaveBeenCalled());
    expect(szene.open).toHaveBeenCalledOnce();
    expect(tor.laeuft).toBe(true);
    expect(screen.queryByLabelText("Spieler"), "das Formular verschwindet").toBeNull();
    optionen!.onBlack!();
    expect(tor.laeuft).toBe(false);
    expect(szene.destroy).toHaveBeenCalled();
  });

  it("öffnet bei falschem Passwort nichts", async () => {
    render(MitTorszene, { zustand: zustand() });
    await waitFor(() => expect(tor.bereit).toBe(true));
    vi.mocked(meldeSpielerAn).mockRejectedValueOnce({ art: "spieler_oder_passwort", meldung: "Spielername oder Passwort stimmen nicht." });
    await fireEvent.input(screen.getByLabelText("Spieler"), { target: { value: "bena" } });
    await fireEvent.input(screen.getByLabelText("Passwort"), { target: { value: "falsch" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await screen.findByText(/stimmen nicht/);
    expect(szene.open).not.toHaveBeenCalled();
    expect(tor.laeuft).toBe(false);
  });

  it("Esc überspringt die Szene, andere Tasten tun dabei nichts", async () => {
    render(MitTorszene, { zustand: zustand() });
    await waitFor(() => expect(tor.bereit).toBe(true));
    await melde_an();
    await waitFor(() => expect(tor.laeuft).toBe(true));
    const andere = new KeyboardEvent("keydown", { key: "s", ctrlKey: true, bubbles: true, cancelable: true });
    window.dispatchEvent(andere);
    expect(andere.defaultPrevented).toBe(true);
    expect(tor.laeuft).toBe(true);
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(tor.laeuft).toBe(false);
    expect(szene.destroy).toHaveBeenCalled();
  });

  it("merkt sich, wenn der Ton ausgeschaltet wird", async () => {
    const { unmount } = render(MitTorszene, { zustand: zustand() });
    await waitFor(() => expect(tor.bereit).toBe(true));
    await fireEvent.click(screen.getByRole("button", { name: "Ton an" }));
    expect(szene.audio).toHaveBeenLastCalledWith(false);
    expect(screen.getByRole("button", { name: "Ton aus" })).toBeTruthy();
    unmount();
    vi.clearAllMocks();
    render(MitTorszene, { zustand: zustand() });
    await waitFor(() => expect(tor.bereit).toBe(true));
    expect(szene.audio).toHaveBeenCalledWith(false);
    expect(szene.audio).not.toHaveBeenCalledWith(true);
  });

  it("zeigt im Sparmodus nur Standbild und Blende", async () => {
    render(MitTorszene, { zustand: zustand(true) });
    await waitFor(() => expect(tor.bereit).toBe(true));
    expect(optionen?.reduced).toBe(true);
  });

  it("meldet ohne Szene sofort an", async () => {
    delete window.Graugraben;
    const z = zustand();
    render(MitTorszene, { zustand: z });
    await melde_an();
    await waitFor(() => expect(z.nachAnmeldung).toHaveBeenCalled());
    expect(tor.laeuft).toBe(false);
  });
});

describe("Tor nach der Anmeldung (Schritt 10)", () => {
  it("baut die Szene nicht neu, wenn die App danach das Aussehen neu lädt", async () => {
    const z = zustand();
    render(MitTorszene, { zustand: z });
    await waitFor(() => expect(tor.bereit).toBe(true));
    await melde_an();
    await waitFor(() => expect(szene.open).toHaveBeenCalled());
    // Wie z.lade() nach der Anmeldung: dasselbe Aussehen als neues Objekt.
    z.aussehen = { aussehen: { sparmodus: false } } as unknown as AussehenAntwort;
    await new Promise((r) => setTimeout(r, 30));
    expect(window.Graugraben, "nur eine Szene").toHaveBeenCalledTimes(1);
    expect(szene.destroy, "das öffnende Tor läuft weiter").not.toHaveBeenCalled();
    expect(tor.laeuft).toBe(true);
    // Auch wenn sich in dieser Zeit der Sparmodus ändert, läuft das Tor zu Ende.
    z.aussehen = { aussehen: { sparmodus: true } } as unknown as AussehenAntwort;
    await new Promise((r) => setTimeout(r, 30));
    expect(window.Graugraben).toHaveBeenCalledTimes(1);
    optionen!.onBlack!();
    expect(tor.laeuft).toBe(false);
  });

  it("baut die Szene vor der Anmeldung neu, wenn der Sparmodus umschaltet", async () => {
    const z = zustand();
    render(MitTorszene, { zustand: z });
    await waitFor(() => expect(tor.bereit).toBe(true));
    z.aussehen = { aussehen: { sparmodus: false } } as unknown as AussehenAntwort;
    await new Promise((r) => setTimeout(r, 30));
    expect(window.Graugraben).toHaveBeenCalledTimes(1);
    z.aussehen = { aussehen: { sparmodus: true } } as unknown as AussehenAntwort;
    await waitFor(() => expect(window.Graugraben).toHaveBeenCalledTimes(2));
    expect(optionen?.reduced).toBe(true);
  });
});
