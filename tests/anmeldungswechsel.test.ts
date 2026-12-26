// Wechsel von Anmeldung, Ansicht und Datenordner im laufenden Fenster: Was
// das Fenster gemerkt hat, gilt nur für die Anmeldung, zu der es gehört.
// Alle Namen sind erfunden.
import { fireEvent, render, screen } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

const kern = vi.hoisted(() => ({ lauscher: [] as string[], pause: 0 }));

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  dateiUrl: (pfad: string) => `medien://${pfad}`,
  ladeWikiuebersicht: vi.fn(async () => ({ kategorien: [], ohne_kategorie: 0, gesamt: 0, staende: [], unlesbar: 0, kalender: [], standardkalender: null })),
  ladeLeseEcke: vi.fn(),
  speichereLeseEcke: vi.fn(),
  ladeAussehen: vi.fn(async () => Promise.reject("fehlt")),
  ladeSchutz: vi.fn(),
  ladeAppInfo: vi.fn(async () => ({ name: "Kaiserreich", version: "0", formatversion: 1 })),
  ladeDatenort: vi.fn(async () => ({ pfad: "D:/Probe", art: "standard" })),
  ladeArbeitsbereiche: vi.fn(async () => []),
  ladeBedienung: vi.fn(async () => ({
    fenstername: "main",
    hauptfenster: true,
    tabs: null,
    fenster: { modus: "fenster", seitenleiste: true, geloeste_merken: true },
    tastenkuerzel: {},
    allgemein: { eingerichtet: true },
  })),
  ladeSitzung: vi.fn(async () => null),
  speichereSitzung: vi.fn(async () => {}),
  ladeHauptmenue: vi.fn(async () => null),
  ladeSchoner: vi.fn(async () => null),
  waermeWikiVor: vi.fn(async () => {}),
  ladeSicherung: vi.fn(async () => ({ problem: null })),
  ladeUpdate: vi.fn(async () => null),
  ladeFehlerbericht: vi.fn(async () => null),
  holeEinspielergebnis: vi.fn(async () => null),
  ladeEinrichtung: vi.fn(async () => Promise.reject("fehlt")),
  ladePostfach: vi.fn(async () => ({ feedback: [], notizen: [], kommentare: [], boegen: [] })),
  ladeSpielerlage: vi.fn(async () => ({ nur_hier: false, server_da: false, alte_daten: null })),
  anderswoUngespeichert: vi.fn(async () => false),
  sperreApp: vi.fn(async () => {}),
  zeigeAls: vi.fn(),
  waehleDatenordner: vi.fn(),
  loeseFenster: vi.fn(),
  spieleUpdateEin: vi.fn(async () => {}),
  ladeKonten: vi.fn(),
  ladeStammbaum: vi.fn(),
  beantworteSchliessen: vi.fn(async () => {}),
  fensterAktion: vi.fn(async () => {}),
}));

import { hoere, ladeArbeitsbereiche, ladePostfach, ladeKonten, ladeLeseEcke, ladeStammbaum, ladeSchutz, ladeSpielerlage, ladeWikiuebersicht, loeseFenster, speichereLeseEcke, sperreApp, waehleDatenordner, zeigeAls, type Leseansicht, type Schutz, type Uebersicht } from "../src/lib/kern";
import UpdateKarte from "../src/ansichten/UpdateKarte.svelte";
import { freigabeliste, ladeFreigabeliste, vergissFreigaben } from "../src/lib/freigaben.svelte";
import { wartendesEinfuegen } from "../src/lib/leeren";
import { aendereLeseecke, ladeLeseecke, leseecken } from "../src/lib/leseecke.svelte";
import { ungespeichert } from "../src/lib/ungespeichert.svelte";
import { artikeltitel, besucht, ladeUebersicht, merkeBesuch, praesentationsnamen, suchvorlage, uebersichten } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const offen: Schutz = { eingerichtet: true, zweifaktor: false, verschluesselung: true, umstellung: false, notfallcodes: 0, gesperrt: false, problem: null };
const notiz = (text: string) => ({ id: text, artikel: "anna00001", text, geaendert: "2026-12-18T10:00:00Z" });
const ecke = (text: string): Leseansicht => ({ artikel: {}, notiz: [notiz(text)] });
const texte = () => leseecken["w"]?.notiz?.map((n) => n.text);

/** Sperrt die App und meldet sich neu an. */
async function wechsleAnmeldung(z: Zustand) {
  vi.mocked(ladeSchutz).mockResolvedValue({ ...offen, gesperrt: true });
  await z.sperre();
  vi.mocked(ladeSchutz).mockResolvedValue(offen);
  await z.nachAnmeldung({ schutz: offen, notfallcode_benutzt: false } as never);
}

beforeEach(() => {
  vi.clearAllMocks();
  kern.lauscher = [];
  vergissFreigaben();
  for (const merker of [leseecken, uebersichten]) for (const k of Object.keys(merker)) delete merker[k];
  vi.mocked(ladeSchutz).mockResolvedValue(offen);
  vi.mocked(hoere).mockImplementation((async (name: string) => {
    await new Promise((r) => setTimeout(r, 5));
    kern.lauscher.push(name);
    return () => void kern.lauscher.splice(kern.lauscher.indexOf(name), 1);
  }) as never);
});

async function geladen() {
  const z = new Zustand();
  await z.lade();
  return z;
}

describe("Neue Anmeldung im selben Fenster", () => {
  it("beginnt ohne das Gemerkte der vorigen", async () => {
    const z = await geladen();
    leseecken["w"] = ecke("alt");
    uebersichten["w"] = { kategorien: [] } as unknown as Uebersicht;
    merkeBesuch("artikel:w:anna00001", "Anna");
    praesentationsnamen["p1"] = "Abend";
    suchvorlage.bereich = "w";
    suchvorlage.suche = { name: "Suche" } as never;
    wartendesEinfuegen.set("bearbeiten:w:anna00001", "Text");
    await wechsleAnmeldung(z);
    expect([leseecken, uebersichten, artikeltitel, praesentationsnamen].map((m) => Object.keys(m))).toEqual([[], [], [], []]);
    expect(besucht).toEqual([]);
    expect(suchvorlage).toEqual({ bereich: "", suche: null });
    expect(wartendesEinfuegen.size).toBe(0);

    vi.mocked(ladeLeseEcke).mockResolvedValue(ecke("eigene"));
    vi.mocked(speichereLeseEcke).mockImplementation(async (_b, e) => ({ ...e, artikel: {} }) as Leseansicht);
    await aendereLeseecke("w", (e) => ({ ...e, notiz: [...(e.notiz ?? []), notiz("neu")] }));
    expect(vi.mocked(speichereLeseEcke).mock.calls[0][1].notiz?.map((n) => n.text)).toEqual(["eigene", "neu"]);
    z.beende();
  });

  it("verwirft Antworten, die noch zur vorigen Anmeldung gehören, und fragt neu", async () => {
    const z = await geladen();
    let antworteEcke!: (e: Leseansicht) => void;
    let antworteUebersicht!: (u: Uebersicht) => void;
    vi.mocked(ladeLeseEcke).mockReturnValueOnce(new Promise((r) => (antworteEcke = r))).mockResolvedValue(ecke("eigene"));
    vi.mocked(ladeWikiuebersicht)
      .mockReturnValueOnce(new Promise((r) => (antworteUebersicht = r)))
      .mockResolvedValue({ gesamt: 2 } as Uebersicht);
    const anfragen = [ladeLeseecke("w"), ladeUebersicht("w")];
    await wechsleAnmeldung(z);
    antworteEcke(ecke("alt"));
    antworteUebersicht({ gesamt: 1 } as Uebersicht);
    await Promise.all(anfragen);
    expect(texte()).toEqual(["eigene"]);
    expect(uebersichten["w"].gesamt).toBe(2);
    z.beende();
  });

  it("bricht eine Änderung ab, die noch auf die vorige Anmeldung wartet", async () => {
    const z = await geladen();
    let antworte!: (e: Leseansicht) => void;
    vi.mocked(ladeLeseEcke).mockReturnValueOnce(new Promise((r) => (antworte = r))).mockResolvedValue(ecke("eigene"));
    const aenderung = aendereLeseecke("w", (e) => ({ ...e, notiz: [notiz("spät")] }));
    const abgelehnt = expect(aenderung).rejects.toMatchObject({ art: "anmeldung_gewechselt" });
    await new Promise((r) => setTimeout(r));
    await wechsleAnmeldung(z);
    antworte(ecke("alt"));
    await abgelehnt;
    expect(speichereLeseEcke).not.toHaveBeenCalled();
    z.beende();
  });
});

describe("Vom Stand der vorigen Anmeldung bleibt nichts", () => {
  /** Meldet dem Fenster etwas, als käme es vom Kern. */
  const melde = (name: string, inhalt: unknown) => (vi.mocked(hoere).mock.calls.filter(([n]) => n === name).at(-1)![1] as (n: unknown) => void)({ von: "app", inhalt });
  const konten = (name: string) => ({ konten: [{ kennung: name, anzeigename: name, geloescht: null }], gruppen: [], spielleitung: null }) as never;
  const spaeter = <T,>() => {
    let antworte!: (wert: T) => void;
    return { antwort: new Promise<T>((r) => (antworte = r)), antworte: (wert: T) => antworte(wert) };
  };

  it("die Namen der Spieler werden neu geholt", async () => {
    const z = await geladen();
    vi.mocked(ladeKonten).mockResolvedValueOnce(konten("Alter Spieler")).mockResolvedValue(konten("Neuer Spieler"));
    await ladeFreigabeliste();
    expect(freigabeliste.spieler.map((s) => s.name)).toEqual(["Alter Spieler"]);
    await wechsleAnmeldung(z);
    expect(freigabeliste.spieler).toEqual([]);
    await ladeFreigabeliste();
    expect(freigabeliste.spieler.map((s) => s.name)).toEqual(["Neuer Spieler"]);
    z.beende();
  });

  it("späte Antworten schreiben nichts mehr", async () => {
    const z = await geladen();
    const [namen, baum, bereiche, feedback] = [spaeter<never>(), spaeter<never>(), spaeter<never>(), spaeter<never>()];
    vi.mocked(ladeKonten).mockReturnValueOnce(namen.antwort).mockResolvedValue(konten("Neuer Spieler"));
    vi.mocked(ladeStammbaum).mockReturnValueOnce(baum.antwort);
    const liste = ladeFreigabeliste();
    render(MitSeite, { zustand: z, seite: "stammbaum:w:baum00001" });
    vi.mocked(ladeArbeitsbereiche).mockReturnValueOnce(bereiche.antwort);
    const lauf = z.ladeBereiche();
    vi.mocked(ladePostfach).mockReturnValueOnce(feedback.antwort);
    z.ladePostzahl();
    await wechsleAnmeldung(z);
    namen.antworte(konten("Alter Spieler"));
    baum.antworte({ titel: "Geheimer Titel", roh: {}, personen: [], linien: [], arten: [], baeume: [] } as never);
    bereiche.antworte([{ id: "g", name: "Geheime Welt", art: "welt" }] as never);
    feedback.antworte({ feedback: [{ id: "a", name: "Berta", text: "", zeit: 1, status: "neu" }], notizen: [], kommentare: [], boegen: [] } as never);
    await Promise.all([liste, lauf]);
    await new Promise((r) => setTimeout(r, 20));
    expect(freigabeliste.spieler.map((s) => s.name)).toEqual(["Neuer Spieler"]);
    expect(Object.values(artikeltitel)).toEqual([]);
    expect(z.bereiche).toEqual([]);
    expect(z.postNeu).toBe(0);
    z.beende();
  });

  it("nach dem Sperren steht keine Nachricht mehr da, und es kommt keine neue", async () => {
    const z = await geladen();
    melde("feedback", { namen: ["Berta"], neu: 3 });
    expect(z.notiz).toMatch(/Berta/);
    vi.mocked(ladeSchutz).mockResolvedValue({ ...offen, gesperrt: true });
    await z.sperre();
    expect([z.notiz, z.notizZiel, z.meldung, z.postNeu]).toEqual([null, null, null, 0]);
    melde("feedback", { namen: ["Berta"], neu: 4 });
    expect([z.notiz, z.postNeu]).toEqual([null, 0]);
    z.beende();
  });

  it("ein Schritt, der beim Wechsel noch zurückgenommen wird, lässt sich danach nicht wiederholen", async () => {
    const z = await geladen();
    const lauf = spaeter<void>();
    z.verlauf.merke({ name: "Alt", zurueck: () => lauf.antwort, wieder: async () => {} });
    const zurueck = z.zurueck();
    await wechsleAnmeldung(z);
    lauf.antworte();
    await zurueck;
    expect(z.verlauf.naechsterWieder).toBeNull();
    expect(z.notiz).toBeNull();
    z.beende();
  });

  it("Verworfenes gilt wieder als offen, wenn ein anderes Fenster offen bleiben will", async () => {
    const z = await geladen();
    const ab = ungespeichert.melde(z.flaeche.aktiverTab().nr, { name: () => "Präsentation „Eins“", offen: () => true, sichere: async () => false });
    const weg = z.schliesseFenster();
    await vi.waitFor(() => expect(ungespeichert.frage).not.toBeNull());
    ungespeichert.frage!.antworte("verwerfen");
    await weg;
    expect(ungespeichert.offen()).toHaveLength(0);
    melde("schliessen_abgebrochen", null);
    expect(ungespeichert.offen()).toHaveLength(1);
    ab();
    z.beende();
  });
});

describe("Meldungen der anderen Fenster", () => {
  it("kommen nach zwei Durchgängen hintereinander nur einmal an", async () => {
    const z = await geladen();
    await vi.waitFor(() => expect(kern.lauscher).toContain("tabgabe"));
    // Der Kern meldet den Wechsel selbst, und das Fenster beginnt auch von sich aus neu.
    const beiWechsel = vi.mocked(hoere).mock.calls.find(([name]) => name === "datenwechsel")![1] as (n: unknown) => void;
    vi.mocked(waehleDatenordner).mockImplementation(async () => {
      beiWechsel({ von: "app", inhalt: null });
      return { pfad: "D:/Andere", art: "gewaehlt" };
    });
    expect(await z.wechsleDatenordner("waehlen")).toBe(true);
    await new Promise((r) => setTimeout(r, 30));
    expect(kern.lauscher.filter((n) => n === "tabgabe")).toHaveLength(1);
    z.beende();
    expect(kern.lauscher).toEqual([]);
  });
});

describe("Verworfenes gilt wieder als offen, wenn das Verlassen nicht zustande kommt", () => {
  const wege: [string, (z: Zustand) => Promise<unknown>][] = [
    ["der Ordnerdialog wird abgebrochen", (z) => (vi.mocked(waehleDatenordner).mockResolvedValue(null), z.wechsleDatenordner("waehlen"))],
    ["der Ordner lässt sich nicht nutzen", (z) => (vi.mocked(waehleDatenordner).mockRejectedValue({ meldung: "Geht nicht." }), z.wechsleDatenordner("waehlen").catch(() => {}))],
    ["das Sperren scheitert", (z) => (vi.mocked(sperreApp).mockRejectedValueOnce({ meldung: "Geht nicht." }), z.sperre())],
    ["die andere Ansicht scheitert", (z) => (vi.mocked(zeigeAls).mockRejectedValueOnce({ meldung: "Geht nicht." }), z.zeigeAls(null))],
    ["das Lösen des Tabs scheitert", (z) => (vi.mocked(loeseFenster).mockRejectedValueOnce({ meldung: "Geht nicht." }), z.loese())],
  ];
  for (const [name, geh] of wege) {
    it(name, async () => {
      const z = await geladen();
      const ab = ungespeichert.melde(z.flaeche.aktiverTab().nr, { name: () => "Präsentation „Eins“", offen: () => true, sichere: async () => false });
      const weg = geh(z);
      await vi.waitFor(() => expect(ungespeichert.frage).not.toBeNull());
      ungespeichert.frage!.antworte("verwerfen");
      await weg;
      expect(ungespeichert.offen()).toHaveLength(1);
      ab();
      z.beende();
    });
  }

  it("das Update wird abgebrochen", async () => {
    const z = await geladen();
    z.update = { version: "1.0.0", moeglich: true, angebot: { version: "1.0.1" } } as never;
    const ab = ungespeichert.melde(1, { name: () => "Präsentation „Eins“", offen: () => true, sichere: async () => false });
    render(MitKomponente, { zustand: z, komponente: UpdateKarte });
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt aktualisieren" }));
    await vi.waitFor(() => expect(ungespeichert.frage).not.toBeNull());
    ungespeichert.frage!.antworte("verwerfen");
    await screen.findByRole("button", { name: "Update abbrechen" });
    expect(ungespeichert.offen()).toHaveLength(0);
    const melde = vi.mocked(hoere).mock.calls.find(([name]) => name === "updatelauf")![1] as (n: unknown) => void;
    melde({ von: "app", inhalt: { phase: "laden", fertig: 0, gesamt: 0, laeuft: false, fehler: null, abgebrochen: true } });
    expect(ungespeichert.offen()).toHaveLength(1);
    ab();
    z.beende();
  });
});

describe("Hinweise nach der Anmeldung eines Spielers (0.4.9)", () => {
  const spieler: Schutz = { ...offen, spielerordner: true, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } } as Schutz;
  const melde = async (schutz: Schutz) => {
    const z = new Zustand();
    z.melde = vi.fn();
    vi.mocked(ladeSchutz).mockResolvedValue(schutz);
    await z.nachAnmeldung({ schutz, rueckholcode_benutzt: false });
    await new Promise((r) => setTimeout(r, 10));
    return vi.mocked(z.melde).mock.calls.map((c) => c[0]);
  };

  it("sagt, dass alte Notizen verschlossen auf diesem PC liegen", async () => {
    vi.mocked(ladeSpielerlage).mockResolvedValueOnce({ nur_hier: false, server_da: false, alte_daten: { dateien: 2, oeffenbar: true } });
    expect((await melde(spieler)).some((t) => t.includes("noch verschlossen auf diesem PC"))).toBe(true);
  });

  it("sagt sonst nichts und fragt bei der Spielleitung gar nicht", async () => {
    expect((await melde(spieler)).some((t) => t.includes("verschlossen"))).toBe(false);
    vi.mocked(ladeSpielerlage).mockClear();
    await melde(offen);
    expect(ladeSpielerlage).not.toHaveBeenCalled();
  });
});
