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
  wandlePlatzhalter: vi.fn(async (_b: string, _k: string, platz: string) => {
    const b = datei.stamm as Stammbaum;
    datei.stamm = { ...b, personen: b.personen?.map((p) => (p.id === platz ? { id: "neuer0001", x: p.x, y: p.y } : p)) };
    return "neuer0001";
  }),
  ladeHistorikbaum: vi.fn(async () => historikansicht()),
  speichereHistorikbaum: vi.fn(async (_b: string, _k: string, b: Historikbaum) => void (datei.historik = raeumeHistorikAuf(b))),
  ladeEntwurf: vi.fn(async () => structuredClone(entwurf)),
  sichereArtikeltext: vi.fn(async () => null),
  speichereEntwurf: vi.fn(),
  holeEntwurf: vi.fn(async () => null),
  merkeEntwurf: vi.fn(async () => {}),
  ladeBasis: vi.fn(async () => "b0"),
  ladeFormular: vi.fn(async () => ({ felder: [], staende: [] })),
  ladeVorschau: vi.fn(async (_id: string, texte: string[]) => texte.map((t) => `<p>${t}</p>`)),
  ladeVorschlaege: vi.fn(async () => ({ vorschlaege: [], html: {} })),
}));

import { ladeStammbaum, ladeWikiuebersicht, speichereEntwurf, speichereStammbaum, wandlePlatzhalter } from "../src/lib/kern";
import { uebersichten } from "../src/lib/wiki.svelte";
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
    ...ohneLeeres({ ...b, oberhaupt: b.oberhaupt && da.has(b.oberhaupt) ? b.oberhaupt : null }, ["rahmen", "oberhaupt", "textgroesse", "einrasten_aus"]),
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
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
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
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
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
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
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

describe("Stammbaum mit Änderungen aus einem anderen Fenster", () => {
  const anfang = {
    personen: [
      { id: "anna00001", x: 0, y: 0 },
      { id: "platz-b", name: "Bote", x: 100, y: 0 },
    ],
    linien: [],
    weiter: [],
  };
  const ids = () => (datei.stamm as Stammbaum).personen?.map((p) => p.id).sort();

  it("wandelt einen Platzhalter um, nimmt es zurück und wiederholt es, ohne Fremdes anzufassen", async () => {
    delete uebersichten["w"];
    vi.mocked(ladeWikiuebersicht).mockResolvedValueOnce({ kategorien: [{ kennung: "lebewesen", name: "Lebewesen", unter: [] }] } as never);
    datei.stamm = structuredClone(anfang);
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Bote: Rahmen, Linien und mehr" }));
    datei.stamm = { ...structuredClone(anfang), personen: [...anfang.personen, { id: "platz-f", name: "Fremd", x: 300, y: 0 }] };
    await fireEvent.click(await screen.findByRole("button", { name: /umwandeln/ }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    await z.verlauf.zurueck();
    expect(ids()).toEqual(["anna00001", "platz-b", "platz-f"]);
    await z.verlauf.wieder();
    expect(ids(), "derselbe Artikel kommt wieder an die Stelle").toEqual(["anna00001", "neuer0001", "platz-f"]);
    expect(wandlePlatzhalter, "es entsteht kein zweiter Artikel").toHaveBeenCalledTimes(1);
  });

  it("speichert zwei schnelle Änderungen beide", async () => {
    datei.stamm = structuredClone(anfang);
    const langsam = () => new Promise((r) => setTimeout(r, 15));
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await screen.findByText("Bote");
    vi.mocked(ladeStammbaum).mockImplementation(async () => {
      const stand = stammansicht();
      await langsam();
      return stand;
    });
    const einrasten = screen.getByRole("button", { name: "Einrasten ausschalten" });
    await fireEvent.change(screen.getByRole("combobox", { name: "Schriftgröße im Baum" }), { target: { value: "140" } });
    await fireEvent.click(einrasten);
    await waitFor(() => expect(z.verlauf.getan).toHaveLength(2));
    expect(datei.stamm).toMatchObject({ textgroesse: 140, einrasten_aus: true });
    await z.verlauf.zurueck();
    expect((datei.stamm as Stammbaum).einrasten_aus).toBeFalsy();
    expect((datei.stamm as Stammbaum).textgroesse).toBe(140);
    vi.mocked(ladeStammbaum).mockImplementation(async () => stammansicht());
  });

  it("ordnet nach Generationen, ohne fremde Namen und Rahmen zu überschreiben", async () => {
    datei.stamm = structuredClone(anfang);
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await screen.findByText("Bote");
    datei.stamm = { ...structuredClone(anfang), personen: [anfang.personen[0], { id: "platz-b", name: "Botin", rahmen: "gold", x: 700, y: 900 }] };
    await fireEvent.click(screen.getByRole("button", { name: "Nach Generationen ordnen" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    const botin = () => (datei.stamm as Stammbaum).personen?.find((p) => p.id === "platz-b");
    expect(botin()).toMatchObject({ name: "Botin", rahmen: "gold" });
    expect(botin()?.y, "geordnet ist trotzdem").not.toBe(900);
    await z.verlauf.zurueck();
    expect(botin()).toEqual({ id: "platz-b", name: "Botin", rahmen: "gold", x: 700, y: 900 });
  });

  it("meldet keinen Erfolg, wenn Rückgängig oder Wiederholen nichts ändert", async () => {
    datei.stamm = structuredClone(anfang);
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await screen.findByText("Bote");
    const setze = async (t: string) => {
      const schon = z.verlauf.getan.length;
      await fireEvent.change(screen.getByRole("combobox", { name: "Schriftgröße im Baum" }), { target: { value: t } });
      await waitFor(() => expect(z.verlauf.getan).toHaveLength(schon + 1));
    };
    await setze("140");
    datei.stamm = { ...(datei.stamm as Stammbaum), textgroesse: 120 };
    await z.zurueck();
    expect((datei.stamm as Stammbaum).textgroesse).toBe(120);
    expect(z.notiz).toBeNull();
    expect(z.meldung).toMatch(/ließ sich nicht rückgängig machen/);

    await setze("140");
    await z.zurueck();
    expect(z.notiz, "ein echter Schritt meldet Erfolg").toMatch(/^Rückgängig gemacht/);
    expect((datei.stamm as Stammbaum).textgroesse).toBe(120);
    datei.stamm = { ...(datei.stamm as Stammbaum), textgroesse: 160 };
    z.notiz = z.meldung = null;
    await z.wiederhole();
    expect(z.notiz).toBeNull();
    expect(z.meldung).toMatch(/ließ sich nicht wiederholen/);
  });

  it("speichert nichts, wenn sich der Baum nicht lesen lässt", async () => {
    datei.stamm = structuredClone(anfang);
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await screen.findByText("Bote");
    vi.mocked(ladeStammbaum).mockRejectedValueOnce({ meldung: "Die Datei ist gesperrt." });
    await fireEvent.click(screen.getByRole("button", { name: "Einrasten ausschalten" }));
    await waitFor(() => expect(z.notiz).toMatch(/gesperrt/));
    expect(speichereStammbaum).not.toHaveBeenCalled();
    expect(z.verlauf.naechsterZurueck).toBeNull();
  });
});

describe("Rückgängig im Historikbaum", () => {
  it("lässt schon beim Ändern stehen, was ein anderes Fenster angelegt hat", async () => {
    const reich = { id: "zeile-reich", name: "Reich", von: 0, bis: 4000, reihe: 0 };
    datei.historik = { zeilen: [reich] };
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "historik:w:hist00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    datei.historik = { zeilen: [reich, { id: "fremd", name: "Fremd", von: 400, bis: 800, reihe: 3 }] };
    await fireEvent.click(screen.getByRole("button", { name: "Balken" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    const zeilen = () => (datei.historik as Historikbaum).zeilen!;
    expect(zeilen()).toHaveLength(3);
    expect(zeilen().find((x) => x.id === "fremd")?.reihe, "auch seine Reihe bleibt").toBe(3);
    await z.verlauf.zurueck();
    expect(zeilen().map((x) => x.id)).toEqual(["zeile-reich", "fremd"]);
  });

  it("zählt jeden Tastendruck beim Verschieben", async () => {
    datei.historik = { zeilen: [{ id: "zeile-reich", name: "Reich", von: 0, bis: 400, reihe: 0 }] };
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "historik:w:hist00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    const balken = screen.getByRole("button", { name: "Reich bearbeiten" });
    void fireEvent.keyDown(balken, { key: "ArrowRight" });
    void fireEvent.keyDown(balken, { key: "ArrowRight" });
    await waitFor(() => expect(z.verlauf.getan).toHaveLength(2));
    expect((datei.historik as Historikbaum).zeilen![0].von).toBe(800);
  });

  it("meldet keinen Erfolg, wenn der neue Balken schon woanders entfernt wurde", async () => {
    // Die Reihe ist noch nicht festgeschrieben: Auch das zählt nicht als Änderung.
    const reich = { id: "zeile-reich", name: "Reich", von: 0, bis: 4000 };
    datei.historik = { zeilen: [reich] };
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "historik:w:hist00001" });
    await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    await fireEvent.click(screen.getByRole("button", { name: "Balken" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    const da = datei.historik as Historikbaum;
    datei.historik = { ...da, zeilen: da.zeilen!.filter((x) => x.id === "zeile-reich") };
    z.notiz = null;
    await z.zurueck();
    expect((datei.historik as Historikbaum).zeilen?.map((x) => x.id)).toEqual(["zeile-reich"]);
    expect(z.notiz).toBeNull();
    expect(z.meldung).toMatch(/ließ sich nicht rückgängig machen/);
  });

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

  it("wiederholt auch, was während des Speicherns zurückgenommen wurde", async () => {
    let fertig!: (wert: unknown) => void;
    vi.mocked(speichereEntwurf).mockImplementationOnce(() => new Promise((r) => (fertig = r)) as never);
    render(MitSeite, { zustand: zustand(), seite: "bearbeiten:w:anna00001" });
    await screen.findByRole("textbox", { name: "Titel" });
    await tippe("Alt Eins");
    await fireEvent.keyDown(window, { key: "s", ctrlKey: true });
    await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled(), { timeout: 4000 });
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect(titel().value).toBe("Alt");
    fertig({ basis: "b1", ids: ["a1"], verschoben: false });
    await screen.findByText("Entwurf, noch nicht im Wiki");
    await fireEvent.click(knopf("Im Editor wiederholen"));
    expect(titel().value).toBe("Alt Eins");
  });

  it("macht aus dem Speichern keinen eigenen Schritt", async () => {
    vi.mocked(speichereEntwurf).mockResolvedValue({ basis: "b1", ids: ["a1"], verschoben: false } as never);
    render(MitSeite, { zustand: zustand(), seite: "bearbeiten:w:anna00001" });
    await screen.findByRole("textbox", { name: "Titel" });
    await tippe("Alt Eins");
    await fireEvent.keyDown(window, { key: "s", ctrlKey: true });
    await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled(), { timeout: 4000 });
    await screen.findByText("Gespeichert");
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect(titel().value).toBe("Alt");
    await fireEvent.click(knopf("Im Editor wiederholen"));
    expect(titel().value).toBe("Alt Eins");
    expect(knopf("Im Editor wiederholen").disabled).toBe(true);
  });
});
