// Sitzungen, Quests, Dateien und Blogs in der Oberfläche (0.6.9). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { ungespeichert } from "../src/lib/ungespeichert.svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeRegelwerk: vi.fn(() => Promise.resolve(null)),
  ladeBoegen: vi.fn(() => Promise.resolve([])),
  ladeBogenreise: vi.fn(() => Promise.resolve(null)),
  ladeKonten: vi.fn(() => Promise.resolve({ konten: [], gruppen: [] })),
  ladeKampagnen: vi.fn(),
  ladeKampagnendatei: vi.fn(() => Promise.resolve(null)),
  ladeArtikelansicht: vi.fn(() => Promise.resolve({ titel: "Der Bach" })),
  ladeWikiuebersicht: vi.fn(() => Promise.resolve({ kategorien: [{ kennung: "ort", name: "Orte" }] })),
  legeArtikelAn: vi.fn(() => Promise.resolve("neu0000001")),
  speichereKampagne: vi.fn((_, neu) => Promise.resolve(neu)),
  waehleAblage: vi.fn(),
  liesLieferung: vi.fn(),
  uebernimmLieferung: vi.fn(() => Promise.resolve("waben01")),
  ladeKampagnentexte: vi.fn(() => Promise.resolve({ kampagnen: [], ordner: "C:/Texte", cloud: false, problem: null })),
  schalteKampagnentexte: vi.fn(() => Promise.resolve([{ kampagnen: ["waben01"], ordner: "C:/Texte", cloud: false, problem: null }, false])),
  ladeEigenenBlog: vi.fn(),
  speichereBeitrag: vi.fn(() => Promise.resolve()),
  loescheBeitrag: vi.fn(() => Promise.resolve()),
}));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, darfRegeln: true, schutz: { eingerichtet: true }, bereiche: [{ art: "welt", id: "welt1" }] as unknown[], melde: vi.fn(), verlauf: { merke: vi.fn() }, flaeche: { zeige: vi.fn(), aktiveSeite: "kampagnen" }, verlassePenPaper: vi.fn() } }));
vi.mock("../src/lib/zustand.svelte", async (original) => ({ ...(await original<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import Kampagnenansicht from "../src/ansichten/kampagne/Kampagnenansicht.svelte";
import PenPaperLeiste from "../src/rahmen/PenPaperLeiste.svelte";
import Blogseite from "../src/seiten/Blogseite.svelte";
import Kampagnenseite from "../src/seiten/Kampagnenseite.svelte";
import Tischseite from "../src/seiten/Tischseite.svelte";
import * as kern from "../src/lib/kern";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import { mitbringsel } from "../src/lib/mitbringsel.svelte";

const grund: kern.Kampagne = {
  formatversion: 1, id: "waben01", name: "Der Wabenstreit", stand: "laeuft", plaetze: [], mit_fraktionen: true,
  sitzungen: [{ id: "s1", nummer: 1, titel: "Ankunft", stand: "laeuft" }],
  ereignisse: [{ id: "e1", am: 1, text: "Eine Spur am Bach.", sitzung: "s1", welt: "5. Mai" }],
  quests: [{ id: "q1", titel: "Wache halten", stand: "laeuft", schritte: [{ id: "t1", text: "Einteilen" }] }],
  fraktionen: [{ id: "f1", name: "Imker", sympathien: [{ id: "f2", wert: 0 }] }, { id: "f2", name: "Bären" }],
};
const sicht: kern.Kampagnensicht = {
  id: "waben01", name: "Der Wabenstreit", kurz: "", stand: "laeuft", aussehen: {}, absage: "", absage_bogen: "", nur_voelker: false, voelker: [], freigaben: [], bloecke: [], fraktionen: [],
  plaetze: [{ id: "p1", name: "", freigehalten: false, mein: true, person: null }],
};
const blog: kern.Blog = { id: "c9", name: "Hedda", mein: false, beitraege: [{ id: "b1", bogen: "c9", titel: "Der erste Abend", text: "Nass.", bilder: [], am: 5 }] };
const stand = (mehr: object) => vi.mocked(kern.ladeKampagnen).mockResolvedValue({ kampagnen: [], unlesbar: [], passt_nicht: {}, sichten: [], blogs: {}, ...mehr } as never);
const knopf = (name: string | RegExp) => screen.getByRole("button", { name });
const zuletzt = () => vi.mocked(kern.speichereKampagne).mock.calls.at(-1)![1];

beforeEach(() => {
  vi.clearAllMocks();
  kampagnen.vergiss();
  mitbringsel.clear();
  z.darfRegeln = true;
  stand({ kampagnen: [grund] });
});

describe("am Tisch", () => {
  it("merkt sich ein Ereignis mit einer Zeile und Enter, ohne die Ansicht zu wechseln", async () => {
    render(Tischseite, { kampagne: "waben01", sitzung: "s1" });
    const feld = await screen.findByLabelText<HTMLInputElement>("Was ist passiert?");
    await fireEvent.input(feld, { target: { value: "Der Müller lügt" } });
    await fireEvent.submit(feld.form!);
    await waitFor(() => expect(zuletzt().ereignisse).toHaveLength(2));
    expect(zuletzt().ereignisse![1]).toMatchObject({ text: "Der Müller lügt", sitzung: "s1", welt: "5. Mai" });
    expect(feld.value).toBe("");
    expect(z.flaeche.zeige).not.toHaveBeenCalled();
  });
  it("ändert den Stand einer Quest mit einem Klick und eine Sympathie mit zweien", async () => {
    render(Tischseite, { kampagne: "waben01", sitzung: "s1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Erledigt" }));
    await waitFor(() => expect(zuletzt().quests![0].stand).toBe("erledigt"));
    screen.getByText("Wache halten");
    await fireEvent.click(knopf("Imker"));
    await fireEvent.click(knopf("Imker zu Bären: eine Stufe besser"));
    await waitFor(() => expect(zuletzt().fraktionen![0].sympathien![0]).toMatchObject({ wert: 1, spruenge: [{ sitzung: "s1" }] }));
  });
});

describe("bei der Spielleitung", () => {
  it("öffnet zuerst die Sitzungen und beendet die laufende", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("button", { name: "Sitzung beenden" }));
    await waitFor(() => expect(zuletzt().sitzungen![0].stand).toBe("beendet"));
  });
  it("trägt ein Ereignis in den Editor eines neuen Artikels, erst nur für die Spielleitung", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Ereignisse" }));
    await fireEvent.click(knopf("Ins Wiki übernehmen"));
    await fireEvent.change(screen.getByLabelText("Wohin"), { target: { value: "neu" } });
    await fireEvent.input(await screen.findByLabelText("Titel"), { target: { value: "Der Bach" } });
    await fireEvent.click(knopf("Artikel anlegen und öffnen"));
    await waitFor(() => expect(mitbringsel.size).toBe(1));
    const [[seite, m]] = [...mitbringsel];
    expect(m).toMatchObject({ text: "**5. Mai:** Eine Spur am Bach.", geheim: true, neu: true });
    expect(z.flaeche.zeige).toHaveBeenCalledWith(seite);
    expect(kern.speichereKampagne).not.toHaveBeenCalled();
    await m.onfertig();
    expect(zuletzt().ereignisse![0].wohin).toBe("welt1/neu0000001");
  });
  it("löscht ein Ereignis und holt es zurück", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Ereignisse" }));
    await fireEvent.click(knopf("Löschen"));
    await waitFor(() => expect(zuletzt().ereignisse![0].weg).toBeGreaterThan(0));
    await fireEvent.change(screen.getByLabelText("Zeigen"), { target: { value: "geloescht" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Zurückholen" }));
    await waitFor(() => expect(zuletzt().ereignisse![0].weg).toBeFalsy());
  });
  it("legt Dateien verborgen ab", async () => {
    vi.mocked(kern.waehleAblage).mockResolvedValue({ dateien: [{ name: "Karte", datei: "a.png", groesse: 5 }], abgelehnt: ["„spiel.exe“: Programme gehen nicht."] } as never);
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Dateien" }));
    await fireEvent.click(knopf("Dateien hineinlegen"));
    await waitFor(() => expect(zuletzt().ablage).toHaveLength(1));
    expect(zuletzt().ablage![0].frei).toBeFalsy();
    screen.getByText(/spiel\.exe/);
    await fireEvent.click(screen.getByRole("switch", { name: /Freigegeben/ }));
    await waitFor(() => expect(zuletzt().ablage![0].frei).toBe(true));
  });
  it("übernimmt aus einer Lieferung nur, was angehakt ist", async () => {
    const zeile = (id: string, an: boolean) => ({ id, gruppe: "Fraktionen", titel: id, status: an ? "bestaetigt" : "vorschlag", neu: true, vorher: "", nachher: "x", an });
    vi.mocked(kern.liesLieferung).mockResolvedValue({ ordner: "C:/R", kampagne: "waben01", vorschau: { name: "Waben", kennung: "w", zeilen: [zeile("Fluss", true), zeile("Berg", false)], maengel: [], geht: true, gleich: 0, zettel: [] } } as never);
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Für KI" }));
    await fireEvent.click(knopf("Ordner auswählen"));
    await fireEvent.click(await screen.findByRole("button", { name: "1 übernehmen" }));
    await waitFor(() => expect(kern.uebernimmLieferung).toHaveBeenCalledWith("waben01", "C:/R", ["Fluss"]));
  });
  it("schaltet die Kampagnen-Texte erst mit dem Admin-Passwort ein", async () => {
    render(Kampagnenseite, { id: "waben01" });
    await fireEvent.click(await screen.findByRole("tab", { name: "Für KI" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Einschalten …" }));
    expect(knopf("Einschalten").hasAttribute("disabled")).toBe(true);
    await fireEvent.input(screen.getByLabelText("Admin-Passwort zur Bestätigung"), { target: { value: "erfunden" } });
    await fireEvent.click(knopf("Einschalten"));
    await waitFor(() => expect(kern.schalteKampagnentexte).toHaveBeenCalledWith("waben01", true, "erfunden"));
  });
});

describe("bei den Spielern", () => {
  it("zeigt nur Teile, in denen etwas steht", async () => {
    const { rerender } = render(Kampagnenansicht, { sicht: { ...sicht, plaetze: [] } });
    expect(screen.queryByRole("button", { name: "Quests" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Blogs" })).toBeNull();
    await rerender({ sicht: { ...sicht, quests: [{ id: "q", titel: "Wache", art: "haupt", stand: "laeuft", text: "", artikel: "", auftrag: "", belohnung: "", schritte: [] }] } as never });
    await fireEvent.click(knopf("Quests"));
    screen.getByRole("heading", { name: "Wache" });
    expect(screen.queryByRole("button", { name: "Dateien" })).toBeNull();
  });
  it("listet Blogs in der Leiste, den eigenen immer", async () => {
    z.darfRegeln = false;
    stand({ sichten: [{ ...sicht, blogs: [blog] }] });
    render(PenPaperLeiste);
    const kopf = await screen.findByRole("button", { name: /Blogs/ });
    expect(screen.queryByRole("button", { name: "Hedda" })).toBeNull();
    await fireEvent.click(kopf);
    screen.getByRole("button", { name: "Mein Blog" });
    await fireEvent.click(knopf("Hedda"));
    expect(z.flaeche.zeige).toHaveBeenCalledWith("blog:waben01:c9");
  });
  it("behält einen Entwurf für sich und veröffentlicht auf Knopfdruck", async () => {
    z.darfRegeln = false;
    stand({ sichten: [sicht] });
    vi.mocked(kern.ladeEigenenBlog).mockResolvedValue({ bogen: "c1", entwuerfe: [], beitraege: [] });
    render(Blogseite, { kampagne: "waben01", blog: "mein" });
    await fireEvent.click(await screen.findByRole("button", { name: "Neuer Beitrag" }));
    await fireEvent.input(screen.getByLabelText("Titel"), { target: { value: "Der Bach" } });
    await fireEvent.click(knopf("Als Entwurf behalten"));
    await waitFor(() => expect(kern.speichereBeitrag).toHaveBeenLastCalledWith(expect.objectContaining({ titel: "Der Bach", bogen: "c1", kampagne: "waben01" }), false));
    await fireEvent.click(await screen.findByRole("button", { name: "Neuer Beitrag" }));
    await fireEvent.input(screen.getByLabelText("Beitrag"), { target: { value: "Nass war es." } });
    await fireEvent.click(knopf("Veröffentlichen"));
    await waitFor(() => expect(kern.speichereBeitrag).toHaveBeenLastCalledWith(expect.objectContaining({ text: "Nass war es." }), true));
  });
  it("bleibt nach einem Wechsel des Reiters bei derselben Sitzung und hält Ungespeichertes bereit (0.6.15)", async () => {
    stand({ kampagnen: [{ ...grund, sitzungen: [...grund.sitzungen!, { id: "s2", nummer: 2, titel: "Nachtwache", stand: "geplant" }] }] });
    render(Kampagnenseite, { props: { id: "waben01" } });
    const titel = () => (screen.getByLabelText("Titel") as HTMLInputElement).value;
    await waitFor(() => expect(titel()).toBe("Ankunft"));
    expect(knopf("Mein Spielleiterschirm (privat)")).toBeTruthy();
    await fireEvent.click(knopf(/Nachtwache/));
    vi.mocked(kern.speichereKampagne).mockRejectedValue(new Error("Platte voll"));
    await fireEvent.input(screen.getByLabelText("Titel"), { target: { value: "Lange Nachtwache" } });
    await fireEvent.blur(screen.getByLabelText("Titel"));
    await waitFor(() => expect(knopf("Noch einmal speichern")).toBeTruthy());
    await fireEvent.click(screen.getByRole("tab", { name: "Quests" }));
    await new Promise((r) => setTimeout(r, 0));
    await fireEvent.click(screen.getByRole("tab", { name: "Sitzungen" }));
    expect(titel()).toBe("Nachtwache");
    vi.mocked(kern.speichereKampagne).mockImplementation((_, neu) => Promise.resolve(neu));
    await waitFor(() => knopf("Hier einsetzen"));
    await fireEvent.click(knopf("Hier einsetzen"));
    await waitFor(() => expect(zuletzt().sitzungen!.find((x) => x.id === "s2")!.titel).toBe("Lange Nachtwache"));
    expect(screen.queryByRole("button", { name: "Hier einsetzen" })).toBeNull();
  });

  it("lässt das Schreibfeld offen, wenn der Entwurf sich nicht speichern lässt (0.6.11)", async () => {
    z.darfRegeln = false;
    stand({ sichten: [sicht] });
    vi.mocked(kern.ladeEigenenBlog).mockResolvedValue({ bogen: "c1", entwuerfe: [], beitraege: [] });
    render(Blogseite, { kampagne: "waben01", blog: "mein" });
    await fireEvent.click(await screen.findByRole("button", { name: "Neuer Beitrag" }));
    await fireEvent.input(screen.getByLabelText("Titel"), { target: { value: "Der Bach" } });
    vi.mocked(kern.speichereBeitrag).mockRejectedValueOnce({ art: "Platte", meldung: "Die Platte ist voll." });
    await fireEvent.click(knopf("Als Entwurf behalten"));
    await screen.findByText(/Der Entwurf ließ sich nicht speichern. Dein Text steht noch hier./);
    expect((screen.getByLabelText("Titel") as HTMLInputElement).value, "nichts ist weg").toBe("Der Bach");
    // Solange er nicht liegt, gilt er als ungespeichert; der zweite Versuch gelingt.
    expect(ungespeichert.offen().map((w) => w.name())).toEqual(["Entwurf im Blog „Der Bach“"]);
    await fireEvent.click(knopf("Als Entwurf behalten"));
    await screen.findByRole("button", { name: "Neuer Beitrag" });
    expect(ungespeichert.offen()).toEqual([]);
  });
  it("fragt beim Schließen nach, wenn ein veröffentlichter Beitrag geändert ist (0.6.11)", async () => {
    z.darfRegeln = false;
    stand({ sichten: [sicht] });
    vi.mocked(kern.ladeEigenenBlog).mockResolvedValue({ bogen: "c1", entwuerfe: [], beitraege: [{ id: "b1", bogen: "c1", kampagne: "waben01", titel: "Der Bach", text: "Nass.", am: 1 }] });
    render(Blogseite, { kampagne: "waben01", blog: "mein" });
    await fireEvent.click(await screen.findByRole("button", { name: "Ändern: Der Bach" }));
    expect(ungespeichert.offen(), "unverändert fragt niemand").toEqual([]);
    await fireEvent.input(screen.getByLabelText("Beitrag"), { target: { value: "Sehr nass." } });
    const offen = ungespeichert.offen();
    expect(offen.map((w) => [w.name(), !!w.still])).toEqual([["Änderung am Beitrag „Der Bach“ („Speichern“ veröffentlicht sie)", false]]);
    expect(await offen[0].sichere()).toBe(true);
    expect(kern.speichereBeitrag).toHaveBeenLastCalledWith(expect.objectContaining({ id: "b1", text: "Sehr nass." }), true);
    expect(ungespeichert.offen()).toEqual([]);
  });
  it("lässt an fremden Blogs nichts ändern", async () => {
    z.darfRegeln = false;
    stand({ sichten: [{ ...sicht, blogs: [blog] }] });
    render(Blogseite, { kampagne: "waben01", blog: "c9" });
    await screen.findByRole("heading", { name: "Der erste Abend" });
    expect(screen.queryByRole("button", { name: /Ändern|Löschen|Neuer/ })).toBeNull();
  });
});
