// Was man geschrieben hat, bleibt, und jede Seite zeigt den heutigen Stand
// (0.4.9): Editor, Rettungsentwurf, Listen, Notizen und Papierkorb. Der Kern
// ist hier mit einer kleinen Ablage nachgebildet. Alles ist erfunden.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Entwurf, GespeicherteListe, LeseEcke, Leseansicht } from "../src/lib/kern";

/** Die nachgebildete Ablage. */
const ablage = vi.hoisted(() => ({
  titel: "Alt",
  texte: [] as { id: string; text: string }[],
  fassung: 0,
  geloescht: false,
  rettung: null as string | null,
  listen: [] as unknown[],
  ecke: {} as unknown,
  naechste: 0,
  weggeworfen: [] as string[],
}));

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  dateiUrl: (pfad: string) => `medien://${pfad}`,
  ladeWikiuebersicht: vi.fn(async () => ({ kategorien: [{ kennung: "lebewesen", name: "Lebewesen", anzahl: 1, unter: [] }], ohne_kategorie: 0, gesamt: 1, staende: [], unlesbar: 0, kalender: [], standardkalender: null })),
  ladeEntwurf: vi.fn(async () => lies()),
  // Wie der Kern: Quelltext wird zu Absätzen, sonst bleibt alles gleich.
  probiereEntwurf: vi.fn(async (_b: string, x: Entwurf) => ({ ...x, quelltext: null, absaetze: x.quelltext == null ? x.absaetze : x.quelltext.split(/\n{2,}/).map((text, i) => ({ id: x.absaetze[i]?.id ?? `q${i}`, text, nur_spielleitung: false })) })),
  ladeAngefangene: vi.fn(async () => []),
  sichereArtikeltext: vi.fn(async () => null),
  speichereEntwurf: vi.fn(async (_b: string, e: Entwurf) => schreibe(e)),
  holeEntwurf: vi.fn(async () => ablage.rettung),
  merkeEntwurf: vi.fn(async (_b: string, _k: string, inhalt: string) => void (ablage.rettung = inhalt)),
  vergissEntwurf: vi.fn(async () => void (ablage.rettung = null)),
  legeEntwurfBeiseite: vi.fn(async () => ((ablage.rettung = null), "D:/w/entwuerfe/welt/anna00001.beschaedigt-1.json")),
  ladeBildpfad: vi.fn(async (_b: string, bild: string) => `D:/w/medien/${bild}`),
  ladeBasis: vi.fn(async () => `b${ablage.fassung}`),
  ladeFormular: vi.fn(async () => ({ felder: [], staende: [] })),
  ladeVorschau: vi.fn(async (_b: string, texte: string[]) => texte.map((t) => `<p>${t}</p>`)),
  ladeVorschlaege: vi.fn(async () => ({ vorschlaege: [], html: {} })),
  ladeArtikelansicht: vi.fn(async () => ansicht()),
  ladeWikiliste: vi.fn(async () => liste()),
  loescheArtikel: vi.fn(async () => ((ablage.geloescht = true), "korb-1")),
  holeAusPapierkorb: vi.fn(async (eintrag: string) => ((ablage.geloescht = false), (ablage.weggeworfen = ablage.weggeworfen.filter((x) => x !== eintrag)), [])),
  ladeListen: vi.fn(async () => structuredClone(ablage.listen)),
  speichereListen: vi.fn(async (_b: string, l: unknown[]) => JSON.parse(JSON.stringify((ablage.listen = JSON.parse(JSON.stringify(l)))))),
  ladeLebendeListe: vi.fn(async () => ({ abfrage: {}, beschreibung: "Alles", spalten: [], zeilen: [], namen: {} })),
  zaehleLebendeListe: vi.fn(async () => 0),
  ladeLeseEcke: vi.fn(async () => ecke()),
  speichereLeseEcke: vi.fn(),
  ladePraesentationen: vi.fn(async () => ({ ordner: [], ohne_ordner: ablage.weggeworfen.length ? [] : [karte] })),
  ladePraesentation: vi.fn(async () => ({ ...karte, artikel: {} })),
  wirfPraesentationWeg: vi.fn(async () => {
    const eintrag = `korb-${++ablage.naechste}`;
    ablage.weggeworfen = [eintrag];
    return eintrag;
  }),
}));

import { sichereArtikeltext, holeEntwurf, ladeEntwurf, ladeFormular, legeEntwurfBeiseite, merkeEntwurf, speichereEntwurf, speichereLeseEcke, vergissEntwurf } from "../src/lib/kern";
import LeseeckeArtikel from "../src/ansichten/LeseeckeArtikel.svelte";
import Leseeckeinhalt from "../src/ansichten/Leseeckeinhalt.svelte";
import { vergissLeseecken } from "../src/lib/leseecke.svelte";
import { wartendesEinfuegen } from "../src/lib/leeren";
import { bringeMit, mitbringsel } from "../src/lib/mitbringsel.svelte";
import { ungespeichert } from "../src/lib/ungespeichert.svelte";
import { besucht } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const karte = { id: "karte001", name: "Karte der Küste", art: "pdf", nur_spielleitung: false, datei: "D:/w/p.pdf", groesse: 1000, hinzugefuegt: "2026-12-16T10:00:00Z", geaendert: "2026-12-16T10:00:00Z", verweise: [] };

function lies(): Entwurf {
  return {
    kennung: "anna00001",
    basis: `b${ablage.fassung}`,
    titel: ablage.titel,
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
    schlagworte_fest: false,
    absaetze: ablage.texte.map((a) => ({ ...a, nur_spielleitung: false, freigabe: null, beitrag: false })),
    quelltext: null,
    namen: {},
  } as unknown as Entwurf;
}

function schreibe(e: Entwurf) {
  if (e.basis !== `b${ablage.fassung}`) throw { art: "artikel_geaendert", meldung: "Der Artikel wurde inzwischen geändert." };
  const neu = e.quelltext != null ? e.quelltext.split(/\n\n+/).map((text, i) => ({ id: ablage.texte[i]?.id ?? null, text })) : e.absaetze;
  ablage.titel = e.titel;
  ablage.texte = neu.filter((a) => a.text.trim()).map((a) => ({ id: a.id ?? `n${++ablage.naechste}`, text: a.text }));
  ablage.fassung++;
  return { basis: `b${ablage.fassung}`, ids: e.quelltext != null ? [] : ablage.texte.map((a) => a.id), verschoben: false };
}

const text = () => ablage.texte.map((a) => a.text).join(" / ");

function ansicht() {
  if (ablage.geloescht) throw { art: "artikel_fehlt", meldung: "Diesen Artikel gibt es nicht." };
  return {
    ...{ kennung: "anna00001", titel: ablage.titel, typ: "lebewesen", kategorie: "Lebewesen", unter: null, stand: null, nur_spielleitung: false, bild: null, bildmitte: null, kopfbild: null },
    ...{ tags: [], schlagworte: [], namen: [], frueher: [], pfad: [], zeit: [], felder: [], beziehungen: [], zeithinweis: null, zeitlos: false, inhalt: [], untereintraege: [], karten: [], erwaehnungen: [], mitglieder: null },
    ...{ ist_stammbaum: false, ist_historik: false, ist_kalender: false, alter: null, stammbaeume: [], erstellt: "2026-01-01T00:00:00Z", geaendert: "2026-01-01T00:00:00Z" },
    absaetze: ablage.texte.map((a) => ({ id: a.id, html: `<p>${a.text}</p>`, nur_spielleitung: false, ueberschrift: null })),
  } as never;
}

function liste() {
  const artikel = { kennung: "anna00001", titel: ablage.titel, typ: "lebewesen", unter: null, bild: null, bildmitte: null, stand: null, nur_spielleitung: false, teils_geheim: false, geaendert: "2026-01-01T00:00:00Z", beginn: null, ende: null, untereintraege: 0 };
  const kacheln = ablage.geloescht ? [] : [{ artikel, gehoert_zu: null, kinder: [] }];
  return { kacheln, gesamt: kacheln.length, artikel: kacheln.length, seite: 1, seiten: 1 } as never;
}

const ecke = () => ({ ...structuredClone(ablage.ecke as LeseEcke), artikel: {} }) as Leseansicht;

function zustand(seite = "start") {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.flaeche.zeige(seite);
  return z;
}

const EDITOR = "bearbeiten:w:anna00001";
const ARTIKEL = "artikel:w:anna00001";
const titel = () => screen.getByRole("textbox", { name: "Titel" }) as HTMLInputElement;
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
const warte = (ms: number) => new Promise((r) => setTimeout(r, ms));

async function editor(z = zustand(EDITOR)) {
  const r = render(MitSeite, { zustand: z, seite: EDITOR });
  await within(r.container).findByRole("textbox", { name: "Titel" });
  // Danach ist auch nach einem Rettungsentwurf geschaut.
  await warte(20);
  return { z, ...r };
}
/** Strg+S: „Fertig“, ohne den Editor zu schließen (0.6.10). */
const strgS = () => fireEvent.keyDown(window, { key: "s", ctrlKey: true });
const tippe = (wert: string) => fireEvent.input(titel(), { target: { value: wert } });
/** Schreibt in einen Absatz und verlässt ihn. */
async function schreibeAbsatz(nr: number, wert: string) {
  await fireEvent.click(knopf(`Absatz ${nr} bearbeiten`));
  await fireEvent.input(await screen.findByRole("textbox", { name: `Absatz ${nr}` }), { target: { value: wert } });
}
const gespeichert = () => waitFor(() => expect(screen.getByText("Gespeichert")).toBeTruthy(), { timeout: 4000 });

beforeEach(() => {
  vi.clearAllMocks();
  Object.assign(ablage, { titel: "Alt", texte: [{ id: "a1", text: "Alt." }], fassung: 0, geloescht: false, rettung: null, listen: [], ecke: {}, weggeworfen: [] });
  vergissLeseecken();
  vi.mocked(speichereEntwurf).mockImplementation(async (_b, e) => schreibe(e) as never);
  vi.mocked(speichereLeseEcke).mockImplementation(async (_b, e) => {
    ablage.ecke = { ...e, notiz: (e.notiz ?? []).map((n) => ({ ...n, id: n.id || `notiz-${++ablage.naechste}` })) };
    return ecke();
  });
});
afterEach(async () => {
  cleanup();
  await warte(5);
});

describe("Schritte im Editor", () => {
  it("Rückgängig nimmt nach „Neue Fassung laden“ nicht die geladene Fassung zurück", async () => {
    await editor();
    await tippe("Mein Titel");
    await strgS();
    await gespeichert();
    // Von einem anderen Gerät kommt ein Absatz dazu, der Editor schreibt in die alte Fassung.
    ablage.texte = [...ablage.texte, { id: "f1", text: "Fremd." }];
    ablage.fassung++;
    await tippe("Mein Titel 2");
    await strgS();
    await fireEvent.click(await screen.findByRole("button", { name: "Neu laden" }, { timeout: 4000 }));
    await screen.findByText("Fremd.");
    expect((knopf("Im Editor rückgängig") as HTMLButtonElement).disabled, "Schritte von vorher gelten nicht mehr").toBe(true);
    await tippe("Neu");
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect(titel().value).toBe("Mein Titel");
    expect(screen.getByText("Fremd.")).toBeTruthy();
    expect(screen.getByTestId("vergleich-entwurf").textContent, "das Ungespeicherte steht zum Vergleich da").toContain("Mein Titel 2");
  }, 15000);

  it("behält beim Wechsel aus dem Quelltext jeden Schritt", async () => {
    await editor();
    await fireEvent.click(knopf("Quelltext"));
    const quelle = () => screen.getByRole("textbox", { name: "Quelltext" }) as HTMLTextAreaElement;
    await screen.findByRole("textbox", { name: "Quelltext" });
    for (const wert of ["Alt. Q1", "Alt. Q1 Q2"]) {
      await fireEvent.input(quelle(), { target: { value: wert } });
      await warte(800);
    }
    await fireEvent.click(knopf(/^(Quelltext|Absätze|Formatiert)/));
    await screen.findByRole("button", { name: "Absatz 1 bearbeiten" });
    await schreibeAbsatz(1, "Alt. Q1 Q2 Absatz");
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect(await screen.findByText("Alt. Q1 Q2"), "nur die letzte Änderung ist zurück").toBeTruthy();
    // Davor war es der Quelltext: Der Schritt erscheint, wo er entstand.
    await fireEvent.click(knopf("Im Editor rückgängig"));
    expect((await screen.findByRole("textbox", { name: "Quelltext" })) as HTMLTextAreaElement).toHaveProperty("value", "Alt. Q1");
    await fireEvent.click(knopf("Im Editor wiederholen"));
    await fireEvent.click(knopf("Im Editor wiederholen"));
    expect(await screen.findByText("Alt. Q1 Q2 Absatz")).toBeTruthy();
    await strgS();
    await waitFor(() => expect(text()).toBe("Alt. Q1 Q2 Absatz"), { timeout: 4000 });
  }, 15000);
});

describe("Bildausschnitt im Editor", () => {
  it("zeigt das Bild mit seinem vollen Pfad (0.5.1)", async () => {
    vi.mocked(ladeEntwurf).mockResolvedValueOnce({ ...lies(), bild: "bilder/anna.webp" });
    const { container } = await editor();
    await fireEvent.click(knopf("Bildausschnitt ändern"));
    await waitFor(() => expect(container.querySelector(".gross img")?.getAttribute("src")).toBe("medien://D:/w/medien/bilder/anna.webp"));
  });
});

describe("Ordner umbenennen", () => {
  it("führt auf die Seite mit dem neuen Namen, und Strg+Z nimmt es zurück", async () => {
    ablage.ecke = { ordner: [{ name: "Reise", artikel: ["anna00001"] }, { name: "Norden", in: "Reise", artikel: [] }] };
    const z = zustand("leseecke:w:Reise");
    render(MitSeite, { zustand: z, seite: "leseecke:w:Reise" });
    await fireEvent.click(await screen.findByRole("button", { name: "Umbenennen" }));
    const feld = screen.getByRole("textbox", { name: "Neuer Name des Ordners" });
    const namen = () => (ablage.ecke as LeseEcke).ordner!.map((o) => [o.name, o.in]);
    await fireEvent.input(feld, { target: { value: "norden" } });
    await fireEvent.submit(feld.closest("form")!);
    expect(z.notiz).toMatch(/gibt es schon/);
    await fireEvent.input(feld, { target: { value: "Süden" } });
    await fireEvent.submit(feld.closest("form")!);
    await waitFor(() => expect(z.flaeche.aktiveSeite).toBe(`leseecke:w:${encodeURIComponent("Süden")}`));
    expect(namen()).toEqual([["Süden", undefined], ["Norden", "Süden"]]);
    await z.verlauf.zurueck();
    expect(namen()).toEqual([["Reise", undefined], ["Norden", "Reise"]]);
  });
});

describe("Rettungsentwurf", () => {
  const gerettet = () => JSON.stringify({ ...lies(), absaetze: [{ id: "a1", text: "Gerettet.", nur_spielleitung: false }] });

  it("geht von selbst weiter, und verworfen wird er nur auf Nachfrage (0.6.10)", async () => {
    ablage.rettung = gerettet();
    await editor();
    expect(await screen.findByText("Gerettet.")).toBeTruthy();
    expect(screen.getByText(/geht es mit deinem Entwurf weiter/)).toBeTruthy();
    expect(text(), "der Artikel ist unberührt").toBe("Alt.");
    await fireEvent.click(knopf("Entwurf verwerfen"));
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Entwurf verwerfen" }));
    expect(await screen.findByText("Alt.")).toBeTruthy();
    await waitFor(() => expect(ablage.rettung).toBeNull());
    expect(speichereEntwurf).not.toHaveBeenCalled();
  });

  const zwei = () => JSON.stringify({ ...JSON.parse(gerettet()), weitere: [{ ...lies(), titel: "Neuer Titel" }] });

  it("fragt bei einer geänderten Fassung und bleibt, bis entschieden ist", async () => {
    ablage.rettung = gerettet();
    ablage.fassung++;
    const erster = await editor();
    await screen.findByTestId("vergleich-entwurf");
    await tippe("Neuer Titel");
    await strgS();
    await waitFor(() => expect(ablage.titel).toBe("Neuer Titel"), { timeout: 4000 });
    await warte(500);
    expect(ablage.rettung, "der Entwurf liegt noch da").toContain("Gerettet.");
    erster.unmount();

    await editor();
    expect((await screen.findByTestId("vergleich-entwurf")).textContent).toContain("Gerettet.");
    await fireEvent.click(knopf("Entwurf übernehmen"));
    await strgS();
    await waitFor(() => expect(text()).toBe("Gerettet."), { timeout: 4000 });
    await waitFor(() => expect(ablage.rettung, "erst jetzt ist er weg").toBeNull());
  }, 15000);

  it("liegen zwei da, fragt der Editor nach einem nach dem anderen", async () => {
    ablage.rettung = zwei();
    await editor();
    await fireEvent.click(await screen.findByRole("button", { name: "Verwerfen" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Wiederherstellen" }));
    expect(titel().value, "nach dem ersten kommt der zweite an die Reihe").toBe("Neuer Titel");
    expect(screen.queryByText(/nicht mehr gespeichert wurden/)).toBeNull();
    await strgS();
    await waitFor(() => expect(ablage.titel).toBe("Neuer Titel"), { timeout: 4000 });
    expect(text()).toBe("Alt.");
  }, 15000);
});

describe("Entwürfe kommen nicht wieder (0.6.11)", () => {
  const gerettet = () => JSON.stringify({ ...lies(), absaetze: [{ id: "a1", text: "Gerettet.", nur_spielleitung: false }] });

  it("räumt den Entwurf weg, sobald wieder dasteht, was im Wiki steht", async () => {
    await editor();
    await tippe("Zwischenstand");
    await waitFor(() => expect(ablage.rettung).toContain("Zwischenstand"), { timeout: 3000 });
    await tippe("Alt");
    await waitFor(() => expect(ablage.rettung, "zurückgeändert gibt es keinen Entwurf mehr").toBeNull(), { timeout: 3000 });
    expect(speichereEntwurf, "am Artikel ändert das nichts").not.toHaveBeenCalled();
  });

  it("räumt ihn auch weg, wenn der Tab gleich danach schließt, mit Strg+S und mit „Fertig“", async () => {
    for (const weg of ["tab", "strg", "fertig"]) {
      ablage.rettung = null;
      const r = await editor();
      await tippe("Zwischenstand");
      await waitFor(() => expect(ablage.rettung).toContain("Zwischenstand"), { timeout: 3000 });
      await tippe("Alt");
      if (weg === "tab") expect(await ungespeichert.pruefe(), weg).toBe(true);
      else if (weg === "strg") await strgS();
      else await fireEvent.click(knopf("Fertig"));
      await waitFor(() => expect(ablage.rettung, weg).toBeNull(), { timeout: 3000 });
      r.unmount();
    }
    expect(speichereEntwurf).not.toHaveBeenCalled();
  }, 20000);

  it("lässt Entwürfe stehen, nach denen noch gefragt wird", async () => {
    ablage.rettung = gerettet();
    ablage.fassung++;
    await editor();
    await screen.findByTestId("vergleich-entwurf");
    await tippe("Zwischenstand");
    await waitFor(() => expect(ablage.rettung).toContain("Zwischenstand"), { timeout: 3000 });
    await tippe("Alt");
    await waitFor(() => expect(ablage.rettung).not.toContain("Zwischenstand"), { timeout: 3000 });
    expect(ablage.rettung, "der ältere bleibt, bis entschieden ist").toContain("Gerettet.");
  });

  it("sagt nur dann „verworfen“, wenn der Entwurf wirklich gelöscht ist", async () => {
    ablage.rettung = gerettet();
    await editor();
    await screen.findByText("Gerettet.");
    vi.mocked(vergissEntwurf).mockRejectedValueOnce({ meldung: "Die Datei ist gesperrt." });
    await fireEvent.click(knopf("Entwurf verwerfen"));
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Entwurf verwerfen" }));
    expect(await screen.findByText(/Der Entwurf ließ sich nicht löschen/)).toBeTruthy();
    expect(screen.queryByText(/Der Entwurf ist verworfen/)).toBeNull();
    expect(ablage.rettung, "er liegt noch da").toContain("Gerettet.");
  });

  it("nimmt einen sehr alten Entwurf erst aus dem Fenster, wenn er im Datenordner liegt", async () => {
    const schluessel = "kaiserreich.entwurf:w:anna00001";
    const uralt = JSON.stringify({ ...lies(), titel: "Uralt" });
    // Dort liegt schon ein anderer: Beide bleiben.
    ablage.rettung = gerettet();
    ablage.fassung++;
    localStorage.setItem(schluessel, uralt);
    const r = await editor();
    await screen.findByTestId("vergleich-entwurf");
    expect(ablage.rettung).toContain("Gerettet.");
    expect(ablage.rettung).toContain("Uralt");
    expect(localStorage.getItem(schluessel)).toBeNull();
    r.unmount();
    // Lässt er sich nicht ablegen, bleibt er im Fenster.
    ablage.rettung = null;
    localStorage.setItem(schluessel, uralt);
    vi.mocked(merkeEntwurf).mockRejectedValueOnce({ meldung: "Die Platte ist voll." });
    await editor();
    expect(localStorage.getItem(schluessel), "nichts ist verloren").toBe(uralt);
    localStorage.removeItem(schluessel);
  }, 15000);
});

describe("Ereignisse aus einer Kampagne im Editor (0.6.11)", () => {
  const bring = (text: string, mehr: Partial<Parameters<typeof bringeMit>[1]> = {}) => {
    const onfertig = vi.fn(async () => {});
    bringeMit(EDITOR, { text, geheim: true, neu: false, onfertig, ...mehr });
    return onfertig;
  };
  const zuletztGespeichert = () => vi.mocked(speichereEntwurf).mock.calls.at(-1)![1];

  it("macht einen neuen Artikel erst mit dem Speichern sichtbar, wenn der Schalter aus ist", async () => {
    for (const geheim of [false, true]) {
      vi.mocked(speichereEntwurf).mockClear();
      vi.mocked(ladeEntwurf).mockImplementationOnce(async () => ({ ...lies(), nur_spielleitung: true }));
      const fertig = bring("Eine Spur am Bach.", { neu: true, geheim });
      const r = await editor();
      expect(speichereEntwurf, "vor dem Speichern bleibt er, wie er angelegt wurde").not.toHaveBeenCalled();
      await fireEvent.click(await screen.findByRole("button", { name: "Speichern" }));
      await waitFor(() => expect(fertig).toHaveBeenCalledTimes(1), { timeout: 4000 });
      expect(zuletztGespeichert().nur_spielleitung, `Schalter ${geheim ? "an" : "aus"}`).toBe(geheim);
      r.unmount();
    }
  }, 15000);

  it("hakt nach dem Speichern alle übernommenen Ereignisse ab, bei einem Fehler keines", async () => {
    const eins = bring("Erstes Ereignis.");
    await editor();
    const zwei = bring("Zweites Ereignis.");
    await screen.findByText(/2 Texte aus der Kampagne/);
    vi.mocked(speichereEntwurf).mockRejectedValueOnce({ meldung: "Die Platte ist voll." });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await screen.findByText(/Die Platte ist voll/);
    // Der Hinweis mit beiden Texten steht wieder da.
    const nochmal = await screen.findByRole("button", { name: "Speichern" });
    expect([eins, zwei].map((f) => f.mock.calls.length), "nichts gespeichert, nichts abgehakt").toEqual([0, 0]);
    await fireEvent.click(nochmal);
    await waitFor(() => expect([eins, zwei].map((f) => f.mock.calls.length)).toEqual([1, 1]), { timeout: 4000 });
    expect(text()).toBe("Alt. / Erstes Ereignis. / Zweites Ereignis.");
  }, 15000);

  it("nimmt mit „Doch nicht“ alle ungespeicherten wieder heraus und hakt keines ab", async () => {
    const eins = bring("Erstes Ereignis.");
    const zwei = bring("Zweites Ereignis.");
    await editor();
    await screen.findByText(/2 Texte aus der Kampagne/);
    await fireEvent.click(screen.getByRole("button", { name: "Doch nicht" }));
    await waitFor(() => expect(screen.queryByText(/Texte aus der Kampagne/)).toBeNull());
    expect(screen.queryByText("Erstes Ereignis.")).toBeNull();
    expect(screen.queryByText("Zweites Ereignis.")).toBeNull();
    expect([eins, zwei].map((f) => f.mock.calls.length)).toEqual([0, 0]);
    expect(speichereEntwurf).not.toHaveBeenCalled();
  });
});

describe("„Artikel leeren“ gilt erst mit „Fertig“ (0.6.11)", () => {
  const gerettet = () => JSON.stringify({ ...lies(), titel: "Neuer Titel" });

  it("leert von der Artikelseite aus nur den Entwurf, und Strg+Z holt den Text zurück", async () => {
    wartendesEinfuegen.set(EDITOR, "");
    const { z } = await editor();
    await waitFor(() => expect(screen.queryByText("Alt.")).toBeNull());
    expect(wartendesEinfuegen.size).toBe(0);
    await waitFor(() => expect(ablage.rettung, "es ist ein Entwurf").not.toBeNull(), { timeout: 3000 });
    expect(text(), "im Wiki steht er noch").toBe("Alt.");
    expect(speichereEntwurf).not.toHaveBeenCalled();
    expect(sichereArtikeltext).not.toHaveBeenCalled();
    expect(titel().value, "Titel und Angaben bleiben").toBe("Alt");
    await z.zurueck();
    expect(await screen.findByText("Alt.")).toBeTruthy();
  });

  it("leert auch einen Editor, der schon offen ist, und lässt die übrigen Änderungen des Entwurfs stehen", async () => {
    ablage.rettung = gerettet();
    await editor();
    await waitFor(() => expect(titel().value).toBe("Neuer Titel"));
    expect(screen.getByText("Alt.")).toBeTruthy();
    wartendesEinfuegen.set(EDITOR, "");
    await waitFor(() => expect(screen.queryByText("Alt.")).toBeNull());
    expect(titel().value, "die Änderung am Titel bleibt").toBe("Neuer Titel");
    expect(text()).toBe("Alt.");
  });

  it("legt den früheren Text bei „Fertig“ in den Papierkorb, auch nach „Leeren“ im Editor", async () => {
    await editor();
    await fireEvent.click(knopf("Leeren"));
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Haupttext leeren" }));
    await waitFor(() => expect(screen.queryByText("Alt.")).toBeNull());
    expect(sichereArtikeltext, "vor „Fertig“ liegt nichts im Papierkorb").not.toHaveBeenCalled();
    await strgS();
    await waitFor(() => expect(text()).toBe(""), { timeout: 4000 });
    expect(sichereArtikeltext).toHaveBeenCalledTimes(1);
    expect(vi.mocked(sichereArtikeltext).mock.invocationCallOrder[0], "erst sichern, dann speichern").toBeLessThan(vi.mocked(speichereEntwurf).mock.invocationCallOrder[0]);
  }, 10000);

  it("legt bei einer gewöhnlichen Änderung nichts in den Papierkorb", async () => {
    await editor();
    await schreibeAbsatz(1, "Etwas anderes.");
    await strgS();
    await waitFor(() => expect(text()).toBe("Etwas anderes."), { timeout: 4000 });
    expect(sichereArtikeltext).not.toHaveBeenCalled();
  }, 10000);

  it("speichert nicht, wenn sich der frühere Text nicht sichern lässt", async () => {
    await editor();
    await fireEvent.click(knopf("Leeren"));
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Haupttext leeren" }));
    vi.mocked(sichereArtikeltext).mockRejectedValueOnce({ meldung: "Der Papierkorb ist gesperrt." });
    await strgS();
    expect(await screen.findByText(/Der Papierkorb ist gesperrt/)).toBeTruthy();
    expect(speichereEntwurf).not.toHaveBeenCalled();
    expect(text(), "der Artikel ist unberührt").toBe("Alt.");
  }, 10000);
});

describe("Rettungsentwurf beim Öffnen", () => {
  const gerettet = () => JSON.stringify({ ...lies(), absaetze: [{ id: "a1", text: "Gerettet.", nur_spielleitung: false }] });
  const oeffne = async () => {
    const r = render(MitSeite, { zustand: zustand(EDITOR), seite: EDITOR });
    await within(r.container).findByRole("textbox", { name: "Titel" });
  };

  it("wird nicht ersetzt, wenn man schreibt, bevor alles geladen ist", async () => {
    ablage.rettung = gerettet();
    vi.mocked(ladeFormular).mockImplementationOnce(() => warte(900).then(() => ({ felder: [], staende: [] }) as never));
    await oeffne();
    await tippe("Schnell getippt");
    await warte(600);
    expect(ablage.rettung).toContain("Gerettet.");
    expect(ablage.rettung).toContain("Schnell getippt");
  });

  it("bleibt liegen, solange sich seine Datei nicht lesen lässt, und wird danach angeboten", async () => {
    ablage.rettung = gerettet();
    const gesperrt = { meldung: "Die Datei ist gesperrt." };
    vi.mocked(holeEntwurf).mockRejectedValueOnce(gesperrt).mockRejectedValueOnce(gesperrt);
    await oeffne();
    expect(screen.getByText(/lässt sich gerade nicht lesen/)).toBeTruthy();
    await tippe("Eins");
    await warte(600);
    expect(ablage.rettung).toBe(gerettet());
    await tippe("Zwei");
    await warte(600);
    expect(ablage.rettung).toContain("Gerettet.");
    expect(ablage.rettung).toContain("Zwei");
    expect(screen.queryByText(/lässt sich gerade nicht lesen/)).toBeNull();
    expect(screen.getByText(/nicht mehr gespeichert wurden/)).toBeTruthy();
  });

  it("legt eine beschädigte Datei auf Wunsch beiseite und hält dann wieder Entwürfe fest", async () => {
    ablage.rettung = "{halb geschr";
    await oeffne();
    expect(screen.getByText(/lässt sich gerade nicht lesen/)).toBeTruthy();
    await tippe("Eins");
    await warte(600);
    expect(ablage.rettung, "von selbst geschieht der Datei nichts").toBe("{halb geschr");
    await fireEvent.click(screen.getByRole("button", { name: "Beiseitelegen" }));
    await waitFor(() => expect(screen.queryByText(/lässt sich gerade nicht lesen/)).toBeNull());
    expect(legeEntwurfBeiseite).toHaveBeenCalledTimes(1);
    await tippe("Zwei");
    await warte(600);
    expect(ablage.rettung).toContain("Zwei");
  });

  it("fragt statt beiseitezulegen, wenn sich die Datei wieder lesen lässt", async () => {
    vi.mocked(legeEntwurfBeiseite).mockClear();
    ablage.rettung = gerettet();
    vi.mocked(holeEntwurf).mockRejectedValueOnce({ meldung: "Die Datei ist gesperrt." });
    await oeffne();
    await fireEvent.click(screen.getByRole("button", { name: "Beiseitelegen" }));
    expect(await screen.findByText(/nicht mehr gespeichert wurden/)).toBeTruthy();
    expect(legeEntwurfBeiseite).not.toHaveBeenCalled();
    expect(ablage.rettung).toContain("Gerettet.");
  });
});

describe("Suchen und Ersetzen", () => {
  async function ersetze(z: Zustand, sichern = true) {
    z.ersetzenRuf++;
    const feld = within(await screen.findByRole("region", { name: "Suchen und Ersetzen" }));
    await fireEvent.input(feld.getByLabelText("Suchen"), { target: { value: "Alt" } });
    await fireEvent.input(feld.getByLabelText("Ersetzen durch"), { target: { value: "Neu" } });
    await fireEvent.click(feld.getByRole("button", { name: "Alle 1 ersetzen" }));
    if (!sichern) return waitFor(() => expect(ablage.rettung).toContain("Neu."), { timeout: 4000 });
    await strgS();
    await waitFor(() => expect(text()).toBe("Neu."), { timeout: 4000 });
  }

  it("nimmt nach dem Schließen auch im Entwurf zurück, ohne den Artikel zu ändern (0.6.10)", async () => {
    const { z, unmount } = await editor();
    await ersetze(z, false);
    unmount();
    await z.zurueck();
    expect(ablage.rettung).toContain("Alt.");
    await z.wiederhole();
    expect(ablage.rettung).toContain("Neu.");
    expect(text()).toBe("Alt.");
    expect(speichereEntwurf).not.toHaveBeenCalled();
  }, 10000);

  it("lässt sich auch nach dem Schließen des Editors zurücknehmen und wiederholen", async () => {
    const { z, unmount } = await editor();
    await ersetze(z);
    unmount();
    // Ein späterer Absatz bleibt stehen.
    ablage.texte = [...ablage.texte, { id: "spaeter", text: "Später." }];
    await z.zurueck();
    expect(text()).toBe("Alt. / Später.");
    expect(z.notiz).toMatch(/^Rückgängig gemacht/);
    await z.wiederhole();
    expect(text()).toBe("Neu. / Später.");
  }, 10000);

  it("meldet keinen Erfolg, wenn nichts mehr zurückzunehmen ist", async () => {
    const { z, unmount } = await editor();
    await ersetze(z);
    unmount();
    ablage.texte = [{ id: "a1", text: "Ganz anders." }];
    z.notiz = null;
    await z.zurueck();
    expect(text()).toBe("Ganz anders.");
    expect(z.notiz).toBeNull();
    expect(z.meldung).toMatch(/ließ sich nicht rückgängig machen/);
  }, 10000);
});

describe("Offene Seiten zeigen den heutigen Stand", () => {
  it("der Artikel nach dem Speichern, ohne einen anderen Editor zu stören", async () => {
    const z = zustand(EDITOR);
    const artikel = render(MitSeite, { zustand: z, seite: ARTIKEL });
    await within(artikel.container).findByText("Alt.");
    const besuche = JSON.stringify(besucht);
    await editor(z);
    vi.mocked(ladeEntwurf).mockClear();
    await schreibeAbsatz(1, "NEUER");
    await strgS();
    await within(artikel.container).findByText("NEUER", {}, { timeout: 4000 });
    expect(text()).toBe("NEUER");
    expect(ladeEntwurf, "der Editor lädt nicht neu").not.toHaveBeenCalled();
    expect(JSON.stringify(besucht), "das Neuladen ist kein Besuch").toBe(besuche);
  }, 10000);

  it("die Kategorie nach dem Löschen und Zurückholen, und der Editor bleibt geschützt", async () => {
    const z = zustand(EDITOR);
    const seite = render(MitSeite, { zustand: z, seite: "kategorie:w:lebewesen" });
    const kategorie = within(seite.container);
    await kategorie.findByText("Alt");
    await editor(z);
    await fireEvent.click(knopf("Löschen"));
    await waitFor(() => expect(kategorie.queryByText("Alt")).toBeNull());
    await z.zurueck();
    expect(await kategorie.findByText("Alt")).toBeTruthy();
    expect(ungespeichert.offen()).toHaveLength(0);
    await tippe("Weiter geschrieben");
    expect(ungespeichert.offen()).toHaveLength(1);
    await strgS();
    await waitFor(() => expect(ablage.titel).toBe("Weiter geschrieben"), { timeout: 4000 });
    expect(await kategorie.findByText("Weiter geschrieben")).toBeTruthy();
  }, 10000);
});

describe("Seitenwechsel im selben Tab", () => {
  it("schützt den nächsten Editor, auch wenn vorher schon einer offen war", async () => {
    const { rerender } = await editor();
    await rerender({ seite: "bearbeiten:w:berta0001" });
    await warte(20);
    await tippe("Berta");
    expect(ungespeichert.offen()).toHaveLength(1);
  });
});

describe("Gespeicherte Listen", () => {
  const namen = () => (ablage.listen as GespeicherteListe[]).map((l) => l.name);
  const finde = (name: string) => (ablage.listen as GespeicherteListe[]).find((l) => l.name === name);

  async function loesche(name: string) {
    const z = zustand("listen:w");
    render(MitSeite, { zustand: z, seite: "listen:w" });
    await fireEvent.click(await screen.findByRole("button", { name }));
    await fireEvent.click(await screen.findByRole("button", { name: "Löschen" }));
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    return z;
  }

  it("Rückgängig holt nur die gelöschte Liste zurück", async () => {
    ablage.listen = [{ name: "Städte" }, { name: "Orden", kategorie: "a" }];
    const z = await loesche("Orden");
    ablage.listen = [...ablage.listen, { name: "Flüsse" }];
    await z.verlauf.zurueck();
    expect(namen()).toEqual(["Städte", "Flüsse", "Orden"]);
    await z.verlauf.wieder();
    expect(namen()).toEqual(["Städte", "Flüsse"]);
  });

  it("behält beide, wenn es den Namen inzwischen wieder gibt", async () => {
    ablage.listen = [{ name: "Orden", kategorie: "alt" }];
    const z = await loesche("Orden");
    ablage.listen = [{ name: "orden", kategorie: "neu" }];
    await z.verlauf.zurueck();
    expect(finde("orden")?.kategorie).toBe("neu");
    expect(finde("Orden (wiederhergestellt)")?.kategorie).toBe("alt");
    await z.verlauf.wieder();
    expect(namen(), "Wiederholen nimmt nur die zurückgeholte weg").toEqual(["orden"]);
    await z.verlauf.zurueck();
    expect(namen()).toEqual(["orden", "Orden (wiederhergestellt)"]);
  });

  it("eine neue Liste ersetzt keine gleichnamige", async () => {
    ablage.listen = [{ name: "Städte", kategorie: "alt" }];
    const z = zustand("listen:w");
    render(MitSeite, { zustand: z, seite: "listen:w" });
    await fireEvent.click(await screen.findByRole("button", { name: "Neue Liste" }));
    const dialog = within(await screen.findByRole("dialog", { name: "Neue Liste" }));
    await fireEvent.input(dialog.getByRole("textbox", { name: "Name der Liste" }), { target: { value: "Stadte" } });
    await fireEvent.click(dialog.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(namen()).toEqual(["Städte", "Stadte (2)"]));
    expect(z.notiz).toMatch(/gibt es schon/);
  });
});

describe("Angefangene Notizen", () => {
  const notizen = () => ((ablage.ecke as LeseEcke).notiz ?? []).map((n) => n.text);
  const orte = [
    { ort: "unter dem Artikel", komponente: LeseeckeArtikel, eigenschaften: { bereich: "w", kennung: "anna00001", titel: "Anna" }, feld: "Meine Notiz", speichern: "Notiz speichern" },
    { ort: "in der Lese-Ecke", komponente: Leseeckeinhalt, eigenschaften: { bereich: "w" }, feld: "Text der Notiz", speichern: "Speichern" },
  ];

  describe.each(orte)("$ort", ({ komponente, eigenschaften, feld, speichern }) => {
    async function schreibeNotiz(wert: string) {
      const z = zustand();
      const r = render(MitKomponente, { zustand: z, komponente: komponente as never, eigenschaften });
      await fireEvent.click(await screen.findByRole("button", { name: "Neue Notiz" }));
      await fireEvent.input(await screen.findByRole("textbox", { name: feld }), { target: { value: wert } });
      return { z, ...r };
    }

    it("bleiben stehen, wenn das Speichern scheitert", async () => {
      const { z } = await schreibeNotiz("Lange Gedanken");
      vi.mocked(speichereLeseEcke).mockRejectedValueOnce({ meldung: "Die Datei ist gesperrt." });
      await fireEvent.click(knopf(speichern));
      await waitFor(() => expect(z.notiz).toMatch(/gesperrt/));
      expect((screen.getByRole("textbox", { name: feld }) as HTMLTextAreaElement).value).toBe("Lange Gedanken");
      expect(z.verlauf.naechsterZurueck).toBeNull();
      await fireEvent.click(knopf(speichern));
      await waitFor(() => expect(screen.queryByRole("textbox", { name: feld })).toBeNull());
      expect(notizen()).toEqual(["Lange Gedanken"]);
    });

    it("speichert die App beim Verlassen still", async () => {
      await schreibeNotiz("Halb fertig");
      expect(ungespeichert.offen()).toHaveLength(1);
      expect(await ungespeichert.pruefe()).toBe(true);
      expect(ungespeichert.frage, "ohne Rückfrage").toBeNull();
      expect(notizen()).toEqual(["Halb fertig"]);
      expect(ungespeichert.offen()).toHaveLength(0);
    });

    it("sind auch gespeichert, wenn die Seite einfach verschwindet, nach „Abbrechen“ aber nicht", async () => {
      const { unmount } = await schreibeNotiz("Unterwegs");
      unmount();
      await waitFor(() => expect(notizen()).toEqual(["Unterwegs"]));
      const zweite = await schreibeNotiz("Doch nicht");
      await fireEvent.click(knopf("Abbrechen"));
      zweite.unmount();
      await warte(20);
      expect(notizen()).toEqual(["Unterwegs"]);
    });
  });
});

describe("Eine angefangene Notiz zu einer Präsentation", () => {
  const notizen = () => ((ablage.ecke as LeseEcke).notiz ?? []).map((n) => n.text);
  const feld = () => screen.getByPlaceholderText("Deine Notiz …") as HTMLTextAreaElement;
  async function schreibeNotiz(wert: string) {
    const seite = "praesentation:w:karte001";
    const z = zustand(seite);
    const r = render(MitSeite, { zustand: z, seite });
    await waitFor(() => expect((knopf("Notiz") as HTMLButtonElement).disabled).toBe(false));
    await fireEvent.click(knopf("Notiz"));
    await fireEvent.input(feld(), { target: { value: wert } });
    return { z, ...r };
  }

  it("speichert die App beim Verlassen still", async () => {
    await schreibeNotiz("Halb fertig");
    expect(await ungespeichert.pruefe()).toBe(true);
    expect(notizen()).toEqual(["Halb fertig"]);
  });

  it("speichert die App nur einmal, wenn man gleich nach dem Knopf geht", async () => {
    const { unmount } = await schreibeNotiz("Einmal");
    const sofort = vi.mocked(speichereLeseEcke).getMockImplementation()!;
    vi.mocked(speichereLeseEcke).mockImplementation(async (b, e) => (await warte(20), sofort(b, e)));
    await fireEvent.click(knopf("In die Lese-Ecke"));
    expect(await ungespeichert.pruefe()).toBe(true);
    unmount();
    await warte(60);
    expect(notizen()).toEqual(["Einmal"]);
  });

  it("ist auch gespeichert, wenn die Seite einfach verschwindet, nach „Abbrechen“ aber nicht", async () => {
    const { unmount } = await schreibeNotiz("Unterwegs");
    unmount();
    await waitFor(() => expect(notizen()).toEqual(["Unterwegs"]));
    const zweite = await schreibeNotiz("Doch nicht");
    await fireEvent.click(knopf("Abbrechen"));
    zweite.unmount();
    await warte(20);
    expect(notizen()).toEqual(["Unterwegs"]);
  });

  it("bleibt stehen, wenn man das Feld zuklappt oder das Speichern scheitert", async () => {
    const { z } = await schreibeNotiz("Lange Gedanken");
    await fireEvent.click(knopf("Notiz"));
    expect(screen.queryByPlaceholderText("Deine Notiz …")).toBeNull();
    await fireEvent.click(knopf("Notiz"));
    expect(feld().value).toBe("Lange Gedanken");
    vi.mocked(speichereLeseEcke).mockRejectedValueOnce({ meldung: "Die Datei ist gesperrt." });
    await fireEvent.click(knopf("In die Lese-Ecke"));
    await waitFor(() => expect(z.notiz).toMatch(/gesperrt/));
    expect(feld().value).toBe("Lange Gedanken");
  });
});

describe("Präsentationen im Papierkorb", () => {
  it.each(["praesentationen:w", "praesentation:w:karte001"])("Wiederholen legt sie wirklich wieder hinein (%s)", async (seite) => {
    const z = zustand(seite);
    render(MitSeite, { zustand: z, seite });
    if (seite.startsWith("praesentationen")) await fireEvent.click(await screen.findByRole("button", { name: /in den Papierkorb/ }));
    else {
      await fireEvent.click(await screen.findByRole("button", { name: "Name und Sichtbarkeit" }));
      await fireEvent.click(await screen.findByRole("button", { name: /In den Papierkorb/ }));
    }
    await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
    expect(ablage.weggeworfen).toHaveLength(1);
    for (let i = 0; i < 2; i++) {
      await z.verlauf.zurueck();
      expect(ablage.weggeworfen, "der neue Eintrag kommt zurück, nicht der erste").toEqual([]);
      await z.verlauf.wieder();
      expect(ablage.weggeworfen).toHaveLength(1);
    }
  });
});
