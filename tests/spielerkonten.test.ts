// Abnahme Phase 3, Schritt 8 und 9: Spielerkonten. Die Anmeldeseite hat ein
// Formular „Spieler und Passwort“ für alle; der Name der Spielleitung meldet
// die Spielleitung an. Mit dem
// Startkennwort wählt ein Spieler sein eigenes Passwort. Die Spielleitung
// verwaltet die Konten unter Einstellungen › Spielerkonten, ein Spieler
// sieht nur sein eigenes Konto.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  meldeAn: vi.fn(),
  istSpielleitung: vi.fn(async (name: string) => name.trim() === "" || name.trim() === "linus"),
  meldeGemerktAn: vi.fn(),
  meldeSpielerAn: vi.fn(),
  setzeSpielerpasswortZurueck: vi.fn(),
  ladeKonten: vi.fn(),
  legeKontoAn: vi.fn(),
  aendereKonto: vi.fn(async () => {}),
  setzeKontoZurueck: vi.fn(),
  sperreKonto: vi.fn(async () => {}),
  loescheKonto: vi.fn(async () => {}),
  legeGruppeAn: vi.fn(),
  benenneSpielleitung: vi.fn(async () => {}),
  setzeSpielleitungsgruppen: vi.fn(async () => {}),
  ladeEigenesKonto: vi.fn(async () => ({ name: "bena", anzeigename: "Bena", email: null, zweifaktor: false, rueckhol_codes: 0 })),
  setzeSpielerEmail: vi.fn(),
}));

import {
  aendereKonto,
  benenneSpielleitung,
  ladeKonten,
  legeKontoAn,
  meldeAn,
  meldeGemerktAn,
  meldeSpielerAn,
  setzeKontoZurueck,
  setzeSpielerEmail,
  sperreKonto,
  type Kontoansicht,
  type Schutz,
} from "../src/lib/kern";
import SpielerkontenKarte from "../src/ansichten/SpielerkontenKarte.svelte";
import Anmeldung from "../src/rahmen/Anmeldung.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitZustand from "./hilfen/MitZustand.svelte";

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

function zustand(schutz: Schutz | null = gesperrt) {
  const z = new Zustand();
  z.schutz = schutz;
  z.nachAnmeldung = vi.fn(async () => {});
  return z;
}

const feld = (name: string | RegExp) => screen.getByLabelText(name) as HTMLInputElement;
const tippe = (name: string | RegExp, wert: string) => fireEvent.input(feld(name), { target: { value: wert } });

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
  };
}

beforeEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
});

describe("Anmeldeseite", () => {
  it("zeigt ein Formular für alle, ohne „Als Admin anmelden“, und erkennt die Spielleitung am Namen", async () => {
    const { unmount } = render(MitKomponente, { zustand: zustand(), komponente: Anmeldung });
    expect(feld("Spieler")).toBeTruthy();
    expect(feld("Passwort")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Als Admin anmelden" }), "der Umschalter ist weg").toBeNull();
    expect(screen.queryByLabelText("Admin-Passwort")).toBeNull();
    vi.mocked(meldeAn).mockResolvedValue({ schutz: { ...gesperrt, gesperrt: false }, notfallcode_benutzt: false });
    await tippe("Spieler", "linus");
    await tippe("Passwort", "ein langes Passwort");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await waitFor(() => expect(meldeAn).toHaveBeenCalledWith("ein langes Passwort", null, false));
    expect(meldeSpielerAn, "der Name der Spielleitung meldet nie einen Spieler an").not.toHaveBeenCalled();
    unmount();

    // Ein Spielername geht an die Spieleranmeldung, nie an die Spielleitung.
    render(MitKomponente, { zustand: zustand(), komponente: Anmeldung });
    expect(feld("Spieler").value, "der zuletzt benutzte Name steht schon da").toBe("linus");
    vi.mocked(meldeSpielerAn).mockResolvedValue({ schutz: { ...gesperrt, gesperrt: false }, rueckholcode_benutzt: false });
    await tippe("Spieler", "bena");
    await tippe("Passwort", "Mein Passwort 1");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await waitFor(() => expect(meldeSpielerAn).toHaveBeenCalledWith("bena", "Mein Passwort 1", null, null, false));
    expect(meldeAn).toHaveBeenCalledTimes(1);
  });

  it("verrät bei falschem Passwort nicht, ob der Name der Spielleitung gehört", async () => {
    render(MitKomponente, { zustand: zustand(), komponente: Anmeldung });
    vi.mocked(meldeAn).mockRejectedValueOnce({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." });
    await tippe("Spieler", "linus");
    await tippe("Passwort", "falsch");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    const leitung = (await screen.findByRole("alert")).textContent;
    vi.mocked(meldeSpielerAn).mockRejectedValueOnce({ art: "falsches_passwort", meldung: "Spielername oder Passwort stimmen nicht." });
    await tippe("Spieler", "bena");
    await tippe("Passwort", "falsch");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await waitFor(() => expect(meldeSpielerAn).toHaveBeenCalled());
    expect(screen.getByRole("alert").textContent).toBe(leitung);
  });

  it("zeigt die Anmeldung auch mit „Angemeldet bleiben“, und ein Klick genügt", async () => {
    const z = zustand({ ...gesperrt, gemerkt: "linus" });
    render(MitKomponente, { zustand: z, komponente: Anmeldung });
    expect(screen.getByRole("heading", { name: "Willkommen zurück, linus" })).toBeTruthy();
    expect(screen.queryByLabelText("Passwort"), "das Passwort ist nicht gespeichert und wird nicht gefragt").toBeNull();
    expect(z.nachAnmeldung, "von selbst geht nichts auf").not.toHaveBeenCalled();
    vi.mocked(meldeGemerktAn).mockResolvedValue({ schutz: { ...gesperrt, gesperrt: false }, notfallcode_benutzt: false });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await waitFor(() => expect(z.nachAnmeldung).toHaveBeenCalled());
    expect(meldeGemerktAn).toHaveBeenCalledTimes(1);
    expect(meldeAn).not.toHaveBeenCalled();
  });

  it("bietet bei gemerkter Anmeldung auch das Passwort an und fällt darauf zurück, wenn sie nicht mehr gilt", async () => {
    render(MitKomponente, { zustand: zustand({ ...gesperrt, gemerkt: "bena" }), komponente: Anmeldung });
    vi.mocked(meldeGemerktAn).mockRejectedValueOnce({ art: "nicht_angemeldet", meldung: "" });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect((await screen.findByRole("alert")).textContent).toContain("gilt nicht mehr");
    expect(feld("Passwort")).toBeTruthy();
  });

  it("lässt mit dem Startkennwort ein eigenes Passwort wählen", async () => {
    const z = zustand();
    render(MitKomponente, { zustand: z, komponente: Anmeldung });
    vi.mocked(meldeSpielerAn).mockRejectedValueOnce({ art: "neues_passwort_noetig", meldung: "Bitte wähle jetzt ein eigenes Passwort." });
    await tippe("Spieler", "bena");
    await tippe("Passwort", "ABCD-EFGH-JKMN-PQRS");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(await screen.findByRole("heading", { name: "Eigenes Passwort wählen" })).toBeTruthy();
    expect(meldeSpielerAn).toHaveBeenLastCalledWith("bena", "ABCD-EFGH-JKMN-PQRS", null, null, false);

    const setzen = screen.getByRole("button", { name: "Passwort setzen und anmelden" }) as HTMLButtonElement;
    await tippe("Neues Passwort (mindestens 8 Zeichen)", "kurz");
    expect(setzen.disabled, "zu kurz").toBe(true);
    await tippe("Neues Passwort (mindestens 8 Zeichen)", "Mein Passwort 1");
    await tippe("Neues Passwort wiederholen", "Mein Passwort 2");
    expect(screen.getByRole("status").textContent).toContain("stimmen noch nicht überein");
    expect(setzen.disabled).toBe(true);
    await tippe("Neues Passwort wiederholen", "Mein Passwort 1");
    vi.mocked(meldeSpielerAn).mockResolvedValueOnce({ schutz: { ...gesperrt, gesperrt: false, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } }, rueckholcode_benutzt: false });
    await fireEvent.click(setzen);
    await waitFor(() => expect(z.nachAnmeldung).toHaveBeenCalled());
    expect(meldeSpielerAn).toHaveBeenLastCalledWith("bena", "ABCD-EFGH-JKMN-PQRS", null, "Mein Passwort 1", false);
  });

  it("verlangt den Code der Authenticator-App erst, wenn der Kern ihn braucht", async () => {
    render(MitKomponente, { zustand: zustand(), komponente: Anmeldung });
    expect(screen.queryByLabelText("Code aus der Authenticator-App")).toBeNull();
    vi.mocked(meldeSpielerAn).mockRejectedValueOnce({ art: "code_noetig", meldung: "" });
    await tippe("Spieler", "bena");
    await tippe("Passwort", "Mein Passwort 1");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect((await screen.findByRole("alert")).textContent).toContain("Code aus deiner Authenticator-App");
    expect(feld("Code aus der Authenticator-App")).toBeTruthy();
    vi.mocked(meldeSpielerAn).mockRejectedValueOnce({ art: "konto_gesperrt", meldung: "Dieses Spielerkonto ist gesperrt. Wende dich an die Spielleitung." });
    await tippe("Passwort", "Mein Passwort 1");
    await tippe("Code aus der Authenticator-App", "123456");
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(meldeSpielerAn).toHaveBeenLastCalledWith("bena", "Mein Passwort 1", "123456", null, false);
    await waitFor(() => expect(screen.getByRole("alert").textContent).toContain("gesperrt"));
  });
});

describe("Kontenübersicht der Spielleitung", () => {
  const admin = () => zustand({ ...gesperrt, gesperrt: false });

  it("speichert den Anzeigenamen auch ohne neuen Spielernamen (0.4.9)", async () => {
    const leitung = { kennung: null, name: "admin", anzeigename: "Spielleitung", eigener_name: false, gruppen: [] };
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [], spielleitung: leitung } as never);
    render(MitKomponente, { zustand: admin(), komponente: SpielerkontenKarte });
    const form = (await screen.findByLabelText(/bisher „admin“/)).closest("form")!;
    // Ohne Eingabe ändert sich am Namen nichts.
    await fireEvent.submit(form);
    await screen.findByText("Dein Konto ist gespeichert.");
    expect(benenneSpielleitung).not.toHaveBeenCalled();
    await fireEvent.input(within(form).getByLabelText("Anzeigename (frei)"), { target: { value: "Die Erzählerin" } });
    await fireEvent.submit(form);
    await waitFor(() => expect(benenneSpielleitung).toHaveBeenCalledWith("admin", "Die Erzählerin"));
  });

  it("ändert an einem Konto nur, was hier geändert wurde (0.5.1)", async () => {
    const gruppen = [{ kennung: "gruppe0001", name: "Runde Dienstag" }, { kennung: "gruppe0002", name: "Eingeweihte" }, { kennung: "gruppe0003", name: "Neulinge" }];
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [konto({ gruppen: ["gruppe0001", "gruppe0002"] })], gruppen } as never);
    render(MitKomponente, { zustand: admin(), komponente: SpielerkontenKarte });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    const form = within(screen.getByRole("group", { name: "Konto bearbeiten" }));
    await fireEvent.click(form.getByRole("checkbox", { name: "Neulinge" }));
    // Ein anderes Fenster nimmt den Spieler inzwischen aus einer Gruppe und nennt ihn anders.
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [konto({ anzeigename: "Bena II", gruppen: ["gruppe0001"] })], gruppen } as never);
    await fireEvent.click(form.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(aendereKonto).toHaveBeenCalledWith("konto00001", "Bena II", ["gruppe0001", "gruppe0003"]));
  });

  it("legt ein Konto an und zeigt das Startkennwort genau einmal", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [{ kennung: "gruppe0001", name: "Runde Dienstag" }] });
    render(MitKomponente, { zustand: admin(), komponente: SpielerkontenKarte });
    expect(await screen.findByText("Noch kein Spielerkonto angelegt.")).toBeTruthy();
    vi.mocked(legeKontoAn).mockResolvedValue({ konto: konto({ status: "wartet" }), startkennwort: "ABCD-EFGH-JKMN-PQRS" });
    await tippe(/Spielername/, "bena");
    await fireEvent.click(screen.getByRole("checkbox", { name: "Runde Dienstag" }));
    await fireEvent.click(screen.getByRole("button", { name: "Konto anlegen" }));
    expect((await screen.findByTestId("startkennwort")).textContent).toBe("ABCD-EFGH-JKMN-PQRS");
    expect(legeKontoAn).toHaveBeenCalledWith("bena", "", ["gruppe0001"]);
    await fireEvent.click(screen.getByRole("button", { name: "Ich habe es weitergegeben" }));
    expect(screen.queryByTestId("startkennwort"), "danach ist es nirgends mehr zu sehen").toBeNull();
  });

  it("zeigt je Konto Status, Zwei-Faktor, E-Mail und letzte Anmeldung und setzt erst nach Rückfrage zurück", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({
      konten: [konto({ zweifaktor: true, rueckhol_codes: 7, email: true, letzte_anmeldung: 1_800_000_000 }), konto({ kennung: "konto00002", name: "carl", anzeigename: "Carl", status: "gesperrt" })],
      gruppen: [],
    });
    render(MitKomponente, { zustand: admin(), komponente: SpielerkontenKarte });
    const bena = await screen.findByRole("listitem", { name: /Bena/ });
    expect(within(bena).getByText("an (7 Rückhol-Codes)")).toBeTruthy();
    expect(within(bena).getByText("hinterlegt")).toBeTruthy();
    expect(within(bena).getByText("aktiv")).toBeTruthy();
    const carl = screen.getByRole("listitem", { name: /Carl/ });
    await fireEvent.click(within(carl).getByRole("button", { name: "Entsperren" }));
    expect(sperreKonto).toHaveBeenCalledWith("konto00002", false);

    await fireEvent.click(within(bena).getByRole("button", { name: "Passwort zurücksetzen" }));
    expect(setzeKontoZurueck, "erst nach der Rückfrage").not.toHaveBeenCalled();
    const frage = screen.getByRole("alertdialog");
    expect(frage.textContent).toContain("Authenticator-App");
    vi.mocked(setzeKontoZurueck).mockResolvedValue({ konto: konto({ status: "wartet" }), startkennwort: "WXYZ-WXYZ-WXYZ-WXYZ" });
    await fireEvent.click(within(frage).getByRole("button", { name: "Zurücksetzen" }));
    expect(setzeKontoZurueck).toHaveBeenCalledWith("konto00001");
    expect((await screen.findByTestId("startkennwort")).textContent).toBe("WXYZ-WXYZ-WXYZ-WXYZ");
  });
});

describe("Einstellungen je Rolle", () => {
  it("zeigt der Spielleitung die Spielerkonten und einem Spieler nur sein eigenes Konto", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [] });
    const admin = new Zustand();
    admin.ansicht = "arbeit";
    const { unmount } = render(MitZustand, { zustand: admin });
    let kategorien = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    expect(kategorien.getByRole("button", { name: "Spieler" })).toBeTruthy();
    expect(kategorien.queryByRole("button", { name: "Mein Konto" })).toBeNull();
    unmount();

    const spieler = new Zustand();
    spieler.ansicht = "arbeit";
    spieler.schutz = { ...gesperrt, gesperrt: false, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } };
    expect(spieler.rolle).toBe("spieler");
    expect(spieler.darfVerwalten).toBe(false);
    render(MitZustand, { zustand: spieler });
    kategorien = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    expect(kategorien.getByRole("button", { name: "Mein Konto" })).toBeTruthy();
    // Schritt 14: Der Server verlangt die Version der Spielleitung, also aktualisiert der Spieler selbst.
    expect(kategorien.getByRole("button", { name: "Über die App" })).toBeTruthy();
    for (const zu of ["Spieler", "Sicherheit", "Sicherung und Daten", "Server und Geräte", "Tastenkürzel"]) {
      expect(kategorien.queryByRole("button", { name: zu }), zu).toBeNull();
    }
    expect(await screen.findByText(/Angemeldet als/)).toBeTruthy();
    vi.mocked(setzeSpielerEmail).mockResolvedValue({ name: "bena", anzeigename: "Bena", email: "bena@example.org", zweifaktor: false, rueckhol_codes: 0 });
    await tippe("Deine E-Mail-Adresse", "bena@example.org");
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    expect(setzeSpielerEmail).toHaveBeenCalledWith("bena@example.org");
  });
});
