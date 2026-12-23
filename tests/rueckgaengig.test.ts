// Rückgängig im Editor, im Stammbaum und im Historikbaum. Der Kern ist hier
// nachgebildet: Er räumt beim Speichern auf wie der echte. Alles ist erfunden.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Baumansicht, Entwurf, Historikansicht, Historikbaum, Stammbaum } from "../src/lib/kern";

const datei = vi.hoisted(() => ({ stamm: {} as unknown, historik: {} as unknown }));

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  dateiUrl: (pfad: string) => `medien://${pfad}`,
  ladeWikiuebersicht: vi.fn(async () => ({ kategorien: [], ohne_kategorie: 0, gesamt: 0, staende: [], unlesbar: 0, kalender: [], standardkalender: null })),
  ladeStammbaum: vi.fn(async () => stammansicht()),
  speichereStammbaum: vi.fn(async (_b: string, _k: string, b: Stammbaum) => void (datei.stamm = raeumeStammbaumAuf(b))),
  ladeHistorikbaum: vi.fn(async () => historikansicht()),
  speichereHistorikbaum: vi.fn(async (_b: string, _k: string, b: Historikbaum) => void (datei.historik = raeumeHistorikAuf(b))),
  ladeEntwurf: vi.fn(async () => structuredClone(entwurf)),
  speichereEntwurf: vi.fn(),
  holeEntwurf: vi.fn(async () => null),
  merkeEntwurf: vi.fn(async () => {}),
  ladeBasis: vi.fn(async () => "b0"),
  ladeFormular: vi.fn(async () => ({ felder: [], staende: [] })),
  ladeVorschau: vi.fn(async (_id: string, texte: string[]) => texte.map((t) => `<p>${t}</p>`)),
  ladeVorschlaege: vi.fn(async () => ({ vorschlaege: [], html: {} })),
}));

import { speichereEntwurf } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

/** Lässt leere Angaben weg und ordnet die Felder wie der Kern. */
function ohneLeeres(x: object, ordnung: string[]): Record<string, unknown> {
  const roh = x as Record<string, unknown>;
  return Object.fromEntries(ordnung.filter((k) => roh[k] !== null && roh[k] !== undefined && roh[k] !== false).map((k) => [k, roh[k]]));
}

function raeumeStammbaumAuf(b: Stammbaum) {
  const da = new Set((b.personen ?? []).map((p) => p.id));
  return structuredClone({
    ...ohneLeeres({ ...b, oberhaupt: b.oberhaupt && da.has(b.oberhaupt) ? b.oberhaupt : null }, ["rahmen", "oberhaupt", "einrasten_aus"]),
    personen: (b.personen ?? []).map((p) => ohneLeeres(p, ["id", "name", "rahmen", "x", "y"])),
    linien: (b.linien ?? []).filter((l) => da.has(l.von) && da.has(l.nach)).map((l) => ohneLeeres(l, ["von", "art", "nach", "name", "sicht"])),
    weiter: (b.weiter ?? []).filter((w) => w.personen.every((p) => da.has(p))),
  });
}

function stammansicht(): Baumansicht {
  const roh = structuredClone(datei.stamm) as Stammbaum;
  return {
    kennung: "baum00001",
    titel: "Stammbaum",
    roh,
    familie: null,
    personen: (roh.personen ?? []).map((p) => ({ id: p.id, titel: p.name ?? "Anna", platzhalter: !!p.name, artikel: null, rahmen: "r", eigener_rahmen: null, x: p.x, y: p.y, symbole: [] })),
    linien: [],
    arten: [],
    verweise: [],
    baeume: [],
  };
}

function raeumeHistorikAuf(b: Historikbaum) {
  return structuredClone({
    zeilen: (b.zeilen ?? []).map((z) => ohneLeeres(z, ["id", "artikel", "name", "unter", "farbe", "von", "bis", "reihe"])),
    ...ohneLeeres(b, ["lebensdaten_aus", "einrasten_aus", "kalender", "anfang", "ende"]),
  });
}

function historikansicht(): Historikansicht {
  const roh = structuredClone(datei.historik) as Historikbaum;
  return {
    kennung: "hist00001",
    titel: "Länder",
    roh,
    kalender: null,
    jahreslaenge: 400,
    zeilen: (roh.zeilen ?? []).map((z, i) => ({
      id: z.id,
      ebene: 0,
      unter: null,
      titel: z.name ?? "Balken",
      artikel: null,
      farbe: z.farbe ?? null,
      von: z.von ?? null,
      bis: z.bis ?? null,
      offen: false,
      zeit_text: "",
      artikel_von: null,
      artikel_bis: null,
      marken: [],
      eintraege: [],
      reihe: z.reihe ?? i,
      fehlt: false,
      nur_spielleitung: false,
    })),
    jahre: Array.from({ length: 18 }, (_, i) => ({ tag: (i - 3) * 400, jahr: i - 2, text: `${i - 2}` })),
    gegenwart: 5000,
    von: -1000,
    bis: 6000,
    anfang_text: null,
    ende_text: null,
  } as unknown as Historikansicht;
}

const entwurf = {
  kennung: "anna00001",
  basis: "b0",
  titel: "Alt",
  typ: "lebewesen",
  unter: null,
  uebergeordnet: null,
  nur_spielleitung: false,
  stand: null,
  tags: [],
  bild: null,
  von: null,
  bis: null,
  kalender: null,
  felder: [],
  karten: [],
  absaetze: [{ id: null, text: "Anna mahlt Korn.", nur_spielleitung: false }],
  quelltext: null,
  namen: {},
} as unknown as Entwurf;

function zustand() {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  return z;
}

beforeEach(() => vi.clearAllMocks());

describe("Rückgängig im Stammbaum", () => {
  const anfang = {
    rahmen: "r",
    oberhaupt: "platz-mutter",
    personen: [
      { id: "anna00001", x: 0, y: 0 },
      { id: "platz-mutter", name: "Mutter", x: 0, y: -200 },
    ],
    linien: [{ von: "anna00001", art: "kind", nach: "platz-mutter", sicht: "spielleiter" }],
    weiter: [{ personen: ["platz-mutter"], baum: "baum00002" }],
  };

  it("bringt einen Platzhalter mit Linie, Verweis-Pfeil und Oberhaupt zurück", async () => {
    datei.stamm = structuredClone(anfang);
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Mutter: Rahmen, Linien und mehr" }));
    await fireEvent.click(screen.getByRole("button", { name: "Aus dem Baum nehmen" }));
    await waitFor(() => expect((datei.stamm as Stammbaum).linien).toEqual([]));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    await z.verlauf.zurueck();
    expect(datei.stamm).toEqual(anfang);
    await z.verlauf.wieder();
    expect((datei.stamm as Stammbaum).personen?.map((p) => p.id)).toEqual(["anna00001"]);
  });

  it("nimmt das Einschalten des Einrastens zurück", async () => {
    datei.stamm = { ...structuredClone(anfang), einrasten_aus: true };
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await screen.findByText("Mutter");
    await fireEvent.click(await screen.findByRole("button", { name: "Einrasten einschalten" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    expect((datei.stamm as Stammbaum).einrasten_aus).toBeUndefined();
    await z.verlauf.zurueck();
    expect((datei.stamm as Stammbaum).einrasten_aus).toBe(true);
  });

  it("lässt stehen, was inzwischen woanders dazukam", async () => {
    datei.stamm = structuredClone(anfang);
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await screen.findByText("Mutter");
    // Ein anderes Fenster ergänzt den Baum, diese Seite zeigt noch den alten Stand.
    const ergaenzt = {
      ...structuredClone(anfang),
      personen: [...anfang.personen, { id: "platz-vater", name: "Vater", x: 200, y: -200 }],
      linien: [...anfang.linien, { von: "anna00001", art: "kind", nach: "platz-vater" }],
      weiter: [...anfang.weiter, { personen: ["platz-vater"], baum: "baum00003" }],
    };
    datei.stamm = structuredClone(ergaenzt);
    await fireEvent.click(screen.getByRole("button", { name: "Mutter: Rahmen, Linien und mehr" }));
    await fireEvent.click(screen.getByRole("button", { name: "Aus dem Baum nehmen" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    const ohneMutter = structuredClone(datei.stamm) as Stammbaum;
    expect(ohneMutter.personen?.map((p) => p.id)).toEqual(["anna00001", "platz-vater"]);
    expect(ohneMutter.linien).toEqual([ergaenzt.linien[1]]);

    await z.verlauf.zurueck();
    const nachOrdnung = (b: Stammbaum) => ({ ...b, personen: [...(b.personen ?? [])].sort((a, c) => a.id.localeCompare(c.id)), linien: [...(b.linien ?? [])].sort((a, c) => a.nach.localeCompare(c.nach)) });
    expect(nachOrdnung(datei.stamm as Stammbaum)).toEqual(nachOrdnung(ergaenzt as unknown as Stammbaum));
    await z.verlauf.wieder();
    expect(datei.stamm).toEqual(ohneMutter);
  });
});

describe("Rückgängig im Historikbaum", () => {
  it("nimmt einen neuen Balken wieder weg", async () => {
    datei.historik = { zeilen: [{ id: "zeile-reich", name: "Reich", von: 0, bis: 4000, reihe: 0 }] };
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "historik:w:hist00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await fireEvent.click(screen.getByRole("button", { name: "Balken" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    expect((datei.historik as Historikbaum).zeilen).toHaveLength(2);
    await z.verlauf.zurueck();
    expect((datei.historik as Historikbaum).zeilen?.map((x) => x.id)).toEqual(["zeile-reich"]);
    await z.verlauf.wieder();
    expect((datei.historik as Historikbaum).zeilen).toHaveLength(2);
  });
});

describe("Rückgängig im Editor", () => {
  const titel = () => screen.getByRole("textbox", { name: "Titel" }) as HTMLInputElement;
  const knopf = (name: string) => screen.getByRole("button", { name }) as HTMLButtonElement;
  const tippe = (wert: string) => fireEvent.input(titel(), { target: { value: wert } });

  it("hält frisch Getipptes fest, bevor es zurückspringt", async () => {
    render(MitSeite, { zustand: zustand(), seite: "bearbeiten:w:anna00001" });
    await screen.findByRole("textbox", { name: "Titel" });
    await tippe("Alt Eins");
    await waitFor(() => expect(knopf("Im Editor rückgängig").disabled).toBe(false), { timeout: 2000 });
    await tippe("Alt Eins Zwei");
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect(titel().value, "nur ein Schritt zurück").toBe("Alt Eins");
    await fireEvent.click(knopf("Im Editor wiederholen"));
    expect(titel().value).toBe("Alt Eins Zwei");
  });

  it("macht aus dem Speichern keinen eigenen Schritt", async () => {
    vi.mocked(speichereEntwurf).mockResolvedValue({ basis: "b1", ids: ["a1"], verschoben: false } as never);
    render(MitSeite, { zustand: zustand(), seite: "bearbeiten:w:anna00001" });
    await screen.findByRole("textbox", { name: "Titel" });
    await tippe("Alt Eins");
    await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled(), { timeout: 4000 });
    await screen.findByText("Gespeichert");
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect(titel().value).toBe("Alt");
    await fireEvent.click(knopf("Im Editor wiederholen"));
    expect(titel().value).toBe("Alt Eins");
    expect(knopf("Im Editor wiederholen").disabled).toBe(true);
  });
});
