// Abnahme 0.5.7: Lese-Ecke als Baukasten und die Erleichterungen im Wiki.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Ansicht, Kurz, LeseEcke, Papierkorbeintrag, Uebersicht } from "../src/lib/kern";

const kurz = (kennung: string, titel: string, extra: Partial<Kurz> = {}): Kurz =>
  ({ kennung, titel, typ: "lebewesen", unter: null, bild: null, bildmitte: null, stand: null, nur_spielleitung: false, teils_geheim: false, geaendert: "2026-12-01T10:00:00Z", beginn: null, ende: null, untereintraege: 0, ...extra }) as Kurz;
const alle = [kurz("anna00001", "Anna"), kurz("bert00001", "Bert", { geaendert: "2026-12-03T10:00:00Z" }), kurz("cora00001", "Cora"), kurz("dora00001", "Dora")];
const uebersicht = {
  kategorien: [
    { kennung: "lebewesen", name: "Lebewesen", anzahl: 4, ohne_unter: 4, ausgeblendet: false, unter: [] },
    { kennung: "orte", name: "Orte", anzahl: 1, ohne_unter: 1, ausgeblendet: false, unter: [] },
  ],
  ohne_kategorie: 0, gesamt: 5, staende: [], unlesbar: 0, kalender: [], standardkalender: null,
} as unknown as Uebersicht;

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeWikiuebersicht: vi.fn(async () => uebersicht),
  ladeWikiliste: vi.fn(async () => ({ kacheln: alle.map((artikel) => ({ artikel, gehoert_zu: null, kinder: [] })), gesamt: 4, artikel: 4, seite: 1, seiten: 1 })),
  ladeArtikelansicht: vi.fn(async (_b: string, k: string): Promise<Partial<Ansicht>> => ({
    kennung: k, titel: alle.find((a) => a.kennung === k)?.titel ?? k, typ: "lebewesen", kategorie: "Lebewesen", unter: null, stand: null, nur_spielleitung: false, bild: null, bildmitte: null, kopfbild: null,
    tags: ["Müller"], schlagworte: ["Mühle"], pfad: [], zeit: [], felder: [], beziehungen: [],
    absaetze: [
      { id: "a1", html: "<p>Erster Text.</p>", nur_spielleitung: false, ueberschrift: null },
      { id: "b1", html: "<h2>Eins</h2>", nur_spielleitung: false, ueberschrift: null, beitrag: true },
      { id: "b2", html: "<h2>Zwei</h2>", nur_spielleitung: false, ueberschrift: null, beitrag: true },
    ] as never,
    inhalt: [], untereintraege: [], karten: [], erwaehnungen: [], stammbaeume: [], erstellt: "2026-12-01T10:00:00Z", geaendert: "2026-12-01T10:00:00Z",
  })),
  ladeLeseEcke: vi.fn(),
  speichereLeseEcke: vi.fn(),
  ladeZuletztGelesen: vi.fn(async () => [{ artikel: alle[2], kategorie: "Lebewesen" }]),
  ladeOftGelesen: vi.fn(async () => [{ artikel: alle[3], kategorie: "Lebewesen" }]),
  ladeSuchfilter: vi.fn(async () => ({ tags: [], felder: [] })),
  sucheImWiki: vi.fn(async () => ({ treffer: [], gesamt: 0 })),
  ladePapierkorb: vi.fn(),
  ladePraesentationen: vi.fn(async () => []),
}));

import { ladeLeseEcke, ladePapierkorb, speichereLeseEcke, sucheImWiki, type Arbeitsbereich } from "../src/lib/kern";
import * as bausteine from "../src/lib/bausteine";
import { gemeint } from "../src/lib/mehrfach";
import { alsVerweis, fuegeEin, lesbar, teile } from "../src/lib/notiztext";
import { benenneOrdnerUm, FAVORITEN, geordnet, legeMehrere, loeseOrdnerAuf } from "../src/lib/leseordner";
import { leseecken, lesefolge } from "../src/lib/leseecke.svelte";
import { aendereWiki, spielergeraet, wikieinstellungenVon } from "../src/lib/wiki.svelte";
import { belegung, BEFEHLE } from "../src/lib/tasten";
import { Arbeitsflaeche } from "../src/lib/arbeitsflaeche.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

let gespeichert: LeseEcke;
const mitArtikeln = (e: LeseEcke) => ({ ...e, artikel: Object.fromEntries(alle.map((a) => [a.kennung, a])) });
function zustand(rolle: "admin" | "spieler" = "admin") {
  const z = new Zustand();
  z.rolle = rolle;
  z.ansicht = "arbeit";
  z.bereiche = [{ id: "bereich1", name: "Welt", einstellungen: { wiki: {} } } as never];
  return z;
}

beforeEach(() => {
  localStorage.clear();
  spielergeraet.an = false;
  spielergeraet.werte = {};
  lesefolge.ordner = null;
  for (const k of Object.keys(leseecken)) delete leseecken[k];
  gespeichert = { favoriten: ["bert00001"], ordner: [{ name: "Spielabend", artikel: ["cora00001", "anna00001", "weg000001", "bert00001"] }], notiz: [], spitznamen: {} };
  vi.mocked(ladeLeseEcke).mockImplementation(async () => mitArtikeln(gespeichert));
  let n = 0;
  const mitId = (l: LeseEcke["baustein"]) => l?.map((b) => (b.id ? b : { ...b, id: `b${++n}` }));
  vi.mocked(speichereLeseEcke).mockImplementation(async (_id, e) => {
    gespeichert = { ...e, ...(e.baustein ? { baustein: mitId(e.baustein) } : {}), ...(e.startbaustein ? { startbaustein: mitId(e.startbaustein) } : {}) };
    return mitArtikeln(gespeichert);
  });
});

describe("Bausteine", () => {
  const e: LeseEcke = { favoriten: ["x"], ordner: [{ name: "A", artikel: [] }] };
  it("zeigt ohne eigene Anordnung die bisherige Lese-Ecke (K3) und setzt nur die Anordnung zurück (K2)", () => {
    expect(bausteine.anordnung(e, "leseecke").map((b) => b.art)).toEqual(["favoriten", "ordner", "notizen", "spitznamen"]);
    expect(bausteine.anordnung(e, "start")).toEqual([]);
    const eigen = bausteine.mitAnordnung(e, "leseecke", bausteine.ohneBaustein("notizen"));
    expect(eigen.baustein?.map((b) => b.art)).toEqual(["favoriten", "ordner", "spitznamen"]);
    expect(bausteine.aufStandard(eigen, "leseecke")).toEqual(e);
  });
  it("ordnet um, nach vorn und nach hinten", () => {
    const b = bausteine.anordnung(e, "leseecke");
    expect(bausteine.ziehe("favoriten", "notizen")(b).map((x) => x.id)).toEqual(["ordner", "notizen", "favoriten", "spitznamen"]);
    expect(bausteine.ziehe("spitznamen", "favoriten")(b).map((x) => x.id)).toEqual(["spitznamen", "favoriten", "ordner", "notizen"]);
    expect(bausteine.ziehe("favoriten", "spitznamen")(b).map((x) => x.id).at(-1)).toBe("favoriten");
  });
  it("bietet „Neu für dich“ nur Spielern an und hört bei zwölf auf", () => {
    const b = bausteine.anordnung(e, "leseecke");
    expect(bausteine.fehlende(b, false)).not.toContain("neu");
    expect(bausteine.fehlende(b, true)).toContain("neu");
    expect(bausteine.fehlende(Array.from({ length: 12 }, (_, i) => ({ id: `${i}`, art: "text" })), true)).toEqual([]);
  });
  it("folgt einem Ordner beim Umbenennen und Auflösen", () => {
    const mit: LeseEcke = { ...e, baustein: [{ id: "1", art: "ordnerinhalt", ordner: "A" }], startbaustein: [{ id: "2", art: "ordnerinhalt", ordner: "A" }] };
    const um = benenneOrdnerUm(mit, "A", "B");
    expect([um.baustein?.[0].ordner, um.startbaustein?.[0].ordner]).toEqual(["B", "B"]);
    expect(loeseOrdnerAuf(um, "B")).toMatchObject({ baustein: [], startbaustein: [] });
  });
});

describe("Ordner und Notizen", () => {
  it("legt mehrere ohne Doppel hinein (K8)", () => {
    const e: LeseEcke = { favoriten: ["a"], ordner: [{ name: "A", artikel: ["b"] }] };
    expect(legeMehrere(e, ["c", "b", "c", "d"], "A").ordner?.[0].artikel).toEqual(["b", "c", "d"]);
    expect(legeMehrere(e, ["b", "a"], FAVORITEN).favoriten).toEqual(["a", "b"]);
  });
  it("zeigt einen Ordner in seiner Reihenfolge, ohne Gesperrtes", () => {
    const artikel = mitArtikeln({}).artikel;
    const o = { name: "A", artikel: ["cora00001", "weg000001", "bert00001", "anna00001"] };
    const namen = (x: typeof o & { sortierung?: string }) => geordnet(x, artikel).map((a) => a.titel);
    expect(namen(o)).toEqual(["Cora", "Bert", "Anna"]);
    expect(namen({ ...o, sortierung: "name" })).toEqual(["Anna", "Bert", "Cora"]);
    expect(namen({ ...o, sortierung: "geaendert" })[0]).toBe("Bert");
  });
  it("liest Verweise in Notizen und setzt sie an den Zeiger", () => {
    const v = alsVerweis("Haus [[alt]] | neu", "haus00001");
    expect(teile(`Siehe ${v}.`)).toEqual([{ text: "Siehe " }, { text: "Haus [alt] / neu", kennung: "haus00001" }, { text: "." }]);
    expect(lesbar(`Siehe ${v}.`)).toBe("Siehe Haus [alt] / neu.");
    expect(lesbar("[[ohne Kennung]]")).toBe("[[ohne Kennung]]");
    expect(fuegeEin("Frag morgen", 4, "[[Anna|anna00001]]").text).toBe("Frag [[Anna|anna00001]] morgen");
  });
});

describe("Lese-Ecke einrichten", () => {
  const seite = "leseecke:bereich1";
  it("eine freie Notiz kommt ohne Artikelfeld aus dem Kern und steht trotzdem da", async () => {
    gespeichert = { ...gespeichert, notiz: [{ id: "n1", text: "Frag nach [[Anna|anna00001]]", geaendert: "2026-12-24T10:00:00Z" } as never] };
    render(MitSeite, { zustand: zustand(), seite });
    expect(await screen.findByText("Freie Notizen")).toBeTruthy();
    expect(await screen.findByRole("button", { name: "Anheften" })).toBeTruthy();
  });

  it("bewegt, blendet aus und holt zurück, nur im Einrichten (K1, K2)", async () => {
    render(MitSeite, { zustand: zustand(), seite });
    await screen.findByRole("button", { name: "Einrichten" });
    expect(screen.queryByRole("button", { name: /ausblenden/ }), "außerhalb ist nichts beweglich").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Einrichten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Notizen ausblenden" }));
    await waitFor(() => expect(gespeichert.baustein?.map((b) => b.art)).toEqual(["favoriten", "ordner", "spitznamen"]));
    const wahl = screen.getAllByRole("combobox").find((s) => within(s).queryByRole("option", { name: "Notizen" }))!;
    await fireEvent.change(wahl, { target: { value: within(wahl).getByRole<HTMLOptionElement>("option", { name: "Notizen" }).value } });
    await waitFor(() => expect(gespeichert.baustein?.map((b) => b.art)).toEqual(["favoriten", "ordner", "spitznamen", "notizen"]));
    const vorher = gespeichert.ordner;
    await fireEvent.click(screen.getByRole("button", { name: "Auf Standard setzen" }));
    const ja = screen.queryByRole("dialog");
    if (ja) await fireEvent.click(within(ja).getAllByRole("button")[0]);
    await waitFor(() => expect(gespeichert.baustein).toBeUndefined());
    expect(gespeichert.ordner).toEqual(vorher);
  });
  it("zeigt Unbekanntes aus einer neueren Version nicht und behält es (K7)", async () => {
    gespeichert.baustein = [{ id: "z", art: "zukunft" }, { id: "o", art: "oft" }];
    render(MitSeite, { zustand: zustand(), seite });
    expect(await screen.findByText("Dora")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Einrichten" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Oft besucht ausblenden" }));
    await waitFor(() => expect(gespeichert.baustein?.map((b) => b.art)).toEqual(["zukunft"]));
  });
});

describe("Artikel (0.5.7)", () => {
  const artikel = (k: string) => `artikel:bereich1:${k}`;
  it("blättert im Ordner und überspringt Gesperrtes (K9)", async () => {
    lesefolge.ordner = { bereich: "bereich1", name: "Spielabend" };
    const z = zustand();
    z.flaeche.zeige(artikel("anna00001"));
    render(MitSeite, { zustand: z, seite: artikel("anna00001") });
    const oben = within(await screen.findByRole("navigation", { name: "Im Ordner blättern, oben" }));
    expect(oben.getByText(/2 von 3/)).toBeTruthy();
    await fireEvent.click(oben.getByRole("button", { name: "Nächster" }));
    expect(z.flaeche.aktiveSeite, "der gesperrte dazwischen fehlt").toBe(artikel("bert00001"));
    cleanup();
    render(MitSeite, { zustand: z, seite: artikel("bert00001") });
    const ende = within(await screen.findByRole("navigation", { name: "Im Ordner blättern, oben" }));
    expect(ende.getByRole<HTMLButtonElement>("button", { name: "Nächster" }).disabled).toBe(true);
    cleanup();
    lesefolge.ordner = null;
    render(MitSeite, { zustand: z, seite: artikel("bert00001") });
    await screen.findByText("Erster Text.");
    expect(screen.queryByRole("navigation", { name: /Im Ordner blättern/ })).toBeNull();
  });
  it("klappt alle Beiträge auf und zu", async () => {
    const { container } = render(MitSeite, { zustand: zustand(), seite: artikel("anna00001") });
    await fireEvent.click(await screen.findByRole("button", { name: "Alle aufklappen" }));
    const teile = [...container.querySelectorAll<HTMLDetailsElement>("details.beitrag")];
    expect(teile.map((d) => d.open)).toEqual([true, true]);
    for (const d of teile) await fireEvent(d, new Event("toggle"));
    await fireEvent.click(await screen.findByRole("button", { name: "Alle zuklappen" }));
    expect(teile.map((d) => d.open)).toEqual([false, false]);
  });
  it("sucht mit einem Klick alle Artikel mit einem Schlagwort", async () => {
    const z = zustand();
    render(MitSeite, { zustand: z, seite: artikel("anna00001") });
    await fireEvent.click(await screen.findByRole("button", { name: "Mühle" }));
    expect(z.flaeche.aktiveSeite).toBe("suche:bereich1");
    cleanup();
    render(MitSeite, { zustand: z, seite: "suche:bereich1" });
    await waitFor(() => expect(sucheImWiki).toHaveBeenCalledWith("bereich1", expect.objectContaining({ tags: ["Mühle"], text: "" }), false));
  });
  it("kennt Kürzel für Bearbeiten, Favorit und Lesemodus; Spieler bearbeiten nicht", async () => {
    const z = zustand();
    z.flaeche.zeige(artikel("anna00001"));
    z.fuehreAus("artikel.favorit");
    await waitFor(() => expect(gespeichert.favoriten).toEqual(["bert00001", "anna00001"]));
    z.fuehreAus("artikel.favorit");
    await waitFor(() => expect(gespeichert.favoriten).toEqual(["bert00001"]));
    const s = zustand("spieler");
    s.flaeche.zeige(artikel("anna00001"));
    s.fuehreAus("artikel.bearbeiten");
    s.fuehreAus("artikel.neu");
    expect([s.flaeche.aktiveSeite, s.neuWunsch]).toEqual([artikel("anna00001"), false]);
    render(MitSeite, { zustand: z, seite: artikel("anna00001") });
    await screen.findByText("Erster Text.");
    z.fuehreAus("ansicht.lesemodus");
    await fireEvent.click(await screen.findByRole("button", { name: "Lesemodus beenden" }));
    z.fuehreAus("artikel.bearbeiten");
    expect(z.flaeche.aktiveSeite).toBe("bearbeiten:bereich1:anna00001");
  });
  it("gibt keinem Kürzel eine Taste doppelt", () => {
    const tasten = BEFEHLE.map((b) => b.vorgabe).filter(Boolean);
    expect(new Set(tasten).size).toBe(tasten.length);
    expect(belegung(BEFEHLE, {}).get("F9")).toBe("ansicht.lesemodus");
  });
});

describe("Kategorie (0.5.7)", () => {
  it("meint mit Umschalt alles dazwischen, in beide Richtungen", () => {
    expect(gemeint(["a", "b", "c", "d"], "a", "c", true)).toEqual(["a", "b", "c"]);
    expect(gemeint(["a", "b", "c", "d"], "d", "b", true)).toEqual(["b", "c", "d"]);
    expect(gemeint(["a", "b"], "a", "b", false)).toEqual(["b"]);
    expect(gemeint(["a", "b"], "fort", "b", true)).toEqual(["b"]);
  });
  it("wählt bis dorthin und legt alle in einem Schritt in einen Ordner, auch für Spieler (K8)", async () => {
    const z = zustand("spieler");
    render(MitSeite, { zustand: z, seite: "kategorie:bereich1:lebewesen" });
    await fireEvent.click(await screen.findByRole("button", { name: "Auswählen" }));
    await fireEvent.click(await screen.findByRole("checkbox", { name: "Bert auswählen" }));
    await fireEvent.click(screen.getByRole("checkbox", { name: "Dora auswählen" }), { shiftKey: true });
    expect(screen.getByText("3 Artikel gewählt.")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Alle auf dieser Seite" }));
    expect(screen.getByText("4 Artikel gewählt.")).toBeTruthy();
    await fireEvent.change(screen.getByRole("combobox", { name: "Ordner der Lese-Ecke" }), { target: { value: "Spielabend" } });
    const vorher = vi.mocked(speichereLeseEcke).mock.calls.length;
    await fireEvent.click(screen.getByRole("button", { name: "Hineinlegen" }));
    await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["cora00001", "anna00001", "weg000001", "bert00001", "dora00001"]));
    expect(vi.mocked(speichereLeseEcke).mock.calls.length - vorher).toBe(1);
    await z.verlauf.zurueck();
    await waitFor(() => expect(gespeichert.ordner?.[0].artikel).not.toContain("dora00001"));
  });
  it("merkt sich Sortierung je Kategorie und die dichte Liste", async () => {
    const z = zustand();
    render(MitSeite, { zustand: z, seite: "kategorie:bereich1:lebewesen" });
    await fireEvent.change(await screen.findByRole("combobox", { name: "Sortierung" }), { target: { value: "geaendert" } });
    await waitFor(() => expect(gespeichert.lesen).toEqual({ "sortierung:lebewesen": "geaendert" }));
    await fireEvent.change(screen.getByRole("combobox", { name: "Ansicht" }), { target: { value: "liste" } });
    expect(within(await screen.findByRole("list", { name: "Artikel" })).getAllByRole("link").map((a) => a.textContent)).toEqual(["Anna", "Bert", "Cora", "Dora"]);
    cleanup();
    render(MitSeite, { zustand: zustand(), seite: "kategorie:bereich1:lebewesen" });
    await waitFor(() => expect(screen.getByRole<HTMLSelectElement>("combobox", { name: "Sortierung" }).value).toBe("geaendert"));
    cleanup();
    render(MitSeite, { zustand: zustand(), seite: "kategorie:bereich1:orte" });
    await screen.findByRole("list", { name: "Artikel" });
    expect(screen.getByRole<HTMLSelectElement>("combobox", { name: "Sortierung" }).value).toBe("name");
  });
});

describe("Leseeinstellungen der Spieler auf allen Geräten (A2)", () => {
  const welt = { id: "bereich1", name: "Welt", einstellungen: { wiki: { schriftgrad: 100 } } } as unknown as Arbeitsbereich;
  it("schreibt sie in die Lese-Ecke und liest sie von dort, aber nichts Fremdes", async () => {
    spielergeraet.an = true;
    expect(await aendereWiki(welt, { schriftgrad: 120, ausgeblendet: ["orte"] })).toBeNull();
    expect(gespeichert.lesen).toEqual({ schriftgrad: 120 });
    // Ein anderes Gerät: nichts gemerkt, nur die Lese-Ecke ist da.
    spielergeraet.werte = {};
    leseecken.bereich1 = mitArtikeln({ lesen: { schriftgrad: 130, ausgeblendet: ["lebewesen"], je_seite: "viele" } }) as never;
    const e = wikieinstellungenVon(welt);
    expect([e.schriftgrad, e.ausgeblendet, e.je_seite]).toEqual([130, [], 15]);
    spielergeraet.an = false;
    expect(wikieinstellungenVon(welt).schriftgrad, "für die Spielleitung gilt weiter das Wiki").toBe(100);
  });
});

describe("Tabs und Papierkorb (0.5.7)", () => {
  it("schließt andere und rechts davon, Angeheftete bleiben", () => {
    const f = new Arbeitsflaeche();
    for (const s of ["a", "b", "c", "d"]) f.oeffne(s);
    const tabs = () => f.bereiche[0].tabs.map((t) => t.seite);
    const nr = (s: string) => f.bereiche[0].tabs.find((t) => t.seite === s)!.nr;
    f.hefte(0, nr("a"));
    f.schliesseMehrere(0, nr("c"), "rechts");
    expect(tabs()).not.toContain("d");
    f.schliesseMehrere(0, nr("c"), "andere");
    expect(tabs()).toEqual(["a", "c"]);
    expect(f.aktiveSeite).toBe("c");
    expect(f.schliessbar(0, nr("c"), "andere")).toEqual([]);
  });
  it("sucht und filtert im Papierkorb", async () => {
    const e = (id: string, name: string, art: string) => ({ id, name, art, bereich: "Welt", geloescht: null, problem: null }) as unknown as Papierkorbeintrag;
    vi.mocked(ladePapierkorb).mockResolvedValue([e("1", "Alte Mühle", "artikel"), e("2", "Mühlenbild", "schonerbild"), e("3", "Brücke", "artikel")]);
    render(MitSeite, { zustand: zustand(), seite: "papierkorb" });
    const namen = () => screen.queryAllByTestId("papierkorb-eintrag").map((x) => x.querySelector("strong")?.textContent);
    await waitFor(() => expect(namen()).toHaveLength(3));
    await fireEvent.input(screen.getByRole("searchbox", { name: "Suchen" }), { target: { value: "mühle" } });
    expect(namen()).toEqual(["Alte Mühle", "Mühlenbild"]);
    await fireEvent.change(screen.getByRole("combobox", { name: "Art" }), { target: { value: "artikel" } });
    expect(namen()).toEqual(["Alte Mühle"]);
  });
});
