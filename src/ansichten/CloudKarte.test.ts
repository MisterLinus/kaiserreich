import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeCloudstand: vi.fn(),
  stelleCloudEin: vi.fn(),
  gleicheCloudAb: vi.fn(),
  ladeCloudkonten: vi.fn(),
  ladeKonten: vi.fn(),
  ladeArtikelansicht: vi.fn(),
}));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ flaeche: { zeige: vi.fn() } }) }));

import CloudKarte from "./CloudKarte.svelte";
import SpielercloudKarte from "./SpielercloudKarte.svelte";
import SpielernotizenArtikel from "./SpielernotizenArtikel.svelte";
import { ladeCloudkonten, ladeCloudstand, ladeKonten, stelleCloudEin, type Cloudansicht, type Kontoansicht, type Spielercloud } from "../lib/kern";

const spieler: Cloudansicht = {
  moeglich: true,
  spielleitung: false,
  aus: false,
  verschluesselt: false,
  verschluesselung_moeglich: true,
  private_dabei: false,
  zuletzt: 1797854000,
  problem: null,
  laeuft: false,
};

const notiz = (id: string, artikel: string, text: string) => ({ id, artikel, text, fuer_admin: true, geaendert: "2026-12-21T11:00:00Z" });
const bena: Spielercloud = {
  aus: false,
  verschluesselt: true,
  geaendert: 1797854000,
  groesse: 100,
  feed: [
    { zeit: 1797854000, art: "notiz", anzahl: 1 },
    { zeit: 1797853000, art: "anmeldung", anzahl: 2 },
    { zeit: 1797852000, art: "wiki", anzahl: 1 },
  ],
  notizen: [{ bereich: "b1", notiz: notiz("n1", "hafen0001", "Frage zur Brücke") }],
};
const konto = { kennung: "bena0001", anzeigename: "Bena", name: "bena" } as Kontoansicht;

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(ladeCloudstand).mockResolvedValue(spieler);
});

describe("Persönliche Cloud (Schritt 12e)", () => {
  it("zeigt ohne Server oder Anmeldung nichts", async () => {
    vi.mocked(ladeCloudstand).mockResolvedValue({ ...spieler, moeglich: false });
    const { container } = render(CloudKarte);
    await new Promise((r) => setTimeout(r, 20));
    expect(container.textContent?.trim()).toBe("");
  });

  it("behauptet kein Löschen, solange der Server nichts davon weiß", async () => {
    vi.mocked(ladeCloudstand).mockResolvedValue({ ...spieler, aus: true, aus_offen: true });
    render(CloudKarte);
    const text = (await screen.findByTestId("cloud-erklaerung")).textContent ?? "";
    expect(text).toContain("löscht er bei der nächsten Verbindung");
    expect(text).not.toContain("ist dort gelöscht");
  });

  it("ist ab Werk an und unverschlüsselt; Verschlüsselung nimmt „Nur für mich“ mit", async () => {
    render(CloudKarte);
    const cloud = await screen.findByRole("switch", { name: /Cloud nutzen/ });
    expect((cloud as HTMLInputElement).checked).toBe(true);
    expect(screen.getByTestId("cloud-erklaerung").textContent).toContain("„Nur für mich“ bleiben dann auf diesem Gerät");
    vi.mocked(stelleCloudEin).mockResolvedValue({ ...spieler, verschluesselt: true, private_dabei: true });
    await fireEvent.click(screen.getByRole("switch", { name: /Verschlüsselung/ }));
    expect(stelleCloudEin).toHaveBeenCalledWith(false, true);
    await waitFor(() => expect(screen.getByTestId("cloud-erklaerung").textContent).toContain("Der Server kann nichts davon lesen"));
  });

  it("sagt, wenn „Nur für mich“ erst nach einer Anmeldung mit Passwort mitgehen", async () => {
    vi.mocked(ladeCloudstand).mockResolvedValue({ ...spieler, verschluesselt: true, private_dabei: false });
    render(CloudKarte);
    const text = (await screen.findByTestId("cloud-erklaerung")).textContent ?? "";
    expect(text).toContain("bleiben gerade auf diesem Gerät");
    expect(text).not.toContain("reisen mit, mit einem eigenen Schlüssel");
  });

  it("ausgeschaltet sagt sie, dass außer der Anmeldung nichts den PC verlässt", async () => {
    render(CloudKarte);
    vi.mocked(stelleCloudEin).mockResolvedValue({ ...spieler, aus: true });
    await fireEvent.click(await screen.findByRole("switch", { name: /Cloud nutzen/ }));
    expect(stelleCloudEin).toHaveBeenCalledWith(true, false);
    await waitFor(() => expect(screen.getByTestId("cloud-erklaerung").textContent).toContain("Außer der Anmeldung verlässt nichts diesen PC"));
    expect(screen.queryByRole("switch", { name: /Verschlüsselung/ })).toBeNull();
  });

  it("zeigt der Spielleitung den Feed ohne Inhalt und die Notizen an sie", async () => {
    render(SpielercloudKarte, { konten: [konto], cloud: { bena0001: bena } });
    const feed = screen.getByTestId("feed");
    expect(feed.textContent).toContain("Bena hat eine Notiz für dich geschrieben");
    expect(feed.textContent).toContain("hat sich angemeldet");
    expect(feed.textContent).not.toContain("×");
    expect(feed.textContent).toContain("hat den neuen Wiki-Stand geholt");
    expect(feed.textContent, "kein Inhalt im Feed").not.toContain("Brücke");
    expect(screen.getByTestId("spielernotizen").textContent).toContain("Frage zur Brücke");
  });

  it("nennt dieselbe Nachricht höchstens einmal je Stunde, neue Notizen immer (0.5.8)", () => {
    const t = 1_800_000_000;
    const zeile = (art: string, minuten: number) => ({ art, zeit: t + minuten * 60, anzahl: 17 });
    const feed = [zeile("anmeldung", 0), zeile("anmeldung", 31), zeile("anmeldung", 62), zeile("wiki", 61), zeile("notiz", 60), zeile("notiz", 62)];
    render(SpielercloudKarte, { konten: [konto], cloud: { bena0001: { ...bena, feed } } } as never);
    const text = screen.getByTestId("feed").textContent!;
    expect(text.match(/hat sich angemeldet/g)).toHaveLength(2);
    expect(text.match(/Wiki-Stand geholt/g)).toHaveLength(1);
    expect(text.match(/Notizen für dich geschrieben/g)).toHaveLength(2);
  });

  it("zeigt im Artikel die Notizen der Spieler zu genau diesem Artikel", async () => {
    vi.mocked(ladeCloudkonten).mockResolvedValue({
      konten: { bena0001: { ...bena, notizen: [...bena.notizen, { bereich: "b1", notiz: notiz("n2", "anderer01", "Woanders") }] } },
      problem: null,
    });
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [konto] } as never);
    render(SpielernotizenArtikel, { bereich: "b1", kennung: "hafen0001" });
    const teil = await screen.findByTestId("notizen-der-spieler");
    await waitFor(() => expect(teil.textContent).toContain("Bena"));
    expect(teil.textContent).toContain("Frage zur Brücke");
    expect(teil.textContent).not.toContain("Woanders");
  });
});
