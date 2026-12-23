// Abnahme Phase 3, Schritt 12b: Konten über den Server. Ein Spieler tritt
// mit einer Einladung bei, setzt sein Passwort per Mail zurück und sieht
// seine Geräte. Die Spielleitung bekommt einen Einladungslink und sieht, wie
// jedes Konto auf dem Server steht. Verlangt der Server eine neuere App,
// geht die Anmeldung nicht. Die Regeln selbst prüfen die Tests in Rust.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeKonten: vi.fn(),
  ladePaketstand: vi.fn(async () => ({ letztes: null, geaendert: 0, braucht_neues: false, moeglich: true })),
  ladeServerkonten: vi.fn(),
  ladeKontoEin: vi.fn(),
  loescheServerkonto: vi.fn(async () => null),
  richteSpielerordnerEin: vi.fn(),
  pruefeEinladung: vi.fn(),
  nimmEinladungAn: vi.fn(),
  ladeSpielerserver: vi.fn(async () => null),
  ladeGeraete: vi.fn(),
  meldeGeraeteAb: vi.fn(),
  benenneGeraetUm: vi.fn(),
  ladeEigenesKonto: vi.fn(async () => ({ name: "bena", anzeigename: "Bena", email: "bena@example.org", zweifaktor: false, rueckhol_codes: 0 })),
  istSpielleitung: vi.fn(async () => false),
  fordereResetmailAn: vi.fn(async () => {}),
  setzeMitMailcodeZurueck: vi.fn(),
  setzeSpielerpasswortZurueck: vi.fn(),
  meldeSpielerAn: vi.fn(),
  ladePflichtversion: vi.fn(async () => null),
  ladeUpdate: vi.fn(async () => ({ eigene: "0.3.1", neue: null, geprueft: null, beim_start: true, problem: null })),
}));

import {
  fordereResetmailAn,
  ladeGeraete,
  ladeKontoEin,
  ladeKonten,
  ladePflichtversion,
  ladeServerkonten,
  ladeSpielerserver,
  loescheServerkonto,
  meldeGeraeteAb,
  meldeSpielerAn,
  nimmEinladungAn,
  pruefeEinladung,
  setzeMitMailcodeZurueck,
  setzeSpielerpasswortZurueck,
  type Geraet,
  type Kontoansicht,
  type Schutz,
} from "../src/lib/kern";
import Anmeldung from "../src/rahmen/Anmeldung.svelte";
import MeinKontoKarte from "../src/ansichten/MeinKontoKarte.svelte";
import SpielerkontenKarte from "../src/ansichten/SpielerkontenKarte.svelte";
import Spielereinrichtung from "../src/ansichten/Spielereinrichtung.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const offen: Schutz = { eingerichtet: true, zweifaktor: false, verschluesselung: true, umstellung: false, notfallcodes: 10, gesperrt: false, problem: null };
const server = { adresse: "https://kaiserreich.test", name: "bena" };
const antwort = { schutz: { ...offen, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } }, rueckholcode_benutzt: false };

function zustand(schutz: Schutz | null) {
  const z = new Zustand();
  z.schutz = schutz;
  z.nachAnmeldung = vi.fn(async () => {});
  return z;
}

const geraet = (teil: Partial<Geraet>): Geraet => ({ kennung: "g1", name: "Windows-PC (20.12.2026)", erste: 1_797_700_000, letzter: 1_797_750_000, dieses: false, ...teil });

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeSpielerserver).mockResolvedValue(null);
  vi.mocked(ladePflichtversion).mockResolvedValue(null);
});

describe("Einladung beim ersten Start", () => {
  it("liest den Link, zeigt wem er gehört und richtet mit eigenem Passwort das Konto ein", async () => {
    const z = zustand(null);
    z.ort = { pfad: "C:\\Users\\Bena\\Documents\\Kaiserreich-Daten", art: "gewaehlt" } as never;
    vi.mocked(pruefeEinladung).mockResolvedValue({ name: "bena", anzeigename: "Bena" });
    vi.mocked(nimmEinladungAn).mockResolvedValue(antwort as never);
    render(MitKomponente, { zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig: () => {} } });

    const weiter = await screen.findByRole("button", { name: "Weiter" });
    expect((weiter as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Code oder Link"), { target: { value: "https://kaiserreich.test/einladung#ABCD-EFGH" } });
    await fireEvent.click(weiter);
    expect(pruefeEinladung).toHaveBeenCalledWith("https://kaiserreich.test/einladung#ABCD-EFGH");
    expect(await screen.findByText(/Die Einladung gehört/)).toBeTruthy();

    const einrichten = screen.getByRole("button", { name: "Konto einrichten" }) as HTMLButtonElement;
    await fireEvent.input(screen.getByLabelText("Dein Passwort (mindestens 8 Zeichen)"), { target: { value: "Mein Passwort 1" } });
    await fireEvent.input(screen.getByLabelText("Passwort wiederholen"), { target: { value: "Mein Passwort 2" } });
    expect(screen.getByText("Die beiden Passwörter sind nicht gleich.")).toBeTruthy();
    expect(einrichten.disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Passwort wiederholen"), { target: { value: "Mein Passwort 1" } });
    await fireEvent.click(einrichten);
    await waitFor(() => expect(nimmEinladungAn).toHaveBeenCalledWith("Mein Passwort 1"));
    expect(z.nachAnmeldung).toHaveBeenCalledWith(antwort);
  });

  it("zeigt die Absage des Servers, etwa für einen benutzten Link", async () => {
    const z = zustand(null);
    z.ort = { pfad: "C:\\Daten\\Kaiserreich-Daten", art: "gewaehlt" } as never;
    vi.mocked(pruefeEinladung).mockRejectedValue({ art: "code_benutzt", meldung: "Dieser Code wurde schon benutzt." });
    render(MitKomponente, { zustand: z, komponente: Spielereinrichtung, eigenschaften: { fertig: () => {} } });
    await fireEvent.input(await screen.findByLabelText("Code oder Link"), { target: { value: "ABCD" } });
    await fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
    expect(await screen.findByText(/schon benutzt/)).toBeTruthy();
    expect(nimmEinladungAn).not.toHaveBeenCalled();
  });
});

describe("Passwort vergessen per Mail", () => {
  it("schickt einen Code und setzt damit ein neues Passwort", async () => {
    vi.mocked(ladeSpielerserver).mockResolvedValue(server);
    vi.mocked(setzeMitMailcodeZurueck).mockResolvedValue(antwort as never);
    const z = zustand({ ...offen, gesperrt: true });
    render(MitKomponente, { zustand: z, komponente: Anmeldung });
    await fireEvent.input(await screen.findByLabelText("Spieler"), { target: { value: "bena" } });
    await fireEvent.click(screen.getByRole("button", { name: "Passwort vergessen" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Stattdessen Code per Mail schicken" }));
    await waitFor(() => expect(fordereResetmailAn).toHaveBeenCalledWith("bena"));
    expect(await screen.findByTestId("mail-hinweis")).toBeTruthy();

    await fireEvent.input(screen.getByLabelText("Code aus der Mail"), { target: { value: "WXYZ-1234" } });
    await fireEvent.input(screen.getByLabelText("Neues Passwort (mindestens 8 Zeichen)"), { target: { value: "Neues Passwort 2" } });
    await fireEvent.input(screen.getByLabelText("Neues Passwort wiederholen"), { target: { value: "Neues Passwort 2" } });
    await fireEvent.click(screen.getByRole("button", { name: "Neues Passwort setzen" }));
    await waitFor(() => expect(setzeMitMailcodeZurueck).toHaveBeenCalledWith("bena", "WXYZ-1234", null, "Neues Passwort 2"));
    expect(setzeSpielerpasswortZurueck).not.toHaveBeenCalled();
  });

  it("bietet ohne Server keine Mail an", async () => {
    render(MitKomponente, { zustand: zustand({ ...offen, gesperrt: true }), komponente: Anmeldung });
    await fireEvent.input(await screen.findByLabelText("Spieler"), { target: { value: "bena" } });
    await fireEvent.click(screen.getByRole("button", { name: "Passwort vergessen" }));
    await screen.findByLabelText("Rückhol-Code");
    expect(screen.queryByRole("button", { name: "Stattdessen Code per Mail schicken" })).toBeNull();
  });
});

describe("Pflicht-Update", () => {
  it("sperrt die Anmeldung und zeigt das Update, wenn der Server eine neuere App verlangt", async () => {
    vi.mocked(meldeSpielerAn).mockRejectedValue({ art: "update_noetig", meldung: "Bitte aktualisiere die App." });
    vi.mocked(ladePflichtversion).mockResolvedValueOnce(null).mockResolvedValue("0.4.0");
    render(MitKomponente, { zustand: zustand({ ...offen, gesperrt: true }), komponente: Anmeldung });
    await fireEvent.input(await screen.findByLabelText("Spieler"), { target: { value: "bena" } });
    await fireEvent.input(screen.getByLabelText("Passwort"), { target: { value: "Mein Passwort 1" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(await screen.findByText(/mindestens 0\.4\.0/)).toBeTruthy();
    expect(screen.getByTestId("pflicht-update")).toBeTruthy();
    expect((screen.getByRole("button", { name: "Anmelden" }) as HTMLButtonElement).disabled).toBe(true);
  });
});

describe("Meine Geräte", () => {
  it("zeigt die Geräte und meldet alle anderen ab", async () => {
    vi.mocked(ladeSpielerserver).mockResolvedValue(server);
    vi.mocked(ladeGeraete).mockResolvedValue([geraet({ kennung: "g1", dieses: true }), geraet({ kennung: "g2", name: "Laptop" })]);
    vi.mocked(meldeGeraeteAb).mockResolvedValue([geraet({ kennung: "g1", dieses: true })]);
    render(MitKomponente, { zustand: zustand(offen), komponente: MeinKontoKarte });
    const liste = await screen.findByTestId("geraete");
    expect(liste.textContent).toContain("(dieses Gerät)");
    expect(liste.textContent).toContain("Laptop");
    // Das eigene Gerät lässt sich nicht einzeln abmelden, nur das andere.
    expect(screen.getAllByRole("button", { name: "Abmelden" })).toHaveLength(1);
    await fireEvent.click(screen.getByRole("button", { name: "Überall sonst abmelden" }));
    await waitFor(() => expect(meldeGeraeteAb).toHaveBeenCalledWith(null));
    expect(await screen.findByText("Alle anderen Geräte sind abgemeldet.")).toBeTruthy();
    expect(screen.queryByText("Laptop")).toBeNull();
  });
});

describe("Einladungen der Spielleitung", () => {
  const konto: Kontoansicht = {
    kennung: "konto00001",
    name: "bena",
    anzeigename: "Bena",
    gruppen: [],
    status: "aktiv",
    zweifaktor: false,
    rueckhol_codes: 0,
    email: false,
    letzte_anmeldung: null,
    startkennwort_bis: null,
    geloescht: null,
  } as never;

  it("zeigt den Stand auf dem Server und einen neuen Einladungslink", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [konto], gruppen: [], spielleitung: null } as never);
    vi.mocked(ladeServerkonten).mockResolvedValue({
      konten: [{ kennung: "konto00001", status: "aktiv", zweifaktor: false, email: true, letzte_anmeldung: 1_797_750_000, einladung_bis: null, geraete: [geraet({})], resetfach: true }],
      mindestversion: "0.3.1",
    });
    vi.mocked(ladeKontoEin).mockResolvedValue({
      konto,
      startkennwort: "ABCD-EFGH-IJKL-MNOP",
      link: "https://kaiserreich.test/einladung#ABCD-EFGH-IJKL-MNOP",
      auf_server: true,
    } as never);
    render(MitKomponente, { zustand: zustand(offen), komponente: SpielerkontenKarte });
    const stand = await screen.findByTestId("serverstand");
    expect(stand.textContent).toContain("angemeldet");
    expect(stand.textContent).toContain("1 Gerät");
    await fireEvent.click(screen.getByRole("button", { name: "Neuer Einladungslink" }));
    expect((await screen.findByTestId("einladungslink")).textContent).toBe("https://kaiserreich.test/einladung#ABCD-EFGH-IJKL-MNOP");
    expect(screen.queryByText(/noch nicht auf dem Server/)).toBeNull();
  });

  it("zeigt Konten, die nur der Server kennt, und löscht sie erst nach Rückfrage", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [], spielleitung: null } as never);
    const nurDort = { kennung: "konto00009", name: "cora", anzeigename: "Cora", fehlt_seit: 1_797_750_000, status: "ruht", zweifaktor: false, email: false, letzte_anmeldung: null, einladung_bis: null, geraete: [], resetfach: false };
    vi.mocked(ladeServerkonten).mockResolvedValue({ konten: [nurDort], mindestversion: null, kennt_geloeschte: true });
    render(MitKomponente, { zustand: zustand(offen), komponente: SpielerkontenKarte });
    expect((await screen.findByTestId("nur-server")).textContent).toContain("Cora");
    await fireEvent.click(screen.getByText("Vom Server löschen"));
    expect(loescheServerkonto).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Endgültig löschen" }));
    await waitFor(() => expect(loescheServerkonto).toHaveBeenCalledWith("konto00009"));
  });

  it("warnt, wenn der Server die Einladung noch nicht kennt", async () => {
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [konto], gruppen: [], spielleitung: null } as never);
    vi.mocked(ladeServerkonten).mockResolvedValue({ konten: [], mindestversion: null });
    vi.mocked(ladeKontoEin).mockResolvedValue({ konto, startkennwort: "X", link: "https://kaiserreich.test/einladung#X", auf_server: false } as never);
    render(MitKomponente, { zustand: zustand(offen), komponente: SpielerkontenKarte });
    expect((await screen.findByTestId("serverstand")).textContent).toContain("noch nicht dort");
    await fireEvent.click(screen.getByRole("button", { name: "Neuer Einladungslink" }));
    expect(await screen.findByText(/noch nicht auf dem Server/)).toBeTruthy();
  });
});
