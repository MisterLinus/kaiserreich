// 0.5.0, Schritt 7: Was die Figur eines Profils sagt und wo sie steht. Dass
// kein Auftrag etwas aus ihr enthält, prüfen die Rust-Tests. Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  dateiUrl: vi.fn(),
  ladeKiakte: vi.fn(),
  ladeKiuebersicht: vi.fn(),
  ladeKiprofile: vi.fn(),
  ladeKiartikelbilder: vi.fn(),
  ladeKibildangaben: vi.fn(),
  nimmKibildAn: vi.fn(),
  nimmKivorschlagAn: vi.fn(),
  setzeKibescheid: vi.fn(),
}));

import beispiel from "../docs/beispiel-ki-profil.json";
import { gemerkt } from "../src/ansichten/ki/entwurf.svelte";
import Emblem from "../src/design/Emblem.svelte";
import * as kern from "../src/lib/kern";
import type { Kiakte, Kiaktenansicht, Kibericht, Kibildvorschlag, Kiemblem, Kiereignis, Kifigur, Kifund, Kiprofilanzeige, Kivorschlag } from "../src/lib/kern";
import { begruessung, berichtsereignis, berichtslage, berichtsspruch, figurname, grusslage, LAGENLISTE, mimik, mitVorrat, probespruch, reaktion, SAETZE, satz, spruch, vergissZettel } from "../src/lib/kifigur";
import { kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import Seite from "../src/seiten/Seite.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";
import MitSeite from "./hilfen/MitSeite.svelte";

const B = "bereich1";
const A = "muehle0001";
const EREIGNISSE: Kiereignis[] = ["gestartet", "fertig", "nichts_gefunden", "gescheitert", "angenommen", "abgelehnt"];

const figur = (mehr: Partial<Kifigur> = {}): Kifigur => ({
  name: "", portraet: null, hintergrund: null, farbe: null, emblem: "feder", persoenlichkeit: "", sprachstil: "", begruessungen: [], reaktionen: {}, ausfuehrlichkeit: "normal", tonfall: "sachlich", ...mehr,
});
const anzeige = (f: Partial<Kifigur> = {}, mehr: Partial<Kiprofilanzeige> = {}): Kiprofilanzeige => ({
  profil: { format: 1, id: "wiki-lektor", name: "Wiki-Lektor", beschreibung: "Prüft Artikel.", funktionen: ["widerspruch"], modell: "claude-sonnet-5-6", verwandte: 15, figur: figur(f) },
  standard: true, geaendert: false, portraet_pfad: null, hintergrund_pfad: null, ...mehr,
});
const profil = (f: Partial<Kifigur> = {}) => anzeige(f).profil;
const alles = { ausfuehrlichkeit: "ausfuehrlich" } as const;

const fund = (nr: number, mehr: Partial<Kifund> = {}) => ({ nr, stufe: "widerspruch", titel: `Fund Nummer ${nr}`, erklaerung: "Zwei Jahre passen nicht.", stellen: [], bescheid: "offen", bescheid_am: null, ...mehr }) as unknown as Kifund;
const vorschlag = (nr: number, mehr: Partial<Kivorschlag> = {}): Kivorschlag => ({
  nr, fund: null, artikel: A, titel: "Mühle", absatz: "st0001", alt: "Alt.", neu: `Neu ${nr}.`, grund: "", abdruck: "", fassung: "", offene_stelle: true, sah_geheimes: false, verdacht: [], verliert: 0, verliert_geheim: 0, bescheid: "offen", bescheid_am: null, ...mehr,
});
const bild = (nr: number, mehr: Partial<Kibildvorschlag> = {}): Kibildvorschlag => ({ nr, pfad: `karten/bild${nr}.png`, pruefwert: "aa", beschreibung: "Eine Mühle.", schlagworte: [], artikel: [], bescheid: "offen", bescheid_am: null, ...mehr });
const ansicht = (bericht: Partial<Kibericht> | null = {}, mehr: Partial<Kiakte> = {}, rest: Partial<Kiaktenansicht> = {}): Kiaktenansicht => ({
  akte: {
    id: "akte00001", wunsch: { bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: A }, profil_name: "Wiki-Lektor", anbieter: "Claude", modell: "claude-sonnet-5-6", blick: "alles",
    begonnen: "2026-12-23T08:00:00Z", beendet: "2026-12-23T08:01:00Z", stand: "fertig", meldung: null, fehler: null, hoechstens: 200_000_000, kosten: 100_000_000, uebertragen: "gesendet",
    artikel: [{ kennung: A, titel: "Mühle", grund: "geprueft", geheim: false, fassung: "a" }], ausgelassen: [], entscheidungen: [],
    bericht: bericht && { modell: "claude-sonnet-5-6", zusammenfassung: "", funde: [], vorschlaege: [], bilder: [], bauauftrag: null, verworfen: { stellen: 0, funde: 0, vorschlaege: 0 }, ...bericht },
    ...mehr,
  },
  unterbrochen: false, lagen: [], ...rest,
});

function zeige(unter?: string, rolle = "admin") {
  const z = new Zustand();
  z.rolle = rolle as Zustand["rolle"];
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  return { z, ...render(MitSeite, { zustand: z, seite: kiseite(B, unter) }) };
}
const mitFigur = (f: Partial<Kifigur> = {}, mehr: Partial<Kiprofilanzeige> = {}) => vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [anzeige(f, mehr)], unlesbar: [] });
/** Zeigt den Bericht in einem echten Tab, damit er merkt, wann er vorn ist. */
function zeigeImTab() {
  const z = new Zustand();
  z.rolle = "admin" as Zustand["rolle"];
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  const seite = kiseite(B, "bericht-akte00001");
  z.flaeche.zeige(seite);
  const tab = z.flaeche.aktiverTab().nr;
  return { z, tab, ...render(MitKomponente, { zustand: z, komponente: Seite, eigenschaften: { seite, tab } }) };
}
/** Die Karte der Figur, ohne doppelte Leerzeichen. */
const karte = (c: Element) => c.querySelector(".figur p")?.textContent?.replace(/\s+/g, " ").trim();

beforeEach(() => {
  vi.resetAllMocks();
  gemerkt.clear();
  vi.mocked(kern.dateiUrl).mockImplementation((pfad) => `bild:${pfad}`);
  vi.mocked(kern.hoere).mockResolvedValue((() => {}) as never);
  vi.mocked(kern.ladeKiakte).mockResolvedValue(ansicht());
  vi.mocked(kern.ladeKiartikelbilder).mockResolvedValue([]);
  vi.mocked(kern.ladeKibildangaben).mockResolvedValue([]);
  vi.mocked(kern.ladeKiuebersicht).mockResolvedValue({ profile: [], modelle: [], verbraucht: 0, reserviert: 0, frei: 1, offen: 0, berichte: { anzahl: 0, bytes: 0, unlesbar: 0 } });
  mitFigur();
});

/** Was keine Figur behaupten soll, die mit der App kommt. */
const VERSPRECHEN = /alles (stimmt|passt|richtig)|(stimmt|passt) alles|kein(e|en)? (Fehler|Widerspr)/i;

describe("Sätze", () => {
  it("verspricht auch im Beispielprofil nichts", () => {
    const { begruessungen, reaktionen } = beispiel.figur;
    expect(Object.keys(reaktionen)).toContain("nichts_gefunden");
    for (const s of [...begruessungen, ...Object.values(reaktionen)]) expect(s).not.toMatch(VERSPRECHEN);
  });

  it("kennt drei Tonfälle mit je sechs Sätzen, die ohne Werte auskommen und nichts versprechen", () => {
    expect(Object.keys(SAETZE)).toEqual(["sachlich", "herzlich", "foermlich"]);
    for (const [tonfall, reihe] of Object.entries(SAETZE)) {
      expect(Object.keys(reihe).sort(), tonfall).toEqual([...EREIGNISSE].sort());
      for (const s of Object.values(reihe)) {
        expect(s, tonfall).not.toMatch(/[{}]/);
        expect(s, tonfall).not.toMatch(VERSPRECHEN);
      }
    }
    expect(new Set(Object.values(SAETZE).flatMap((r) => Object.values(r))).size, "keiner doppelt").toBe(18);
  });

  it("nimmt zuerst den eigenen Satz, sonst den des Tonfalls", () => {
    const p = profil({ tonfall: "herzlich", reaktionen: { fertig: " Die Jahre sind durchgesehen. ", nichts_gefunden: "  " } });
    expect(satz(p, "fertig")).toBe("Die Jahre sind durchgesehen.");
    expect(satz(p, "nichts_gefunden"), "Leeres zählt nicht").toBe(SAETZE.herzlich.nichts_gefunden);
  });

  it("schweigt knapp, meldet normal das Ende und sagt ausführlich zu allem etwas", () => {
    const was = (ausfuehrlichkeit: Kifigur["ausfuehrlichkeit"]) => EREIGNISSE.filter((e) => satz(profil({ ausfuehrlichkeit, reaktionen: { gestartet: "Los.", fertig: "Da." } }), e) !== null);
    expect(was("knapp")).toEqual([]);
    expect(was("normal")).toEqual(["fertig", "nichts_gefunden"]);
    expect(was("ausfuehrlich")).toEqual(EREIGNISSE);
  });

  it("füllt Platzhalter und zeigt nie einen halben Satz", () => {
    const p = profil({ reaktionen: { fertig: "{anzahl} zu „{artikel}“ für {kosten}. {anzahl}! {wetter}" } });
    // „$&“ und eine Klammer im Titel sind nur Text.
    expect(satz(p, "fertig", { anzahl: 3, artikel: "$& {kosten}", kosten: "0,10 $" })).toBe("3 zu „$& {kosten}“ für 0,10 $. 3! {wetter}");
    expect(satz(p, "fertig", { anzahl: 0, artikel: "Mühle", kosten: "0,10 $" }), "Null ist ein Wert").toMatch(/^0 zu/);
    for (const werte of [{}, { anzahl: 3, kosten: "0,10 $" }, { anzahl: 3, artikel: "", kosten: "0,10 $" }, { anzahl: 3, artikel: "Mühle", kosten: null }])
      expect(satz(p, "fertig", werte)).toBe(SAETZE.sachlich.fertig);
  });

  it("wählt eine Begrüßung und übergeht, was sich nicht sagen lässt", () => {
    const p = profil({ begruessungen: ["Guten Tag.", " ", "Wie geht es „{artikel}“?", "Was steht an?"] });
    expect([0, 0.49, 0.5, 0.999].map((w) => begruessung(p, w))).toEqual(["Guten Tag.", "Guten Tag.", "Was steht an?", "Was steht an?"]);
    expect(begruessung(profil())).toBeNull();
    expect(begruessung(profil({ begruessungen: ["Hallo."], ausfuehrlichkeit: "knapp" }))).toBeNull();
  });

  it("heißt ohne eigenen Namen wie das Profil", () => {
    expect(figurname(profil({ name: " " }))).toBe("Wiki-Lektor");
    expect(figurname(profil({ name: " Der Chronist " }))).toBe("Der Chronist");
  });
});

describe("Ereignisse", () => {
  it("kommen aus dem Stand des Berichts", () => {
    const e = (a: Kiaktenansicht, leer = false) => berichtsereignis(a, leer);
    expect(e(ansicht())).toBe("fertig");
    expect(e(ansicht(), true)).toBe("nichts_gefunden");
    expect(e(ansicht(null, { stand: "begonnen" }))).toBe("gestartet");
    expect(e(ansicht(null, { stand: "gescheitert" }))).toBe("gescheitert");
    expect(e(ansicht(null, { stand: "abgebrochen" }))).toBeNull();
    expect(e(ansicht(null, { stand: "begonnen" }, { unterbrochen: true }))).toBeNull();
    expect(e(ansicht(null)), "fertig ohne Bericht").toBeNull();
  });

  it("nennt, was sich gerade entschieden hat, und wo", () => {
    const stand = (f: Partial<Kifund> = {}, v: Partial<Kivorschlag> = {}, b: Partial<Kibildvorschlag> = {}, lagen: Kiaktenansicht["lagen"] = []) =>
      ansicht({ funde: [fund(1, f)], vorschlaege: [vorschlag(1, { fund: 1 }), vorschlag(2, v), vorschlag(3, { fund: 9 })], bilder: [bild(1, b)] }, {}, { lagen });
    const lage = (nr: number): Kiaktenansicht["lagen"] => [{ nr, lage: "angenommen", eintrag: "eintrag000001" }];
    const f = { was: "fund", nr: 1 } as const;
    const v = (nr: number) => ({ was: "vorschlag", nr }) as const;
    const b = { was: "bild", nr: 1 } as const;
    for (const p of [f, v(1), v(2), v(3), b, v(8)]) expect(reaktion(stand(), p)).toBeNull();
    expect(reaktion(stand({}, {}, {}, lage(1)), v(1))).toMatchObject({ ereignis: "angenommen", was: "fund", nr: 1 });
    expect(reaktion(stand({}, {}, {}, lage(1)), v(2)), "ein anderer Vorschlag").toBeNull();
    expect(reaktion(stand({}, {}, {}, lage(3)), v(3)), "ein Vorschlag zu einem Fund, den es nicht gibt").toMatchObject({ ereignis: "angenommen", was: "lose", nr: 3 });
    expect(reaktion(stand({ bescheid: "beabsichtigt" }), f)).toMatchObject({ ereignis: "abgelehnt", was: "fund", nr: 1 });
    expect(reaktion(stand({ bescheid: "entschieden" }), f)).toMatchObject({ ereignis: "abgelehnt", was: "fund", nr: 1 });
    expect(reaktion(stand({}, { bescheid: "nicht_wichtig" }), v(2))).toMatchObject({ ereignis: "abgelehnt", was: "lose", nr: 2 });
    expect(reaktion(stand({}, {}, { bescheid: "entschieden" }), b), "so heißt angenommen bei Bildern").toMatchObject({ ereignis: "angenommen", was: "bild", nr: 1 });
    expect(reaktion(stand({}, {}, { bescheid: "falsch_verstanden" }), b)).toMatchObject({ ereignis: "abgelehnt", was: "bild", nr: 1 });
    expect(reaktion(stand({ bescheid: "zurueckgestellt" }), f), "Später ist keine Antwort").toBeNull();
  });
});

describe("Emblem", () => {
  it("zeichnet sechs verschiedene, nur als Schmuck, in Akzentfarbe oder der eigenen", () => {
    const namen: Kiemblem[] = ["feder", "bild", "funke", "werkzeug", "buch", "auge"];
    const pfade = namen.map((name) => {
      const { container, unmount } = render(Emblem, { name });
      const svg = container.querySelector("svg")!;
      expect(svg.getAttribute("aria-hidden")).toBe("true");
      expect(svg.dataset.emblem).toBe(name);
      expect(svg.style.color).toBe("");
      const d = svg.querySelector("path:last-of-type")!.getAttribute("d")!;
      expect(d).toMatch(/^M[-\d.\sMmLlHhVvCcSsAaZz]+$/);
      unmount();
      return d;
    });
    expect(new Set(pfade).size).toBe(6);
    const { container } = render(Emblem, { name: "buch", farbe: "#8a6d3b" });
    expect(container.querySelector("svg")!.style.color).toBe("rgb(138, 109, 59)");
  });
});

describe("Bericht", () => {
  const oeffne = async (a?: Kiaktenansicht) => {
    if (a) vi.mocked(kern.ladeKiakte).mockResolvedValue(a);
    const r = zeige("bericht-akte00001");
    await waitFor(() => expect(r.container.querySelector(".figur")).not.toBeNull());
    return r;
  };

  it("zeigt die neutrale Figur mit Emblem und lässt die sachlichen Angaben stehen", async () => {
    const { container } = await oeffne(ansicht({ zusammenfassung: "Ein Jahr passt nicht.", funde: [fund(1)] }));
    expect(karte(container)).toBe("Wiki-LektorIch bin fertig.");
    expect(container.querySelector(".figur [data-emblem=feder]")).not.toBeNull();
    expect(container.querySelector(".figur img")).toBeNull();
    expect(container.querySelector<HTMLElement>(".figur")!.style.getPropertyValue("--profilfarbe")).toBe("");
    screen.getByText(/Von Sonnet 5\.6 am .* für 0,10\s\$\./);
    screen.getByText("Ein Jahr passt nicht.");
    screen.getByRole("heading", { name: "1 Fund" });
  });

  it("nennt Namen, Porträt, Hintergrund, Farbe und den eigenen Satz", async () => {
    mitFigur({ name: "Der Chronist", farbe: "#8a6d3b", reaktionen: { fertig: "{anzahl} Stellen in „{artikel}“, {kosten}." } }, { portraet_pfad: "C:/k/p.png", hintergrund_pfad: "C:/k/h.webp" });
    const { container } = await oeffne(ansicht({ funde: [fund(1), fund(2)], vorschlaege: [vorschlag(1, { fund: 1 }), vorschlag(2)] }));
    expect(karte(container)).toBe("Der Chronist3 Stellen in „Mühle“, 0,10 $.");
    const k = container.querySelector<HTMLElement>(".figur")!;
    expect(k.style.getPropertyValue("--profilfarbe")).toBe("#8a6d3b");
    expect([...k.querySelectorAll("img")].map((i) => [i.getAttribute("src"), i.alt])).toEqual([["bild:C:/k/h.webp", ""], ["bild:C:/k/p.png", ""]]);
    expect(k.querySelector("svg")).toBeNull();
    // Die eigene Farbe steht nie an Text.
    for (const t of k.querySelectorAll<HTMLElement>("p, strong, span")) expect(t.style.color).toBe("");
    // Lässt sich ein Bild nicht zeigen, steht das Emblem da.
    await fireEvent.error(k.querySelector(".portraet")!);
    await fireEvent.error(k.querySelector(".hintergrund")!);
    expect(k.querySelector("img")).toBeNull();
    expect(k.querySelector("svg")).not.toBeNull();
  });

  it("widerspricht auch bei einem beruhigenden Satz nicht der App", async () => {
    mitFigur({ reaktionen: { nichts_gefunden: "Hier passt alles zusammen." } });
    const { container } = await oeffne();
    expect(karte(container)).toContain("Hier passt alles zusammen.");
    screen.getByText("Claude hat nichts gefunden. Das heißt nicht, dass alles stimmt.");
  });

  it("zeigt fremden Text nie als HTML", async () => {
    mitFigur({ name: "<b>Eva</b>", reaktionen: { nichts_gefunden: "<img src=x>" } });
    const { container } = await oeffne();
    expect(karte(container)).toBe("<b>Eva</b><img src=x>");
    expect(container.querySelector(".figur img, .figur b")).toBeNull();
  });

  it("nennt eine Antwort nur aus Text nicht „0 Stellen“", async () => {
    mitFigur({ reaktionen: { fertig: "{anzahl} Stellen." } });
    const { container } = await oeffne(ansicht({ zusammenfassung: "So ist es." }, { wunsch: { bereich: B, art: "eigener", profil: "wiki-lektor", text: "Wie?" } }));
    expect(karte(container)).toContain("Ich bin fertig.");
  });

  it("sagt knapp nichts und normal nichts zu einem laufenden oder gescheiterten Auftrag", async () => {
    mitFigur({ ausfuehrlichkeit: "knapp" });
    const knapp = await oeffne();
    expect(karte(knapp.container)).toBe("Wiki-Lektor");
    knapp.unmount();
    mitFigur();
    for (const stand of ["begonnen", "gescheitert"] as const) {
      const r = await oeffne(ansicht(null, { stand, meldung: stand === "gescheitert" ? "Kein Netz." : null }));
      expect(karte(r.container)).toBe("Wiki-Lektor");
      r.unmount();
    }
    mitFigur(alles);
    const { container } = await oeffne(ansicht(null, { stand: "gescheitert", meldung: "Kein Netz." }));
    expect(karte(container)).toContain("Das hat nicht geklappt.");
    screen.getByText("Kein Netz.");
  });

  it("geht auch ohne Profil und ohne die Liste der Profile", async () => {
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [], unlesbar: [] });
    const erster = zeige("bericht-akte00001");
    await screen.findByText(/Claude hat nichts gefunden/);
    expect(erster.container.querySelector(".figur")).toBeNull();
    erster.unmount();
    vi.mocked(kern.ladeKiprofile).mockRejectedValue("Gesperrt.");
    const { container } = zeige("bericht-akte00001");
    await screen.findByText(/Claude hat nichts gefunden/);
    expect(container.querySelector(".figur")).toBeNull();
    expect(screen.queryByText(/Gesperrt/)).toBeNull();
  });

  it("antwortet ausführlich am abgelehnten Fund, und wieder geöffnet nicht mehr", async () => {
    mitFigur({ ...alles, name: "Eva", farbe: "#8a6d3b" });
    const [offen, zu] = [ansicht({ funde: [fund(1), fund(2)] }), ansicht({ funde: [fund(1), fund(2, { bescheid: "nicht_wichtig" })] })];
    const { container } = await oeffne(offen);
    expect(container.querySelector(".antwort")).toBeNull();
    const zweiter = within(screen.getByRole("heading", { name: /Fund Nummer 2/ }).closest("article")!);
    await fireEvent.click(zweiter.getByRole("button", { name: /ablehnen/i }));
    vi.mocked(kern.setzeKibescheid).mockResolvedValueOnce(zu);
    await fireEvent.click(await zweiter.findByRole("button", { name: /Nicht wichtig/ }));
    await waitFor(() => expect(container.querySelector(".antwort")).not.toBeNull());
    const antwort = container.querySelector<HTMLElement>(".antwort")!;
    expect(antwort.textContent).toBe("Eva: Das ist vermerkt.");
    expect(antwort.previousElementSibling!.textContent).toContain("Fund Nummer 2");
    expect(antwort.style.getPropertyValue("--profilfarbe")).toBe("#8a6d3b");
    vi.mocked(kern.setzeKibescheid).mockResolvedValueOnce(offen);
    await fireEvent.click(zweiter.getByRole("button", { expanded: false }));
    await fireEvent.click(zweiter.getByRole("button", { name: /Wieder öffnen|wieder öffnen/ }));
    await waitFor(() => expect(container.querySelector(".antwort")).toBeNull());
  });

  it("antwortet nach dem Annehmen eines Vorschlags", async () => {
    mitFigur(alles);
    const { container } = await oeffne(ansicht({ vorschlaege: [vorschlag(1)] }, {}, { lagen: [{ nr: 1, lage: "offen", eintrag: null }] }));
    const danach = ansicht({ vorschlaege: [vorschlag(1)] }, {}, { lagen: [{ nr: 1, lage: "angenommen", eintrag: "eintrag000001" }] });
    vi.mocked(kern.nimmKivorschlagAn).mockImplementation(async () => {
      vi.mocked(kern.ladeKiakte).mockResolvedValue(danach);
      return { art: "angenommen", eintrag: "eintrag000001" } as unknown as kern.Kiannahme;
    });
    await fireEvent.click(screen.getByRole("button", { name: /annehmen/i }));
    await waitFor(() => expect(container.querySelector(".antwort")?.textContent).toBe("Wiki-Lektor: Das ist übernommen."));
  });

  /** Fängt „kiauftrag“ ab. Die App sendet es auch dem Fenster, das gerade selbst etwas tat. */
  function mitNachricht() {
    let wenn: ((n: { inhalt: unknown }) => void) | undefined;
    vi.mocked(kern.hoere).mockImplementation((async (name: string, f: typeof wenn) => (name === "kiauftrag" && (wenn = f), () => {})) as never);
    return () => wenn!({ inhalt: { id: "akte00001", stufe: "fertig" } });
  }
  const warte = (ms: number) => new Promise((r) => setTimeout(r, ms));
  const WANN = ["vor", "nach"] as const;

  it.each(WANN)("antwortet auf einen Vorschlag auch, wenn die eigene Nachricht %s der Antwort kommt", async (wann) => {
    mitFigur(alles);
    const sende = mitNachricht();
    const stand = (lage: "offen" | "angenommen") => ansicht({ vorschlaege: [vorschlag(1)] }, {}, { lagen: [{ nr: 1, lage, eintrag: lage === "offen" ? null : "eintrag000001" }] });
    const { container } = await oeffne(stand("offen"));
    vi.mocked(kern.nimmKivorschlagAn).mockImplementation(async () => {
      vi.mocked(kern.ladeKiakte).mockImplementation(async () => (await warte(20), stand("angenommen")));
      if (wann === "vor") sende();
      if (wann === "vor") await warte(40);
      else setTimeout(sende, 5);
      return { art: "angenommen", eintrag: "eintrag000001" } as unknown as kern.Kiannahme;
    });
    await fireEvent.click(screen.getByRole("button", { name: /annehmen/i }));
    await waitFor(() => expect(container.querySelector(".antwort")?.textContent).toBe("Wiki-Lektor: Das ist übernommen."));
    await warte(60);
    expect(container.querySelector(".antwort"), "sie bleibt").not.toBeNull();
    // Nimmt es jemand nebenan zurück, passt der Satz nicht mehr.
    vi.mocked(kern.ladeKiakte).mockResolvedValue(stand("offen"));
    sende();
    await waitFor(() => expect(container.querySelector(".antwort")).toBeNull());
  });

  it.each(WANN)("antwortet am Bild auch, wenn die eigene Nachricht %s der Antwort kommt", async (wann) => {
    mitFigur(alles);
    const sende = mitNachricht();
    const { container } = await oeffne(ansicht({ bilder: [bild(1)] }));
    const danach = ansicht({ bilder: [bild(1, { bescheid: "entschieden" })] });
    vi.mocked(kern.nimmKibildAn).mockImplementation(async () => {
      vi.mocked(kern.ladeKiakte).mockImplementation(async () => (await warte(5), danach));
      vi.mocked(kern.ladeKibildangaben).mockImplementation(async () => (await warte(40), []));
      if (wann === "vor") sende();
      else setTimeout(sende, 60);
      return danach;
    });
    await fireEvent.click(screen.getByRole("button", { name: "Annehmen" }));
    await waitFor(() => expect(container.querySelector(".antwort")?.textContent).toBe("Wiki-Lektor: Das ist übernommen."));
    await warte(80);
    expect(container.querySelector(".antwort")).not.toBeNull();
  });

  it("antwortet direkt unter der angenommenen Fassung, nicht unter der letzten", async () => {
    mitFigur(alles);
    const stand = (nr?: number) => ansicht({ vorschlaege: [vorschlag(1), vorschlag(2), vorschlag(3)] }, { wunsch: { bereich: B, art: "kreativ", profil: "wiki-lektor", artikel: A } }, { lagen: [1, 2, 3].map((n) => ({ nr: n, lage: n === nr ? "angenommen" : "offen", eintrag: null })) });
    const { container } = await oeffne(stand());
    vi.mocked(kern.nimmKivorschlagAn).mockImplementation(async () => (vi.mocked(kern.ladeKiakte).mockResolvedValue(stand(1)), { art: "angenommen", eintrag: "eintrag000001" } as unknown as kern.Kiannahme));
    const erste = screen.getByRole("region", { name: "Fassung 1 für Mühle" });
    await fireEvent.click(within(erste).getByRole("button", { name: /annehmen/i }));
    await waitFor(() => expect(container.querySelectorAll(".antwort")).toHaveLength(1));
    expect(erste.nextElementSibling).toBe(container.querySelector(".antwort"));
  });

  it("antwortet am angenommenen Bild, normal aber nicht", async () => {
    for (const ausfuehrlichkeit of ["ausfuehrlich", "normal"] as const) {
      mitFigur({ ausfuehrlichkeit });
      vi.mocked(kern.ladeKibildangaben).mockResolvedValue([]);
      const r = await oeffne(ansicht({ bilder: [bild(1), bild(2)] }));
      vi.mocked(kern.nimmKibildAn).mockImplementation(async () => {
        vi.mocked(kern.ladeKibildangaben).mockResolvedValue([{ pfad: "karten/bild2.png", datei: "", beschreibung: "Eine Mühle.", schlagworte: [], artikel: [], modell: null, akte: "akte00001", geaendert: "", ausgetauscht: false }]);
        return ansicht({ bilder: [bild(1), bild(2, { bescheid: "entschieden" })] });
      });
      const zweites = screen.getByRole("article", { name: "Bild bild2.png" });
      await fireEvent.click(within(zweites).getByRole("button", { name: "Annehmen" }));
      await waitFor(() => expect(within(zweites).queryByRole("button", { name: "Annehmen" })).toBeNull());
      expect([...r.container.querySelectorAll(".antwort")].map((a) => a.textContent)).toEqual(ausfuehrlichkeit === "normal" ? [] : ["Wiki-Lektor: Das ist übernommen."]);
      if (ausfuehrlichkeit !== "normal") expect(zweites.querySelector(".antwort")).not.toBeNull();
      r.unmount();
    }
  });
});

describe("Bericht im Tab", () => {
  it("zeigt nach dem Bearbeiten in einem anderen Tab die neue Figur", async () => {
    const { z, tab, container } = zeigeImTab();
    await waitFor(() => expect(karte(container)).toBe("Wiki-LektorDiesmal habe ich nichts für dich."));
    z.flaeche.oeffne(kiseite(B, "profil-wiki-lektor"));
    mitFigur({ name: "Eva", tonfall: "herzlich" });
    await waitFor(() => expect(z.flaeche.aktiverTab().nr).not.toBe(tab));
    await new Promise((r) => setTimeout(r));
    z.flaeche.waehle(0, tab);
    await waitFor(() => expect(karte(container)).toBe("EvaDiesmal kam leider nichts dabei heraus."));
  });
});

describe("Übersicht", () => {
  it("zeigt je Profil Emblem oder Porträt, Name und Begrüßung", async () => {
    const chronist = anzeige({ name: "Der Chronist", farbe: "#8a6d3b", emblem: "buch", begruessungen: ["Welches Jahr?"] }, { portraet_pfad: "C:/k/p.png" });
    const stumm = anzeige({ name: "Eva", ausfuehrlichkeit: "knapp", begruessungen: ["Hallo."] });
    Object.assign(chronist.profil, { id: "chronist", name: "Chronist" });
    Object.assign(stumm.profil, { id: "stumm", name: "Stumm" });
    vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [anzeige({ begruessungen: ["Welchen Artikel sehen wir uns an?"] }), chronist, stumm], unlesbar: [] });
    zeige();
    const zeile = async (name: string) => (await screen.findByRole("link", { name })).closest("li")!;
    const gruss = (li: Element) => li.querySelector(".gruss")?.textContent?.trim();
    const [erste, zweite, dritte] = [await zeile("Wiki-Lektor"), await zeile("Chronist"), await zeile("Stumm")];
    expect(gruss(erste)).toBe("„Welchen Artikel sehen wir uns an?“");
    expect(erste.querySelector("[data-emblem=feder]")).not.toBeNull();
    expect(gruss(zweite)).toBe("Der Chronist: „Welches Jahr?“");
    expect(zweite.style.getPropertyValue("--profilfarbe")).toBe("#8a6d3b");
    expect(zweite.querySelector("img")!.getAttribute("src")).toBe("bild:C:/k/p.png");
    await fireEvent.error(zweite.querySelector("img")!);
    expect(zweite.querySelector("img")).toBeNull();
    expect(zweite.querySelector("[data-emblem=buch]")).not.toBeNull();
    expect(gruss(dritte), "der Name bleibt").toBe("Eva");
    within(erste).getByText("Prüft Artikel.");
  });
});

it("zeigt Spielern keine Figur und fragt gar nicht erst danach", async () => {
  mitFigur({ name: "Der Chronist", begruessungen: ["Hallo."] });
  for (const unter of [undefined, "bericht-akte00001"]) {
    const { container, unmount } = zeige(unter, "spieler");
    await screen.findByText("Diese Seite gibt es nur für die Spielleitung.");
    expect(container.querySelector("[data-emblem], .figur")).toBeNull();
    unmount();
  }
  expect(kern.ladeKiprofile).not.toHaveBeenCalled();
});

// ---------- 0.5.6: Bilder und mehrere Sprüche je Lage ----------

describe("Lagen (0.5.6)", () => {
  beforeEach(() => {
    localStorage.clear();
    vergissZettel();
  });
  const drei = { ...alles, sprueche: { widerspruch: ["Eins.", "Zwei.", "Drei."], fertig: ["Fertig."], abgelehnt: ["Nein."] } };

  it("sind dieselben wie im Kern", async () => {
    const { default: kernquelle } = await import("../kern/src/ki/profile.rs?raw");
    const liste = /pub const LAGEN: \[&str; 17\] = \[([^\]]+)\]/.exec(kernquelle)![1];
    expect([...liste.matchAll(/"(\w+)"/g)].map((m) => m[1])).toEqual(LAGENLISTE);
  });

  it("liest die App aus dem Bericht ab", () => {
    const mit = (...stufen: Kifund["stufe"][]) => ansicht({ funde: stufen.map((stufe, i) => fund(i + 1, { stufe })) });
    expect(berichtslage(mit("widerspruch", "widerspruch", "widerspruch", "hinweis"), false)).toBe("viele_widersprueche");
    expect(berichtslage(mit("hinweis", "widerspruch"), false)).toBe("widerspruch");
    expect(berichtslage(mit("hinweis", "unklar"), false)).toBe("unklar");
    expect(berichtslage(mit("hinweis"), false)).toBe("hinweis");
    expect(berichtslage(mit(), false), "etwa ein Vorschlag ohne Fund").toBe("fertig");
    expect(berichtslage(mit(), true)).toBe("nichts_gefunden");
    expect(berichtslage(ansicht(null, { stand: "begonnen" }), false, true)).toBe("eigener_artikel");
    const nein = (bescheid: Kifund["bescheid"]) => reaktion(ansicht({ funde: [fund(1, { bescheid })] }), { was: "fund", nr: 1 })?.lage;
    expect([nein("falsch_verstanden"), nein("aendere_selbst"), nein("nicht_wichtig")]).toEqual(["falsch_verstanden", "aendere_selbst", "abgelehnt"]);
    expect([grusslage(new Date(2026, 0, 1, 3)), grusslage(new Date(2026, 0, 1, 5))]).toEqual(["nach_mitternacht", "begruessung"]);
  });

  it("wiederholt keinen Spruch, bevor alle dran waren, auch nach einem Neustart", () => {
    const p = profil(drei);
    const runde = [1, 2, 3].map((n) => {
      vergissZettel();
      return spruch(p, "widerspruch", {}, `a${n}/bericht`);
    });
    expect([...runde].sort()).toEqual(["Drei.", "Eins.", "Zwei."]);
    expect(spruch(p, "widerspruch", {}, "a4/bericht", () => 0), "nicht zweimal hintereinander").not.toBe(runde[2]);
    vergissZettel();
    expect(spruch(p, "widerspruch", {}, "a1/bericht"), "ein gelesener Bericht behält seinen").toBe(runde[0]);
    expect(localStorage.getItem("kaiserreich.figursprueche"), "kein Text im offenen Speicher").not.toMatch(/Eins|Zwei|Drei/);
  });

  it("nimmt ohne eigenen Spruch oder Wert den nächsten, nie einen halben Satz", () => {
    const p = profil(drei);
    expect(spruch(p, "unklar", {}, "x")).toBe("Fertig.");
    expect(spruch(p, "dritte_ablehnung", {}, "x")).toBe("Nein.");
    expect(spruch(p, "angenommen", {}, "x")).toBe(SAETZE.sachlich.angenommen);
    expect(spruch(p, "begruessung", {}, "x")).toBeNull();
    expect(spruch(profil({ sprueche: { hinweis: ["{anzahl} Hinweise."] }, reaktionen: { fertig: "Mein Satz." } }), "hinweis", {}, "x")).toBe("Mein Satz.");
    expect(spruch(profil({ ...drei, ausfuehrlichkeit: "normal" }), "abgelehnt", {}, "x")).toBeNull();
    expect(probespruch(p, "widerspruch", 4, {})).toBe("Zwei.");
  });

  it("zeigt ohne eigenes Bild das Grundbild", () => {
    const a = { portraet_pfad: "grund.png", mimik_pfade: { abgelehnt: "nein.png", fertig: "fertig.png" } };
    expect(mimik(a, "abgelehnt")).toBe("nein.png");
    expect(mimik(a, "dritte_ablehnung")).toBe("nein.png");
    expect(mimik(a, "widerspruch")).toBe("grund.png");
    expect(mimik(a, "abgelehnt", ["nein.png"])).toBe("grund.png");
    expect(mimik({ portraet_pfad: null }, "fertig")).toBeNull();
  });
});

describe("Reaktionen von Claude (0.5.6)", () => {
  const eva = { ...alles, name: "Eva", sprueche: { widerspruch: ["Fest."], abgelehnt: ["Fest nein."] } };
  const reaktionen = { bericht: "Neu und fertig!", punkte: [{ was: "fund" as const, nr: 1, saetze: { abgelehnt: "Neu nein." } }] };
  const sage = (a: Kiaktenansicht, wo: Parameters<typeof berichtsspruch>[3] = "bericht", wartet = true) => berichtsspruch(profil(eva), a, wo === "bericht" ? "widerspruch" : "abgelehnt", wo, {}, wartet);
  const mit = (rest: Partial<Kiaktenansicht> = {}) => ansicht({ funde: [fund(1), fund(2)] }, {}, rest);
  beforeEach(() => {
    localStorage.clear();
    vergissZettel();
  });

  it("gehen vor, fehlende ersetzt ein fester Spruch", () => {
    expect(sage(mit({ reaktionen }))).toBe("Neu und fertig!");
    expect(sage(mit({ reaktionen }), { was: "fund", nr: 1 })).toBe("Neu nein.");
    expect(sage(mit({ reaktionen }), { was: "fund", nr: 2 })).toBe("Fest nein.");
    expect(berichtsspruch(profil({ ...eva, ausfuehrlichkeit: "knapp" }), mit({ reaktionen }), "widerspruch", "bericht", {}, true)).toBeNull();
  });

  it("lassen nur den Satz zum Bericht warten, und was einmal fest dasteht, bleibt", () => {
    expect(sage(mit({ reagiert: true }))).toBe("…");
    expect(sage(mit({ reagiert: true }), { was: "fund", nr: 1 })).toBe("Fest nein.");
    expect(sage(mit({ reagiert: true }), "bericht", false)).toBe("Fest.");
    // Die späte Antwort ändert beides nicht mehr.
    expect(sage(mit({ reaktionen }))).toBe("Fest.");
    expect(sage(mit({ reaktionen }), { was: "fund", nr: 1 })).toBe("Fest nein.");
  });

  it("geben im Bericht nach zehn Sekunden auf", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"], now: Date.parse("2026-12-23T08:01:02Z") });
    try {
      mitFigur(eva);
      vi.mocked(kern.ladeKiakte).mockResolvedValue(mit({ reagiert: true }));
      const { container } = zeige("bericht-akte00001");
      await vi.advanceTimersByTimeAsync(100);
      expect(karte(container)).toBe("Eva…");
      expect(screen.getByRole("heading", { name: /Fund Nummer 1/ })).toBeTruthy();
      await vi.advanceTimersByTimeAsync(7_800);
      expect(karte(container)).toBe("Eva…");
      await vi.advanceTimersByTimeAsync(200);
      expect(karte(container)).toBe("EvaFest.");
    } finally {
      vi.useRealTimers();
    }
  });

  it("füllen den Vorrat an Begrüßungen, ohne das Profil zu ändern", () => {
    const a = anzeige({ begruessungen: ["Hallo."] }, { vorrat: { begruessungen: ["Na?"], gestartet: ["Los."] } });
    expect(mitVorrat(a).figur.begruessungen).toEqual(["Hallo.", "Na?"]);
    expect(mitVorrat(a).figur.sprueche).toEqual({ gestartet: ["Los."] });
    expect(a.profil.figur.begruessungen).toEqual(["Hallo."]);
  });
});
