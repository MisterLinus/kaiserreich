import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeGeraetestand: vi.fn(),
  gleicheGeraeteAb: vi.fn(),
  ladeGeraetekonflikte: vi.fn(),
  loeseGeraetekonflikt: vi.fn(),
  ladeGeraeteErsetzt: vi.fn(),
  holeGeraeteErsetztZurueck: vi.fn(),
  vergissGeraeteErsetzt: vi.fn(),
}));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ flaeche: { zeige: vi.fn() } }) }));

import GeraeteKarte from "./GeraeteKarte.svelte";
import {
  gleicheGeraeteAb,
  hoere,
  holeGeraeteErsetztZurueck,
  ladeGeraeteErsetzt,
  ladeGeraetekonflikte,
  ladeGeraetestand,
  loeseGeraetekonflikt,
  type Geraeteansicht,
  type Geraetekonflikt,
} from "../lib/kern";

const stand: Geraeteansicht = {
  moeglich: true,
  grund: null,
  eingerichtet: true,
  zuletzt: 1797854000,
  problem: null,
  laeuft: false,
  fertig: 0,
  gesamt: 0,
  konflikte: 0,
  ersetzt: 0,
  kasten_passwort: true,
  kasten_codes: 10,
  letztes: null,
};

const konflikt: Geraetekonflikt = {
  id: "k1",
  pfad: "Testwelt/artikel/Welt/Hafen.md",
  fern: "Fassung vom Haupt-PC",
  fern_zeit: 1797853000,
  erkannt: 1797854000,
  hier: "Fassung vom Zweit-PC",
};

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(ladeGeraetestand).mockResolvedValue(stand);
  vi.mocked(ladeGeraetekonflikte).mockResolvedValue([]);
  vi.mocked(ladeGeraeteErsetzt).mockResolvedValue([]);
});

describe("Abgleich mit deinen Geräten (Schritt 12f)", () => {
  it("sagt ohne Admin-Passwort oder Server, warum es nicht geht", async () => {
    vi.mocked(ladeGeraetestand).mockResolvedValue({ ...stand, moeglich: false, grund: "Der Abgleich braucht ein Admin-Passwort." });
    render(GeraeteKarte);
    expect((await screen.findByTestId("geraete-grund")).textContent).toContain("Admin-Passwort");
    expect(screen.queryByRole("button", { name: "Jetzt abgleichen" })).toBeNull();
  });

  it("vergisst einen Fehler, sobald ein neuer Versuch läuft", async () => {
    let melde: (n: { von: string; inhalt: Geraeteansicht }) => void = () => {};
    vi.mocked(hoere).mockImplementation(((name: string, f: typeof melde) => {
      if (name === "geraete") melde = f;
      return Promise.resolve(() => {});
    }) as unknown as typeof hoere);
    vi.mocked(gleicheGeraeteAb).mockRejectedValue({ meldung: "Der Server antwortet nicht wie erwartet: Fehler 502" });
    render(GeraeteKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Jetzt abgleichen" }));
    expect(await screen.findByText(/Fehler 502/)).toBeTruthy();
    melde({ von: "app", inhalt: { ...stand, laeuft: true, problem: "Fehler 502", fertig: 40, gesamt: 1010 } });
    await waitFor(() => expect(screen.queryByText(/Fehler 502/)).toBeNull());
    melde({ von: "app", inhalt: { ...stand, problem: "Fehler 502" } });
    expect(await screen.findByText(/versucht es in etwa 2 Minuten von selbst wieder/)).toBeTruthy();
  });

  it("nennt, womit ein neues Gerät hereinkommt", async () => {
    render(GeraeteKarte);
    const k = await screen.findByTestId("geraete-kasten");
    expect(k.textContent).toContain("Admin-Passwort");
    expect(k.textContent).toContain("10 Notfall-Codes");
  });

  it("ohne Notfall-Codes im Kasten rät sie, die Codes einmal zu erneuern", async () => {
    vi.mocked(ladeGeraetestand).mockResolvedValue({ ...stand, kasten_codes: 0 });
    render(GeraeteKarte);
    expect((await screen.findByTestId("geraete-kasten")).textContent).toContain("erneuere die Notfall-Codes einmal");
  });

  it("zeigt beide Fassungen nebeneinander und übernimmt die gewählte", async () => {
    vi.mocked(ladeGeraetestand).mockResolvedValue({ ...stand, konflikte: 1 });
    vi.mocked(ladeGeraetekonflikte).mockResolvedValue([konflikt]);
    render(GeraeteKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Vergleichen" }));
    expect((screen.getByTestId("konflikt-hier") as HTMLTextAreaElement).value).toBe("Fassung vom Zweit-PC");
    expect((screen.getByTestId("konflikt-fern") as HTMLTextAreaElement).value).toBe("Fassung vom Haupt-PC");
    await fireEvent.click(screen.getByRole("button", { name: "Fassung vom anderen Gerät nehmen" }));
    await waitFor(() => expect(loeseGeraetekonflikt).toHaveBeenCalledWith("k1", "Fassung vom Haupt-PC"));
  });

  it("führt zusammen, was im linken Feld steht", async () => {
    vi.mocked(ladeGeraetestand).mockResolvedValue({ ...stand, konflikte: 1 });
    vi.mocked(ladeGeraetekonflikte).mockResolvedValue([konflikt]);
    render(GeraeteKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Vergleichen" }));
    const speichern = screen.getByRole("button", { name: "Zusammengeführt speichern" }) as HTMLButtonElement;
    expect(speichern.disabled).toBe(true);
    await fireEvent.input(screen.getByTestId("konflikt-hier"), { target: { value: "Beides zusammen" } });
    await fireEvent.click(speichern);
    await waitFor(() => expect(loeseGeraetekonflikt).toHaveBeenCalledWith("k1", "Beides zusammen"));
  });

  it("legt ältere Fassungen unter „Gesichertes“ ab und holt sie von dort zurück", async () => {
    vi.mocked(ladeGeraetestand).mockResolvedValue({ ...stand, ersetzt: 1 });
    vi.mocked(ladeGeraeteErsetzt).mockResolvedValue([{ id: "e1", pfad: "Testwelt/kalender.toml", ablage: "geraete/ersetzt/e1/kalender.toml", zeit: 1797854000, von_hier: true }]);
    const karte = render(GeraeteKarte);
    expect((await screen.findByTestId("geraete-aeltere")).textContent).toContain("Gesichertes");
    karte.unmount();
    render(GeraeteKarte, { teil: "aeltere" });
    expect((await screen.findByTestId("geraete-ersetzt")).textContent).toContain("Testwelt/kalender.toml");
    await fireEvent.click(screen.getByRole("button", { name: "Diese wieder nehmen" }));
    await waitFor(() => expect(holeGeraeteErsetztZurueck).toHaveBeenCalledWith("e1"));
  });
});
