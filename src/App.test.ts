import { beforeEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("./lib/kern", async (original) => ({
  ...(await original<typeof import("./lib/kern")>()),
  ladeZuletztGelesen: vi.fn(async () => []),
  ladeKommentarfreigaben: vi.fn(async () => []),
  ladeAppInfo: vi.fn(),
  ladeDatenort: vi.fn(),
  ladeTextstand: vi.fn(async () => ({ an: false, ordner: "X:\\Wiki-Texte", cloud: false, artikel: null, problem: null, verwaist: [] })),
  ladeArbeitsbereiche: vi.fn(),
  legeArbeitsbereichAn: vi.fn(),
  ladeAussehen: vi.fn(),
  hintergrundUrl: vi.fn(() => null),
  ladeBedienung: vi.fn(),
  setzeFenstermodus: vi.fn(),
  fensterAktion: vi.fn(),
  meldeUngespeichert: vi.fn(),
  beantworteSchliessen: vi.fn(),
  anderswoUngespeichert: vi.fn(),
  loeseFenster: vi.fn(),
  dockeFensterAn: vi.fn(),
  speichereTastenkuerzel: vi.fn(),
  ladeBildpfad: vi.fn(async (_b: string, bild: string) => `D:/w/medien/${bild}`),
  ladeVersuche: vi.fn(async () => ({})),
  speichereVersuch: vi.fn(),
  ladeHistorikbaum: vi.fn(),
  speichereHistorikbaum: vi.fn(),
  merkeSeitenleiste: vi.fn(),
  hoere: vi.fn(),
  merkeLeise: vi.fn(),
  speichereAussehen: vi.fn(),
  stelleFensterWiederHer: vi.fn(),
  merkeGeloesteFenster: vi.fn(),
  schliesseEinrichtungAb: vi.fn(),
  ladeEinrichtung: vi.fn(),
  merkeEinrichtung: vi.fn(),
  passeEinrichtungAn: vi.fn(),
  waehleDatenordner: vi.fn(),
  nimmStandardordner: vi.fn(),
  aendereArbeitsbereich: vi.fn(),
  ladeSpeicherplaetze: vi.fn(),
  speichereAufPlatz: vi.fn(),
  leerePlatz: vi.fn(),
  ladeVonPlatz: vi.fn(),
  loescheArbeitsbereich: vi.fn(),
  ladePapierkorb: vi.fn(),
  holeAusPapierkorb: vi.fn(),
  loescheEndgueltig: vi.fn(),
  leerePapierkorb: vi.fn(),
  loescheMenueHintergrund: vi.fn(),
  speichereEffekte: vi.fn(),
  ladeSicherung: vi.fn(),
  sichereJetzt: vi.fn(),
  stelleSicherungEin: vi.fn(),
  waehleSicherungsordner: vi.fn(),
  nimmStandardSicherungsordner: vi.fn(),
  loescheSicherung: vi.fn(),
  spieleSicherungZurueck: vi.fn(),
  ladeBereichsplaetze: vi.fn(),
  speichereBereichAufPlatz: vi.fn(),
  leereBereichsplatz: vi.fn(),
  ladeBereichVonPlatz: vi.fn(),
  ladeSchoner: vi.fn(),
  speichereSchoner: vi.fn(),
  fuegeSchonerBilderHinzu: vi.fn(),
  loescheSchonerBild: vi.fn(),
  ladeHauptmenue: vi.fn(),
  speichereHauptmenue: vi.fn(),
  wuenscheLang: vi.fn(),
  fuegeMenueHintergruendeHinzu: vi.fn(),
  ordneMenueHintergruende: vi.fn(),
  ladeSitzung: vi.fn(),
  speichereSitzung: vi.fn(),
  ladeSchutz: vi.fn(),
  ladePflichtversion: vi.fn(async () => null),
  richteSchutzEin: vi.fn(),
  meldeAn: vi.fn(),
  istSpielleitung: vi.fn(),
  meldeGemerktAn: vi.fn(),
  setzePasswortZurueck: vi.fn(),
  aenderePasswort: vi.fn(),
  beginneZweifaktor: vi.fn(),
  bestaetigeZweifaktor: vi.fn(),
  entferneZweifaktor: vi.fn(),
  erneuereNotfallcodes: vi.fn(),
  setzeVerschluesselung: vi.fn(),
  entferneSchutz: vi.fn(),
  sperreApp: vi.fn(),
  setzeNichtStoeren: vi.fn(),
  setzeRueckfrageLaden: vi.fn(),
  setzeStartseite: vi.fn(),
  setzeEinstellungsliste: vi.fn(),
  ladeExport: vi.fn(),
  waehleExportordner: vi.fn(),
  starteExport: vi.fn(),
  brecheExportAb: vi.fn(),
  beendeAngemeldetBleiben: vi.fn(),
  waehleEinspieldatei: vi.fn(),
  starteEinspielen: vi.fn(),
  brecheEinspielenAb: vi.fn(),
  holeEinspielergebnis: vi.fn(),
  ladeUpdate: vi.fn(),
  pruefeUpdate: vi.fn(),
  stelleUpdateEin: vi.fn(),
  spieleUpdateEin: vi.fn(),
  brecheUpdateAb: vi.fn(),
  ladeFehlerbericht: vi.fn(),
  meldeFehler: vi.fn(),
  merkeFehlerberichtGesehen: vi.fn(),
  leereFehlerbericht: vi.fn(),
  ladeFehlerberichtText: vi.fn(),
  speichereFehlerbericht: vi.fn(),
  ladeSystemangaben: vi.fn(),
  ladeBerichtsvorschau: vi.fn(),
  speichereBerichtZip: vi.fn(),
  pruefeWiki: vi.fn(),
  baueSuchindexNeu: vi.fn(),
  erneuereVorschaubilder: vi.fn(),
  oeffneAppOrdner: vi.fn(),
  setzeProtokoll: vi.fn(),
  ladeProtokoll: vi.fn(),
  setzeFehlerhinweis: vi.fn(),
  ladeNutzung: vi.fn(),
  setzeNutzungsbereich: vi.fn(),
  dateiUrl: vi.fn((pfad: string) => `asset://${pfad}`),
  ladeWikiuebersicht: vi.fn(),
  ladeWikiliste: vi.fn(),
  ladeArtikelansicht: vi.fn(),
  ladeZuletzt: vi.fn(),
  ladeKinder: vi.fn(),
  sichereBild: vi.fn(),
  ladeZufall: vi.fn(),
  ladeBilderliste: vi.fn(),
  oeffneAdresse: vi.fn(),
  sucheImWiki: vi.fn(),
  ladeSuchfilter: vi.fn(),
  speichereWikieinstellungen: vi.fn(),
  setzeBildmitte: vi.fn(),
  ladeEntwurf: vi.fn(),
  ladeFormular: vi.fn(),
  ladeVorschau: vi.fn(),
  sichereArtikeltext: vi.fn(async () => null),
  speichereEntwurf: vi.fn(),
  // Wie der Kern: Quelltext wird zu Absätzen, sonst bleibt alles gleich.
  probiereEntwurf: vi.fn(async (_id: string, x: import("./lib/kern").Entwurf) => ({
    ...x,
    quelltext: null,
    absaetze: x.quelltext === null ? x.absaetze : x.quelltext.split(/\n{2,}/).map((text, i) => ({ id: `q${i}`, text, nur_spielleitung: false, beitrag: false, freigabe: null })),
  })),
  ladeAngefangene: vi.fn(async () => []),
  merkeEntwurf: vi.fn(async () => {}),
  holeEntwurf: vi.fn(),
  ladeBasis: vi.fn(),
  ladePostfach: vi.fn(async () => ({ feedback: [], notizen: [], kommentare: [], boegen: [] })),
  vergissEntwurf: vi.fn(),
  legeArtikelAn: vi.fn(),
  loescheArtikel: vi.fn(),
  loescheViele: vi.fn(),
  leereArtikel: vi.fn(),
  zufallsdatum: vi.fn(),
  waehleBild: vi.fn(),
  legeBildAb: vi.fn(),
  ladeAufbau: vi.fn(),
  speichereAufbau: vi.fn(),
  benenneUnterUm: vi.fn(),
  verschiebeUnter: vi.fn(),
  zusammenlegenVorschau: vi.fn(),
  legeZusammen: vi.fn(),
  nimmZusammenlegungZurueck: vi.fn(),
  haengeArtikelUm: vi.fn(),
  setzeSichten: vi.fn(),
  ladeKonten: vi.fn(),
  ladeVorschlaege: vi.fn(),
  ladeVerlinkung: vi.fn(),
  speichereVerlinkung: vi.fn(),
  ladeUnverlinkte: vi.fn(),
  verlinke: vi.fn(),
  entlinke: vi.fn(),
  wechsleVerweise: vi.fn(),
  erzeugeSchlagworte: vi.fn(),
  pruefeSchlagworte: vi.fn(),
  uebernimmSchlagworte: vi.fn(),
  ladeLebendeListe: vi.fn(),
  listenblock: vi.fn(),
  listenabfrage: vi.fn(),
  ladeListen: vi.fn(),
  speichereListen: vi.fn(),
  ladeLeseEcke: vi.fn(async () => ({ artikel: {} })),
  ladeStammbaum: vi.fn(),
  pruefeWeltdaten: vi.fn(),
  pruefeFamilien: vi.fn(),
  uebernimmFamilien: vi.fn(),
  nimmFamilienZurueck: vi.fn(),
  uebernimmWeltdaten: vi.fn(),
  speichereStammbaum: vi.fn(),
  legeStammbaumAn: vi.fn(),
  knuepfeLinie: vi.fn(),
  knuepfeNeueLinie: vi.fn(),
  loeseLinie: vi.fn(),
  setzeRahmen: vi.fn(),
  wandlePlatzhalter: vi.fn(),
  speichereLeseEcke: vi.fn(),
  ladeGrosseLeseEcke: vi.fn(),
  ladePraesentationen: vi.fn(),
  ladePraesentation: vi.fn(),
  speicherePraesentationsordnung: vi.fn(),
  legePraesentationAb: vi.fn(),
  waehlePraesentationen: vi.fn(),
  speicherePraesentation: vi.fn(),
  aenderePraesentation: vi.fn(),
  wirfPraesentationWeg: vi.fn(),
}));

import { ungespeichert } from "./lib/ungespeichert.svelte";
import { mitbringsel } from "./lib/mitbringsel.svelte";
import App from "./App.svelte";
import { kartenangabe } from "./lib/einstellungskarten";
import { leseecken } from "./lib/leseecke.svelte";
import { freigabeliste } from "./lib/freigaben.svelte";
import { besucht } from "./lib/wiki.svelte";
import { Zustand } from "./lib/zustand.svelte";
import {
  ladeZuletztGelesen,
  beendeAngemeldetBleiben,
  waehleEinspieldatei,
  starteEinspielen,
  brecheEinspielenAb,
  holeEinspielergebnis,
  type Einspielvorschau,
  ladeUpdate,
  pruefeUpdate,
  stelleUpdateEin,
  spieleUpdateEin,
  brecheUpdateAb,
  ladeFehlerbericht,
  meldeFehler,
  merkeFehlerberichtGesehen,
  leereFehlerbericht,
  ladeFehlerberichtText,
  speichereFehlerbericht,
  ladeSystemangaben,
  ladeBerichtsvorschau,
  speichereBerichtZip,
  pruefeWiki,
  baueSuchindexNeu,
  erneuereVorschaubilder,
  setzeProtokoll,
  setzeFehlerhinweis,
  ladeNutzung,
  setzeNutzungsbereich,
  type Fehlerberichtstand,
  type Nutzungsstand,
  type Updatestand,
  ladeSchutz,
  ladePflichtversion,
  richteSchutzEin,
  meldeAn,
  istSpielleitung,
  setzePasswortZurueck,
  aenderePasswort,
  beginneZweifaktor,
  bestaetigeZweifaktor,
  entferneZweifaktor,
  erneuereNotfallcodes,
  setzeVerschluesselung,
  entferneSchutz,
  sperreApp,
  ladePostfach,
  setzeNichtStoeren,
  setzeRueckfrageLaden,
  setzeStartseite,
  setzeEinstellungsliste,
  ladeExport,
  waehleExportordner,
  starteExport,
  brecheExportAb,
  type Exportstand,
  type Schutz,
  loescheArbeitsbereich,
  ladePapierkorb,
  holeAusPapierkorb,
  loescheEndgueltig,
  leerePapierkorb,
  loescheMenueHintergrund,
  speichereEffekte,
  ladeSicherung,
  sichereJetzt,
  stelleSicherungEin,
  waehleSicherungsordner,
  nimmStandardSicherungsordner,
  loescheSicherung,
  spieleSicherungZurueck,
  ladeBereichsplaetze,
  speichereBereichAufPlatz,
  leereBereichsplatz,
  ladeBereichVonPlatz,
  ladeSchoner,
  speichereSchoner,
  fuegeSchonerBilderHinzu,
  loescheSchonerBild,
  type Bereichsplaetze,
  type Papierkorbeintrag,
  type SchonerAntwort,
  type Sicherungsstand,
  aendereArbeitsbereich,
  speichereAussehen,
  ladeSpeicherplaetze,
  ladeVonPlatz,
  leerePlatz,
  merkeGeloesteFenster,
  nimmStandardordner,
  schliesseEinrichtungAb,
  ladeEinrichtung,
  merkeEinrichtung,
  passeEinrichtungAn,
  speichereAufPlatz,
  stelleFensterWiederHer,
  waehleDatenordner,
  type Speicherplatz,
  dateiUrl,
  ladeWikiuebersicht,
  ladeWikiliste,
  ladeArtikelansicht,
  oeffneAdresse,
  sucheImWiki,
  ladeSuchfilter,
  ladeBildpfad,
  ladeEntwurf,
  ladeFormular,
  ladeVorschau,
  speichereEntwurf,
  merkeEntwurf,
  holeEntwurf,
  ladeBasis,
  vergissEntwurf,
  legeArtikelAn,
  loescheArtikel,
  loescheViele,
  leereArtikel,
  zufallsdatum,
  type Entwurf,
  ladeAufbau,
  speichereAufbau,
  benenneUnterUm,
  verschiebeUnter,
  zusammenlegenVorschau,
  legeZusammen,
  nimmZusammenlegungZurueck,
  haengeArtikelUm,
  setzeSichten,
  ladeKonten,
  type Aufbaustand,
  type Vorschlaege,
  ladeVorschlaege,
  ladeVerlinkung,
  speichereVerlinkung,
  ladeUnverlinkte,
  verlinke,
  entlinke,
  wechsleVerweise,
  ladeAngefangene,
  erzeugeSchlagworte,
  pruefeSchlagworte,
  uebernimmSchlagworte,
  ladeLebendeListe,
  listenblock,
  listenabfrage,
  ladeListen,
  speichereListen,
  ladeLeseEcke,
  ladeStammbaum,
  pruefeWeltdaten,
  pruefeFamilien,
  uebernimmFamilien,
  nimmFamilienZurueck,
  uebernimmWeltdaten,
  speichereStammbaum,
  legeStammbaumAn,
  knuepfeNeueLinie,
  loeseLinie,
  setzeRahmen,
  wandlePlatzhalter,
  type Baumansicht,
  type Stammbaum,
  speichereLeseEcke,
  ladeGrosseLeseEcke,
  ladePraesentationen,
  ladePraesentation,
  meldeUngespeichert,
  beantworteSchliessen,
  speicherePraesentationsordnung,
  speicherePraesentation,
  aenderePraesentation,
  wirfPraesentationWeg,
  type Praesentation,
  type LeseEcke,
  type Listenergebnis,
  type Feldwert,
  ladeZuletzt,
  ladeKinder,
  sichereBild,
  ladeZufall,
  speichereWikieinstellungen,
  type Uebersicht,
  WIKI_VORGABEN,
  type Kurz,
  type Ansicht,
  type Suchtreffer,
  dockeFensterAn,
  fuegeMenueHintergruendeHinzu,
  ordneMenueHintergruende,
  ladeHauptmenue,
  ladeSitzung,
  speichereHauptmenue,
  wuenscheLang,
  speichereSitzung,
  type MenueAntwort,
  fensterAktion,
  hoere,
  ladeAppInfo,
  ladeArbeitsbereiche,
  ladeAussehen,
  ladeBedienung,
  ladeDatenort,
  legeArbeitsbereichAn,
  loeseFenster,
  merkeSeitenleiste,
  setzeFenstermodus,
  speichereTastenkuerzel,
  ladeVersuche,
  speichereVersuch,
  ladeHistorikbaum,
  speichereHistorikbaum,
  type Arbeitsbereich,
  type Aussehen,
  type AussehenAntwort,
  type Bedienung,
  merkeLeise,
  type Nachricht,
} from "./lib/kern";

const welt: Arbeitsbereich = { id: "abcdefgh12345", name: "World of Empire", art: "welt", ordner: "World of Empire", einstellungen: { menue_hintergruende: true }, problem: null };
const leeresWiki: Uebersicht = { kategorien: [], ohne_kategorie: 0, gesamt: 0, staende: [], unlesbar: 0, kalender: [], standardkalender: null };
const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false };
const bedienung: Bedienung = {
  fenstername: "main",
  hauptfenster: true,
  tabs: null,
  allgemein: { eingerichtet: true },
  fenster: { modus: "fenster", breite: 1280, hoehe: 800, maximiert: false, seitenleiste: true, geloeste_merken: true },
  tastenkuerzel: {},
};

const plaetze: Speicherplatz[] = [1, 2, 3, 4, 5].map((platz) => ({ platz, name: null, gespeichert: null, problem: null }));

/** Wechselt in den Einstellungen die Kategorie. */
async function kategorie(name: string) {
  await fireEvent.click(within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" })).getByRole("button", { name }));
}

/** Wie kategorie, wartet aber erst, bis die Einstellungen da sind. */
async function kategorieSpaeter(name: string) {
  await fireEvent.click(within(await screen.findByRole("navigation", { name: "Kategorien der Einstellungen" })).getByRole("button", { name }));
}

const geloestesFenster: Bedienung = {
  ...bedienung,
  fenstername: "fenster-1",
  hauptfenster: false,
  tabs: { formatversion: 1, bereiche: [{ tabs: ["einstellungen"], aktiv: 0 }], fokus: 0, anteil: 50 },
};

const sicherungsstand: Sicherungsstand = {
  einstellung: { beim_start: true, beim_schliessen: true, behalten: 30 },
  ordner: "E:\\Kaiserreich-Sicherungen",
  standard: true,
  sicherungen: [],
  problem: null,
};
const ohneSchutz: Schutz = { eingerichtet: false, zweifaktor: false, verschluesselung: false, umstellung: false, notfallcodes: 0, gesperrt: false, problem: null };
const mitSchutz: Schutz = { ...ohneSchutz, eingerichtet: true, notfallcodes: 10 };
const exportstand: Exportstand = { einstellung: {}, umfang: { dateien: 12, bytes: 5 * 1024 * 1024 }, laeuft: false };
const keinUpdate: Updatestand = { version: "9.9.9", beim_start: true, geprueft: null, angebot: null, fehler: null, prueft: false, laeuft: false, moeglich: true, eingespielt: false };
const leererBericht: Fehlerberichtstand = { eintraege: [], datei: "E:\\Kaiserreich-Daten\\.app\\fehlerbericht.jsonl", neue_abstuerze: 0 };
const zehnCodes = Array.from({ length: 10 }, (_, i) => `AAAA-BBBB-CCCC-${String(i + 1).padStart(4, "0")}`);
const schoner: SchonerAntwort = { einstellung: { an: true, minuten: 15, quelle: "hauptmenue" }, eigene: [] };
const bereichsplaetze: Bereichsplaetze[] = [{ id: "abcdefgh12345", name: "World of Empire", plaetze }];

const menue: MenueAntwort = {
  einstellung: { wechsel: true, takt: 10, musik: true, lautstaerke: 40 },
  hintergruende: [],
  alle: [],
  ordner: "E:\\Kaiserreich-Daten\\hauptmenue",
  musik: [],
  musik_ordner: "E:\\Kaiserreich-Daten\\musik\\hauptmenue",
};

// Der Probe-Browser der Tests kann nicht zeichnen: Die Effekte bekommen keinen Stift.
HTMLCanvasElement.prototype.getContext = (() => null) as typeof HTMLCanvasElement.prototype.getContext;

// Der Probe-Browser der Tests kennt weder Überblendungen noch Tonwiedergabe.
Element.prototype.animate = function () {
  const lauf = { cancel() {}, currentTime: 0, finished: Promise.resolve() } as unknown as Animation;
  let fertig: Animation["onfinish"] = null;
  Object.defineProperty(lauf, "onfinish", {
    get: () => fertig,
    set: (wenn: Animation["onfinish"]) => {
      fertig = wenn;
      queueMicrotask(() => wenn?.call(lauf, new Event("finish") as AnimationPlaybackEvent));
    },
  });
  return lauf;
};
const spiele = vi.fn(async () => {});
HTMLMediaElement.prototype.play = spiele;
HTMLMediaElement.prototype.pause = vi.fn();

let einrichtungsstand: import("./lib/kern").Einrichtungsstand;

beforeEach(() => {
  vi.resetAllMocks();
  // Die Liste für die Freigabewahl wird je Test frisch geholt.
  freigabeliste.geladen = false;
  freigabeliste.spieler = [];
  freigabeliste.gruppen = [];
  // Der Besuchspfad gilt je Fenster; ein Test erbt ihn nicht vom vorigen.
  besucht.splice(0);
  vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [] });
  // Ein leerer Spielername oder „admin“ meldet die Spielleitung an (Schritt 9).
  vi.mocked(istSpielleitung).mockImplementation(async (name: string) => name.trim() === "" || name.trim() === "admin");
  vi.mocked(merkeEntwurf).mockResolvedValue(undefined);
  vi.mocked(holeEntwurf).mockResolvedValue(null);
  vi.mocked(vergissEntwurf).mockResolvedValue(undefined);
  vi.mocked(dateiUrl).mockImplementation((pfad) => `asset://${pfad}`);
  vi.mocked(ladeHauptmenue).mockResolvedValue(menue);
  vi.mocked(ladeWikiuebersicht).mockResolvedValue(leeresWiki);
  vi.mocked(ladeZuletzt).mockResolvedValue([]);
  vi.mocked(ladeZufall).mockResolvedValue([]);
  vi.mocked(speichereWikieinstellungen).mockImplementation(async (_id, e) => e);
  vi.mocked(speichereHauptmenue).mockImplementation(async (einstellung) => ({ ...menue, einstellung }));
  vi.mocked(fuegeMenueHintergruendeHinzu).mockResolvedValue(0);
  vi.mocked(ladeSitzung).mockResolvedValue(null);
  vi.mocked(speichereSitzung).mockResolvedValue();
  spiele.mockResolvedValue();
  document.documentElement.removeAttribute("data-design");
  vi.mocked(ladeAppInfo).mockResolvedValue({ name: "Kaiserreich", version: "9.9.9", formatversion: 1 });
  vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "E:\\Kaiserreich-Daten", art: "stick" });
  vi.mocked(ladeArbeitsbereiche).mockResolvedValue([]);
  vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: standard, hintergrund_pfad: null, warnung: null });
  vi.mocked(ladeBedienung).mockResolvedValue(bedienung);
  vi.mocked(hoere).mockResolvedValue(() => {});
  vi.mocked(setzeFenstermodus).mockImplementation(async (modus) => modus);
  vi.mocked(fensterAktion).mockResolvedValue();
  vi.mocked(loeseFenster).mockResolvedValue("neu");
  vi.mocked(stelleFensterWiederHer).mockResolvedValue(0);
  vi.mocked(merkeGeloesteFenster).mockImplementation(async (an) => an);
  vi.mocked(schliesseEinrichtungAb).mockResolvedValue({ eingerichtet: true });
  // Schritt 15: Der Stand des Assistenten liegt hier im Speicher.
  einrichtungsstand = { admin: {}, spieler: {}, nachtrag: "automatisch", stand: { katalog: "0.4.0" } };
  vi.mocked(ladeEinrichtung).mockImplementation(async () => structuredClone(einrichtungsstand));
  vi.mocked(merkeEinrichtung).mockImplementation(async (stand) => {
    einrichtungsstand = { ...einrichtungsstand, stand: structuredClone(stand) };
    return structuredClone(einrichtungsstand);
  });
  vi.mocked(passeEinrichtungAn).mockImplementation(async (admin, spieler, nachtrag) => {
    einrichtungsstand = { ...einrichtungsstand, admin: structuredClone(admin), spieler: structuredClone(spieler), nachtrag };
    return structuredClone(einrichtungsstand);
  });
  vi.mocked(ladeSpeicherplaetze).mockResolvedValue(plaetze);
  vi.mocked(ladePapierkorb).mockResolvedValue([]);
  vi.mocked(ladeSicherung).mockResolvedValue(sicherungsstand);
  vi.mocked(ladeBereichsplaetze).mockResolvedValue(bereichsplaetze);
  vi.mocked(ladeSchoner).mockResolvedValue(schoner);
  vi.mocked(ladeSchutz).mockResolvedValue(ohneSchutz);
  vi.mocked(ladeExport).mockResolvedValue(exportstand);
  vi.mocked(ladeUpdate).mockResolvedValue(keinUpdate);
  vi.mocked(holeEinspielergebnis).mockResolvedValue(null);
  vi.mocked(ladeFehlerbericht).mockResolvedValue(leererBericht);
  vi.mocked(merkeFehlerberichtGesehen).mockResolvedValue(leererBericht);
  vi.mocked(setzeProtokoll).mockImplementation(async (an) => an);
  vi.mocked(setzeFehlerhinweis).mockImplementation(async (an) => ({ ...bedienung.allgemein, fehlerhinweis: an }));
  vi.mocked(setzeNutzungsbereich).mockResolvedValue();
  vi.mocked(meldeFehler).mockResolvedValue();
  vi.mocked(setzeRueckfrageLaden).mockImplementation(async (an) => ({ eingerichtet: true, rueckfrage_laden: an }));
  vi.mocked(speichereSchoner).mockImplementation(async (einstellung) => ({ ...schoner, einstellung }));
  vi.mocked(dockeFensterAn).mockResolvedValue();
  vi.mocked(merkeSeitenleiste).mockResolvedValue();
  vi.mocked(speichereTastenkuerzel).mockImplementation(async (k) => k);
});

const seitenleiste = () => within(screen.getByRole("navigation", { name: "Seitenleiste" }));
const flaeche = () => within(screen.getByRole("main"));
const tabs = () => screen.getAllByRole("tab").map((t) => t.textContent?.trim());
/** Liefert, was das Hauptfenster auf eine Nachricht hin tut. */
const empfaenger = <T>(ereignis: string) => vi.mocked(hoere).mock.calls.find((c) => c[0] === ereignis)![1] as (n: Nachricht<T>) => void;
/** Der Rückgängig-Knopf in der Fensterleiste. */
const rueckKnopf = () => screen.getByTitle(/^(Rückgängig: |Nichts zum Rückgängigmachen)/);
const druecke = (key: string, extra: KeyboardEventInit = {}) => fireEvent.keyDown(window, { key, ...extra });
/** Startet die App und geht vom Hauptmenü auf die Arbeitsfläche. */
async function bereit() {
  render(App);
  await fireEvent.click(await screen.findByRole("button", { name: /^Weiter/ }));
}

it("nennt eine schlechte Nachricht nicht „Erledigt“ (0.5.0)", async () => {
  const lade = vi.spyOn(Zustand.prototype, "lade");
  await bereit();
  const z = lade.mock.contexts[0] as Zustand;
  lade.mockRestore();
  z.melde("Der Auftrag ist gescheitert.", null, "fehler");
  await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Fehler: Der Auftrag ist gescheitert."));
  z.melde("Der Bericht ist da.");
  await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Erledigt: Der Bericht ist da."));
});

it("sagt aus dem Testprotokoll ohne KI-Recht nicht „Erledigt“ (0.5.0)", async () => {
  await bereit();
  window.dispatchEvent(new CustomEvent("kaiserreich-einstellung", { detail: "messung" }));
  await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Hinweis: Das geht nur angemeldet"));
});

describe("Startseite", () => {
  it("zeigt Version und Arbeitsbereiche, aber keinen Datenordner", async () => {
    await bereit();
    expect(screen.getByText(/Noch keiner vorhanden. Lege/)).toBeTruthy();
    expect(screen.queryByTestId("datenort"), "der Datenordner steht nicht auf der Startseite").toBeNull();
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Übersicht");
  });

  it("erscheint im gespeicherten Design", async () => {
    vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, design: "hell" }, hintergrund_pfad: null, warnung: null });
    await bereit();
    expect(document.documentElement.dataset.design).toBe("hell");
  });

  it("meldet verständlich, wenn der Kern nicht antwortet", async () => {
    vi.mocked(ladeDatenort).mockRejectedValue({ art: "kein_datenort", meldung: "Es ließ sich kein Datenordner bestimmen." });
    render(App);
    const meldung = await screen.findByRole("alert");
    expect(meldung.textContent).toContain("kein Datenordner");
    expect(meldung.textContent).toContain("Fehler:");
    expect(screen.getByRole("button", { name: "Schließen" }), "das Fenster lässt sich trotzdem schließen").toBeTruthy();
  });

  it("listet Arbeitsbereiche und zeigt beschädigte mit Hinweis in Worten", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([
      welt,
      { id: null, name: "Kaputt", art: null, ordner: "Kaputt", einstellungen: null, problem: "Die Einstellungsdatei ist nicht lesbar." },
    ]);
    await bereit();
    const seite = within(screen.getByRole("tabpanel"));
    expect(seite.getByText("World of Empire")).toBeTruthy();
    expect(seite.getByText("Welt", { selector: ".marke" })).toBeTruthy();
    expect(seite.getByText(/Einstellungsdatei ist nicht lesbar/).textContent).toContain("Achtung:");
  });

  it("legt einen Arbeitsbereich an und zeigt ihn danach", async () => {
    vi.mocked(legeArbeitsbereichAn).mockResolvedValue(welt);
    await bereit();
    const knopf = screen.getByRole("button", { name: "Arbeitsbereich anlegen" }) as HTMLButtonElement;
    expect(knopf.disabled).toBe(true);

    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "World of Empire" } });
    await fireEvent.change(screen.getByLabelText("Art"), { target: { value: "kampagne" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await fireEvent.click(knopf);

    expect(legeArbeitsbereichAn).toHaveBeenCalledWith("World of Empire", "kampagne");
    expect(await screen.findByText("Ordner „World of Empire“")).toBeTruthy();
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("");
    expect(seitenleiste().getByRole("button", { name: /World of Empire/ }), "auch die Seitenleiste kennt ihn").toBeTruthy();
  });

  it("zeigt die Meldung des Kerns, wenn der Name vergeben ist", async () => {
    vi.mocked(legeArbeitsbereichAn).mockRejectedValue({
      art: "name_vergeben",
      meldung: "Es gibt bereits einen Arbeitsbereich mit dem Namen „Novel“.",
    });
    await bereit();
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Novel" } });
    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich anlegen" }));
    expect((await screen.findByRole("alert")).textContent).toContain("bereits einen Arbeitsbereich");
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Novel");
  });
});

describe("Hauptmenü", () => {
  const knoepfe = () => within(screen.getByRole("navigation", { name: "Hauptmenü" })).getAllByRole("button").map((k) => k.textContent?.trim());
  const sitzung = { formatversion: 1, bereiche: [{ tabs: ["start", "einstellungen"], aktiv: 1 }], fokus: 0, anteil: 50 };
  const bilder = [
    { pfad: "E:\\d\\hauptmenue\\burg.png", art: "bild" as const, an: true, markierung: "World of Empire" },
    { pfad: "E:\\d\\hauptmenue\\stadt.webm", art: "video" as const, an: true, markierung: "Ashes of Crime" },
  ];

  it("ist das Erste, was die App zeigt, mit Logo, Version und großen Knöpfen", async () => {
    render(App);
    expect((await screen.findByTestId("version")).textContent).toBe("Version 9.9.9");
    expect(knoepfe()).toEqual(["Weiter", "Wiki", "Pen & Paper", "Große Lese-Ecke", "Einstellungen", "Patch-Notes", "App schließen"]);
    expect(screen.getByRole("img", { name: "Kaiserreich-Logo" })).toBeTruthy();
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Hauptmenü");
    expect(screen.queryAllByRole("tab"), "Tabs und Seitenleiste ruhen dahinter").toHaveLength(0);
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect(screen.queryByRole("button", { name: /Seitenleiste/ })).toBeNull();
  });

  it("zeigt „Spiele“, solange eine Welt welche hat (0.6.25)", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    const { unmount } = render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Spiele" }));
    expect(screen.getByRole("tab", { selected: true }).textContent).toContain("Spiele");
    unmount();
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([{ ...welt, einstellungen: { ...welt.einstellungen, wiki: { ...welt.einstellungen?.wiki, raetsel: false } } } as never]);
    render(App);
    await screen.findByTestId("version");
    await screen.findByRole("button", { name: "Große Lese-Ecke" });
    expect(screen.queryByRole("button", { name: "Spiele" })).toBeNull();
  });

  it("stellt mit „Weiter“ die Tabs vom letzten Mal wieder her", async () => {
    vi.mocked(ladeSitzung).mockResolvedValue(sitzung);
    render(App);
    expect((await screen.findByRole("button", { name: /^Weiter/ })).textContent).toContain("Zuletzt: Einstellungen");
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
    expect(screen.getByRole("tab", { name: "Einstellungen" }).getAttribute("aria-selected")).toBe("true");
  });

  it("führt mit „Wiki“ zur einzigen Welt, sonst zur Übersicht", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeSitzung).mockResolvedValue(sitzung);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Wiki" }));
    expect(tabs(), "die Tabs vom letzten Mal bleiben, die Welt kommt dazu").toEqual(["Übersicht", "Einstellungen", "World of Empire"]);
    expect(screen.getByRole("heading", { name: "World of Empire", level: 2 })).toBeTruthy();
  });

  it("öffnet die Einstellungen und schließt die App", async () => {
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Einstellungen" }));
    expect(flaeche().getByRole("heading", { name: "Farben und Schrift" })).toBeTruthy();

    await fireEvent.click(seitenleiste().getByRole("button", { name: "Hauptmenü" }));
    await fireEvent.click(screen.getByRole("button", { name: "App schließen" }));
    await waitFor(() => expect(fensterAktion).toHaveBeenCalledWith("schliessen"));
    expect(speichereSitzung, "vorher werden die offenen Tabs gemerkt").toHaveBeenCalled();
  });

  it("kehrt per Taste zurück und behält dabei, was offen war", async () => {
    await bereit();
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Entwurf" } });
    await druecke("H", { ctrlKey: true, shiftKey: true });
    expect(screen.getByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
    expect(screen.getByRole("button", { name: /^Weiter/ }).textContent).toContain("Zuletzt: Übersicht");

    await druecke("t", { ctrlKey: true });
    await druecke("H", { ctrlKey: true, shiftKey: true });
    expect(tabs(), "im Hauptmenü ruhen die Tab-Tasten").toEqual(["Übersicht"]);
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Entwurf");
  });

  it("beginnt auf Wunsch gleich mit der gewählten Startseite", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeSitzung).mockResolvedValue(sitzung);
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, allgemein: { eingerichtet: true, startseite: "tabs" } });
    const erster = render(App);
    await waitFor(() => expect(tabs()).toEqual(["Übersicht", "Einstellungen"]));
    expect(screen.queryByRole("navigation", { name: "Hauptmenü" })).toBeNull();
    erster.unmount();

    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, allgemein: { eingerichtet: true, startseite: "leseecke" } });
    const zweiter = render(App);
    await waitFor(() => expect(tabs()).toContain("Lese-Ecke"));
    zweiter.unmount();

    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, allgemein: { eingerichtet: true, startseite: "wiki" } });
    render(App);
    await waitFor(() => expect(tabs()).toContain("World of Empire"));
  });

  it("stellt die Startseite in den Einstellungen ein", async () => {
    vi.mocked(setzeStartseite).mockImplementation(async (startseite) => ({ eingerichtet: true, startseite }));
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Einstellungen" }));
    await kategorie("Start und Hauptmenü");
    const wahl = screen.getByLabelText("Beim Start öffnen") as HTMLSelectElement;
    expect(wahl.value, "ab Werk wie bisher").toBe("hauptmenue");
    await fireEvent.change(wahl, { target: { value: "leseecke" } });
    expect(setzeStartseite).toHaveBeenCalledWith("leseecke");
    expect(await screen.findByText(/öffnet gleich die Lese-Ecke/)).toBeTruthy();
  });

  it("öffnet Suche, Lese-Ecke, Präsentationen und Stammbäume einer Welt per eigener Taste", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeWikiuebersicht).mockResolvedValue({
      ...leeresWiki,
      kategorien: [{ kennung: "voelker", name: "Völker", anzahl: 1, ohne_unter: 0, ausgeblendet: false, unter: [{ name: "Stammbäume", anzahl: 1 }] }],
    });
    vi.mocked(ladeBedienung).mockResolvedValue({
      ...bedienung,
      tastenkuerzel: {
        "seite:suche:abcdefgh12345": "F2",
        "seite:leseecke:abcdefgh12345": "F4",
        "seite:praesentationen:abcdefgh12345": "F8",
        "seite:stammbaeume:abcdefgh12345": "F9",
      },
    });
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    const aktiv = () => screen.getAllByRole("tab").find((t) => t.getAttribute("aria-selected") === "true")?.textContent?.trim();
    for (const [taste, titel] of [["F2", "Suche"], ["F4", "Lese-Ecke"], ["F8", "Präsentationen"], ["F9", "Stammbäume"]]) {
      await druecke(taste);
      await waitFor(() => expect(aktiv()).toBe(titel));
    }

    await druecke(",", { ctrlKey: true });
    await fireEvent.click(screen.getByRole("button", { name: "Tastenkürzel" }));
    for (const name of ["Dashboard", "Suche", "Lese-Ecke", "Präsentationen", "Stammbäume"]) {
      expect(screen.getByText(`Seite „${name} World of Empire“ öffnen`)).toBeTruthy();
    }
  });

  it("geht im Tab mit Knopf, Alt+Pfeil und Maustaste zurück und vor", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    const aktiv = () => screen.getAllByRole("tab").find((t) => t.getAttribute("aria-selected") === "true")?.textContent?.trim();
    expect(aktiv()).toBe("Einstellungen");
    await fireEvent.click(screen.getByRole("button", { name: "Eine Seite zurück" }));
    expect(aktiv()).toBe("Übersicht");
    await druecke("ArrowRight", { altKey: true });
    expect(aktiv()).toBe("Einstellungen");
    await fireEvent.mouseUp(window, { button: 3 });
    expect(aktiv()).toBe("Übersicht");
    expect((screen.getByRole("button", { name: "Eine Seite zurück" }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("holt mit Esc ein Menü nach vorn", async () => {
    await bereit();
    await druecke("Escape");
    const menue = await screen.findByRole("dialog", { name: "Kaiserreich" });
    expect(within(menue).getByRole("button", { name: "Kaiserreich schließen" })).toBeTruthy();
    await druecke("Escape");
    expect(screen.queryByRole("dialog", { name: "Kaiserreich" })).toBeNull();
    await druecke("Escape");
    await fireEvent.click(within(screen.getByRole("dialog", { name: "Kaiserreich" })).getByRole("button", { name: "Einstellungen" }));
    expect(screen.queryByRole("dialog", { name: "Kaiserreich" })).toBeNull();
    expect(tabs()).toEqual(["Einstellungen"]);
    await druecke("Escape");
    await fireEvent.click(within(screen.getByRole("dialog", { name: "Kaiserreich" })).getByRole("button", { name: "Hauptmenü" }));
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
  });

  it("öffnet aus dem Hauptmenü heraus Seiten per eigener Taste", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    await druecke(",", { ctrlKey: true });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
  });

  it("merkt sich die offenen Tabs kurz nach jeder Änderung", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await waitFor(() =>
      expect(speichereSitzung).toHaveBeenLastCalledWith({ formatversion: 1, bereiche: [{ tabs: ["einstellungen"], aktiv: 0 }], fokus: 0, anteil: 50 }),
    );
  });

  it("zeigt ohne eigene Hintergründe das Wappen und nennt den fehlenden Soundtrack", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    expect(document.querySelector(".schicht.ersatz")).toBeTruthy();
    expect(screen.queryByTestId("hintergrund-von")).toBeNull();
    expect(screen.getByTestId("musikstand").textContent).toContain("Noch keine Menümusik");
    expect(screen.getByTestId("musikstand").title).toContain("musik\\hauptmenue");
  });

  it("wechselt im eingestellten Takt zwischen den Hintergründen und nennt ihre Markierung", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, einstellung: { ...menue.einstellung, takt: 5 }, hintergruende: bilder });
      render(App);
      expect((await screen.findByTestId("hintergrund-von")).textContent).toBe("World of Empire");
      expect(document.querySelector(".schicht img")?.getAttribute("src")).toBe(`asset://${bilder[0].pfad}`);
      await vi.advanceTimersByTimeAsync(4000);
      expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire");
      await vi.advanceTimersByTimeAsync(1500);
      await waitFor(() => expect(screen.getByTestId("hintergrund-von").textContent).toBe("Ashes of Crime"));
      await waitFor(() => expect(document.querySelector(".schicht video")?.getAttribute("src")).toBe(`asset://${bilder[1].pfad}`));
      await vi.advanceTimersByTimeAsync(5200);
      await waitFor(() => expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire"));
    } finally {
      vi.useRealTimers();
    }
  });

  it("legt Effekte über das Bild, außer im Sparmodus oder wenn sie abgeschaltet sind", async () => {
    const nebel = { name: "Bodennebel", art: "nebel" as const, an: true, x: 0, y: 62, breite: 45, hoehe: 38, staerke: 0.2, dauer: 60, alle: 0, streuung: 0, anzahl: 0, farbe: "#7fb8b0" };
    const mitEffekt = { ...menue, hintergruende: [{ ...bilder[0], effekte: [nebel] }], alle: [] };
    const zeigtEffekte = async () => {
      const { unmount } = render(App);
      await screen.findByTestId("hintergrund-von");
      await fireEvent.load(document.querySelector(".schicht img")!);
      const da = !!document.querySelector(".schicht [data-testid=effekte]");
      unmount();
      return da;
    };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitEffekt);
    expect(await zeigtEffekte()).toBe(true);

    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...mitEffekt, einstellung: { ...menue.einstellung, effekte: false } });
    expect(await zeigtEffekte()).toBe(false);

    vi.mocked(ladeHauptmenue).mockResolvedValue(mitEffekt);
    vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, sparmodus: true }, hintergrund_pfad: null, warnung: null });
    expect(await zeigtEffekte()).toBe(false);

    // Ein Bild ohne Effektdatei bleibt, wie es war.
    vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: standard, hintergrund_pfad: null, warnung: null });
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: [bilder[0]] });
    expect(await zeigtEffekte()).toBe(false);
  });

  it("bleibt im Sparmodus und bei ausgeschaltetem Wechsel bei einem ruhigen Bild", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    try {
      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, einstellung: { ...menue.einstellung, takt: 3 }, hintergruende: bilder });
      vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, sparmodus: true }, hintergrund_pfad: null, warnung: null });
      const { unmount } = render(App);
      await screen.findByTestId("hintergrund-von");
      await vi.advanceTimersByTimeAsync(7000);
      expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire");
      unmount();

      vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: standard, hintergrund_pfad: null, warnung: null });
      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, einstellung: { ...menue.einstellung, takt: 3, wechsel: false }, hintergruende: bilder });
      render(App);
      await screen.findByTestId("hintergrund-von");
      await vi.advanceTimersByTimeAsync(7000);
      expect(screen.getByTestId("hintergrund-von").textContent).toBe("World of Empire");
    } finally {
      vi.useRealTimers();
    }
  });

  it("spielt hinterlegte Musik in der eingestellten Lautstärke und lässt sie abschalten", async () => {
    const mitMusik = { ...menue, musik: ["E:\\d\\musik\\hauptmenue\\thema.mp3"] };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitMusik);
    vi.mocked(speichereHauptmenue).mockImplementation(async (einstellung) => ({ ...mitMusik, einstellung }));
    render(App);
    const knopf = await screen.findByRole("button", { name: "Musik an" });
    expect(knopf.getAttribute("aria-pressed")).toBe("true");
    const spieler = document.querySelector("audio")!;
    expect(spieler.getAttribute("src")).toBe("asset://E:\\d\\musik\\hauptmenue\\thema.mp3");
    expect(spieler.loop, "ein einzelnes Stück läuft in Schleife").toBe(true);
    await waitFor(() => expect(spiele).toHaveBeenCalled());
    expect(spieler.volume).toBeCloseTo(0.4);
    await fireEvent.playing(spieler);
    expect(screen.getByTestId("musikstand").textContent).toContain("läuft");

    await fireEvent.click(knopf);
    expect(speichereHauptmenue).toHaveBeenCalledWith({ ...menue.einstellung, musik: false });
    expect(await screen.findByRole("button", { name: "Musik aus" })).toBeTruthy();
    await waitFor(() => expect(HTMLMediaElement.prototype.pause).toHaveBeenCalled());
  });

  it("lässt die Musik in den Einstellungen weiterlaufen und hält sie auf anderen Seiten an", async () => {
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, musik: ["E:\\d\\musik\\hauptmenue\\thema.mp3"] });
    render(App);
    await screen.findByRole("button", { name: "Musik an" });
    await waitFor(() => expect(spiele).toHaveBeenCalled());
    vi.mocked(HTMLMediaElement.prototype.pause).mockClear();
    spiele.mockClear();
    await fireEvent.click(screen.getByRole("button", { name: "Einstellungen" }));
    await screen.findByRole("heading", { name: "Einstellungen", level: 2 });
    expect(document.querySelector("audio"), "der Spieler bleibt bestehen").toBeTruthy();
    expect(HTMLMediaElement.prototype.pause, "in den Einstellungen läuft die Musik weiter").not.toHaveBeenCalled();

    await fireEvent.click(screen.getByRole("tab", { name: /Übersicht/ }));
    await waitFor(() => expect(HTMLMediaElement.prototype.pause, "auf anderen Seiten schweigt sie").toHaveBeenCalled());
    spiele.mockClear();
    await druecke("H", { ctrlKey: true, shiftKey: true });
    await waitFor(() => expect(spiele, "zurück im Menü spielt sie weiter").toHaveBeenCalled());
  });

  it("zeigt die interaktive Fassung nur, wenn sie gewählt ist, und lässt dann die Menümusik schweigen", async () => {
    vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
    try {
      const lang = { ordner: "E:\\d\\lang", film: "E:\\d\\lang\\film.mp4", groesse: 5_000_000, szene: { format: 1, dauer: 60, spuren: ["a.ogg"] } };
      const film = { pfad: "E:\\d\\hauptmenue\\Sturm.mp4", art: "video" as const, an: true, markierung: "Probe", effekte: [], lang };
      const mitFilm = { ...menue, musik: ["E:\\d\\musik\\hauptmenue\\thema.mp3"], hintergruende: [film], alle: [film] };
      vi.mocked(ladeHauptmenue).mockResolvedValue(mitFilm);
      const kurz = render(App);
      await screen.findByRole("button", { name: "Musik an" });
      expect(document.querySelector("video")!.getAttribute("src")).toBe("asset://E:\\d\\hauptmenue\\Sturm.mp4");
      await waitFor(() => expect(spiele).toHaveBeenCalled());
      kurz.unmount();

      vi.mocked(ladeHauptmenue).mockResolvedValue({ ...mitFilm, einstellung: { ...menue.einstellung, interaktiv: "Sturm.mp4" } });
      render(App);
      await screen.findByRole("button", { name: "Ton an" });
      expect(document.querySelector("video")!.getAttribute("src")).toBe("asset://E:\\d\\lang\\film.mp4");
      const musik = document.querySelector("audio");
      expect(spiele.mock.contexts.filter((k: unknown) => k === musik), "die Menümusik schweigt").toHaveLength(0);

      await fireEvent.click(screen.getByRole("button", { name: "Einstellungen" }));
      await screen.findByRole("heading", { name: "Einstellungen", level: 2 });
      expect(document.querySelector("video"), "der Film endet mit dem Menü").toBeNull();
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it("lädt einem Spieler die interaktive Fassung erst, wenn er sie wählt", async () => {
    const film = { pfad: "E:\\d\\hauptmenue\\Sturm.mp4", art: "video" as const, an: true, markierung: "Probe", effekte: [], lang_angebot: 259_000_000 };
    const mitFilm = { ...menue, hintergruende: [film], alle: [film] };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitFilm);
    vi.mocked(speichereHauptmenue).mockImplementation(async (einstellung) => ({ ...mitFilm, einstellung }));
    vi.mocked(wuenscheLang).mockRejectedValueOnce(new Error("Keine Verbindung")).mockResolvedValue();
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
    await fireEvent.click(screen.getByRole("radio", { name: /^Interaktiv/ }));
    const wahl = (await screen.findByLabelText("Interaktiver Hintergrund")) as HTMLSelectElement;
    expect(wahl.value).toBe("");
    expect(wahl.textContent).toContain("259 MB");
    expect(wuenscheLang, "die Kachel allein lädt noch nichts").not.toHaveBeenCalled();

    vi.mocked(speichereHauptmenue).mockClear();
    await fireEvent.change(wahl, { target: { value: "Sturm.mp4" } });
    await waitFor(() => expect(wahl.disabled).toBe(false));
    expect(speichereHauptmenue, "ohne Dateien bleibt es bei der bisherigen Art").not.toHaveBeenCalled();

    await fireEvent.change(wahl, { target: { value: "Sturm.mp4" } });
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenCalledWith(expect.objectContaining({ interaktiv: "Sturm.mp4" })));
    expect(wuenscheLang).toHaveBeenLastCalledWith("Sturm.mp4", true);
  });

  it("spielt auf Wunsch auch im Wiki, ohne von vorn zu beginnen", async () => {
    const mitMusik = { ...menue, musik: ["E:\\d\\musik\\hauptmenue\\thema.mp3"] };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitMusik);
    vi.mocked(speichereHauptmenue).mockImplementation(async (einstellung) => ({ ...mitMusik, einstellung }));
    await bereit();
    const spieler = document.querySelector("audio");
    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
    const ort = screen.getByLabelText("Musik läuft") as HTMLSelectElement;
    expect(ort.value, "ab Werk nur im Hauptmenü").toBe("menue");
    await fireEvent.change(ort, { target: { value: "wiki" } });
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, musik: false, musik_wiki: true }));
    spiele.mockClear();
    vi.mocked(HTMLMediaElement.prototype.pause).mockClear();
    await fireEvent.change(ort, { target: { value: "beide" } });
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, musik: true, musik_wiki: true }));
    await druecke("H", { ctrlKey: true, shiftKey: true });
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    expect(HTMLMediaElement.prototype.pause, "beim Wechsel läuft sie weiter").not.toHaveBeenCalled();
    expect(document.querySelector("audio"), "derselbe Spieler").toBe(spieler);
  });

  it("zeigt im Kino-Modus nur den Hintergrund, bis zu einem Klick oder einer Taste", async () => {
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: bilder, alle: bilder });
    const { container } = render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Kino-Modus" }));
    const ende = await screen.findByRole("button", { name: "Kino-Modus beenden" });
    expect(container.querySelector("main.menue.kino")).toBeTruthy();
    await fireEvent.pointerMove(ende);
    expect(container.querySelector("main.menue.kino"), "Bewegen allein beendet ihn nicht").toBeTruthy();
    await fireEvent.click(ende);
    expect(container.querySelector("main.menue.kino")).toBeNull();
    expect(screen.getByRole("navigation", { name: "Hauptmenü" }), "der Klick löst sonst nichts aus").toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Kino-Modus" }));
    await screen.findByRole("button", { name: "Kino-Modus beenden" });
    await druecke(",", { ctrlKey: true });
    expect(container.querySelector("main.menue.kino")).toBeNull();
    expect(screen.queryByRole("heading", { name: "Einstellungen", level: 2 }), "die Taste löst sonst nichts aus").toBeNull();
  });

  it("stellt Takt und Lautstärke in den Einstellungen ein", async () => {
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: bilder, alle: bilder });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
    expect(screen.getByTestId("menue-hintergruende").textContent).toContain("2 Hintergründe, davon erscheinen 2 im Hauptmenü");
    await fireEvent.change(screen.getByLabelText("Wechsel alle"), { target: { value: "30" } });
    expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, takt: 30 });
    const regler = screen.getByRole("slider", { name: "Lautstärke" });
    await fireEvent.input(regler, { target: { value: "70" } });
    expect(screen.getByText("70 %")).toBeTruthy();
    await fireEvent.change(regler, { target: { value: "70" } });
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, takt: 30, lautstaerke: 70 }));
    await fireEvent.click(screen.getByLabelText(/Hintergründe wechseln/));
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith({ ...menue.einstellung, takt: 30, lautstaerke: 70, wechsel: false }));
    await fireEvent.click(screen.getByLabelText(/Bewegte Effekte über den Hintergründen/));
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith(expect.objectContaining({ effekte: false })));
  });

  it("verwaltet die Hintergründe unabhängig von den Arbeitsbereichen in den Einstellungen", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    // Auf der Seite eines Arbeitsbereichs gibt es keine Hintergründe mehr.
    await fireEvent.click(seitenleiste().getByRole("button", { name: /World of Empire/ }));
    expect(screen.queryByText("Hintergründe im Hauptmenü")).toBeNull();
    expect(screen.queryByLabelText(/Hintergründe dieses Arbeitsbereichs/)).toBeNull();

    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
    expect(screen.getByTestId("menue-hintergruende").textContent).toContain("Noch keine Hintergründe");

    vi.mocked(fuegeMenueHintergruendeHinzu).mockResolvedValue(2);
    const drei = [...bilder, { pfad: "E:\\d\\hauptmenue\\lager.png", art: "bild" as const, an: false, markierung: "" }];
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: bilder, alle: drei });
    await fireEvent.click(within(screen.getByTestId("menue-hintergruende").closest<HTMLElement>(".karte")!).getByRole("button", { name: "Bilder oder Videos hinzufügen …" }));
    expect(fuegeMenueHintergruendeHinzu).toHaveBeenCalledWith(undefined);
    expect(await screen.findByText("2 Hintergründe sind dazugekommen.")).toBeTruthy();
    const liste = within(screen.getByTestId("hintergrundliste"));
    expect(liste.getAllByRole("listitem")).toHaveLength(3);
    expect(screen.getByTestId("menue-hintergruende").textContent).toContain("3 Hintergründe, davon erscheinen 2");

    // Ordnen, an und aus, Markierung: jeweils die ganze Liste geht an den Kern.
    vi.mocked(ordneMenueHintergruende).mockImplementation(async (neu) => ({ ...menue, hintergruende: bilder, alle: drei.map((h, i) => ({ ...h, ...neu[i], pfad: drei.find((x) => x.pfad.endsWith(neu[i].datei))!.pfad })) }));
    await fireEvent.click(liste.getByRole("button", { name: "lager.png nach oben" }));
    expect(ordneMenueHintergruende).toHaveBeenLastCalledWith([
      { datei: "burg.png", an: true, markierung: "World of Empire" },
      { datei: "lager.png", an: false, markierung: "" },
      { datei: "stadt.webm", an: true, markierung: "Ashes of Crime" },
    ]);
    expect(liste.getByRole("button", { name: "burg.png nach oben" })).toHaveProperty("disabled", true);
    await fireEvent.click(liste.getByLabelText("burg.png im Hauptmenü zeigen"));
    await waitFor(() => expect(ordneMenueHintergruende).toHaveBeenLastCalledWith(expect.arrayContaining([{ datei: "burg.png", an: false, markierung: "World of Empire" }])));
    await fireEvent.change(liste.getByLabelText("Markierung von stadt.webm"), { target: { value: "  Born to be a Hero " } });
    await waitFor(() => expect(ordneMenueHintergruende).toHaveBeenLastCalledWith(expect.arrayContaining([{ datei: "stadt.webm", an: true, markierung: "Born to be a Hero" }])));

    // Der Filter: das Menü zeigt nur eine Markierung.
    await fireEvent.change(screen.getByLabelText("Das Hauptmenü zeigt"), { target: { value: "World of Empire" } });
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith(expect.objectContaining({ markierung: "World of Empire" })));
    // Zufällige Reihenfolge: einmal beim Start gemischt.
    await fireEvent.click(screen.getByLabelText(/Zufällige Reihenfolge/));
    await waitFor(() => expect(speichereHauptmenue).toHaveBeenLastCalledWith(expect.objectContaining({ zufaellig: true })));
  });
});

describe("Einstellungen in Kategorien", () => {
  const inhalt = () => flaeche().getAllByRole("heading", { level: 2 }).map((h) => h.textContent?.trim());

  it("ordnet alles in Kategorien und zeigt immer nur eine", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await druecke(",", { ctrlKey: true });
    const nav = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    expect(nav.getAllByRole("button").map((k) => k.textContent?.trim())).toEqual(["App-Design", "Start und Hauptmenü", "Tastenkürzel", "Sicherung und Daten", "Server und Geräte", "Spieler", "Sicherheit", "Über die App"]);
    expect(nav.getByRole("button", { name: "App-Design" }).getAttribute("aria-current")).toBe("page");
    const erwartet: [string, string[]][] = [
      ["App-Design", ["Design und Vorschau", "Farben und Schrift", "Lesen", "Grafik", "Bewegung", "Fenster"]],
      ["Start und Hauptmenü", ["Start und Assistent", "Hauptmenü", "Hintergründe des Hauptmenüs", "Bildschirmschoner"]],
      ["Tastenkürzel", ["Tastenkürzel"]],
      ["Sicherung und Daten", ["Sicherung", "Rückfrage vor dem Laden", "Speicherplätze für Einstellungen", "Speicherplätze je Arbeitsbereich", "Datenordner", "Wiki-Texte"]],
      ["Spieler", ["Meldungen über Spieler", "Spielerkonten", "Gruppen", "Einrichtungsassistent anpassen", "Jahresrückblick"]],
      ["Sicherheit", ["Admin-Passwort"]],
      ["Über die App", ["Updates", "Über Kaiserreich", "Nutzungszeit", "Testansicht", "Debug", "Hinweise und Protokoll", "Fehlerbericht", "Zähler für den Jahresrückblick"]],
    ];
    for (const [name, karten] of erwartet) {
      await kategorie(name);
      await waitFor(() => expect(inhalt(), name).toEqual(["Einstellungen", ...karten]));
    }
    expect(nav.getByRole("button", { name: "Über die App" }).getAttribute("aria-current")).toBe("page");
    expect(nav.getByRole("button", { name: "App-Design" }).getAttribute("aria-current")).toBeNull();
  });

  it("fasst Sparmodus und Bewegung zu einer Auswahl zusammen (0.5.6)", async () => {
    vi.mocked(speichereAussehen).mockImplementation(async (aussehen) => ({ aussehen, hintergrund_pfad: null, warnung: null }));
    vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, sparmodus: true }, hintergrund_pfad: null, warnung: null });
    await bereit();
    await druecke(",", { ctrlKey: true });
    expect(screen.queryByLabelText(/Sparmodus/)).toBeNull();
    const wahl = screen.getByLabelText("Bewegung", { selector: "select" }) as HTMLSelectElement;
    expect(wahl.value, "wer den Sparmodus hatte, steht auf Aus").toBe("aus");
    expect(document.documentElement.dataset.bewegung).toBe("aus");
    await fireEvent.change(wahl, { target: { value: "ruhig" } });
    await waitFor(() => expect(speichereAussehen).toHaveBeenLastCalledWith(expect.objectContaining({ sparmodus: false, gestaltung: { bewegung: "ruhig" } })));
    expect(document.documentElement.dataset.bewegung).toBe("ruhig");
  });

  it("hat für jede Karte einen Eintrag und sagt, wofür sie gilt (0.5.6)", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await druecke(",", { ctrlKey: true });
    const fehlt = new Set<string>();
    for (const k of within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" })).getAllByRole("button")) {
      await fireEvent.click(k);
      await new Promise((r) => setTimeout(r, 0));
      for (const h of document.querySelectorAll(".inhalt .karte h2:not(.muster h2)")) if (!kartenangabe(h.textContent!.trim())) fehlt.add(h.textContent!.trim());
    }
    expect([...fehlt]).toEqual([]);
    await kategorie("Tastenkürzel");
    expect(flaeche().getByText("Gilt auf diesem PC, mit der Cloud auf allen deinen")).toBeTruthy();
    // Dasselbe für die Einstellungen eines Arbeitsbereichs.
    await fireEvent.click(flaeche().getByRole("button", { name: "World of Empire" }));
    await screen.findByRole("heading", { name: "Name und Art" });
    for (const h of document.querySelectorAll(".inhalt .karte h2")) expect(kartenangabe(h.textContent!.trim()), h.textContent!).toBeTruthy();
    expect(screen.getAllByText("Gilt für dieses Wiki").length).toBeGreaterThan(2);
  });

  it("findet Karten auch unter anderen Wörtern (0.5.6)", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    const zeigt = () => [...document.querySelectorAll<HTMLElement>(".inhalt .karte:not([hidden]) h2")].map((h) => h.textContent?.trim());
    for (const [wort, karte] of [["Backup", "Sicherung"], ["Dunkelmodus", "Farben und Schrift"], ["Benachrichtigung", "Meldungen über Spieler"], ["Hotkeys", "Tastenkürzel"], ["Sparmodus", "Bewegung"], ["Nicht stören", "Meldungen über Spieler"]]) {
      await fireEvent.input(screen.getByLabelText("Einstellung suchen"), { target: { value: wort } });
      await waitFor(() => expect(zeigt(), wort).toContain(karte));
      expect(zeigt().length, `${wort} findet nicht alles`).toBeLessThan(8);
    }
  });

  it("ändert die Gestaltung sofort, lässt jede Schriftfarbe stehen und setzt sie zurück (D7, D13, D19, D20)", async () => {
    vi.mocked(speichereAussehen).mockImplementation(async (aussehen) => ({ aussehen, hintergrund_pfad: null, warnung: null }));
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("App-Design");
    const wurzel = document.documentElement;
    const zuletzt = () => vi.mocked(speichereAussehen).mock.lastCall![0].gestaltung!;
    await fireEvent.change(screen.getByLabelText("Schriftfarbe"), { target: { value: "eigene" } });
    const palette = await screen.findByLabelText("Eigene Schriftfarbe");
    // Beim Ziehen in der Palette ist die Farbe schon zu sehen, gespeichert wird am Ende.
    await fireEvent.input(palette, { target: { value: "#ff00aa" } });
    expect(wurzel.style.getPropertyValue("--schriftfarbe")).toBe("#ff00aa");
    await fireEvent.change(palette);
    await waitFor(() => expect(zuletzt().schriftfarbe).toBe("#ff00aa"));
    await fireEvent.change(screen.getByLabelText("Zeilenabstand"), { target: { value: "135" } });
    await waitFor(() => expect(zuletzt()).toMatchObject({ schriftfarbe: "#ff00aa", zeilenabstand: 135 }));
    await fireEvent.click(screen.getByRole("button", { name: "Standardfarbe der Schrift" }));
    await waitFor(() => expect(zuletzt()).toMatchObject({ schriftfarbe: null, zeilenabstand: 135 }));
    expect(wurzel.dataset.schriftfarbe).toBeUndefined();

    await fireEvent.click(screen.getByLabelText(/^Holzknöpfe/));
    await waitFor(() => expect(wurzel.dataset.ohne).toBe("holz"));
    // Jede Gruppe setzt nur sich selbst zurück.
    const karte = (name: string) => within(screen.getByRole("heading", { name }).closest<HTMLElement>(".karte")!);
    await fireEvent.click(karte("Lesen").getByRole("button", { name: "Zurück auf Standard" }));
    await waitFor(() => expect(zuletzt()).toMatchObject({ zeilenabstand: 100, holz_aus: true }));
    await fireEvent.click(karte("Grafik").getByRole("button", { name: "Zurück auf Standard" }));
    await waitFor(() => expect(wurzel.dataset.ohne).toBeUndefined());
  });

  it("zeigt Spielern Lesen und Bewegung, aber nicht Grafik (D13)", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, spieler: { konto: "konto0001", name: "anna", anzeigename: "Anna" } });
    render(App);
    await screen.findByRole("button", { name: /^Weiter/ });
    await druecke(",", { ctrlKey: true });
    await kategorie("App-Design");
    expect(inhalt()).toEqual(["Einstellungen", "Design und Vorschau", "Farben und Schrift", "Lesen", "Bewegung", "Fenster"]);
  });

  it("hält in der Testansicht fest, was auffällt, ohne das Wiki anzufassen (D14 bis D16)", async () => {
    let gemerkt: import("./lib/kern").Versuche = {};
    vi.mocked(ladeVersuche).mockImplementation(async () => gemerkt);
    vi.mocked(speichereVersuch).mockImplementation(async (id, v) => (gemerkt = { ...gemerkt, [id]: v }));
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
    await fireEvent.click(flaeche().getByRole("button", { name: "Testansicht öffnen" }));
    expect(await screen.findByRole("heading", { name: "Herrscher der Beispielwelt" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Als Standard merken" }), "am Beispiel gibt es nichts zu speichern").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Mit feiner Linie" }));
    await fireEvent.change(screen.getByLabelText("Was fällt dir auf?"), { target: { value: "Gut lesbar" } });
    await fireEvent.click(screen.getByRole("button", { name: "Übernehmen" }));
    expect(gemerkt).toEqual({ "namen-kurzer-balken": { fassung: "linie", beobachtung: "Gut lesbar", entscheidung: "uebernehmen" } });
    expect(ladeHistorikbaum).not.toHaveBeenCalled();
    expect(speichereHistorikbaum).not.toHaveBeenCalled();
    expect(ladeWikiuebersicht).not.toHaveBeenCalled();
  });

  const ansichtswahl = (name: string) => fireEvent.click(within(screen.getByRole("group", { name: "Ansicht der Einstellungen" })).getByRole("button", { name }));
  /** Alles mit einem Namen, was in den Karten steckt: Titel, Schalter, Felder, Knöpfe. */
  const bestand = () =>
    [...document.querySelectorAll(".inhalt .karte")].flatMap((k) => [
      `Karte ${k.querySelector("h2")?.textContent?.trim()}`,
      ...[...k.querySelectorAll(".innen label, .innen button, .innen legend")].map((e) => `${k.querySelector("h2")?.textContent?.trim()}: ${e.textContent?.trim()}`),
    ]);

  it.each(["admin", "spieler"])("zeigt in der Liste genau dieselben Einstellungen wie in den Fenstern: %s (D22, D26)", async (rolle) => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(setzeEinstellungsliste).mockResolvedValue({ eingerichtet: true });
    if (rolle === "spieler") vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, spieler: { konto: "konto0001", name: "anna", anzeigename: "Anna" } });
    render(App);
    await screen.findByRole("button", { name: /^Weiter/ });
    await druecke(",", { ctrlKey: true });
    const nav = within(screen.getByRole("navigation", { name: "Kategorien der Einstellungen" }));
    const fenster = new Set<string>();
    for (const k of nav.getAllByRole("button")) {
      await fireEvent.click(k);
      await new Promise((r) => setTimeout(r, 0));
      for (const b of bestand()) fenster.add(b);
    }
    // Kleine Kacheln zeigen je Kategorie dasselbe, und nichts ist zugeklappt.
    await ansichtswahl("Kleine Kacheln");
    expect(setzeEinstellungsliste).toHaveBeenCalledWith(false, true);
    const klein = new Set<string>();
    for (const k of nav.getAllByRole("button")) {
      await fireEvent.click(k);
      await new Promise((r) => setTimeout(r, 0));
      for (const b of bestand()) klein.add(b);
      expect(document.querySelector(".inhalt .klappe")).toBeNull();
    }
    expect([...klein].sort()).toEqual([...fenster].sort());
    await ansichtswahl("Liste");
    expect(setzeEinstellungsliste).toHaveBeenCalledWith(true, false);
    await waitFor(() => expect([...new Set(bestand())].sort()).toEqual([...fenster].sort()));
    expect(fenster.size, "die Prüfung vergleicht wirklich etwas").toBeGreaterThan(rolle === "admin" ? 60 : 20);
  });

  it("findet Einstellungen über ihren Namen und ändert sie in der Liste (D23, D27)", async () => {
    vi.mocked(setzeEinstellungsliste).mockResolvedValue({ eingerichtet: true });
    vi.mocked(speichereAussehen).mockImplementation(async (aussehen) => ({ aussehen, hintergrund_pfad: null, warnung: null }));
    await bereit();
    await druecke(",", { ctrlKey: true });
    const zeigt = () => [...document.querySelectorAll<HTMLElement>(".inhalt .karte:not([hidden]) h2")].map((h) => h.textContent?.trim());
    const suche = (value: string) => fireEvent.input(screen.getByLabelText("Einstellung suchen"), { target: { value } });
    await suche("schriftgröße");
    await waitFor(() => expect(zeigt()).toEqual(["Farben und Schrift"]));
    await ansichtswahl("Liste");
    await waitFor(() => expect(zeigt()).toEqual(["Farben und Schrift"]));
    await fireEvent.change(screen.getByLabelText("Schriftgröße"), { target: { value: "125" } });
    // Die andere Karte desselben Aussehens darf das nicht mit Altem überschreiben.
    await suche("bewegung");
    await waitFor(() => expect(zeigt()).toContain("Bewegung"));
    await fireEvent.change(screen.getByLabelText("Bewegung", { selector: "select" }), { target: { value: "aus" } });
    await waitFor(() => expect(speichereAussehen).toHaveBeenLastCalledWith(expect.objectContaining({ schriftgrad: 125, gestaltung: { bewegung: "aus" } })));
    await suche("gibtesnicht");
    expect(await screen.findByText(/Keine Einstellung gefunden/)).toBeTruthy();
    await suche("");
    await ansichtswahl("Fenster");
    await kategorie("App-Design");
    expect((screen.getByLabelText("Schriftgröße") as HTMLSelectElement).value).toBe("125");
  });

  it("wandert mit den Pfeiltasten durch die Kategorien", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    const nav = screen.getByRole("navigation", { name: "Kategorien der Einstellungen" });
    await fireEvent.keyDown(nav, { key: "ArrowLeft" });
    expect(inhalt(), "vor der ersten steht die letzte").toContain("Hinweise und Protokoll");
    await fireEvent.keyDown(nav, { key: "ArrowDown" });
    expect(inhalt()).toContain("Farben und Schrift");
    await fireEvent.keyDown(nav, { key: "ArrowRight" });
    expect(inhalt()).toContain("Bildschirmschoner");
  });

  it("führt von den allgemeinen Einstellungen zu denen eines Arbeitsbereichs", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await druecke(",", { ctrlKey: true });
    await fireEvent.click(flaeche().getByRole("button", { name: "World of Empire" }));
    expect(screen.getByRole("heading", { name: "Wiki-Einstellungen" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Name und Art" })).toBeTruthy();
  });

  it("ändert Name, Art und den Schalter eines Arbeitsbereichs", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(aendereArbeitsbereich).mockResolvedValue(welt);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Wiki" }));
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Wiki-Einstellungen" }));
    const speichern = screen.getByRole("button", { name: "Speichern" }) as HTMLButtonElement;
    expect(speichern.disabled, "ohne Änderung gibt es nichts zu speichern").toBe(true);

    await fireEvent.input(screen.getByLabelText("Name des Arbeitsbereichs"), { target: { value: "Welt des Reichs" } });
    await fireEvent.change(screen.getByLabelText("Art des Arbeitsbereichs"), { target: { value: "kampagne" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([{ ...welt, name: "Welt des Reichs", art: "kampagne" }]);
    await fireEvent.click(speichern);
    expect(aendereArbeitsbereich).toHaveBeenCalledWith("abcdefgh12345", "Welt des Reichs", "kampagne", { menue_hintergruende: true });
    expect(await screen.findByText("Name und Art sind gespeichert.")).toBeTruthy();
    expect(screen.getByText("Für den Arbeitsbereich „Welt des Reichs“. Änderungen gelten sofort.")).toBeTruthy();
    expect(seitenleiste().getByRole("heading", { name: /Welt des Reichs/ })).toBeTruthy();


    vi.mocked(aendereArbeitsbereich).mockRejectedValue({ art: "name_vergeben", meldung: "Es gibt bereits einen Arbeitsbereich mit dem Namen „X“." });
    await fireEvent.input(screen.getByLabelText("Name des Arbeitsbereichs"), { target: { value: "X" } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    expect(await screen.findByText(/Es gibt bereits einen Arbeitsbereich/)).toBeTruthy();
  });

  it("wechselt den Datenordner und beginnt dort frisch", async () => {
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung und Daten");
    expect(screen.queryByRole("button", { name: "Zurück zum Standardordner" }), "im Standardordner unnötig").toBeNull();

    vi.mocked(waehleDatenordner).mockResolvedValue(null);
    await fireEvent.click(within(screen.getByRole("heading", { name: "Datenordner" }).closest<HTMLElement>(".karte")!).getByRole("button", { name: "Anderen Ordner wählen …" }));
    await waitFor(() => expect(waehleDatenordner).toHaveBeenCalledTimes(1));
    expect(ladeDatenort, "abgebrochen: alles bleibt").toHaveBeenCalledTimes(1);
    expect(tabs()).toEqual(["Einstellungen"]);

    const neu = { pfad: "D:\\Welten", art: "gewaehlt" as const };
    vi.mocked(waehleDatenordner).mockResolvedValue(neu);
    vi.mocked(ladeDatenort).mockResolvedValue(neu);
    await fireEvent.click(within(screen.getByRole("heading", { name: "Datenordner" }).closest<HTMLElement>(".karte")!).getByRole("button", { name: "Anderen Ordner wählen …" }));
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(tabs(), "die Tabs des alten Ordners sind fort").toEqual(["Übersicht"]);
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung und Daten");
    expect(screen.getByTestId("datenort").textContent).toBe("D:\\Welten");

    vi.mocked(nimmStandardordner).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zum Standardordner" }));
    await waitFor(() => expect(nimmStandardordner).toHaveBeenCalled());
  });

  it("lässt den Datenordner im Stick-Modus fest und meldet, wenn der Wechsel scheitert", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung und Daten");
    expect(within(screen.getByRole("heading", { name: "Datenordner" }).closest<HTMLElement>(".karte")!).queryByRole("button", { name: "Anderen Ordner wählen …" })).toBeNull();
    expect(screen.getByText(/Dieser Ort ist fest/)).toBeTruthy();
  });

  it("meldet, wenn sich der gewählte Ordner nicht nutzen lässt", async () => {
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Daten", art: "gewaehlt" });
    vi.mocked(waehleDatenordner).mockRejectedValue({ art: "format_zu_neu", meldung: "Dieser Ordner stammt von einer neueren Version." });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung und Daten");
    await fireEvent.click(within(screen.getByRole("heading", { name: "Datenordner" }).closest<HTMLElement>(".karte")!).getByRole("button", { name: "Anderen Ordner wählen …" }));
    expect(await screen.findByText(/neueren Version/)).toBeTruthy();
    expect(screen.getByTestId("datenort").textContent).toBe("C:\\Daten");
  });

  it("schaltet ab, dass gelöste Fenster wiederkommen", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("App-Design");
    const schalter = screen.getByLabelText(/Gelöste Fenster beim nächsten Start wieder öffnen/) as HTMLInputElement;
    expect(schalter.checked).toBe(true);
    await fireEvent.click(schalter);
    expect(merkeGeloesteFenster).toHaveBeenCalledWith(false);
    await waitFor(() => expect((screen.getByLabelText(/Gelöste Fenster beim nächsten Start/) as HTMLInputElement).checked).toBe(false));
  });
});

describe("Speicherplätze für Einstellungen", () => {
  const belegt: Speicherplatz[] = plaetze.map((p) =>
    p.platz === 2 ? { ...p, name: "Spielabend", gespeichert: "2026-12-14T12:00:00Z" } : p,
  );
  async function oeffne() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung und Daten");
    await screen.findByTestId("speicherplatz-5");
  }
  const platz = (nr: number) => within(screen.getByTestId(`speicherplatz-${nr}`));

  it("zeigt fünf Plätze und legt den jetzigen Stand unter einem Namen ab", async () => {
    vi.mocked(speichereAufPlatz).mockResolvedValue(belegt);
    await oeffne();
    expect(screen.getAllByText(/^\d\. Leer$/)).toHaveLength(5);
    expect(platz(1).queryByRole("button", { name: "Laden" }), "ein leerer Platz lässt sich nicht laden").toBeNull();

    await fireEvent.input(platz(2).getByLabelText("Name für Platz 2"), { target: { value: "Spielabend" } });
    await fireEvent.click(platz(2).getByRole("button", { name: "Hier speichern" }));
    expect(speichereAufPlatz).toHaveBeenCalledWith(2, "Spielabend");
    expect(await platz(2).findByText("2. Spielabend")).toBeTruthy();
    expect(platz(2).getByText(/gespeichert am 14\.12\.2026/)).toBeTruthy();
    expect(screen.getByText("Die jetzigen Einstellungen liegen auf Speicherplatz 2.")).toBeTruthy();
  });

  it("lädt einen Platz", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(ladeVonPlatz).mockResolvedValue();
    await oeffne();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    expect(ladeVonPlatz, "geladen wird erst nach Rückfrage").not.toHaveBeenCalled();
    expect(platz(2).getByText("Die jetzigen Einstellungen werden ersetzt.")).toBeTruthy();
    await fireEvent.click(platz(2).getByRole("button", { name: "Abbrechen" }));
    expect(platz(2).queryByRole("button", { name: "Wirklich laden" })).toBeNull();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich laden" }));
    expect(ladeVonPlatz).toHaveBeenCalledWith(2);
    expect(await screen.findByText("„Spielabend“ ist geladen.")).toBeTruthy();
  });

  it("lädt nur die angehakten Bereiche (D12)", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(ladeVonPlatz).mockResolvedValue();
    await oeffne();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    for (const k of platz(2).getAllByRole("checkbox")) if (!/^Tastenkürzel$/.test(k.closest("label")!.textContent!.trim())) await fireEvent.click(k);
    expect(platz(2).getByText(/Ersetzt wird nur, was angehakt ist/)).toBeTruthy();
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich laden" }));
    expect(ladeVonPlatz).toHaveBeenCalledWith(2, ["hotkeys"]);
    expect(await screen.findByText("Aus „Spielabend“ sind die gewählten Bereiche geladen.")).toBeTruthy();
    // Beim nächsten Mal ist wieder alles angehakt, und ohne Haken lädt nichts.
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    const kaesten = platz(2).getAllByRole("checkbox") as HTMLInputElement[];
    expect(kaesten.every((k) => k.checked)).toBe(true);
    for (const k of kaesten) await fireEvent.click(k);
    expect(platz(2).getByRole("button", { name: "Wirklich laden" })).toHaveProperty("disabled", true);
  });

  it("lädt ohne Rückfrage, wenn sie abgeschaltet ist, und lässt sie wieder einschalten", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, allgemein: { eingerichtet: true, rueckfrage_laden: false } });
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(ladeVonPlatz).mockResolvedValue();
    await oeffne();
    const schalter = screen.getByRole("switch", { name: /Vor dem Laden eines Speicherplatzes nachfragen/ }) as HTMLInputElement;
    expect(schalter.checked).toBe(false);
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    expect(ladeVonPlatz).toHaveBeenCalledWith(2);

    await fireEvent.click(schalter);
    expect(setzeRueckfrageLaden).toHaveBeenCalledWith(true);
    await waitFor(() => expect(platz(2).getByRole("button", { name: "Laden" })).toBeTruthy());
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    expect(ladeVonPlatz, "mit Rückfrage bleibt es bei dem einen Mal").toHaveBeenCalledTimes(1);
    expect(platz(2).getByRole("button", { name: "Wirklich laden" })).toBeTruthy();
  });

  it("lädt einen Platz per Taste, fragt vorher und lässt die Tasten stehen (0.5.6)", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(ladeVonPlatz).mockResolvedValue();
    await bereit();
    const taste = (n: number) => druecke("!", { ctrlKey: true, shiftKey: true, code: `Digit${n}` });
    await taste(2);
    expect((await screen.findByTestId("notiz")).textContent).toContain("„Spielabend“ laden?");
    expect(ladeVonPlatz).not.toHaveBeenCalled();
    await taste(2);
    await waitFor(() => expect(ladeVonPlatz).toHaveBeenCalledWith(2, ["aussehen", "hauptmenue", "bildschirmschoner", "fenster", "uebriges"]));
    vi.mocked(ladeVonPlatz).mockClear();
    await taste(5);
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Speicherplatz 5 ist leer"));
    expect(ladeVonPlatz).not.toHaveBeenCalled();
  });

  it("übernimmt die Rückfrage, wenn ein anderes Fenster sie umstellt", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    await oeffne();
    empfaenger<unknown>("allgemein")({ von: "fenster-1", inhalt: { eingerichtet: true, rueckfrage_laden: false } });
    await waitFor(() => expect((screen.getByRole("switch", { name: /Vor dem Laden/ }) as HTMLInputElement).checked).toBe(false));
  });

  it("ersetzt und leert einen belegten Platz erst nach Rückfrage", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(belegt);
    vi.mocked(speichereAufPlatz).mockResolvedValue(belegt);
    vi.mocked(leerePlatz).mockResolvedValue(plaetze);
    await oeffne();
    await fireEvent.click(platz(2).getByRole("button", { name: "Mit jetzigem Stand ersetzen" }));
    expect(speichereAufPlatz).not.toHaveBeenCalled();
    await fireEvent.click(platz(2).getByRole("button", { name: "Abbrechen" }));
    expect(platz(2).queryByRole("button", { name: "Wirklich ersetzen" })).toBeNull();

    await fireEvent.click(platz(2).getByRole("button", { name: "Mit jetzigem Stand ersetzen" }));
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich ersetzen" }));
    expect(speichereAufPlatz, "ohne neuen Namen bleibt der alte").toHaveBeenCalledWith(2, "Spielabend");

    await waitFor(() => expect(platz(2).getByRole("button", { name: "Leeren" })).toBeTruthy());
    await fireEvent.click(platz(2).getByRole("button", { name: "Leeren" }));
    expect(leerePlatz).not.toHaveBeenCalled();
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich leeren" }));
    expect(leerePlatz).toHaveBeenCalledWith(2);
    expect(await platz(2).findByText("2. Leer")).toBeTruthy();
  });

  it("meldet einen unlesbaren Platz und einen Fehler beim Laden", async () => {
    vi.mocked(ladeSpeicherplaetze).mockResolvedValue(
      belegt.map((p) => (p.platz === 3 ? { ...p, problem: "Die Einstellungsdatei ist nicht lesbar." } : p)),
    );
    vi.mocked(ladeVonPlatz).mockRejectedValue({ art: "speicherplatz_fehlt", meldung: "Der Speicherplatz 2 ist leer oder es gibt ihn nicht." });
    await oeffne();
    expect(platz(3).getByText("3. Nicht lesbar")).toBeTruthy();
    expect(platz(3).getByRole("button", { name: "Leeren" })).toBeTruthy();
    await fireEvent.click(platz(2).getByRole("button", { name: "Laden" }));
    await fireEvent.click(platz(2).getByRole("button", { name: "Wirklich laden" }));
    expect(await screen.findByText(/ist leer oder es gibt ihn nicht/)).toBeTruthy();
  });

  it("übernimmt nach dem Laden die Darstellung des Fensters", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("App-Design");
    empfaenger<unknown>("bedienung")({ von: "app", inhalt: { ...bedienung.fenster, modus: "vollbild", seitenleiste: false, geloeste_merken: false } });
    await waitFor(() => expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("vollbild"));
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect((screen.getByLabelText(/Gelöste Fenster beim nächsten Start/) as HTMLInputElement).checked).toBe(false);
  });
});

describe("Einrichtungsassistent", () => {
  const neu = { ...bedienung, allgemein: { eingerichtet: false } };
  const schritt = () => screen.getByTestId("einrichtung-schritt").textContent;
  const assistent = () => within(screen.getByRole("dialog", { name: "Kaiserreich einrichten" }));

  it("erscheint beim ersten Start, fragt nach dem Weg und der Stufe und führt durch Klein", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "C:\\Users\\l\\Documents\\Kaiserreich", art: "standard" });
    einrichtungsstand.stand = {};
    render(App);
    await screen.findByRole("dialog", { name: "Kaiserreich einrichten" });
    await waitFor(() => expect(schritt()).toBe("Willkommen"));
    expect(assistent().getByRole("heading", { name: "Wie fängst du an?" })).toBeTruthy();
    expect(assistent().getByRole("button", { name: "Von meinem anderen PC holen" })).toBeTruthy();
    expect(assistent().getByRole("button", { name: "Ich bin Spieler und habe eine Einladung" })).toBeTruthy();

    await fireEvent.click(assistent().getByRole("button", { name: "Neu einrichten" }));
    expect(schritt()).toBe("Stufe wählen");
    const klein = assistent().getByRole("button", { name: /^Klein/ });
    expect(klein.textContent).toContain("5 Einstellungen");
    // Ohne Arbeitsbereich fehlt in Groß der Kalender.
    expect(assistent().getByRole("button", { name: /^Groß/ }).textContent).toContain("9 Einstellungen");

    await fireEvent.click(klein);
    // Ohne Arbeitsbereich kommt nach dem Datenordner „Wiki laden“ dazu; es zählt nicht zu den fünf.
    await waitFor(() => expect(schritt()).toBe("Schritt 1 von 6: Datenordner"));
    expect(assistent().getByTestId("datenort").textContent).toBe("C:\\Users\\l\\Documents\\Kaiserreich");
    expect(assistent().queryByRole("button", { name: "Überspringen" }), "der Datenordner ist Pflicht").toBeNull();
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 2 von 6: Wiki laden"));
    expect(assistent().getByText("Daten von einem anderen Gerät mitbringen")).toBeTruthy();
    await fireEvent.click(assistent().getByRole("button", { name: "Überspringen" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 3 von 6: Server und eigene Geräte"));
    // Ohne Admin-Passwort fragt der Cloud-Schritt danach (E-134).
    expect(assistent().getByLabelText(/^Admin-Passwort \(/)).toBeTruthy();
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 4 von 6: Automatische Sicherung"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 5 von 6: Aussehen"));
    expect(assistent().getByTestId("empfohlen").textContent).toContain("Empfohlen");
    expect(assistent().getByLabelText("Design")).toBeTruthy();

    // Zurück geht einen Schritt zurück.
    await fireEvent.click(assistent().getByRole("button", { name: "Zurück" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 4 von 6: Automatische Sicherung"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 5 von 6: Aussehen"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 6 von 6: Updates"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Zusammenfassung");
    expect(assistent().getByText("Übersprungen")).toBeTruthy();
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Fertig");
    expect(assistent().getByRole("button", { name: "Mit der nächsten Stufe weitermachen" })).toBeTruthy();
    expect(schliesseEinrichtungAb).not.toHaveBeenCalled();

    // Der Fortschritt war unterwegs gemerkt; mit „Fertig“ bleibt nichts offen.
    expect(merkeEinrichtung).toHaveBeenCalledWith(expect.objectContaining({ offen: expect.objectContaining({ weg: "neu", stufe: "klein" }) }));
    await fireEvent.click(assistent().getByRole("button", { name: "Fertig" }));
    expect(schliesseEinrichtungAb).toHaveBeenCalledTimes(1);
    expect(merkeEinrichtung).toHaveBeenLastCalledWith(expect.objectContaining({ offen: null, stufe: "klein", katalog: "0.4.0" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
  });

  it("ändert beim Durchgehen nichts und setzt eine Empfehlung nur auf Klick", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    einrichtungsstand.stand = {};
    render(App);
    await screen.findByRole("dialog", { name: "Kaiserreich einrichten" });
    await waitFor(() => expect(schritt()).toBe("Willkommen"));
    await fireEvent.click(assistent().getByRole("button", { name: "Neu einrichten" }));
    await fireEvent.click(assistent().getByRole("button", { name: /^Klein/ }));
    await waitFor(() => expect(schritt()).toBe("Schritt 1 von 5: Datenordner"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 2 von 5: Server und eigene Geräte"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 3 von 5: Automatische Sicherung"));
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 4 von 5: Aussehen"));
    expect(stelleSicherungEin, "Ansehen allein ändert nichts").not.toHaveBeenCalled();
    expect(speichereAussehen).not.toHaveBeenCalled();
    vi.mocked(speichereAussehen).mockImplementation(async (a) => ({ ...(await ladeAussehen()), aussehen: a }));
    await fireEvent.click(assistent().getByRole("button", { name: "Empfehlung übernehmen" }));
    await waitFor(() => expect(speichereAussehen).toHaveBeenCalledWith(expect.objectContaining({ design: "dunkel", schriftgrad: 100 })));
    expect(await assistent().findByText("Die Empfehlung ist übernommen.")).toBeTruthy();
    expect(speichereAussehen).toHaveBeenCalledTimes(1);
    expect(einrichtungsstand.stand.gesehen).toEqual(expect.arrayContaining(["daten.ordner", "darstellung.aussehen"]));
  });

  it("fragt nach einem Abbruch beim nächsten Start „Einrichtung fortsetzen?“", async () => {
    einrichtungsstand.stand = { offen: { weg: "neu", stufe: "gross", stelle: "fenster.modus" }, gesehen: [], katalog: "0.4.0" };
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    const dialog = within(await screen.findByRole("dialog", { name: "Kaiserreich einrichten" }));
    await waitFor(() => expect(schritt()).toBe("Fortsetzen"));
    await fireEvent.click(dialog.getByRole("button", { name: "Fortsetzen" }));
    await waitFor(() => expect(schritt()).toMatch(/^Schritt \d+ von 10: Fenster$/));
  });

  it("bricht mit Esc nach einer Rückfrage ab und merkt sich die Stelle", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    einrichtungsstand.stand = {};
    render(App);
    await screen.findByRole("dialog");
    await waitFor(() => expect(schritt()).toBe("Willkommen"));
    await fireEvent.click(assistent().getByRole("button", { name: "Neu einrichten" }));
    await fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    expect(assistent().getByText("Einrichtung abbrechen?")).toBeTruthy();
    await fireEvent.click(assistent().getByRole("button", { name: "Ja, abbrechen" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(einrichtungsstand.stand.offen).toEqual(expect.objectContaining({ weg: "neu", stelle: "stufe" }));
  });

  it("zeigt nach einem Update nur die neuen Punkte, oder einen Hinweis", async () => {
    einrichtungsstand.stand = { katalog: "0.3.0", stufe: "klein", gesehen: [] };
    einrichtungsstand.nachtrag = "hinweis";
    await bereit();
    const hinweis = await screen.findByTestId("nachtrag-hinweis");
    await fireEvent.click(within(hinweis).getByRole("button", { name: "Einrichten" }));
    await screen.findByRole("dialog", { name: "Kaiserreich einrichten" });
    expect(screen.getByText("Neu seit dem Update")).toBeTruthy();
    await waitFor(() => expect(schritt()).toMatch(/^Schritt 1 von \d+: /));
  });

  it("lässt sich überspringen und hält währenddessen die Tastenkürzel an", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(neu);
    render(App);
    await screen.findByRole("dialog");
    await druecke(",", { ctrlKey: true });
    expect(screen.queryAllByRole("tab")).toHaveLength(0);
    await fireEvent.click(assistent().getByRole("button", { name: "Einrichtung überspringen" }));
    expect(schliesseEinrichtungAb).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).toBeNull();
  });


  it("bleibt nach der Einrichtung fort und lässt sich aus den Einstellungen erneut starten", async () => {
    await bereit();
    expect(screen.queryByRole("dialog")).toBeNull();
    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
    await fireEvent.click(screen.getByRole("button", { name: "Einrichtungsassistent erneut starten" }));
    await waitFor(() => expect(schritt()).toBe("Willkommen"));
    expect(assistent().queryByRole("heading", { name: "Wie fängst du an?" }), "die Wege gibt es nur beim ersten Start").toBeNull();
    await fireEvent.click(assistent().getByRole("button", { name: "Weiter" }));
    expect(schritt()).toBe("Stufe wählen");
    await fireEvent.click(assistent().getByRole("button", { name: "Abbrechen" }));
    await fireEvent.click(assistent().getByRole("button", { name: "Ja, abbrechen" }));
    expect(screen.queryByRole("dialog")).toBeNull();

    // Nur eine Gruppe: ohne Stufenwahl gleich zu ihren Punkten.
    await fireEvent.change(screen.getByLabelText("Nur eine Gruppe einrichten"), { target: { value: "hauptmenue" } });
    await fireEvent.click(screen.getByRole("button", { name: "Nur diese Gruppe" }));
    await waitFor(() => expect(schritt()).toBe("Schritt 1 von 2: Hauptmenü"));
  });

  it("erscheint nicht in gelösten Fenstern", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...geloestesFenster, allgemein: neu.allgemein });
    render(App);
    await screen.findByRole("heading", { name: "Farben und Schrift" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.queryByRole("button", { name: "Einrichtungsassistent erneut starten" })).toBeNull();
  });
});

describe("Fenster über einen Neustart hinweg", () => {
  it("holt beim ersten Betreten die gelösten Fenster vom letzten Mal zurück, genau einmal", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    expect(stelleFensterWiederHer, "im Hauptmenü noch nicht").not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(stelleFensterWiederHer).toHaveBeenCalledTimes(1);
    await druecke("H", { ctrlKey: true, shiftKey: true });
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(stelleFensterWiederHer).toHaveBeenCalledTimes(1);
  });

  it("beginnt als gelöstes Fenster mit allen Tabs von zuletzt und merkt sich Änderungen", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({
      ...geloestesFenster,
      tabs: { formatversion: 1, bereiche: [{ tabs: ["start"], aktiv: 0 }, { tabs: ["einstellungen", "start"], aktiv: 0 }], fokus: 1, anteil: 30 },
    });
    render(App);
    await screen.findByRole("heading", { name: "Farben und Schrift" });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen", "Übersicht"]);
    expect(stelleFensterWiederHer, "das ist Sache des Hauptfensters").not.toHaveBeenCalled();
    await druecke("w", { ctrlKey: true });
    await waitFor(() =>
      expect(speichereSitzung).toHaveBeenLastCalledWith({
        formatversion: 1,
        bereiche: [{ tabs: ["start"], aktiv: 0 }, { tabs: ["start"], aktiv: 0 }],
        fokus: 1,
        anteil: 30,
      }),
    );
  });

  it("nimmt einen Tab auf, der aus einem anderen Fenster herübergezogen wurde", async () => {
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    empfaenger<unknown>("tabgabe")({ von: "fenster-2", inhalt: { an: "fenster-7", seite: "einstellungen" } });
    await Promise.resolve();
    expect(screen.queryAllByRole("tab"), "die Gabe galt einem anderen Fenster").toHaveLength(0);

    empfaenger<unknown>("tabgabe")({ von: "fenster-2", inhalt: { an: "main", seite: "einstellungen" } });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht", "Einstellungen"]));
    expect(screen.getByRole("tab", { name: "Einstellungen" }).getAttribute("aria-selected")).toBe("true");
  });

  it("behält sein Fenster, wenn der gezogene Tab in einem anderen Fenster landet", async () => {
    vi.mocked(loeseFenster).mockResolvedValue("fenster");
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    const tab = screen.getByRole("tab", { name: "Einstellungen" });
    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 300, clientY: -40 });
    await fireEvent.pointerUp(tab, { clientX: 300, clientY: -40, screenX: 2500, screenY: 300 });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht"]));
    expect(fensterAktion, "das Hauptfenster bleibt offen").not.toHaveBeenCalled();
  });

  it("schließt ein gelöstes Fenster, sobald sein letzter Tab hinausgezogen wurde", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    vi.mocked(loeseFenster).mockResolvedValue("fenster");
    render(App);
    await screen.findByRole("heading", { name: "Farben und Schrift" });
    const tab = screen.getByRole("tab", { name: "Einstellungen" });
    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 300, clientY: -40 });
    await fireEvent.pointerUp(tab, { clientX: 300, clientY: -40, screenX: 200, screenY: 300 });
    await waitFor(() => expect(fensterAktion).toHaveBeenCalledWith("schliessen"));
  });
});

describe("Seitenleiste und Tabs", () => {
  it("führt über die Seitenleiste zu den Einstellungen und zurück", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    await kategorie("Sicherung und Daten");
    expect(screen.getByTestId("datenort").textContent).toBe("E:\\Kaiserreich-Daten");
    expect(screen.getByText(/Stick-Modus/)).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Datenordner" })).toBeTruthy();
    expect(flaeche().queryByRole("heading", { name: "Arbeitsbereiche" })).toBeNull();
    expect(tabs(), "ein Klick bleibt im selben Tab").toEqual(["Einstellungen"]);
    expect(seitenleiste().getByRole("button", { name: "Einstellungen" }).getAttribute("aria-current")).toBe("page");
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Einstellungen");

    await fireEvent.click(seitenleiste().getByRole("button", { name: "Übersicht" }));
    expect(flaeche().getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(screen.queryByTestId("datenort")).toBeNull();
  });

  it("öffnet mit Strg+Klick einen neuen Tab und wechselt zwischen Tabs", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
    expect(screen.getByRole("tab", { name: "Einstellungen" }).getAttribute("aria-selected")).toBe("true");

    await fireEvent.click(screen.getByRole("tab", { name: "Übersicht" }));
    expect(flaeche().getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Farben und Schrift" }), "verdeckte Tabs sind nicht zu sehen").toBeNull();

    await fireEvent.click(screen.getByRole("button", { name: "Tab „Einstellungen“ schließen" }));
    expect(tabs()).toEqual(["Übersicht"]);
  });

  it("öffnet einen Arbeitsbereich als eigene Seite", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    expect(screen.getByRole("heading", { name: "World of Empire", level: 2 })).toBeTruthy();
    expect(await screen.findByText(/In diesem Arbeitsbereich steht noch kein Artikel/)).toBeTruthy();
    expect(tabs()).toEqual(["World of Empire"]);
  });

  it("blendet die Seitenleiste aus und merkt sich das", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Schnellmenü" }));
    await fireEvent.click(screen.getByRole("menuitemcheckbox", { name: "Seitenleiste ausblenden" }));
    expect(screen.queryByRole("menu")).toBeNull();
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect(merkeSeitenleiste).toHaveBeenCalledWith(false);
    await druecke("b", { ctrlKey: true });
    expect(screen.getByRole("navigation", { name: "Seitenleiste" })).toBeTruthy();
    expect(merkeSeitenleiste).toHaveBeenLastCalledWith(true);
  });

  it("öffnet oben links ein Schnellmenü (0.6.22)", async () => {
    await bereit();
    const knopf = screen.getByRole("button", { name: "Schnellmenü" });
    await fireEvent.click(knopf);
    const punkte = () => screen.getAllByRole("menuitem").map((x) => x.textContent?.trim());
    expect(punkte()).toEqual(["Wiki", "Pen & Paper", "Einstellungen", "Hauptmenü"]);
    await druecke("Escape");
    expect(screen.queryByRole("menu")).toBeNull();
    await fireEvent.click(knopf);
    await fireEvent.click(screen.getByRole("menuitem", { name: "Einstellungen" }));
    expect(tabs()).toContain("Einstellungen");
    await fireEvent.click(knopf);
    await fireEvent.click(screen.getByRole("menuitem", { name: "Pen & Paper" }));
    expect(await screen.findByRole("navigation", { name: "Pen & Paper" })).toBeTruthy();
    await fireEvent.click(knopf);
    await fireEvent.click(screen.getByRole("menuitem", { name: "Wiki" }));
    expect(screen.queryByRole("navigation", { name: "Pen & Paper" })).toBeNull();
    await fireEvent.click(knopf);
    await fireEvent.click(screen.getByRole("menuitem", { name: "Hauptmenü" }));
    expect(await screen.findByRole("button", { name: /^Weiter/ })).toBeTruthy();
  });

  it("startet mit eingeklappter Seitenleiste, wenn das so gespeichert ist", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenster: { ...bedienung.fenster, seitenleiste: false } });
    await bereit();
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
  });
});

describe("Geteilte Ansicht und gelöste Fenster", () => {
  it("teilt die Ansicht, verschiebt den Teiler und führt wieder zusammen", async () => {
    await bereit();
    expect(screen.queryByRole("separator", { name: "Breite der beiden Hälften" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Ansicht teilen" }));
    expect(screen.getByTestId("bereich-1")).toBeTruthy();
    expect(screen.getAllByRole("tablist").map((l) => l.getAttribute("aria-label"))).toEqual(["Tabs links", "Tabs rechts"]);

    const teiler = screen.getByRole("separator", { name: "Breite der beiden Hälften" });
    expect(teiler.getAttribute("aria-valuenow")).toBe("50");
    await fireEvent.keyDown(teiler, { key: "ArrowRight" });
    expect(teiler.getAttribute("aria-valuenow")).toBe("52");
    expect(screen.getByTestId("bereich-0").style.flexGrow).toBe("52");
    await fireEvent.keyDown(teiler, { key: "Home" });
    expect(teiler.getAttribute("aria-valuenow")).toBe("20");
    await fireEvent.dblClick(teiler);
    expect(teiler.getAttribute("aria-valuenow")).toBe("50");

    await fireEvent.click(within(screen.getByTestId("bereich-1")).getByRole("button", { name: "Ansicht zusammenführen" }));
    expect(screen.queryByTestId("bereich-1")).toBeNull();
    expect(tabs()).toEqual(["Übersicht", "Übersicht"]);
  });

  it("zeigt in jeder Hälfte eine andere Seite", async () => {
    await bereit();
    await druecke("S", { ctrlKey: true, shiftKey: true });
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    expect(within(screen.getByTestId("bereich-0")).getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(within(screen.getByTestId("bereich-1")).getByRole("heading", { name: "Farben und Schrift" })).toBeTruthy();

    await druecke("F6");
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    expect(within(screen.getByTestId("bereich-0")).getByRole("heading", { name: "Farben und Schrift" }), "F6 wechselt die Hälfte").toBeTruthy();
  });

  it("löst einen Tab in ein eigenes Fenster", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    await fireEvent.click(screen.getByRole("button", { name: "Tab in ein eigenes Fenster lösen" }));
    expect(loeseFenster).toHaveBeenCalledWith("einstellungen", undefined);
    await waitFor(() => expect(tabs()).toEqual(["Übersicht"]));
  });

  it("behält den Tab, wenn sich das Fenster nicht öffnen lässt", async () => {
    vi.mocked(loeseFenster).mockRejectedValue({ art: "fenster", meldung: "Das Fenster ließ sich nicht öffnen." });
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    await druecke("N", { ctrlKey: true, shiftKey: true });
    await waitFor(() => expect(screen.queryAllByRole("alert").some((a) => a.textContent?.includes("nicht öffnen"))).toBe(true));
    expect(tabs()).toEqual(["Einstellungen"]);
  });

  it("beginnt als gelöstes Fenster mit der mitgegebenen Seite", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    render(App);
    expect(await screen.findByRole("heading", { name: "Farben und Schrift" })).toBeTruthy();
    expect(tabs()).toEqual(["Einstellungen"]);
    await kategorie("App-Design");
    expect(screen.getByText(/gelösten Fenster gilt die Wahl nur/)).toBeTruthy();
  });

  it("zieht einen Tab aus dem Fenster heraus und öffnet ihn dort als Fenster", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    const tab = screen.getByRole("tab", { name: "Einstellungen" });
    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 302, clientY: 21 });
    await fireEvent.pointerUp(tab, { clientX: 302, clientY: 21 });
    expect(loeseFenster, "ein kleiner Ruck ist noch kein Ziehen").not.toHaveBeenCalled();

    await fireEvent.pointerDown(tab, { button: 0, clientX: 300, clientY: 20 });
    await fireEvent.pointerMove(tab, { clientX: 300, clientY: -40 });
    await fireEvent.pointerUp(tab, { clientX: 300, clientY: -40, screenX: 900, screenY: 150 });
    expect(loeseFenster).toHaveBeenCalledWith("einstellungen", { x: 900, y: 150 });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht"]));
  });

  it("rückt Tabs mit der Tastatur nach links und rechts", async () => {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }), { ctrlKey: true });
    await druecke("PageUp", { ctrlKey: true, shiftKey: true });
    expect(tabs()).toEqual(["Einstellungen", "Übersicht"]);
    await druecke("PageUp", { ctrlKey: true, shiftKey: true });
    await druecke("PageDown", { ctrlKey: true, shiftKey: true });
    expect(tabs()).toEqual(["Übersicht", "Einstellungen"]);
  });

  it("dockt ein gelöstes Fenster mit allen Tabs wieder an", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    render(App);
    await screen.findByRole("heading", { name: "Farben und Schrift" });
    await druecke("t", { ctrlKey: true });
    await fireEvent.click(screen.getByRole("button", { name: "Andocken" }));
    expect(dockeFensterAn).toHaveBeenCalledWith(["einstellungen", "start"]);
  });

  it("nimmt im Hauptfenster angedockte Tabs auf und hat selbst keinen Andocken-Knopf", async () => {
    await bereit();
    expect(screen.queryByRole("button", { name: "Andocken" })).toBeNull();
    empfaenger<string[]>("andocken")({ von: "fenster-1", inhalt: ["einstellungen"] });
    await waitFor(() => expect(tabs()).toEqual(["Übersicht", "Einstellungen"]));
    await druecke("D", { ctrlKey: true, shiftKey: true });
    expect(dockeFensterAn).not.toHaveBeenCalled();
  });

  it("übernimmt Änderungen aus anderen Fenstern, aber nicht die eigenen", async () => {
    await bereit();
    const aufruf = vi.mocked(hoere).mock.calls.find((c) => c[0] === "aussehen")!;
    const melde = aufruf[1] as (n: Nachricht<AussehenAntwort>) => void;
    const dunkel = { aussehen: { ...standard, design: "dunkel" as const }, hintergrund_pfad: null, warnung: null };
    melde({ von: "main", inhalt: dunkel });
    expect(document.documentElement.dataset.design).toBeUndefined();
    melde({ von: "fenster-1", inhalt: dunkel });
    expect(document.documentElement.dataset.design).toBe("dunkel");
  });
});

describe("Fenster und Tasten", () => {
  it("bedient das Fenster über die eigene Leiste", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Minimieren" }));
    await fireEvent.click(screen.getByRole("button", { name: "Maximieren oder verkleinern" }));
    await fireEvent.click(screen.getByRole("button", { name: "Schließen" }));
    await waitFor(() => expect(vi.mocked(fensterAktion).mock.calls.map((c) => c[0])).toEqual(["minimieren", "maximieren", "schliessen"]));
  });

  it("behält in Randlos die Leiste und wechselt mit F11 ins Vollbild und zurück", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenster: { ...bedienung.fenster, modus: "randlos" } });
    await bereit();
    expect(screen.getByRole("button", { name: "Maximieren oder verkleinern" }), "Randlos hat die volle Leiste").toBeTruthy();
    expect(screen.queryByRole("button", { name: "Als Fenster" })).toBeNull();
    expect(screen.getByTestId("fenstertitel").hasAttribute("data-tauri-drag-region"), "an der Leiste lässt sich ziehen").toBe(true);

    await druecke("F11");
    expect(setzeFenstermodus).toHaveBeenLastCalledWith("vollbild");
    expect(await screen.findByRole("button", { name: "Als Fenster" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Maximieren oder verkleinern" })).toBeNull();
    await druecke("F11");
    await waitFor(() => expect(setzeFenstermodus).toHaveBeenLastCalledWith("randlos"));
  });

  it("gilt als Fenster, sobald es in Randlos verkleinert wurde", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, fenster: { ...bedienung.fenster, modus: "randlos" } });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("App-Design");
    expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("randlos");
    empfaenger<string>("fenstermodus")({ von: "app", inhalt: "fenster" });
    await waitFor(() => expect((screen.getByLabelText("Darstellung") as HTMLSelectElement).value).toBe("fenster"));
  });

  it("stellt den Fenstermodus in den Einstellungen um", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("App-Design");
    await fireEvent.change(screen.getByLabelText("Darstellung"), { target: { value: "randlos" } });
    expect(setzeFenstermodus).toHaveBeenCalledWith("randlos");
    expect(await screen.findByText(/Taskleiste von Windows bleibt sichtbar/)).toBeTruthy();
  });

  it("öffnet und schließt Tabs mit den Tasten ab Werk", async () => {
    await bereit();
    await druecke("t", { ctrlKey: true });
    await druecke("t", { ctrlKey: true });
    expect(tabs()).toHaveLength(3);
    await druecke("Tab", { ctrlKey: true });
    expect(screen.getAllByRole("tab")[0].getAttribute("aria-selected")).toBe("true");
    await druecke("w", { ctrlKey: true });
    expect(tabs()).toHaveLength(2);
  });

  it("lädt mit F5 den Tab neu und holt frische Daten", async () => {
    await bereit();
    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "Entwurf" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    expect(await druecke("F5"), "der eingebaute Browser lädt dabei nicht neu").toBe(false);
    expect(await flaeche().findByText("Ordner „World of Empire“")).toBeTruthy();
    expect((screen.getByLabelText("Name") as HTMLInputElement).value, "die Seite beginnt frisch").toBe("");
    expect(tabs()).toEqual(["Übersicht"]);
  });

  it("öffnet Seiten mit selbst vergebenen F-Tasten", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeBedienung).mockResolvedValue({
      ...bedienung,
      tastenkuerzel: { "seite:einstellungen": "F2", "seite:bereich:abcdefgh12345": "F3", "tab.neu": "" },
    });
    await bereit();
    await druecke("F2");
    expect(screen.getByRole("heading", { name: "Farben und Schrift" })).toBeTruthy();
    await druecke("F3");
    expect(screen.getByRole("heading", { name: "World of Empire", level: 2 })).toBeTruthy();
    await druecke("t", { ctrlKey: true });
    expect(tabs(), "eine entfernte Taste tut nichts mehr").toHaveLength(1);
  });

  it("hält die Kürzel des eingebauten Browsers zurück, aber nicht das Schreiben", async () => {
    await bereit();
    expect(await druecke("F5"), "F5 lädt die App nicht neu").toBe(false);
    expect(await druecke("p", { ctrlKey: true })).toBe(false);
    expect(await druecke("a")).toBe(true);
    expect(await druecke("c", { ctrlKey: true })).toBe(true);
  });

  it("nimmt eine neue Taste auf, weist Unpassendes ab und speichert", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Tastenkürzel");
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Neuer Tab“ ändern" }));
    expect(screen.getByRole("status").textContent).toContain("Drücke jetzt");

    await druecke("w", { ctrlKey: true });
    expect(tabs(), "beim Aufnehmen löst die Taste nichts aus").toEqual(["Einstellungen"]);
    expect(screen.getByText(/Strg\+W ist schon für „Tab schließen“ vergeben/)).toBeTruthy();
    await druecke("k");
    expect(screen.getByText(/Strg oder Alt kombinieren/)).toBeTruthy();
    expect(speichereTastenkuerzel).not.toHaveBeenCalled();

    await druecke("F8");
    expect(speichereTastenkuerzel).toHaveBeenCalledWith({ "tab.neu": "F8" });
    const zeile = within(await screen.findByTestId("kuerzel-tab.neu"));
    await waitFor(() => expect(zeile.getByText("F8")).toBeTruthy());

    await druecke("F8");
    expect(tabs()).toHaveLength(2);
    await fireEvent.click(screen.getByRole("tab", { name: "Einstellungen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Neuer Tab“ zurücksetzen" }));
    expect(speichereTastenkuerzel).toHaveBeenLastCalledWith({});
  });

  it("bricht die Aufnahme mit Esc ab und entfernt Tasten", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Tastenkürzel");
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Vollbild ein oder aus“ ändern" }));
    await druecke("Escape");
    expect(screen.queryByRole("status")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Taste für „Vollbild ein oder aus“ entfernen" }));
    expect(speichereTastenkuerzel).toHaveBeenCalledWith({ "ansicht.vollbild": "" });
    await waitFor(() => expect(within(screen.getByTestId("kuerzel-ansicht.vollbild")).getByText("keine Taste")).toBeTruthy());
  });
});

describe("Papierkorb und Rückgängig", () => {
  const korb: Papierkorbeintrag[] = [
    { id: "eintrag1", art: "arbeitsbereich", name: "Alte Welt", herkunft: "Alte Welt", geloescht: "2026-12-14T10:00:00Z", bereich: null, problem: null },
    { id: "eintrag2", art: "hintergrund", name: "Burg.png", herkunft: "hauptmenue/Burg.png", geloescht: "2026-12-13T10:00:00Z", bereich: "World of Empire", problem: null },
  ];

  async function zuDenHintergruenden() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
  }

  async function aufBereichsseite() {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: /World of Empire/ }));
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Wiki-Einstellungen" }));
  }

  it("legt einen Arbeitsbereich erst nach Rückfrage in den Papierkorb und holt ihn mit Strg+Z zurück", async () => {
    vi.mocked(loescheArbeitsbereich).mockResolvedValueOnce("eintrag1").mockResolvedValueOnce("eintrag9");
    vi.mocked(holeAusPapierkorb).mockResolvedValue([]);
    await aufBereichsseite();

    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich löschen" }));
    expect(loescheArbeitsbereich, "der erste Klick fragt nur nach").not.toHaveBeenCalled();
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([]);
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich in den Papierkorb legen" }));
    await waitFor(() => expect(loescheArbeitsbereich).toHaveBeenCalledWith("abcdefgh12345"));
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("liegt jetzt im Papierkorb"));
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Übersicht");
    expect(rueckKnopf().getAttribute("title")).toContain("World of Empire");

    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await druecke("z", { ctrlKey: true });
    await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledWith("eintrag1"));
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Rückgängig gemacht: Arbeitsbereich „World of Empire“ gelöscht"));
    await waitFor(() => expect(seitenleiste().getByRole("button", { name: /World of Empire/ })).toBeTruthy());

    // Wiederholen löscht erneut; danach holt Rückgängig den neuen Eintrag zurück.
    await druecke("y", { ctrlKey: true });
    await waitFor(() => expect(loescheArbeitsbereich).toHaveBeenCalledTimes(2));
    await waitFor(() => expect(rueckKnopf().hasAttribute("disabled")).toBe(false));
    await fireEvent.click(rueckKnopf());
    await waitFor(() => expect(holeAusPapierkorb).toHaveBeenLastCalledWith("eintrag9"));
  });

  // U-12 und B-28: Die Schriftgröße geht von 50 bis 200 %, und eine
  // abgelehnte Gegenwart bleibt nicht stehen.
  it("bietet die Schriftgröße von 50 bis 200 % und lehnt eine unmögliche Gegenwart ab", async () => {
    await aufBereichsseite();
    const regler = (await screen.findByRole("slider", { name: "Schriftgröße der Artikel" })) as HTMLInputElement;
    expect([regler.min, regler.max]).toEqual(["50", "200"]);
    vi.mocked(speichereWikieinstellungen).mockRejectedValueOnce("Diese Gegenwart gibt es im Augustiuskalender nicht: Der 3. Monat hat nur 40 Tage.");
    const gegenwart = screen.getByRole("textbox", { name: /^Gegenwart/ }) as HTMLInputElement;
    await fireEvent.change(gegenwart, { target: { value: "45.3.1252" } });
    expect(await screen.findByText(/Diese Gegenwart gibt es im Augustiuskalender nicht/)).toBeTruthy();
    await waitFor(() => expect(vi.mocked(speichereWikieinstellungen).mock.lastCall![1].gegenwart).toBe("45.3.1252"));
    // Gespeichert bleibt, was vorher galt; die nächste Änderung schickt es mit.
    await fireEvent.click(screen.getByRole("slider", { name: "Schriftgröße der Artikel" }));
    await fireEvent.change(regler, { target: { value: "60" } });
    await waitFor(() => expect(vi.mocked(speichereWikieinstellungen).mock.lastCall![1]).toEqual(expect.objectContaining({ schriftgrad: 60, gegenwart: null })));
  });

  it("lässt Strg+Z in Textfeldern beim Schreiben", async () => {
    vi.mocked(legeArbeitsbereichAn).mockResolvedValue(welt);
    vi.mocked(loescheArbeitsbereich).mockResolvedValue("eintrag1");
    await bereit();
    const feld = screen.getByLabelText("Name");
    await fireEvent.input(feld, { target: { value: "World of Empire" } });
    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich anlegen" }));
    await waitFor(() => expect(legeArbeitsbereichAn).toHaveBeenCalled());
    await waitFor(() => expect(rueckKnopf().hasAttribute("disabled")).toBe(false));

    await fireEvent.keyDown(feld, { key: "z", ctrlKey: true });
    expect(loescheArbeitsbereich, "im Textfeld gilt Strg+Z dem Text").not.toHaveBeenCalled();
    await druecke("z", { ctrlKey: true });
    await waitFor(() => expect(loescheArbeitsbereich, "sonst nimmt es das Anlegen zurück").toHaveBeenCalledWith("abcdefgh12345"));
  });

  it("macht das Umbenennen rückgängig und weist auf einen alten Ordnernamen hin", async () => {
    const umbenannt = { ...welt, name: "Neue Welt", ordner_passt: false, ordner_hinweis: "Zugriff verweigert" };
    vi.mocked(aendereArbeitsbereich).mockResolvedValue(umbenannt);
    await aufBereichsseite();
    expect(screen.getByText("Der Ordner des Arbeitsbereichs wird gleich mit umbenannt.")).toBeTruthy();
    await fireEvent.input(screen.getByLabelText("Name des Arbeitsbereichs"), { target: { value: "Neue Welt" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([umbenannt]);
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(aendereArbeitsbereich).toHaveBeenCalledWith("abcdefgh12345", "Neue Welt", "welt", { menue_hintergruende: true }));
    await waitFor(() => expect(screen.getByText(/Der Ordner trägt noch den alten Namen „World of Empire“/).textContent).toContain("Zugriff verweigert"));
    expect(screen.getByRole("button", { name: "Ordner jetzt umbenennen" })).toBeTruthy();

    await fireEvent.click(rueckKnopf());
    await waitFor(() => expect(aendereArbeitsbereich).toHaveBeenLastCalledWith("abcdefgh12345", "World of Empire", "welt", { menue_hintergruende: true }));
  });

  it("entfernt Hintergründe in den Papierkorb", async () => {
    const burg = { pfad: "E:\\D\\hauptmenue\\Burg.png", art: "bild" as const, an: true, markierung: "" };
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: [burg], alle: [burg] });
    vi.mocked(loescheMenueHintergrund).mockResolvedValue("eintrag2");
    await zuDenHintergruenden();
    const liste = within(await screen.findByTestId("hintergrundliste"));
    vi.mocked(ladeHauptmenue).mockResolvedValue(menue);
    await fireEvent.click(liste.getByRole("button", { name: "Burg.png entfernen" }));
    await waitFor(() => expect(loescheMenueHintergrund).toHaveBeenCalledWith("E:\\D\\hauptmenue\\Burg.png"));
    await waitFor(() => expect(screen.getByText("„Burg.png“ liegt jetzt im Papierkorb.")).toBeTruthy());
    expect(screen.queryByTestId("hintergrundliste")).toBeNull();
  });

  it("richtet die Effekte eines Hintergrunds ein und schiebt ihr Feld mit den Pfeiltasten", async () => {
    const pfad = "E:\\D\\hauptmenue\\Burg.png";
    const nebel = { name: "Bodennebel", art: "nebel" as const, an: true, x: 10, y: 62, breite: 45, hoehe: 30, staerke: 0.2, dauer: 60, alle: 0, streuung: 0, anzahl: 0, farbe: "#7fb8b0" };
    const burg = { pfad, art: "bild" as const, an: true, markierung: "", effekte: [nebel] };
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, hintergruende: [burg], alle: [burg] });
    vi.mocked(speichereEffekte).mockImplementation(async (_pfad, effekte) => effekte);
    await zuDenHintergruenden();
    const liste = within(await screen.findByTestId("hintergrundliste"));
    expect(screen.queryByTestId("effekt-editor")).toBeNull();
    await fireEvent.click(liste.getByRole("button", { name: "Effekte für Burg.png einrichten" }));
    const editor = within(await screen.findByTestId("effekt-editor"));
    expect(editor.getByTestId("effekt-liste").textContent).toContain("Bodennebel");
    expect(editor.getByRole("button", { name: "Speichern" })).toHaveProperty("disabled", true);

    // Pfeil nach rechts schiebt um ein halbes Prozent, mit Umschalt wächst das Feld.
    const feld = editor.getByTestId("effekt-feld");
    expect(feld.style.left).toBe("10%");
    await fireEvent.keyDown(feld, { key: "ArrowRight" });
    await fireEvent.keyDown(feld, { key: "ArrowUp" });
    await fireEvent.keyDown(feld, { key: "ArrowDown", shiftKey: true });
    expect([feld.style.left, feld.style.top, feld.style.height]).toEqual(["10.5%", "61.5%", "30.5%"]);

    // Ein zweiter Effekt kommt dazu: eine Strecke mit Anfang und Ende.
    await fireEvent.change(editor.getByTestId("effekt-neue-art"), { target: { value: "bahn" } });
    await fireEvent.click(editor.getByRole("button", { name: "Hinzufügen" }));
    expect(editor.getByTestId("effekt-anfang")).toBeTruthy();
    expect(editor.getByTestId("effekt-ende").style.left).toBe("60%");
    await fireEvent.keyDown(editor.getByTestId("effekt-ende"), { key: "ArrowLeft" });
    expect(editor.getByTestId("effekt-ende").style.left).toBe("59.5%");
    // Feinere Einstellungen: Die Bahn hängt am Nebel und kommt zwei Sekunden später.
    const feines = within(editor.getByTestId("effekt-feines"));
    await fireEvent.change(feines.getByLabelText("Hängt an Effekt"), { target: { value: "Bodennebel" } });
    await fireEvent.change(feines.getByLabelText("Art der Kopplung"), { target: { value: "ausloesen" } });
    await fireEvent.input(feines.getByLabelText("Verzögerung (Sekunden)"), { target: { value: "2" } });

    await fireEvent.click(editor.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(speichereEffekte).toHaveBeenCalledTimes(1));
    const [ziel, gespeichert] = vi.mocked(speichereEffekte).mock.calls[0];
    expect(ziel).toBe(pfad);
    expect(gespeichert).toHaveLength(2);
    expect(gespeichert[0]).toMatchObject({ name: "Bodennebel", x: 10.5, y: 61.5, hoehe: 30.5 });
    expect(gespeichert[1]).toMatchObject({ art: "bahn", zu_x: 59.5, zu_y: 60, ausloeser: "Bodennebel", kopplung: "ausloesen", verzoegerung: 2 });
    expect(gespeichert[0]).not.toHaveProperty("richtung");
    await waitFor(() => expect(screen.getByText("Die Effekte sind gespeichert.")).toBeTruthy());

    await fireEvent.click(editor.getByRole("button", { name: "Schließen" }));
    expect(screen.queryByTestId("effekt-editor")).toBeNull();
  });

  it("zeigt den Papierkorb, stellt wieder her und löscht endgültig nur nach Rückfrage", async () => {
    vi.mocked(ladePapierkorb).mockResolvedValue(korb);
    vi.mocked(holeAusPapierkorb).mockResolvedValue([korb[1]]);
    vi.mocked(loescheEndgueltig).mockResolvedValue([]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Papierkorb" }));
    const eintraege = await screen.findAllByTestId("papierkorb-eintrag");
    expect(eintraege).toHaveLength(2);
    expect(eintraege[0].textContent).toContain("Alte Welt");
    expect(eintraege[0].textContent).toContain("Arbeitsbereich");
    expect(eintraege[1].textContent).toContain("aus „World of Empire“");
    expect(screen.getByText(/leert sich nie von selbst/)).toBeTruthy();

    vi.mocked(ladePapierkorb).mockResolvedValue([korb[1]]);
    await fireEvent.click(within(eintraege[0]).getByRole("button", { name: "Wiederherstellen" }));
    await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledWith("eintrag1"));
    await waitFor(() => expect(screen.getAllByTestId("papierkorb-eintrag")).toHaveLength(1));
    expect(await screen.findByText("„Alte Welt“ ist wieder da.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Endgültig löschen" }));
    expect(loescheEndgueltig).not.toHaveBeenCalled();
    vi.mocked(ladePapierkorb).mockResolvedValue([]);
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich endgültig löschen" }));
    await waitFor(() => expect(loescheEndgueltig).toHaveBeenCalledWith("eintrag2"));
    expect(await screen.findByTestId("papierkorb-leer")).toBeTruthy();
  });

  it("sagt vor dem endgültigen Löschen, dass die Berichte der KI mitgehen", async () => {
    vi.mocked(ladePapierkorb).mockResolvedValue([{ ...korb[0], mit_ki: true }, { ...korb[0], id: "eintrag3", name: "Leere Welt", mit_ki: false }, { ...korb[0], id: "eintrag4", name: "Neue Welt", mit_ki: true }]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Papierkorb" }));
    const [mit, ohne] = await screen.findAllByTestId("papierkorb-eintrag");
    const satz = /verschwinden auch alle Berichte, Entscheidungen und Bildangaben der KI/;
    expect(screen.queryByText(satz)).toBeNull();
    await fireEvent.click(within(ohne).getByRole("button", { name: "Endgültig löschen" }));
    expect(screen.queryByText(satz)).toBeNull();
    await fireEvent.click(within(mit).getByRole("button", { name: "Endgültig löschen" }));
    expect(within(mit).getByText(satz).textContent).toContain("Mit „Alte Welt“");
    await fireEvent.click(screen.getByRole("button", { name: "Papierkorb leeren" }));
    expect(within(mit).queryByText(satz)).toBeNull();
    expect(screen.getByText(satz).textContent).not.toContain("Leere Welt");
    expect(screen.getByText(satz).textContent).toContain("Mit „Alte Welt“ und „Neue Welt“ verschwinden");
    expect(loescheEndgueltig).not.toHaveBeenCalled();
  });

  it("leert den Papierkorb nur nach Rückfrage", async () => {
    vi.mocked(ladePapierkorb).mockResolvedValue(korb);
    vi.mocked(leerePapierkorb).mockResolvedValue([]);
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Papierkorb" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Papierkorb leeren" }));
    expect(leerePapierkorb).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Papierkorb leeren" }));
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich alles endgültig löschen" }));
    await waitFor(() => expect(leerePapierkorb).toHaveBeenCalled());
  });
});

describe("Gesichertes und Sicherung", () => {
  const mitSicherungen: Sicherungsstand = {
    ...sicherungsstand,
    sicherungen: [
      { datei: "sicherung-20261214-150322-hand.zip", erstellt: "2026-12-14T14:03:22Z", anlass: "hand", groesse: 4096, texte: 12, medien: 3, problem: null },
      { datei: "sicherung-20261213-090000-start.zip", erstellt: null, anlass: null, groesse: 10, texte: 0, medien: 0, problem: "Das Archiv ist nicht lesbar." },
    ],
  };

  it("führt über die Schatztruhe im Hauptmenü zu Sicherungen und Speicherplätzen", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeSicherung).mockResolvedValue(mitSicherungen);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Gesichertes" }));
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Gesichertes");
    const sicherungen = await screen.findAllByTestId("sicherung");
    expect(sicherungen).toHaveLength(2);
    expect(sicherungen[0].textContent).toContain("von Hand");
    expect(sicherungen[0].textContent).toContain("12 Textdateien, 3 Bilder und Medien, 4 KB");
    expect(sicherungen[1].textContent).toContain("Das Archiv ist nicht lesbar.");
    expect(within(sicherungen[1]).queryByRole("button", { name: "Zurückspielen" }), "eine kaputte Sicherung lässt sich nicht zurückspielen").toBeNull();
    expect(screen.getByText("E:\\Kaiserreich-Sicherungen")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Speicherplätze für Einstellungen" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Speicherplätze von „World of Empire“" })).toBeTruthy();
  });

  it("sichert auf Knopfdruck und spielt nur nach Rückfrage zurück", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue(sicherungsstand);
    vi.mocked(sichereJetzt).mockResolvedValue(mitSicherungen);
    vi.mocked(spieleSicherungZurueck).mockResolvedValue();
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    expect(await screen.findByTestId("keine-sicherungen")).toBeTruthy();
    await fireEvent.click(flaeche().getByRole("button", { name: "Jetzt sichern" }));
    await waitFor(() => expect(screen.getAllByTestId("sicherung")).toHaveLength(2));
    expect(screen.getByText("Die Sicherung ist angelegt und geprüft.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Zurückspielen" }));
    expect(spieleSicherungZurueck).not.toHaveBeenCalled();
    expect(screen.getByText(/Alle Texte und Einstellungen werden auf diesen Stand gebracht/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich zurückspielen" }));
    await waitFor(() => expect(spieleSicherungZurueck).toHaveBeenCalledWith("sicherung-20261214-150322-hand.zip"));
  });

  it("beginnt frisch im Hauptmenü, wenn eine Sicherung zurückgespielt wurde", async () => {
    await bereit();
    await druecke("t", { ctrlKey: true });
    expect(tabs()).toHaveLength(2);
    empfaenger<null>("datenwechsel")({ von: "app", inhalt: null });
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    expect(tabs(), "die alten Tabs gehören zum alten Stand").toEqual(["Übersicht"]);
  });

  it("sichert über den Knopf in der Fensterleiste und meldet Fehlschläge", async () => {
    vi.mocked(sichereJetzt).mockResolvedValueOnce(mitSicherungen).mockRejectedValueOnce({ art: "datei", meldung: "Der Sicherungsordner ist nicht erreichbar." });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt sichern" }));
    await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Gesichert nach E:\\Kaiserreich-Sicherungen"));
    await druecke("B", { ctrlKey: true, shiftKey: true });
    expect((await screen.findByRole("alert")).textContent).toContain("nicht erreichbar");
  });

  it("meldet beim Start, wenn die letzte Sicherung nicht geklappt hat", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue({ ...sicherungsstand, problem: "Der Ordner fehlt." });
    render(App);
    expect((await screen.findByRole("alert")).textContent).toContain("Die letzte Sicherung hat nicht geklappt: Der Ordner fehlt.");
  });

  it("stellt ein, wann gesichert wird, wie viel bleibt und wohin", async () => {
    vi.mocked(stelleSicherungEin).mockImplementation(async (einstellung) => ({ ...sicherungsstand, einstellung }));
    vi.mocked(waehleSicherungsordner).mockResolvedValue({ ...sicherungsstand, ordner: "D:\\Sicher", standard: false });
    vi.mocked(nimmStandardSicherungsordner).mockResolvedValue(sicherungsstand);
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherung und Daten");
    await fireEvent.click(await screen.findByRole("switch", { name: /Beim Schließen sichern/ }));
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenCalledWith({ beim_start: true, beim_schliessen: false, behalten: 30 }));
    await fireEvent.change(screen.getByLabelText("So viele Sicherungen bleiben"), { target: { value: "50" } });
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenLastCalledWith({ beim_start: true, beim_schliessen: false, behalten: 50 }));
    const videos = screen.getByRole("switch", { name: /Videos mitsichern/ }) as HTMLInputElement;
    expect(videos.checked, "ab Werk werden Videos gesichert").toBe(true);
    await fireEvent.click(videos);
    await waitFor(() => expect(stelleSicherungEin).toHaveBeenLastCalledWith({ beim_start: true, beim_schliessen: false, behalten: 50, videos: false }));

    expect(screen.queryByRole("button", { name: "Zurück zum Standardordner" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Anderen Ordner wählen …" }));
    await waitFor(() => expect(screen.getByTestId("sicherungsordner").textContent).toBe("D:\\Sicher"));
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zum Standardordner" }));
    await waitFor(() => expect(screen.getByTestId("sicherungsordner").textContent).toBe("E:\\Kaiserreich-Sicherungen"));
  });

  it("legt den Stand eines Arbeitsbereichs auf einen Speicherplatz und lädt ihn", async () => {
    const belegt: Bereichsplaetze[] = [
      { ...bereichsplaetze[0], plaetze: plaetze.map((p) => (p.platz === 1 ? { ...p, name: "Vor dem Umbau", gespeichert: "2026-12-14T10:00:00Z" } : p)) },
    ];
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(speichereBereichAufPlatz).mockResolvedValue(belegt);
    vi.mocked(ladeBereichVonPlatz).mockResolvedValue();
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    const platz = within(await screen.findByTestId("bereichsplatz-abcdefgh12345-1"));
    await fireEvent.input(platz.getByLabelText("Name für Platz 1 von World of Empire"), { target: { value: "Vor dem Umbau" } });
    await fireEvent.click(platz.getByRole("button", { name: "Hier speichern" }));
    await waitFor(() => expect(speichereBereichAufPlatz).toHaveBeenCalledWith("abcdefgh12345", 1, "Vor dem Umbau"));
    expect(await screen.findByText("Der jetzige Stand von „World of Empire“ liegt auf Speicherplatz 1.")).toBeTruthy();
    await fireEvent.click(await platz.findByRole("button", { name: "Laden" }));
    expect(ladeBereichVonPlatz).not.toHaveBeenCalled();
    expect(platz.getByText(/Der jetzige Stand dieses Arbeitsbereichs wird ersetzt/)).toBeTruthy();
    await fireEvent.click(platz.getByRole("button", { name: "Wirklich laden" }));
    await waitFor(() => expect(ladeBereichVonPlatz).toHaveBeenCalledWith("abcdefgh12345", 1));
    expect(speichereAufPlatz, "die Speicherplätze der Einstellungen bleiben unberührt").not.toHaveBeenCalled();
  });
});

describe("Bildschirmschoner", () => {
  const uhren = () => vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "Date"] });

  it("erscheint nach der eingestellten Zeit ohne Regung und endet mit der ersten Taste", async () => {
    const mitBildern = {
      ...menue,
      hintergruende: [
        { pfad: "E:\\a.png", art: "bild" as const, an: true, markierung: "" },
        { pfad: "E:\\b.png", art: "bild" as const, an: true, markierung: "" },
      ],
    };
    vi.mocked(ladeHauptmenue).mockResolvedValue(mitBildern);
    await bereit();
    uhren();
    try {
      // Eine Regung stellt die Uhr neu.
      await fireEvent.pointerMove(window);
      await vi.advanceTimersByTimeAsync(14 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner")).toBeNull();
      await fireEvent.pointerMove(window);
      await vi.advanceTimersByTimeAsync(14 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner"), "die Bewegung hat die Uhr neu gestellt").toBeNull();
      await vi.advanceTimersByTimeAsync(61_000);
      const schirm = screen.getByTestId("bildschirmschoner");
      expect(schirm.querySelector("img")?.getAttribute("src")).toBe("asset://E:\\a.png");
      expect(schirm.querySelector("audio"), "ohne Ton").toBeNull();

      // Die Bilder wechseln im Takt des Hauptmenüs.
      await vi.advanceTimersByTimeAsync(10_500);
      expect([...screen.getByTestId("bildschirmschoner").querySelectorAll("img")].some((b) => b.getAttribute("src") === "asset://E:\\b.png")).toBe(true);

      // Die erste Taste beendet ihn nur und löst keinen Befehl aus.
      await druecke("t", { ctrlKey: true });
      await vi.advanceTimersByTimeAsync(2000);
      expect(screen.queryByTestId("bildschirmschoner")).toBeNull();
      expect(tabs()).toEqual(["Übersicht"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("kommt nicht während der Arbeit an Folien und nicht während einer Vorführung (0.4.7)", async () => {
    await bereit();
    uhren();
    let voll: Element | null = null;
    Object.defineProperty(document, "fullscreenElement", { configurable: true, get: () => voll });
    try {
      await fireEvent.pointerMove(window);
      await vi.advanceTimersByTimeAsync(14 * 60_000);
      window.dispatchEvent(new Event("kaiserreich:regung"));
      await vi.advanceTimersByTimeAsync(14 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner"), "die Arbeit an Folien zählt").toBeNull();
      voll = document.body;
      await vi.advanceTimersByTimeAsync(60 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner"), "nicht in der Vorführung").toBeNull();
      voll = null;
      await vi.advanceTimersByTimeAsync(15 * 60_000);
      expect(screen.getByTestId("bildschirmschoner")).toBeTruthy();
    } finally {
      vi.useRealTimers();
      Reflect.deleteProperty(document, "fullscreenElement");
    }
  });

  it("bleibt aus, wenn er abgeschaltet ist", async () => {
    vi.mocked(ladeSchoner).mockResolvedValue({ ...schoner, einstellung: { ...schoner.einstellung, an: false } });
    await bereit();
    uhren();
    try {
      await vi.advanceTimersByTimeAsync(60 * 60_000);
      expect(screen.queryByTestId("bildschirmschoner")).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it("lässt Dauer und Quelle einstellen, eigene Bilder verwalten und ansehen", async () => {
    const mitEigenen: SchonerAntwort = { ...schoner, eigene: [{ pfad: "E:\\D\\bildschirmschoner\\Nacht.jpg", art: "bild", an: true, markierung: "" }] };
    vi.mocked(fuegeSchonerBilderHinzu).mockResolvedValue(mitEigenen);
    vi.mocked(loescheSchonerBild).mockResolvedValue("eintrag3");
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Start und Hauptmenü");
    expect((screen.getByLabelText("Erscheint nach") as HTMLSelectElement).value).toBe("15");
    await fireEvent.change(screen.getByLabelText("Erscheint nach"), { target: { value: "5" } });
    await waitFor(() => expect(speichereSchoner).toHaveBeenCalledWith({ an: true, minuten: 5, quelle: "hauptmenue" }));
    await fireEvent.change(screen.getByLabelText("Zeigt"), { target: { value: "eigene" } });
    await waitFor(() => expect(speichereSchoner).toHaveBeenLastCalledWith({ an: true, minuten: 5, quelle: "eigene" }));
    expect(await screen.findByText(/Solange du keine eigenen Bilder hinterlegt hast/)).toBeTruthy();

    await fireEvent.click(within(screen.getByRole("heading", { name: "Bildschirmschoner" }).closest<HTMLElement>(".karte")!).getByRole("button", { name: "Bilder oder Videos hinzufügen …" }));
    expect(await screen.findByText("Ein Bild ist dazugekommen.")).toBeTruthy();
    vi.mocked(ladeSchoner).mockResolvedValue(schoner);
    await fireEvent.click(screen.getByRole("button", { name: "Nacht.jpg entfernen" }));
    await waitFor(() => expect(loescheSchonerBild).toHaveBeenCalledWith("E:\\D\\bildschirmschoner\\Nacht.jpg"));
    expect(await screen.findByText("„Nacht.jpg“ liegt jetzt im Papierkorb.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Jetzt ansehen" }));
    expect(await screen.findByTestId("bildschirmschoner")).toBeTruthy();
  });

  it("hält im Hauptmenü die Musik an, solange er läuft", async () => {
    vi.mocked(ladeHauptmenue).mockResolvedValue({ ...menue, musik: ["E:\\musik\\a.mp3"] });
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    uhren();
    try {
      // Eine Regung stellt die Uhr, ab jetzt läuft die Probezeit.
      await fireEvent.pointerMove(window);
      vi.mocked(HTMLMediaElement.prototype.pause).mockClear();
      await vi.advanceTimersByTimeAsync(15 * 60_000 + 500);
      expect(screen.getByTestId("bildschirmschoner")).toBeTruthy();
      expect(HTMLMediaElement.prototype.pause).toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("Admin-Schutz", () => {
  const gesperrt: Schutz = { ...mitSchutz, gesperrt: true };
  const feld = (name: string | RegExp) => screen.getByLabelText(name) as HTMLInputElement;
  async function sicherheit() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherheit");
  }
  /** Gibt in der offenen Rückfrage das Passwort ein und bestätigt. */
  async function bestaetige(knopf: string) {
    await fireEvent.input(feld("Zur Bestätigung dein Admin-Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: knopf }));
  }

  it("zeigt gesperrt nur die Anmeldung und holt nichts aus den Welten", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    render(App);
    expect(await screen.findByRole("heading", { name: "Anmelden" })).toBeTruthy();
    expect(screen.getByTestId("fenstertitel").textContent).toBe("Kaiserreich – Anmeldung");
    expect(ladeArbeitsbereiche, "gesperrt fragt das Fenster nicht nach Arbeitsbereichen").not.toHaveBeenCalled();
    expect(ladeHauptmenue).not.toHaveBeenCalled();
    expect(ladeSicherung).not.toHaveBeenCalled();
    expect(screen.queryByRole("navigation", { name: "Hauptmenü" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Jetzt sichern" }), "die Leiste zeigt nur die Fensterknöpfe").toBeNull();
    expect(screen.getByRole("button", { name: "Schließen" })).toBeTruthy();
    expect(screen.queryByLabelText(/Code aus der Authenticator-App/), "ohne zweiten Faktor kein Feld für den Code").toBeNull();

    // Tastenkürzel ruhen, solange gesperrt ist.
    await druecke(",", { ctrlKey: true });
    expect(screen.queryByRole("navigation", { name: "Kategorien der Einstellungen" })).toBeNull();

    const anmelden = screen.getByRole("button", { name: "Anmelden" }) as HTMLButtonElement;
    expect(anmelden.disabled).toBe(true);
    vi.mocked(meldeAn).mockRejectedValue({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." });
    await fireEvent.input(feld("Passwort"), { target: { value: "falsch" } });
    await fireEvent.click(anmelden);
    expect((await screen.findByRole("alert")).textContent).toContain("Spielername oder Passwort stimmen nicht.");
    expect(feld("Passwort").value, "das falsche Passwort bleibt nicht stehen").toBe("");

    vi.mocked(meldeAn).mockResolvedValue({ schutz: mitSchutz, notfallcode_benutzt: false });
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    await fireEvent.input(feld("Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(meldeAn).toHaveBeenLastCalledWith("ein langes Passwort", null, false);
    expect(screen.queryByRole("switch", { name: /30 Tage angemeldet bleiben/ }), "wo das Gerät es nicht kann, fehlt der Schalter").toBeNull();
    await waitFor(() => expect(ladeUpdate, "erst nach der Anmeldung wird nach Updates gefragt").toHaveBeenCalledTimes(1));
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
    expect(ladeArbeitsbereiche).toHaveBeenCalled();
    expect(screen.queryByRole("heading", { name: "Anmelden" })).toBeNull();
  });

  it("nennt die Wartezeit nach zu vielen Fehlversuchen", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    vi.mocked(meldeAn).mockRejectedValue({ art: "zu_viele_versuche", meldung: "Zu viele Fehlversuche. Bitte warte 30 Sekunden." });
    render(App);
    await fireEvent.input(await screen.findByLabelText("Passwort"), { target: { value: "geraten" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect((await screen.findByRole("alert")).textContent).toContain("warte 30 Sekunden");
  });

  it("verlangt mit zweitem Faktor einen Code und meldet einen verbrauchten Notfall-Code", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...gesperrt, zweifaktor: true });
    vi.mocked(meldeAn).mockRejectedValueOnce({ art: "code_noetig", meldung: "Es fehlt der Code." });
    render(App);
    await fireEvent.input(await screen.findByLabelText("Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect((await screen.findByRole("alert")).textContent).toContain("Code aus deiner Authenticator-App");

    vi.mocked(meldeAn).mockResolvedValue({ schutz: { ...mitSchutz, zweifaktor: true, notfallcodes: 9 }, notfallcode_benutzt: true });
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, zweifaktor: true, notfallcodes: 9 });
    await fireEvent.input(feld("Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld("Code aus der Authenticator-App"), { target: { value: " AAAA-BBBB-CCCC-0001 " } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(meldeAn).toHaveBeenLastCalledWith("ein langes Passwort", "AAAA-BBBB-CCCC-0001", false);
    expect(await screen.findByText(/Ein Notfall-Code wurde verbraucht. Es sind noch 9 übrig./)).toBeTruthy();
  });

  it("setzt mit einem Notfall-Code ein neues Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Passwort vergessen" }));
    expect(screen.getByRole("heading", { name: "Passwort vergessen" })).toBeTruthy();
    const setzen = screen.getByRole("button", { name: "Neues Passwort setzen" }) as HTMLButtonElement;
    await fireEvent.input(feld("Notfall-Code"), { target: { value: "AAAA-BBBB-CCCC-0002" } });
    await fireEvent.input(feld(/^Neues Passwort \(/), { target: { value: "ganz neues Passwort" } });
    expect(setzen.disabled, "erst mit der Wiederholung geht es weiter").toBe(true);
    await fireEvent.input(feld("Neues Passwort wiederholen"), { target: { value: "ganz neues Passwort" } });

    vi.mocked(setzePasswortZurueck).mockResolvedValue({ schutz: { ...mitSchutz, notfallcodes: 9 }, notfallcode_benutzt: true });
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, notfallcodes: 9 });
    await fireEvent.click(setzen);
    expect(setzePasswortZurueck).toHaveBeenCalledWith("AAAA-BBBB-CCCC-0002", null, "ganz neues Passwort");
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();

    // Der Weg zurück zur Anmeldung.
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    empfaenger<null>("datenwechsel")({ von: "app", inhalt: null });
    await fireEvent.click(await screen.findByRole("button", { name: "Passwort vergessen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zur Anmeldung" }));
    expect(screen.getByRole("heading", { name: "Anmelden" })).toBeTruthy();
  });

  it("sperrt über das Schloss und mit Strg+L, ohne Schutz gibt es nichts zu sperren", async () => {
    await bereit();
    expect(screen.queryByRole("button", { name: "App sperren" }), "ohne Admin-Passwort kein Schloss").toBeNull();
    await druecke("l", { ctrlKey: true });
    expect(await screen.findByText(/richte zuerst unter Einstellungen › Sicherheit ein Admin-Passwort ein/)).toBeTruthy();
    expect(sperreApp).not.toHaveBeenCalled();
  });

  it("nennt nach dem Ende von außen gleich den Grund und bei einer Mindestversion den Weg zum Update (0.4.9)", async () => {
    await bereit();
    const sichere = vi.fn(async () => true);
    const ab = ungespeichert.melde(1, { name: () => "Notiz", offen: () => true, sichere, still: true });
    empfaenger<string>("abgemeldet")({ von: "app", inhalt: "Du wurdest abgemeldet. Bitte melde dich neu an." });
    expect(sichere, "Angefangenes wird vorher still gespeichert").toHaveBeenCalledTimes(1);
    ab();
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    empfaenger<null>("datenwechsel")({ von: "app", inhalt: null });
    expect(await screen.findByRole("heading", { name: "Anmelden" })).toBeTruthy();
    expect(screen.getByText("Du wurdest abgemeldet. Bitte melde dich neu an.")).toBeTruthy();
    cleanup();
    vi.mocked(hoere).mockClear();

    vi.mocked(ladePflichtversion).mockResolvedValue("9.9.9");
    vi.mocked(ladeSchutz).mockResolvedValue({ ...gesperrt, gesperrt: false });
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    empfaenger<string>("abgemeldet")({ von: "app", inhalt: "Bitte aktualisiere die App auf Version 9.9.9 oder neuer." });
    vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
    empfaenger<null>("datenwechsel")({ von: "app", inhalt: null });
    expect((await screen.findByText(/verlangt eine neuere Version der App \(mindestens 9\.9\.9\)/)).textContent).toContain("Du wurdest gerade abgemeldet.");
    expect(screen.getByTestId("pflicht-update")).toBeTruthy();
    vi.mocked(ladePflichtversion).mockResolvedValue(null);
  });

  it("zeigt nach dem Sperren die Anmeldung", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(sperreApp).mockImplementation(async () => {
      vi.mocked(ladeSchutz).mockResolvedValue(gesperrt);
      return gesperrt;
    });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "App sperren" }));
    expect(await screen.findByRole("heading", { name: "Anmelden" })).toBeTruthy();
    expect(sperreApp).toHaveBeenCalledTimes(1);
    expect(speichereSitzung, "vor dem Sperren merkt sich die App die offenen Tabs").toHaveBeenCalled();
    expect(screen.queryByRole("main")?.textContent ?? "").not.toContain("Arbeitsbereiche");

    vi.mocked(meldeAn).mockResolvedValue({ schutz: mitSchutz, notfallcode_benutzt: false });
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    await fireEvent.input(feld("Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    await fireEvent.click(await screen.findByRole("button", { name: /^Weiter/ }));
    vi.mocked(sperreApp).mockClear();
    await druecke("l", { ctrlKey: true });
    await waitFor(() => expect(sperreApp).toHaveBeenCalledTimes(1));
  });

  it("richtet in den Einstellungen das Passwort ein und zeigt die Notfall-Codes genau einmal", async () => {
    vi.mocked(richteSchutzEin).mockResolvedValue({ schutz: mitSchutz, codes: zehnCodes });
    const schreibe = vi.fn(async () => {});
    Object.defineProperty(navigator, "clipboard", { value: { writeText: schreibe }, configurable: true });
    await sicherheit();
    await fireEvent.input(feld(/^Admin-Passwort \(/), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld("Passwort wiederholen"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Admin-Passwort einrichten" }));
    const codes = within(await screen.findByTestId("notfallcodes"));
    expect(codes.getAllByRole("listitem")).toHaveLength(10);
    await fireEvent.click(codes.getByRole("button", { name: "In die Zwischenablage kopieren" }));
    expect(schreibe).toHaveBeenCalledWith(zehnCodes.join("\n"));
    expect(await codes.findByRole("button", { name: "Kopiert" })).toBeTruthy();
    await fireEvent.click(codes.getByRole("button", { name: "Ich habe sie notiert" }));
    expect(screen.queryByTestId("notfallcodes")).toBeNull();

    expect(screen.getByTestId("schutz-stand").textContent).toContain("mit dem Passwort");
    expect(screen.getByTestId("notfallcodes-stand").textContent).toBe("Noch 10 Notfall-Codes sind gültig.");
    expect(screen.getByTestId("verschluesselung-stand").textContent).toContain("Die Verschlüsselung ist aus.");
    expect(screen.getByRole("button", { name: "App sperren" }), "jetzt gibt es das Schloss in der Leiste").toBeTruthy();
  });

  it("meldet, wenn das Einrichten scheitert", async () => {
    vi.mocked(richteSchutzEin).mockRejectedValue({ art: "schutz_vorhanden", meldung: "Es gibt schon einen Admin-Schutz." });
    await sicherheit();
    await fireEvent.input(feld(/^Admin-Passwort \(/), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld("Passwort wiederholen"), { target: { value: "ein langes Passwort" } });
    await fireEvent.click(screen.getByRole("button", { name: "Admin-Passwort einrichten" }));
    expect(await screen.findByText(/Es gibt schon einen Admin-Schutz/)).toBeTruthy();
  });

  it("ändert das Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(aenderePasswort).mockResolvedValue();
    await sicherheit();
    const aendern = screen.getByRole("button", { name: "Passwort ändern" }) as HTMLButtonElement;
    await fireEvent.input(feld("Jetziges Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(feld(/^Neues Passwort \(/), { target: { value: "noch ein Passwort" } });
    expect(aendern.disabled).toBe(true);
    await fireEvent.input(feld("Neues Passwort wiederholen"), { target: { value: "noch ein Passwort" } });
    await fireEvent.click(aendern);
    expect(aenderePasswort).toHaveBeenCalledWith("ein langes Passwort", "noch ein Passwort");
    expect(await screen.findByText("Das Passwort ist geändert.")).toBeTruthy();
    expect(feld("Jetziges Passwort").value).toBe("");
  });

  it("richtet die Authenticator-App mit QR-Code ein und entfernt sie wieder", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(beginneZweifaktor).mockResolvedValue({
      geheimnis: "ABCD EFGH IJKL MNOP",
      adresse: "otpauth://totp/Kaiserreich:Admin?secret=ABCDEFGHIJKLMNOP",
      qr_breite: 3,
      qr: [true, false, true, false, true, false, true, false, true],
    });
    vi.mocked(bestaetigeZweifaktor).mockResolvedValue({ ...mitSchutz, zweifaktor: true });
    await sicherheit();
    await fireEvent.click(screen.getByRole("button", { name: "Authenticator-App einrichten" }));
    const qr = await screen.findByRole("img", { name: "QR-Code für die Authenticator-App" });
    expect(qr.getAttribute("viewBox"), "ringsum bleibt ein heller Rand von vier Feldern").toBe("0 0 11 11");
    expect(qr.querySelector("path")?.getAttribute("d")).toBe("M4 4h1v1h-1zM6 4h1v1h-1zM5 5h1v1h-1zM4 6h1v1h-1zM6 6h1v1h-1z");
    expect(screen.getByTestId("geheimnis").textContent).toBe("ABCD EFGH IJKL MNOP");

    const bestaetigen = screen.getByRole("button", { name: "Bestätigen" }) as HTMLButtonElement;
    expect(bestaetigen.disabled).toBe(true);
    await fireEvent.input(feld("Code aus der App"), { target: { value: "123456" } });
    await fireEvent.click(bestaetigen);
    expect(bestaetigeZweifaktor).toHaveBeenCalledWith("123456");
    expect(await screen.findByText(/Die Anmeldung verlangt zusätzlich einen Code/)).toBeTruthy();
    expect(screen.getByTestId("schutz-stand").textContent).toContain("mit Passwort und Code aus der Authenticator-App");

    vi.mocked(entferneZweifaktor).mockResolvedValue(mitSchutz);
    await fireEvent.click(screen.getByRole("button", { name: "Authenticator-App entfernen" }));
    expect(entferneZweifaktor, "erst nach dem Passwort").not.toHaveBeenCalled();
    await bestaetige("Entfernen");
    expect(entferneZweifaktor).toHaveBeenCalledWith("ein langes Passwort");
    expect(await screen.findByRole("button", { name: "Authenticator-App einrichten" })).toBeTruthy();
  });

  it("erzeugt neue Notfall-Codes nur mit Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, notfallcodes: 1 });
    vi.mocked(erneuereNotfallcodes).mockRejectedValueOnce({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." });
    await sicherheit();
    expect(screen.getByTestId("notfallcodes-stand").textContent).toBe("Noch 1 Notfall-Code ist gültig.");
    await fireEvent.click(screen.getByRole("button", { name: "Neue Notfall-Codes erzeugen" }));
    await bestaetige("Neue erzeugen");
    expect(await screen.findByText(/Das Passwort stimmt nicht/)).toBeTruthy();
    expect(screen.queryByTestId("notfallcodes")).toBeNull();

    vi.mocked(erneuereNotfallcodes).mockResolvedValue(zehnCodes);
    await bestaetige("Neue erzeugen");
    expect(within(await screen.findByTestId("notfallcodes")).getAllByRole("listitem")).toHaveLength(10);
    expect(screen.getByTestId("notfallcodes-stand").textContent).toBe("Noch 10 Notfall-Codes sind gültig.");
  });

  it("schaltet die Verschlüsselung mit Passwort ein und zeigt den Fortschritt", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    let fertig: (s: Schutz) => void = () => {};
    vi.mocked(setzeVerschluesselung).mockImplementation(() => new Promise((r) => (fertig = r)));
    await sicherheit();
    await fireEvent.click(screen.getByRole("button", { name: "Verschlüsselung einschalten" }));
    await bestaetige("Einschalten");
    expect(setzeVerschluesselung).toHaveBeenCalledWith(true, "ein langes Passwort");
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === "verschluesselung").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt: { fertig: 40, gesamt: 100 } }));
    const balken = (await screen.findByRole("progressbar", { name: "Fortschritt der Umstellung" })) as HTMLProgressElement;
    await waitFor(() => expect(balken.value).toBe(40));

    fertig({ ...mitSchutz, verschluesselung: true });
    expect(await screen.findByText("Deine Daten sind jetzt verschlüsselt.")).toBeTruthy();
    expect(screen.getByTestId("verschluesselung-stand").textContent).toContain("Die Verschlüsselung ist an.");
    expect((screen.getByRole("button", { name: "Admin-Schutz entfernen" }) as HTMLButtonElement).disabled, "verschlüsselt lässt sich der Schutz nicht entfernen").toBe(true);
    expect(screen.getByRole("button", { name: "Verschlüsselung ausschalten" })).toBeTruthy();
  });

  it("entfernt den Schutz nur mit Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(entferneSchutz).mockResolvedValue(ohneSchutz);
    await sicherheit();
    await fireEvent.click(screen.getByRole("button", { name: "Admin-Schutz entfernen" }));
    expect(entferneSchutz).not.toHaveBeenCalled();
    await bestaetige("Wirklich entfernen");
    expect(entferneSchutz).toHaveBeenCalledWith("ein langes Passwort");
    expect(await screen.findByRole("button", { name: "Admin-Passwort einrichten" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "App sperren" })).toBeNull();
  });

  it("lässt den Schutz in gelösten Fenstern nur ansehen", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue(geloestesFenster);
    render(App);
    await kategorieSpaeter("Sicherheit");
    expect(await screen.findByText("Den Admin-Schutz stellst du im Hauptfenster ein.")).toBeTruthy();
  });
});

describe("Komplett-Export", () => {
  const mitOrdner: Exportstand = { ...exportstand, einstellung: { ordner: "F:\\Export" } };
  const melde = (inhalt: unknown) =>
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === "export").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt }));
  async function oeffne() {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    await screen.findByTestId("export-umfang");
  }

  it("verlangt zuerst einen Zielordner und nennt Umfang und geschätzte Dauer", async () => {
    vi.mocked(waehleExportordner).mockResolvedValueOnce(null).mockResolvedValue(mitOrdner);
    await oeffne();
    expect(screen.getByTestId("export-zuletzt").textContent).toBe("Bisher wurde noch nicht exportiert.");
    expect(screen.getByTestId("export-umfang").textContent).toContain("12 Dateien, 5,0 MB");
    expect(screen.getByTestId("export-umfang").textContent).toContain("Geschätzte Dauer: wenige Sekunden.");
    const start = screen.getByRole("button", { name: "Jetzt exportieren" }) as HTMLButtonElement;
    expect(start.disabled).toBe(true);

    await fireEvent.click(screen.getByRole("button", { name: "Zielordner wählen …" }));
    await waitFor(() => expect(waehleExportordner).toHaveBeenCalledTimes(1));
    expect(screen.queryByTestId("export-ordner"), "abgebrochene Auswahl ändert nichts").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Zielordner wählen …" }));
    expect((await screen.findByTestId("export-ordner")).textContent).toBe("F:\\Export");
    expect((screen.getByRole("button", { name: "Jetzt exportieren" }) as HTMLButtonElement).disabled).toBe(false);
  });

  it("zeigt Fortschritt und Restzeit, danach Datei und Datum", async () => {
    vi.mocked(ladeExport).mockResolvedValue(mitOrdner);
    vi.mocked(starteExport).mockResolvedValue();
    await oeffne();
    vi.useFakeTimers({ toFake: ["Date"] });
    try {
      vi.setSystemTime(new Date("2026-12-14T12:00:00Z"));
      await fireEvent.click(screen.getByRole("button", { name: "Jetzt exportieren" }));
      expect(starteExport).toHaveBeenCalledTimes(1);
      const balken = (await screen.findByRole("progressbar", { name: "Fortschritt des Exports" })) as HTMLProgressElement;
      expect(screen.queryByRole("button", { name: "Jetzt exportieren" }), "während des Exports gibt es nur Abbrechen").toBeNull();

      vi.setSystemTime(new Date("2026-12-14T12:00:10Z"));
      melde({ fertig: 1024 * 1024, gesamt: 5 * 1024 * 1024, laeuft: true, datei: null, fehler: null, abgebrochen: false });
      await waitFor(() => expect(balken.value).toBe(20));
      expect(screen.getByTestId("export-lauf").textContent).toContain("20 %, 1,0 MB von 5,0 MB.");
      expect(screen.getByTestId("export-lauf").textContent, "10 Sekunden für ein Fünftel, also noch 40").toContain("Noch etwa 40 Sekunden.");
    } finally {
      vi.useRealTimers();
    }

    vi.mocked(ladeExport).mockResolvedValue({
      ...mitOrdner,
      einstellung: { ordner: "F:\\Export", zuletzt: "2026-12-14T12:00:50Z", dauer_sekunden: 50, umfang: 5 * 1024 * 1024 },
      umfang: { dateien: 24, bytes: 10 * 1024 * 1024 },
    });
    melde({ fertig: 5, gesamt: 5, laeuft: false, datei: "F:\\Export\\Kaiserreich-Export-2026-12-14.zip", fehler: null, abgebrochen: false });
    expect(await screen.findByText(/Der Export ist fertig: F:\\Export\\Kaiserreich-Export-2026-12-14.zip/)).toBeTruthy();
    await waitFor(() => expect(screen.getByTestId("export-zuletzt").textContent).toMatch(/^Letzter Export: 14\.12\.2026/));
    expect(screen.getByTestId("export-umfang").textContent, "doppelter Umfang, doppelte Dauer").toContain("Geschätzte Dauer: etwa 2 Minuten.");
    expect(screen.queryByRole("progressbar", { name: "Fortschritt des Exports" })).toBeNull();
  });

  it("bricht ab und meldet Fehler", async () => {
    vi.mocked(ladeExport).mockResolvedValue({ ...mitOrdner, laeuft: true });
    vi.mocked(brecheExportAb).mockResolvedValue();
    await oeffne();
    expect(screen.getByRole("progressbar", { name: "Fortschritt des Exports" }), "ein laufender Export ist auch nach dem Öffnen der Seite zu sehen").toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Export abbrechen" }));
    expect(brecheExportAb).toHaveBeenCalledTimes(1);
    vi.mocked(ladeExport).mockResolvedValue(mitOrdner);
    melde({ fertig: 0, gesamt: 0, laeuft: false, datei: null, fehler: null, abgebrochen: true });
    expect(await screen.findByText(/Der Export wurde abgebrochen/)).toBeTruthy();

    vi.mocked(starteExport).mockRejectedValue({ art: "ein_ausgabe", meldung: "Der Ordner F:\\Export ist nicht erreichbar." });
    await fireEvent.click(await screen.findByRole("button", { name: "Jetzt exportieren" }));
    expect(await screen.findByText(/ist nicht erreichbar/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Jetzt exportieren" })).toBeTruthy();

    melde({ fertig: 0, gesamt: 0, laeuft: false, datei: null, fehler: "Der Datenträger ist voll.", abgebrochen: false });
    expect(await screen.findByText(/Der Datenträger ist voll/)).toBeTruthy();
  });

  it("sagt bei eingeschalteter Verschlüsselung, dass der Export verschlüsselt bleibt", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, verschluesselung: true });
    vi.mocked(ladeExport).mockResolvedValue(mitOrdner);
    vi.mocked(starteExport).mockResolvedValue();
    await oeffne();
    expect(screen.getByText(/Der Export enthält die Daten so, wie sie auf der Platte liegen, also verschlüsselt/)).toBeTruthy();
    expect((screen.getByRole("switch", { name: /Unverschlüsselt exportieren/ }) as HTMLInputElement).checked, "ab Werk bleibt der Export verschlüsselt").toBe(false);
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt exportieren" }));
    expect(starteExport).toHaveBeenLastCalledWith(false, null);
  });

  it("exportiert auf Wunsch unverschlüsselt, aber nur mit Passwort", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, verschluesselung: true });
    vi.mocked(ladeExport).mockResolvedValue(mitOrdner);
    vi.mocked(starteExport).mockRejectedValueOnce({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." }).mockResolvedValue();
    await oeffne();
    await fireEvent.click(screen.getByRole("switch", { name: /Unverschlüsselt exportieren/ }));
    expect(screen.getByText(/lässt sich ohne Kaiserreich und ohne Passwort öffnen/)).toBeTruthy();
    expect(screen.queryByTestId("export-verschluesselt")).toBeNull();
    const start = () => screen.getByRole("button", { name: "Jetzt exportieren" }) as HTMLButtonElement;
    expect(start().disabled, "ohne Passwort geht es nicht los").toBe(true);

    const feld = screen.getByLabelText("Admin-Passwort zur Bestätigung") as HTMLInputElement;
    await fireEvent.input(feld, { target: { value: "falsch" } });
    await fireEvent.click(start());
    expect(starteExport).toHaveBeenLastCalledWith(true, "falsch");
    expect(await screen.findByText(/Das Passwort stimmt nicht/)).toBeTruthy();

    await fireEvent.input(feld, { target: { value: "ein langes Passwort" } });
    await fireEvent.click(start());
    expect(starteExport).toHaveBeenLastCalledWith(true, "ein langes Passwort");
    expect(await screen.findByRole("progressbar", { name: "Fortschritt des Exports" })).toBeTruthy();
  });

  it("belegt die Wahl vom letzten Mal vor und bietet sie ohne Verschlüsselung gar nicht an", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, verschluesselung: true });
    vi.mocked(ladeExport).mockResolvedValue({ ...mitOrdner, einstellung: { ordner: "F:\\Export", klartext: true } });
    await oeffne();
    expect((screen.getByRole("switch", { name: /Unverschlüsselt exportieren/ }) as HTMLInputElement).checked).toBe(true);
    expect(screen.getByLabelText("Admin-Passwort zur Bestätigung"), "das Passwort ist trotzdem jedes Mal nötig").toBeTruthy();
  });

  it("zeigt ohne Verschlüsselung keinen Schalter dafür", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    vi.mocked(ladeExport).mockResolvedValue({ ...mitOrdner, einstellung: { ordner: "F:\\Export", klartext: true } });
    vi.mocked(starteExport).mockResolvedValue();
    await oeffne();
    expect(screen.queryByRole("switch", { name: /Unverschlüsselt exportieren/ })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt exportieren" }));
    expect(starteExport).toHaveBeenLastCalledWith(false, null);
  });
});

describe("Angemeldet bleiben", () => {
  const gesperrt: Schutz = { ...mitSchutz, gesperrt: true, merken_moeglich: true, merken_bis: null };

  it("bietet den Schalter bei der Anmeldung an und erklärt, was er bedeutet", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...gesperrt, zweifaktor: true });
    vi.mocked(meldeAn).mockResolvedValue({ schutz: mitSchutz, notfallcode_benutzt: false });
    render(App);
    const schalter = (await screen.findByRole("switch", { name: /Auf diesem Gerät 30 Tage angemeldet bleiben/ })) as HTMLInputElement;
    expect(schalter.checked, "ab Werk aus").toBe(false);
    expect(screen.queryByTestId("merken-hinweis")).toBeNull();
    await fireEvent.click(schalter);
    const hinweis = screen.getByTestId("merken-hinweis").textContent ?? "";
    expect(hinweis).toContain("ohne Passwort und ohne Code");
    expect(hinweis).toContain("nicht auf dem Stick");

    await fireEvent.input(screen.getByLabelText("Passwort"), { target: { value: "ein langes Passwort" } });
    await fireEvent.input(screen.getByLabelText("Code aus der Authenticator-App"), { target: { value: "123456" } });
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, zweifaktor: true, merken_moeglich: true, merken_bis: 1_800_000_000 });
    await fireEvent.click(screen.getByRole("button", { name: "Anmelden" }));
    expect(meldeAn).toHaveBeenLastCalledWith("ein langes Passwort", "123456", true);
    expect(await screen.findByRole("navigation", { name: "Hauptmenü" })).toBeTruthy();
  });

  it("zeigt in den Einstellungen, bis wann das Gerät angemeldet bleibt, und beendet es auf Wunsch", async () => {
    // 1 800 000 000 Sekunden nach 1970 ist der 15. Januar 2027.
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, merken_moeglich: true, merken_bis: 1_800_000_000 });
    vi.mocked(beendeAngemeldetBleiben).mockResolvedValue({ ...mitSchutz, merken_moeglich: true, merken_bis: null });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherheit");
    expect(screen.getByTestId("merken-stand").textContent).toContain("bis zum 15. Januar 2027 angemeldet");
    await fireEvent.click(screen.getByRole("button", { name: "Angemeldet bleiben beenden" }));
    await waitFor(() => expect(beendeAngemeldetBleiben).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(screen.getByTestId("merken-stand").textContent).toContain("bleibt nicht angemeldet"));
    expect(screen.queryByRole("button", { name: "Angemeldet bleiben beenden" })).toBeNull();
    const erklaerung = screen.getByText(/Steckst du den Stick an einen anderen PC, fragt die App dort nach dem Passwort/).textContent ?? "";
    expect(erklaerung).toContain("beendet es nur für dieses Gerät");
    expect(erklaerung).not.toContain("auf allen Geräten");
  });

  it("warnt beim Entfernen des Schutzes vor unlesbaren älteren Sicherungen", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(mitSchutz);
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Sicherheit");
    expect(screen.getByText(/Sicherungen und Exporte, die verschlüsselt entstanden sind, gehören zu diesem Admin-Schutz/)).toBeTruthy();
  });
});

describe("Patch-Notes nach einem Update", () => {
  const neuigkeiten = { version: "9.9.9", name: "Winterausgabe", notizen: "## Neu\n- **Wiki**: Artikel anlegen\n\n## Behoben\n- Kleinigkeiten", veroeffentlicht: "2026-12-20T10:00:00Z" };

  it("zeigt gegliedert, was in der laufenden Version neu ist, und weist nach dem Update darauf hin", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue({ ...keinUpdate, eingespielt: true, neuigkeiten });
    await bereit();
    expect((await screen.findByTestId("notiz")).textContent).toContain("Was neu ist, steht unter Einstellungen › Über die App.");
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
    const kasten = screen.getByTestId("update-neuigkeiten") as HTMLDetailsElement;
    expect(kasten.open, "direkt nach dem Update ist der Kasten aufgeklappt").toBe(true);
    expect(within(kasten).getByText("Neu in Version 9.9.9: Winterausgabe")).toBeTruthy();
    const titel = within(kasten).getAllByRole("heading").map((t) => t.textContent);
    expect(titel).toEqual(["Neu", "Behoben"]);
    const punkte = within(kasten).getAllByRole("listitem");
    expect(punkte.map((p) => p.textContent)).toEqual(["Wiki: Artikel anlegen", "Kleinigkeiten"]);
    expect(punkte[0].querySelector("strong")?.textContent).toBe("Wiki");
  });

  it("bleibt später zugeklappt erreichbar", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue({ ...keinUpdate, neuigkeiten });
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
    expect((screen.getByTestId("update-neuigkeiten") as HTMLDetailsElement).open).toBe(false);
  });

  it("fehlt, wenn die Version nicht über ein Update kam", async () => {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
    expect(screen.queryByTestId("update-neuigkeiten")).toBeNull();
  });
});

describe("Aus Datei einspielen", () => {
  const exportdatei: Einspielvorschau = { datei: "Kaiserreich-Export-2026-12-14.zip", art: "export", erstellt: "2026-12-14T12:00:00Z", dateien: 24, umfang: 5 * 1024 * 1024, verschluesselt: false, bringt_schutz: false, fremder_schutz: false, medien: 0, medien_fehlen: 0, ersetzt_daten: true };
  const melde = (inhalt: unknown) =>
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === "einspielen").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt }));
  async function oeffne() {
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    await screen.findByRole("button", { name: "Datei wählen …" });
  }

  it("zeigt erst, was in der Datei steckt, und fragt vor dem Ersetzen zweimal", async () => {
    vi.mocked(waehleEinspieldatei).mockResolvedValueOnce(null).mockResolvedValue(exportdatei);
    vi.mocked(starteEinspielen).mockResolvedValue();
    vi.mocked(brecheEinspielenAb).mockResolvedValue();
    await oeffne();
    await fireEvent.click(screen.getByRole("button", { name: "Datei wählen …" }));
    await waitFor(() => expect(waehleEinspieldatei).toHaveBeenCalledTimes(1));
    expect(screen.queryByTestId("einspiel-vorschau"), "abgebrochene Auswahl ändert nichts").toBeNull();

    await fireEvent.click(screen.getByRole("button", { name: "Datei wählen …" }));
    const vorschau = (await screen.findByTestId("einspiel-vorschau")).textContent ?? "";
    expect(vorschau).toContain("Komplett-Export vom 14.12.2026");
    expect(vorschau).toContain("24 Dateien, 5,0 MB.");
    expect(vorschau).toContain("Kaiserreich-Export-2026-12-14.zip");
    expect(vorschau).toContain("Alle Texte und Einstellungen in diesem Datenordner werden durch den Stand der Datei ersetzt.");

    await fireEvent.click(screen.getByRole("button", { name: "Jetzt einspielen" }));
    expect(starteEinspielen, "der erste Klick fragt nur nach").not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt einspielen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich einspielen" }));
    expect(starteEinspielen).toHaveBeenCalledTimes(1);

    expect((await screen.findByTestId("einspiel-lauf")).textContent).toContain("Schritt 1 von 3: Die Datei wird ganz gelesen und geprüft (0 %).");
    melde({ phase: "pruefen", fertig: 1024 * 1024, gesamt: 4 * 1024 * 1024, laeuft: true, fehler: null, abgebrochen: false });
    await waitFor(() => expect(screen.getByTestId("einspiel-lauf").textContent).toContain("(25 %)"));
    await fireEvent.click(screen.getByRole("button", { name: "Einspielen abbrechen" }));
    expect(brecheEinspielenAb).toHaveBeenCalledTimes(1);
    melde({ phase: "sichern", fertig: 0, gesamt: 0, laeuft: true, fehler: null, abgebrochen: false });
    await waitFor(() => expect(screen.getByTestId("einspiel-lauf").textContent).toContain("Schritt 2 von 3: Der jetzige Stand wird gesichert."));
    expect(screen.queryByRole("button", { name: "Einspielen abbrechen" }), "nach der Prüfung gibt es kein Abbrechen mehr").toBeNull();
    melde({ phase: "entpacken", fertig: 2, gesamt: 4, laeuft: true, fehler: null, abgebrochen: false });
    await waitFor(() => expect(screen.getByTestId("einspiel-lauf").textContent).toContain("Schritt 3 von 3: Die Daten werden eingespielt (50 %)."));
  });

  it("meldet Abbruch und Fehler und lässt eine fremd verschlüsselte Datei nicht zu", async () => {
    vi.mocked(waehleEinspieldatei).mockResolvedValue({ ...exportdatei, ersetzt_daten: false, bringt_schutz: true, verschluesselt: true });
    vi.mocked(starteEinspielen).mockResolvedValue();
    await oeffne();
    await fireEvent.click(screen.getByRole("button", { name: "Datei wählen …" }));
    expect((await screen.findByTestId("einspiel-vorschau")).textContent).toContain("Die Datei bringt ihren Admin-Schutz mit.");
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt einspielen" }));
    expect(starteEinspielen, "wo nichts ersetzt wird, reicht ein Klick").toHaveBeenCalledTimes(1);
    melde({ phase: "", fertig: 0, gesamt: 0, laeuft: false, fehler: null, abgebrochen: true });
    expect(await screen.findByText("Das Einspielen wurde abgebrochen. Es wurde nichts verändert.")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt einspielen" }));
    melde({ phase: "", fertig: 0, gesamt: 0, laeuft: false, fehler: "„Welt/film.mp4“ ist beschädigt.", abgebrochen: false });
    expect(await screen.findByText(/ist beschädigt/)).toBeTruthy();

    vi.mocked(waehleEinspieldatei).mockResolvedValue({ ...exportdatei, fremder_schutz: true, verschluesselt: true });
    await fireEvent.click(screen.getByRole("button", { name: "Andere Datei wählen …" }));
    await waitFor(() => expect(screen.getByTestId("einspiel-vorschau").textContent).toContain("mit einem anderen Admin-Schutz verschlüsselt"));
    expect(screen.queryByRole("button", { name: "Jetzt einspielen" })).toBeNull();

    vi.mocked(waehleEinspieldatei).mockRejectedValue({ art: "kein_einspielbares", meldung: "Diese Datei ist weder ein Komplett-Export noch eine Sicherung von Kaiserreich." });
    await fireEvent.click(screen.getByRole("button", { name: "Andere Datei wählen …" }));
    expect(await screen.findByText(/weder ein Komplett-Export noch eine Sicherung/)).toBeTruthy();
    expect(screen.queryByTestId("einspiel-vorschau")).toBeNull();
  });

  it("sagt bei einer Sicherung, ob ihre Bilder und Videos mitkommen", async () => {
    const sicherung: Einspielvorschau = { ...exportdatei, datei: "2026-12-14_12-00-00-hand.zip", art: "sicherung", medien: 12, medien_fehlen: 0 };
    vi.mocked(waehleEinspieldatei).mockResolvedValueOnce(sicherung).mockResolvedValue({ ...sicherung, medien_fehlen: 5 });
    await oeffne();
    await fireEvent.click(screen.getByRole("button", { name: "Datei wählen …" }));
    const text = (await screen.findByTestId("einspiel-vorschau")).textContent ?? "";
    expect(text).toContain("Sicherung vom 14.12.2026");
    expect(text).toContain("Die 12 Bilder, Musikstücke und Videos dazu liegen im Ordner „medien“ daneben und kommen mit.");
    await fireEvent.click(screen.getByRole("button", { name: "Andere Datei wählen …" }));
    await waitFor(() => expect(screen.getByTestId("einspiel-vorschau").textContent).toContain("5 davon liegen nicht neben der Datei"));
  });

  it("meldet nach dem Neubeginn einmal, was eingespielt wurde", async () => {
    vi.mocked(holeEinspielergebnis).mockResolvedValueOnce({ art: "export", dateien: 24, medien: 0, medien_fehlen: 0, vorher: "F:\\Sicherungen\\daten-abc\\2026-12-14-vorher.zip" });
    await bereit();
    const notiz = (await screen.findByTestId("notiz")).textContent ?? "";
    expect(notiz).toContain("Der Export ist eingespielt: 24 Dateien.");
    expect(notiz).toContain("Der Stand von vorher liegt als Sicherung hier: F:\\Sicherungen\\daten-abc\\2026-12-14-vorher.zip");
  });

  it("steht auch im Einrichtungsassistenten beim Datenordner", async () => {
    vi.mocked(ladeBedienung).mockResolvedValue({ ...bedienung, allgemein: { eingerichtet: false } });
    vi.mocked(waehleEinspieldatei).mockResolvedValue({ ...exportdatei, ersetzt_daten: false });
    render(App);
    const assistent = within(await screen.findByRole("dialog", { name: "Kaiserreich einrichten" }));
    // Schritt 15: Bei leerem Wiki kommt „Wiki laden“ gleich nach dem Datenordner.
    await fireEvent.click(await assistent.findByRole("button", { name: "Neu einrichten" }));
    await fireEvent.click(assistent.getByRole("button", { name: /^Klein/ }));
    await waitFor(() => expect(assistent.getByTestId("einrichtung-schritt").textContent).toBe("Schritt 1 von 6: Datenordner"));
    await fireEvent.click(assistent.getByRole("button", { name: "Weiter" }));
    expect(await assistent.findByText("Daten von einem anderen Gerät mitbringen")).toBeTruthy();
    await fireEvent.click(assistent.getByRole("button", { name: "Datei wählen …" }));
    expect((await assistent.findByTestId("einspiel-vorschau")).textContent).toContain("Komplett-Export");
    expect(assistent.getByRole("button", { name: "Jetzt einspielen" })).toBeTruthy();
  });
});

describe("Debug-Menü", () => {
  const melde = (ereignis: string, inhalt: unknown) =>
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === ereignis).forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt }));
  const neu = (minuten: number) => new Date(Date.now() + minuten * 60_000).toISOString();
  async function oeffne(reiter?: string) {
    await bereit();
    await druecke("D", { ctrlKey: true, shiftKey: true });
    await screen.findByRole("tablist", { name: "Bereiche des Debug-Menüs" });
    if (reiter) await fireEvent.click(screen.getByRole("tab", { name: reiter }));
  }

  it("geht mit Strg+Umschalt+D auf und hat fünf Reiter", async () => {
    await oeffne();
    const reiter = within(screen.getByRole("tablist", { name: "Bereiche des Debug-Menüs" })).getAllByRole("tab");
    expect(reiter.map((r) => r.textContent?.trim())).toEqual(["Fehler", "Fehlerbericht erstellen", "Datenprüfung", "Werkzeuge", "System"]);
    expect(reiter[0].getAttribute("aria-selected")).toBe("true");
  });

  it("zeigt einen neuen Fehler mit Zeit, Quelle und Text und weist unten rechts darauf hin", async () => {
    await bereit();
    const eintrag = { zeit: neu(1), version: "9.9.9", quelle: "kern" as const, meldung: "Testfehler: Datei fehlt", details: "probe.md", anzahl: 1 };
    vi.mocked(ladeFehlerbericht).mockResolvedValue({ ...leererBericht, eintraege: [eintrag], gesehen_bis: null });
    melde("fehlerbericht", null);
    const hinweis = await screen.findByTestId("fehler-hinweis");
    expect(hinweis.textContent).toContain("Gerade ist ein Fehler aufgetreten.");

    vi.mocked(merkeFehlerberichtGesehen).mockResolvedValue({ ...leererBericht, eintraege: [eintrag], gesehen_bis: null });
    await fireEvent.click(within(hinweis).getByRole("button", { name: "Ansehen" }));
    const zeile = within(await screen.findByRole("list", { name: "Einträge des Fehlerberichts" })).getAllByRole("listitem")[0];
    expect(zeile.textContent).toContain("Neu");
    expect(zeile.textContent).toContain("Kern");
    expect(zeile.textContent).toContain("Testfehler: Datei fehlt");
    expect(zeile.textContent).toMatch(/\d{2}\.\d{2}\.\d{4}/);
    await waitFor(() => expect(screen.queryByTestId("fehler-hinweis"), "angesehen ist angesehen").toBeNull());
  });

  it("weist nicht auf Fehler hin, wenn der Hinweis aus ist, und nie auf Protokolleinträge", async () => {
    await oeffne();
    const schalter = screen.getByRole("switch", { name: /Unten rechts auf neue Fehler hinweisen/ }) as HTMLInputElement;
    expect(schalter.checked).toBe(true);
    await fireEvent.click(schalter);
    expect(setzeFehlerhinweis).toHaveBeenCalledWith(false);
    await fireEvent.click(screen.getByRole("button", { name: "App-Design" }));
    vi.mocked(ladeFehlerbericht).mockResolvedValue({ ...leererBericht, eintraege: [{ zeit: neu(1), version: "9.9.9", quelle: "kern", meldung: "aus", anzahl: 1 }] });
    melde("fehlerbericht", null);
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.queryByTestId("fehler-hinweis"), "ausgeschaltet: kein Hinweis").toBeNull();

    melde("allgemein", { ...bedienung.allgemein, fehlerhinweis: true });
    vi.mocked(ladeFehlerbericht).mockResolvedValue({ ...leererBericht, eintraege: [{ zeit: neu(2), version: "9.9.9", quelle: "protokoll", meldung: "wiki_suche brauchte 900 ms", anzahl: 1 }] });
    melde("fehlerbericht", null);
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.queryByTestId("fehler-hinweis"), "Protokoll ist kein Fehler").toBeNull();
  });

  it("schaltet das ausführliche Protokoll nur für diese Sitzung ein", async () => {
    await oeffne();
    const schalter = () => screen.getByRole("switch", { name: /Ausführliches Protokoll für diese Sitzung/ }) as HTMLInputElement;
    expect(schalter().checked).toBe(false);
    await fireEvent.click(schalter());
    expect(setzeProtokoll).toHaveBeenCalledWith(true);
    await waitFor(() => expect(schalter().checked).toBe(true));
    cleanup();
    await oeffne();
    expect(schalter().checked, "nach einem Neustart ist es wieder aus").toBe(false);
  });

  it("zeigt den Inhalt des Fehlerberichts, bevor er als Zip gespeichert wird", async () => {
    vi.mocked(ladeBerichtsvorschau).mockResolvedValue([
      { name: "system.txt", inhalt: "Kaiserreich 9.9.9\nWindows 11" },
      { name: "einstellungen.toml", inhalt: "[schutz]\nhash = \"(entfernt)\"" },
    ]);
    vi.mocked(speichereBerichtZip).mockResolvedValue("C:\\Users\\linus\\Desktop\\Kaiserreich-Fehlerbericht.zip");
    await oeffne("Fehlerbericht erstellen");
    const speichern = screen.getByRole("button", { name: "Als Zip speichern …" }) as HTMLButtonElement;
    expect(speichern.disabled, "erst ansehen, dann speichern").toBe(true);
    await fireEvent.click(screen.getByRole("button", { name: "Inhalt ansehen" }));
    const liste = within(await screen.findByRole("list", { name: "Inhalt des Fehlerberichts" }));
    expect(liste.getByText("system.txt")).toBeTruthy();
    expect(liste.getByText(/\(entfernt\)/)).toBeTruthy();
    await fireEvent.click(speichern);
    expect(await screen.findByText(/Der Fehlerbericht liegt jetzt hier: .*Kaiserreich-Fehlerbericht\.zip/)).toBeTruthy();
  });

  it("prüft die Daten nur auf Knopfdruck und öffnet einen Fund in einem neuen Tab", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(pruefeWiki).mockResolvedValue({
      artikel: 12,
      funde: [
        { art: "kaputter_verweis", kennung: "kurt00001", titel: "Kurt", stammbaum: false, text: "Verweis auf „fehlt0001“ führt ins Leere.", datei: "Personen/Kurt.md" },
        { art: "stammbaum", kennung: "baum00001", titel: "Haus Algavia", stammbaum: true, text: "Person garv kommt doppelt vor.", datei: null },
        { art: "unlesbar", kennung: null, titel: "Kaputt.md", stammbaum: false, text: "Die Datei lässt sich nicht lesen.", datei: "Kaputt/Kaputt.md" },
        { art: "platzhalter_sichtbar", kennung: "baum00002", titel: "Haus Nord", stammbaum: true, text: "Spieler können diesen Platzhalter sehen: „Mutter“.", datei: null },
      ],
    });
    await oeffne("Datenprüfung");
    expect(pruefeWiki, "die Prüfung läuft nicht von selbst").not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Prüfung starten" }));
    expect((await screen.findByTestId("pruefung-ergebnis")).textContent).toContain("12 Artikel geprüft, 4 Funde.");
    expect(pruefeWiki).toHaveBeenCalledWith(welt.id);
    expect(screen.getByRole("region", { name: "Verweise ins Leere" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Reparieren/ }), "nur ein Bericht, kein Reparieren").toBeNull();
    // Nur die Tabs der Arbeitsfläche, nicht die Reiter des Debug-Menüs.
    const arbeitstabs = () => screen.getAllByRole("tab").filter((t) => !t.closest('[role="tablist"][aria-label="Bereiche des Debug-Menüs"]'));
    const vorher = arbeitstabs().length;
    await fireEvent.click(screen.getByRole("button", { name: "Kurt" }));
    await waitFor(() => expect(arbeitstabs().length).toBe(vorher + 1));
    await fireEvent.click(screen.getByRole("tab", { name: "Einstellungen" }));
    await fireEvent.click(await screen.findByRole("button", { name: "Haus Algavia (Stammbaum)" }));
    await waitFor(() => expect(arbeitstabs().length).toBe(vorher + 2));
    await fireEvent.click(screen.getByRole("tab", { name: "Einstellungen" }));
    expect(await screen.findByRole("region", { name: "Platzhalter, die Spieler sehen" })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Haus Nord (Stammbaum)" }));
    await waitFor(() => expect(arbeitstabs().length).toBe(vorher + 3));
  });

  it("baut den Suchindex neu und erneuert die verkleinerten Bilder", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(baueSuchindexNeu).mockResolvedValue(1534);
    vi.mocked(erneuereVorschaubilder).mockResolvedValue(7);
    await oeffne("Werkzeuge");
    await fireEvent.click(screen.getByRole("button", { name: "Suchindex neu aufbauen" }));
    expect(await screen.findByText("Der Suchindex ist neu aufgebaut, mit 1534 Artikeln. Kein Artikel wurde verändert.")).toBeTruthy();
    expect(baueSuchindexNeu).toHaveBeenCalledWith(welt.id);
    await fireEvent.click(screen.getByRole("button", { name: "Verkleinerte Bilder neu erzeugen" }));
    expect(await screen.findByText("7 verkleinerte Bilder entstehen beim nächsten Ansehen neu.")).toBeTruthy();
  });

  it("zeigt Version, Datenordner, freien Speicher und die Sitzung", async () => {
    vi.mocked(ladeSystemangaben).mockResolvedValue({
      app: "Kaiserreich",
      version: "9.9.9",
      formatversion: 1,
      betriebssystem: "Windows 11 Home 24H2 (Build 26100)",
      datenordner: "D:\\Datenordner Kaiserreich",
      ortsart: "selbst gewählt",
      frei_bytes: 5 * 1024 ** 3,
      ordner: [{ name: "welten", bytes: 2048, dateien: 3 }],
      sitzung_sekunden: 600,
    });
    await oeffne("System");
    const angaben = await screen.findByTestId("systemangaben");
    expect(angaben.textContent).toContain("Kaiserreich 9.9.9");
    expect(angaben.textContent).toContain("Windows 11 Home 24H2");
    expect(angaben.textContent).toContain("5 GB");
    expect(angaben.textContent).toContain("10 Min.");
    expect(within(screen.getByRole("list", { name: "Größen der Ordner" })).getByText("2 KB, 3 Dateien")).toBeTruthy();
  });
});

it("öffnet mit einem Klick auf den Feedback-Hinweis die Liste (0.4.3)", async () => {
  await bereit();
  vi.mocked(hoere).mock.calls.filter((c) => c[0] === "feedback").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt: { namen: ["Ben"], neu: 1 } }));
  const notiz = within(await screen.findByTestId("notiz"));
  expect(notiz.getByText("Neues Feedback von Ben.")).toBeTruthy();
  await fireEvent.click(notiz.getByRole("button", { name: "Postfach öffnen" }));
  await waitFor(() => expect(tabs()).toContain("Postfach"));
  expect(screen.queryByTestId("notiz")).toBeNull();
});

it("hält mit „Nicht stören“ Meldungen über Spieler zurück und nennt sie danach (0.5.6)", async () => {
  vi.mocked(setzeNichtStoeren).mockImplementation(async (an) => ({ eingerichtet: true, nicht_stoeren: an }));
  await bereit();
  const feedback = (neu: number) =>
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === "feedback").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt: { namen: ["Ben"], kommentare: ["Ben"], neu } }));
  await druecke(",", { ctrlKey: true });
  await kategorie("Spieler");
  await fireEvent.click(screen.getByRole("switch", { name: /Nicht stören/ }));
  expect(setzeNichtStoeren).toHaveBeenLastCalledWith(true);
  feedback(1);
  await new Promise((r) => setTimeout(r, 20));
  expect(screen.queryByTestId("notiz")).toBeNull();
  vi.mocked(ladePostfach).mockResolvedValue({ feedback: [], notizen: [], kommentare: [{ id: "k1", name: "Ben", text: "Hallo", zeit: 1, stand: "wartet", gelesen: false }] } as never);
  await fireEvent.click(screen.getByRole("button", { name: "Nicht stören ausschalten" }));
  expect((await screen.findByTestId("notiz")).textContent).toContain("Im Postfach liegt etwas Neues.");
  feedback(2);
  await waitFor(() => expect(screen.getByTestId("notiz").textContent).toContain("Neues Feedback von Ben."));
});

describe("Updates", () => {
  const angebot = { version: "10.0.0", name: "Winterausgabe", notizen: "- Neu: Wiki\n- Behoben: Kleinigkeiten", seite: "https://github.com/MisterLinus/kaiserreich/releases/tag/v10.0.0", groesse: 8 * 1024 * 1024, veroeffentlicht: "2026-12-20T10:00:00Z" };
  const mitUpdate: Updatestand = { ...keinUpdate, geprueft: "2026-12-21T08:00:00Z", angebot };
  const melde = (ereignis: string, inhalt: unknown) =>
    vi.mocked(hoere).mock.calls.filter((c) => c[0] === ereignis).forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt }));
  async function oeffne() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
  }

  it("meldet eine neue Version unten rechts und lässt sich auf später vertagen", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue(mitUpdate);
    render(App);
    const hinweis = await screen.findByTestId("update-hinweis");
    expect(hinweis.textContent).toContain("Version 10.0.0 ist da.");
    expect(hinweis.textContent).toContain("Du nutzt Version 9.9.9.");
    await fireEvent.click(within(hinweis).getByRole("button", { name: "Später" }));
    expect(screen.queryByTestId("update-hinweis")).toBeNull();
    // Dieselbe Version meldet sich in diesem Lauf nicht noch einmal, eine neuere schon.
    melde("update", mitUpdate);
    await Promise.resolve();
    expect(screen.queryByTestId("update-hinweis")).toBeNull();
    melde("update", { ...mitUpdate, angebot: { ...angebot, version: "10.0.1" } });
    expect((await screen.findByTestId("update-hinweis")).textContent).toContain("Version 10.0.1 ist da.");
  });

  it("führt vom Hinweis zu den Einzelheiten und spielt das Update ein", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue(mitUpdate);
    vi.mocked(spieleUpdateEin).mockResolvedValue();
    vi.mocked(brecheUpdateAb).mockResolvedValue();
    render(App);
    await fireEvent.click(within(await screen.findByTestId("update-hinweis")).getByRole("button", { name: "Ansehen" }));
    const nav = within(await screen.findByRole("navigation", { name: "Kategorien der Einstellungen" }));
    expect(nav.getByRole("button", { name: "Über die App" }).getAttribute("aria-current")).toBe("page");
    expect(screen.queryByTestId("update-hinweis"), "wer nachsieht, braucht den Hinweis nicht mehr").toBeNull();
    expect(screen.getByTestId("update-version").textContent).toBe("Du nutzt Version 9.9.9.");
    const karte = screen.getByTestId("update-angebot").textContent ?? "";
    expect(karte).toContain("Version 10.0.0 ist da.");
    expect(karte).toContain("Veröffentlicht am 20. Dezember 2026.");
    expect(karte).toContain("Größe: 8,0 MB.");
    const notizen = within(within(screen.getByTestId("update-angebot")).getByTestId("patchnotes"));
    expect(notizen.getAllByRole("listitem").map((p) => p.textContent), "aus den Zeilen wird eine richtige Liste").toEqual(["Neu: Wiki", "Behoben: Kleinigkeiten"]);
    expect(screen.getByText(/Die App sichert zuerst deine Daten/)).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Jetzt aktualisieren" }));
    await waitFor(() => expect(spieleUpdateEin).toHaveBeenCalledTimes(1));
    expect((await screen.findByTestId("update-lauf")).textContent).toContain("Schritt 1 von 3: Deine Daten werden gesichert.");
    expect(screen.queryByRole("button", { name: "Jetzt aktualisieren" })).toBeNull();
    melde("updatelauf", { phase: "laden", fertig: 2 * 1024 * 1024, gesamt: 8 * 1024 * 1024, laeuft: true, fehler: null, abgebrochen: false });
    await waitFor(() => expect(screen.getByTestId("update-lauf").textContent).toContain("Schritt 2 von 3: Die neue Version wird geladen und geprüft (25 %)."));
    expect((screen.getByRole("progressbar", { name: "Fortschritt des Updates" }) as HTMLProgressElement).value).toBe(25);
    await fireEvent.click(screen.getByRole("button", { name: "Update abbrechen" }));
    expect(brecheUpdateAb).toHaveBeenCalledTimes(1);
    melde("updatelauf", { phase: "austausch", fertig: 0, gesamt: 0, laeuft: true, fehler: null, abgebrochen: false });
    await waitFor(() => expect(screen.getByTestId("update-lauf").textContent).toContain("Schritt 3 von 3"));
    expect(screen.queryByRole("button", { name: "Update abbrechen" }), "beim Austausch gibt es kein Zurück mehr").toBeNull();
  });

  it("zeigt, warum ein Update nicht geklappt hat, und lässt es neu versuchen", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue(mitUpdate);
    vi.mocked(spieleUpdateEin).mockClear().mockResolvedValue();
    await oeffne();
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt aktualisieren" }));
    await waitFor(() => expect(spieleUpdateEin).toHaveBeenCalledTimes(1));
    melde("updatelauf", { phase: "", fertig: 0, gesamt: 0, laeuft: false, fehler: "Das Update hat nicht geklappt: Die Prüfsumme der geladenen Datei stimmt nicht. Sie wurde verworfen.", abgebrochen: false });
    expect(await screen.findByText(/Die Prüfsumme der geladenen Datei stimmt nicht/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Jetzt aktualisieren" })).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Jetzt aktualisieren" }));
    await waitFor(() => expect(spieleUpdateEin).toHaveBeenCalledTimes(2));
    melde("updatelauf", { phase: "", fertig: 0, gesamt: 0, laeuft: false, fehler: null, abgebrochen: true });
    expect(await screen.findByText(/Das Update wurde abgebrochen. Es wurde nichts verändert./)).toBeTruthy();

    vi.mocked(spieleUpdateEin).mockRejectedValue({ art: "export_laeuft", meldung: "Es läuft bereits ein Export." });
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt aktualisieren" }));
    expect(await screen.findByText(/Es läuft bereits ein Export/)).toBeTruthy();
  });

  it("sucht auf Knopfdruck und sagt, wenn alles aktuell ist oder GitHub nicht antwortet", async () => {
    vi.mocked(pruefeUpdate)
      .mockResolvedValueOnce({ ...keinUpdate, geprueft: "2026-12-21T08:00:00Z" })
      .mockResolvedValueOnce({ ...keinUpdate, geprueft: "2026-12-21T08:05:00Z", fehler: "GitHub ist gerade nicht erreichbar: Es gibt keine Verbindung ins Internet." })
      .mockResolvedValue(mitUpdate);
    await oeffne();
    expect(screen.queryByTestId("update-hinweis"), "ohne neue Version kein Hinweis").toBeNull();
    expect(screen.getByTestId("update-geprueft").textContent?.trim()).toBe("Seit dem Start der App wurde noch nicht nachgesehen.");
    const suche = () => screen.getByRole("button", { name: "Jetzt nach Updates suchen" });
    await fireEvent.click(suche());
    expect(await screen.findByText("Du hast die neueste Version.")).toBeTruthy();
    expect(screen.getByTestId("update-geprueft").textContent).toMatch(/Zuletzt nachgesehen: 21\.12\.2026.* Es gibt keine neuere Version\./);

    await fireEvent.click(suche());
    expect(await screen.findByText(/GitHub ist gerade nicht erreichbar/)).toBeTruthy();
    expect(screen.queryByText("Du hast die neueste Version.")).toBeNull();

    await fireEvent.click(suche());
    expect((await screen.findByTestId("update-angebot")).textContent).toContain("Version 10.0.0 ist da.");
  });

  it("schaltet die Suche beim Start ab und sagt, was dabei übertragen wird", async () => {
    vi.mocked(stelleUpdateEin).mockImplementation(async (an) => ({ ...keinUpdate, beim_start: an }));
    await oeffne();
    const schalter = screen.getByRole("switch", { name: /Beim Start nach Updates suchen/ }) as HTMLInputElement;
    expect(schalter.checked).toBe(true);
    await fireEvent.click(schalter);
    expect(stelleUpdateEin).toHaveBeenCalledWith(false);
    await waitFor(() => expect((screen.getByRole("switch", { name: /Beim Start nach Updates suchen/ }) as HTMLInputElement).checked).toBe(false));
    expect(screen.getByText(/Dabei wird nichts über dich oder deine Welten\s+übertragen/)).toBeTruthy();
  });

  it("sagt nach dem Neustart, dass das Update eingespielt ist", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue({ ...keinUpdate, eingespielt: true });
    render(App);
    expect((await screen.findByTestId("notiz")).textContent).toContain("Kaiserreich wurde auf Version 9.9.9 aktualisiert.");
  });

  it("bietet in einer Fassung, die sich nicht selbst austauscht, nur den Weg von Hand", async () => {
    vi.mocked(ladeUpdate).mockResolvedValue({ ...mitUpdate, moeglich: false });
    await oeffne();
    expect(screen.getByText(/Diese Fassung der App tauscht sich nicht selbst aus/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Jetzt aktualisieren" })).toBeNull();
  });

  it("zeigt gesperrt keinen Hinweis", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, gesperrt: true });
    vi.mocked(ladeUpdate).mockResolvedValue(mitUpdate);
    render(App);
    await screen.findByRole("heading", { name: "Anmelden" });
    expect(ladeUpdate).not.toHaveBeenCalled();
    expect(screen.queryByTestId("update-hinweis")).toBeNull();
  });
});

describe("Fehlerbericht", () => {
  const voll: Fehlerberichtstand = {
    ...leererBericht,
    eintraege: [
      { zeit: "2026-12-14T17:30:00Z", version: "9.9.9", quelle: "absturz", meldung: "Die App ist abgestürzt: Index außerhalb", details: "Stelle: kern/src/archiv.rs:12\nFaden: main", anzahl: 1 },
      { zeit: "2026-12-14T16:00:00Z", version: "9.9.9", quelle: "kern", meldung: "Die Sicherung hat nicht geklappt.", details: "Zugriff verweigert", anzahl: 3 },
      { zeit: "2026-12-13T10:00:00Z", version: "9.9.8", quelle: "oberflaeche", meldung: "TypeError: x ist nicht definiert", anzahl: 1 },
    ],
  };
  async function oeffne() {
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
  }

  it("ist leer, solange nichts schiefging, und sagt, dass nichts das Gerät verlässt", async () => {
    await oeffne();
    expect(await screen.findByTestId("bericht-leer")).toBeTruthy();
    expect(screen.getByText(/Der Bericht bleibt auf diesem Gerät und geht nie von selbst ins Internet/)).toBeTruthy();
    expect((screen.getByRole("button", { name: "Als Textdatei speichern …" }) as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByText("E:\\Kaiserreich-Daten\\.app\\fehlerbericht.jsonl")).toBeTruthy();
    expect(merkeFehlerberichtGesehen).toHaveBeenCalled();
  });

  it("listet die Einträge mit Quelle, Zeit, Version und Einzelheiten", async () => {
    vi.mocked(merkeFehlerberichtGesehen).mockResolvedValue(voll);
    await oeffne();
    expect((await screen.findByTestId("bericht-anzahl")).textContent).toContain("3 Einträge");
    const zeilen = within(screen.getByRole("list", { name: "Einträge des Fehlerberichts" })).getAllByRole("listitem");
    expect(zeilen).toHaveLength(3);
    expect(zeilen[0].textContent).toContain("Absturz");
    expect(zeilen[0].textContent).toContain("Die App ist abgestürzt: Index außerhalb");
    expect(zeilen[0].textContent).toContain("kern/src/archiv.rs:12");
    expect(zeilen[1].textContent).toMatch(/Kern.*14\.12\.2026.*Version 9\.9\.9, 3 Mal/);
    expect(zeilen[2].textContent).toContain("Oberfläche");
    expect(within(zeilen[2]).queryByText("Einzelheiten"), "ohne Einzelheiten kein Aufklapper").toBeNull();
  });

  it("speichert, kopiert und leert erst nach Rückfrage", async () => {
    vi.mocked(merkeFehlerberichtGesehen).mockResolvedValue(voll);
    vi.mocked(speichereFehlerbericht).mockResolvedValueOnce(null).mockResolvedValue("C:\\Users\\linus\\Desktop\\Kaiserreich-Fehlerbericht.txt");
    vi.mocked(ladeFehlerberichtText).mockResolvedValue("Fehlerbericht von Kaiserreich 9.9.9\n…");
    vi.mocked(leereFehlerbericht).mockResolvedValue(leererBericht);
    const schreibe = vi.fn(async () => {});
    Object.defineProperty(navigator, "clipboard", { value: { writeText: schreibe }, configurable: true });
    await oeffne();
    await screen.findByTestId("bericht-anzahl");

    await fireEvent.click(screen.getByRole("button", { name: "Als Textdatei speichern …" }));
    await waitFor(() => expect(speichereFehlerbericht).toHaveBeenCalledTimes(1));
    expect(screen.queryByText(/Der Bericht liegt jetzt hier/), "abgebrochen: keine Meldung").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Als Textdatei speichern …" }));
    expect(await screen.findByText(/Der Bericht liegt jetzt hier: C:\\Users\\linus\\Desktop\\Kaiserreich-Fehlerbericht.txt/)).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "In die Zwischenablage kopieren" }));
    await waitFor(() => expect(schreibe).toHaveBeenCalledWith("Fehlerbericht von Kaiserreich 9.9.9\n…"));
    expect(await screen.findByText("Der Bericht liegt in der Zwischenablage.")).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Bericht leeren" }));
    expect(leereFehlerbericht).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    expect(screen.queryByRole("button", { name: "Wirklich leeren" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Bericht leeren" }));
    await fireEvent.click(screen.getByRole("button", { name: "Wirklich leeren" }));
    expect(await screen.findByTestId("bericht-leer")).toBeTruthy();
    expect(leereFehlerbericht).toHaveBeenCalledTimes(1);
  });

  it("weist nach einem Absturz beim nächsten Start darauf hin", async () => {
    vi.mocked(ladeFehlerbericht).mockResolvedValue({ ...voll, neue_abstuerze: 1 });
    vi.mocked(merkeFehlerberichtGesehen).mockResolvedValue(voll);
    render(App);
    const hinweis = await screen.findByTestId("absturz-hinweis");
    expect(hinweis.textContent).toContain("Die App wurde beim letzten Mal unerwartet beendet.");
    await fireEvent.click(within(hinweis).getByRole("button", { name: "Fehlerbericht ansehen" }));
    const nav = within(await screen.findByRole("navigation", { name: "Kategorien der Einstellungen" }));
    expect(nav.getByRole("button", { name: "Über die App" }).getAttribute("aria-current"), "der Fehlerbericht steht im Debug-Menü").toBe("page");
    expect(screen.getByRole("heading", { level: 2, name: "Fehlerbericht" })).toBeTruthy();
    await waitFor(() => expect(screen.queryByTestId("absturz-hinweis"), "angesehen ist angesehen").toBeNull());
    expect(merkeFehlerberichtGesehen).toHaveBeenCalled();
  });

  // Fehlerbericht vom 17.12.2026, Fehler 3: ein Tastendruck ohne Taste, etwa aus einer Vorschlagsliste.
  it("übergeht einen Tastendruck ohne Taste, ohne Fehler", async () => {
    await bereit();
    window.dispatchEvent(new KeyboardEvent("keydown"));
    window.dispatchEvent(Object.assign(new Event("keydown"), { ctrlKey: true }));
    await new Promise((r) => setTimeout(r, 20));
    expect(meldeFehler).not.toHaveBeenCalled();
  });

  it("hält Fehler der Oberfläche fest, aber keine Absagen des Kerns", async () => {
    await bereit();
    const fehler = new Error("x ist nicht definiert");
    // Ein Hinweis des Browsers zur Größenmessung ist kein Fehler der App.
    window.dispatchEvent(new ErrorEvent("error", { message: "ResizeObserver loop completed with undelivered notifications." }));
    window.dispatchEvent(new ErrorEvent("error", { message: "Uncaught Error: x ist nicht definiert", error: fehler }));
    await waitFor(() => expect(meldeFehler).toHaveBeenCalledTimes(1));
    expect(vi.mocked(meldeFehler).mock.calls[0][0]).toBe("Uncaught Error: x ist nicht definiert");
    expect(vi.mocked(meldeFehler).mock.calls[0][1]).toContain("x ist nicht definiert");

    const absage = (grund: unknown) => {
      const ereignis = new Event("unhandledrejection") as Event & { reason?: unknown };
      ereignis.reason = grund;
      window.dispatchEvent(ereignis);
    };
    absage({ art: "falsches_passwort", meldung: "Das Passwort stimmt nicht." });
    absage(new TypeError("Laden fehlgeschlagen"));
    await waitFor(() => expect(meldeFehler).toHaveBeenCalledTimes(2));
    expect(vi.mocked(meldeFehler).mock.calls[1][0]).toBe("Laden fehlgeschlagen");
  });
});

describe("Nutzungszeit", () => {
  const nutzung: Nutzungsstand = {
    gesamt: 3 * 3600 + 12 * 60 + 5,
    heute: 45 * 60,
    sitzung: 30,
    seit: "2026-12-01",
    tage: [
      { tag: "2026-12-14", sekunden: 45 * 60 },
      { tag: "2026-12-13", sekunden: 90 * 60 },
    ],
    bereiche: [
      { id: "abcdefgh12345", name: "World of Empire", sekunden: 2 * 3600 },
      { id: "geloescht0001", name: null, sekunden: 600 },
    ],
    sitzungen: [{ beginn: "2026-12-14T17:00:00Z", sekunden: 30 }],
  };

  it("zeigt gesamt, heute, je Arbeitsbereich, je Tag und je Sitzung", async () => {
    vi.mocked(ladeNutzung).mockResolvedValue(nutzung);
    await bereit();
    await druecke(",", { ctrlKey: true });
    await kategorie("Über die App");
    expect((await screen.findByTestId("nutzung-gesamt")).textContent).toBe("3 Std. 12 Min.");
    expect(screen.getByTestId("nutzung-heute").textContent).toBe("45 Min.");
    expect(screen.getByTestId("nutzung-sitzung").textContent).toBe("unter 1 Min.");
    expect(screen.getByText(/Gezählt wird seit .*01\.12\.2026/)).toBeTruthy();
    const bereiche = within(screen.getByTestId("nutzung-bereiche")).getAllByRole("row").map((r) => r.textContent?.replace(/\s+/g, " ").trim());
    expect(bereiche).toEqual(["World of Empire2 Std. 0 Min.", "Gelöschter Arbeitsbereich10 Min."]);
    const tage = within(screen.getByTestId("nutzung-tage")).getAllByRole("row");
    expect(tage[0].textContent).toMatch(/14\.12\.2026.*45 Min\./);
    expect(tage[1].textContent).toMatch(/13\.12\.2026.*1 Std\. 30 Min\./);
    expect(within(screen.getByTestId("nutzung-sitzungen")).getAllByRole("row")).toHaveLength(1);
    expect(screen.getByText(/Leerlauf wird nicht abgezogen/)).toBeTruthy();

    vi.mocked(ladeNutzung).mockResolvedValue({ ...nutzung, sitzung: 120 });
    await fireEvent.click(screen.getByRole("button", { name: "Aktualisieren" }));
    await waitFor(() => expect(screen.getByTestId("nutzung-sitzung").textContent).toBe("2 Min."));
  });

  it("meldet dem Kern, welcher Arbeitsbereich gerade vorn ist", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    render(App);
    await screen.findByRole("navigation", { name: "Hauptmenü" });
    await waitFor(() => expect(setzeNutzungsbereich).toHaveBeenLastCalledWith(null));
    await fireEvent.click(screen.getByRole("button", { name: /^Weiter/ }));
    await fireEvent.click(seitenleiste().getByRole("button", { name: /^World of Empire/ }));
    await waitFor(() => expect(setzeNutzungsbereich).toHaveBeenLastCalledWith("abcdefgh12345"));
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Wiki-Einstellungen" }));
    expect(setzeNutzungsbereich, "auch die Seiten des Wikis gehören zum Bereich").toHaveBeenLastCalledWith("abcdefgh12345");
    // Im Arbeitsbereich ist „Allgemein“ zugeklappt; aufgeklappt bleibt es so gespeichert.
    expect(seitenleiste().queryByRole("button", { name: "Einstellungen" })).toBeNull();
    await fireEvent.click(seitenleiste().getByRole("button", { name: /^Allgemein/ }));
    await waitFor(() => expect(speichereWikieinstellungen).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ allgemein_offen: true })));
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Einstellungen" }));
    await waitFor(() => expect(setzeNutzungsbereich).toHaveBeenLastCalledWith(null));
  });
});

describe("Sicherungen eines früheren Admin-Schutzes", () => {
  it("kennzeichnet sie und bietet kein Zurückspielen an", async () => {
    vi.mocked(ladeSicherung).mockResolvedValue({
      ...sicherungsstand,
      sicherungen: [
        { datei: "sicherung-20261220-100000-update.zip", erstellt: "2026-12-20T09:00:00Z", anlass: "update", groesse: 4096, texte: 12, medien: 3, problem: null, fremder_schutz: false },
        { datei: "sicherung-20261214-150322-hand.zip", erstellt: "2026-12-14T14:03:22Z", anlass: "hand", groesse: 4096, texte: 12, medien: 3, problem: null, fremder_schutz: true },
      ],
    });
    await bereit();
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Gesichertes" }));
    const sicherungen = await screen.findAllByTestId("sicherung");
    expect(sicherungen[0].textContent).toContain("vor einem Update");
    expect(within(sicherungen[0]).getByRole("button", { name: "Zurückspielen" })).toBeTruthy();
    expect(sicherungen[1].textContent).toContain("mit einem früheren Admin-Schutz verschlüsselt");
    expect(within(sicherungen[1]).queryByRole("button", { name: "Zurückspielen" })).toBeNull();
    expect(within(sicherungen[1]).getByRole("button", { name: "Löschen" }), "löschen lässt sie sich weiterhin").toBeTruthy();
  });
});

describe("Wiki lesen", () => {
  const kurz = (kennung: string, titel: string, extra: Partial<Kurz> = {}): Kurz => ({
    kennung,
    titel,
    typ: "lebewesen",
    unter: "NPC",
    bild: null,
    bildmitte: null,
    stand: "Altstand",
    nur_spielleitung: false,
    teils_geheim: false,
    geaendert: "2026-12-01T10:00:00Z",
    beginn: null,
    ende: null,
    untereintraege: 0,
    ...extra,
  });
  const anna = kurz("anna00001", "Anna", { untereintraege: 1 });
  const bert = kurz("bert00001", "Bert", { nur_spielleitung: true });
  const wiki: Uebersicht = {
    kategorien: [{ kennung: "lebewesen", name: "Lebewesen", anzahl: 2, ohne_unter: 0, ausgeblendet: false, unter: [{ name: "NPC", anzahl: 2 }] }],
    ohne_kategorie: 0,
    gesamt: 2,
    staende: [{ name: "Altstand", anzahl: 2 }],
    unlesbar: 0,
    kalender: [],
    standardkalender: null,
  };
  const ansicht = (k: Kurz, html: string, erwaehnungen: Ansicht["erwaehnungen"] = []): Ansicht => ({
    kennung: k.kennung,
    titel: k.titel,
    typ: "lebewesen",
    kategorie: "Lebewesen",
    unter: "NPC",
    stand: "Altstand",
    nur_spielleitung: k.nur_spielleitung,
    bild: null,
    bildmitte: null,
    kopfbild: null,
    tags: ["Händlerin"],
    pfad: [],
    zeit: [{ art: "Geboren", text: "3. Tag des Frühlings 1201", kalender: null }],
    felder: [
      { kennung: "titel", name: "Titel", werte: [{ text: "Herrin der Mühle", verweis: null, fehlt: false, rolle: null, zeit: null, nur_spielleitung: false }] },
      { kennung: "volk", name: "Volk", werte: [{ text: "Elfen", verweis: null, fehlt: true, rolle: null, zeit: null, nur_spielleitung: false }] },
    ],
    beziehungen: [],
    absaetze: [
      { id: "a1", html: `<h2 id="herkunft">Herkunft</h2>`, nur_spielleitung: false, ueberschrift: { ebene: 2, text: "Herkunft", anker: "herkunft" } },
      { id: "a2", html, nur_spielleitung: false, ueberschrift: null },
      { id: "a3", html: `<h2 id="geheimes">Geheimes</h2><p>Psst.</p>`, nur_spielleitung: true, ueberschrift: { ebene: 2, text: "Geheimes", anker: "geheimes" } },
    ],
    inhalt: [
      { ebene: 2, text: "Herkunft", anker: "herkunft" },
      { ebene: 2, text: "Geheimes", anker: "geheimes" },
    ],
    untereintraege: [],
    karten: [],
    erwaehnungen,
    erstellt: "2026-12-01T10:00:00Z",
    geaendert: "2026-12-01T10:00:00Z",
  });

  beforeEach(() => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    vi.mocked(ladeWikiuebersicht).mockResolvedValue(wiki);
    vi.mocked(ladeZuletzt).mockResolvedValue([anna, bert]);
    vi.mocked(ladeKinder).mockImplementation(async (_id, kennung) => (kennung === "anna00001" ? [bert] : []));
    vi.mocked(ladeWikiliste).mockResolvedValue({
      kacheln: [{ artikel: anna, gehoert_zu: null, kinder: [{ artikel: bert, gehoert_zu: null, kinder: [] }] }],
      gesamt: 1,
      artikel: 2,
      seite: 1,
      seiten: 1,
    });
    vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) =>
      kennung === "anna00001"
        ? ansicht(anna, `<p>Anna kennt <a class="verweis" href="#" data-artikel="bert00001">Bert</a> und <a class="verweis fehlt" href="#" data-artikel="weg000001">Niemand</a>.</p>`)
        : ansicht(bert, "<p>Bert.</p>"),
    );
  });

  describe("Rückfrage aus dem Menü „…“ (0.5.0)", () => {
    const frage = (name = "Haupttext leeren?") => screen.queryByRole("alertdialog", { name, hidden: true });
    /** Wahr heißt: Niemand hat die Taste geschluckt. */
    const frei = (key: string, extra: KeyboardEventInit = {}) => fireEvent.keyDown(document.activeElement ?? document.body, { key, ...extra });
    async function menue(eintrag: string) {
      const griff = await screen.findByLabelText("Weitere Schritte für diesen Artikel");
      (griff.parentElement as HTMLDetailsElement).open = true;
      const knopf = await screen.findByText(eintrag, { selector: "button" });
      knopf.focus();
      await fireEvent.click(knopf);
      return griff;
    }
    let z: Zustand;
    beforeEach(async () => {
      const lade = vi.spyOn(Zustand.prototype, "lade");
      await bereit();
      z = lade.mock.contexts[0] as Zustand;
      lade.mockRestore();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    });

    it("bleibt offen, wenn Esc nur den Bildschirmschoner beendet", async () => {
      await menue("Artikel leeren");
      z.schonerAktiv = true;
      await frei("Escape");
      expect([z.schonerAktiv, !!frage()]).toEqual([false, true]);
      await frei("Escape");
      expect(frage()).toBeNull();
    });

    it("lässt in einem verdeckten Tab und hinter dem Hauptmenü die Tasten in Ruhe", async () => {
      await menue("Artikel leeren");
      await waitFor(() => expect(frage()!.contains(document.activeElement)).toBe(true));
      await druecke("t", { ctrlKey: true });
      expect(frage()!.closest("[hidden]"), "sie bleibt eingehängt").toBeTruthy();
      (document.activeElement as HTMLElement).blur();
      expect([await frei("Tab"), await frei("Tab", { shiftKey: true })]).toEqual([true, true]);
      // Esc gehört dem, was zu sehen ist, und beantwortet nichts Verdecktes.
      await frei("Escape");
      expect(await screen.findByRole("dialog", { name: "Kaiserreich" })).toBeTruthy();
      await frei("Escape");
      expect(frage()).toBeTruthy();

      await druecke("Tab", { ctrlKey: true });
      await waitFor(() => expect(frage()!.closest("[hidden]")).toBeNull());
      expect(await frei("Tab"), "wieder zu sehen, nimmt sie die Tasten").toBe(false);
      expect(frage()!.contains(document.activeElement)).toBe(true);

      await druecke("H", { ctrlKey: true, shiftKey: true });
      await waitFor(() => expect(frage()!.closest("[hidden]")).toBeTruthy());
      (document.activeElement as HTMLElement).blur();
      expect(await frei("Tab")).toBe(true);
      await frei("Escape");
      expect(frage()).toBeTruthy();
    });

    const dialog = (name: string) => screen.queryByRole("dialog", { name });
    const imFokus = () => document.activeElement as HTMLElement;

    it("überlässt Tab und Esc dem Esc-Menü, das über ihr liegt", async () => {
      await menue("Artikel leeren");
      await waitFor(() => expect(frage()!.contains(imFokus())).toBe(true));
      await druecke("t", { ctrlKey: true });
      imFokus().blur();
      await frei("Escape");
      await waitFor(() => expect(imFokus().textContent).toContain("Weiterarbeiten"));
      await druecke("Tab", { ctrlKey: true });
      await waitFor(() => expect(frage()!.closest("[hidden]")).toBeNull());

      expect(await frei("Tab", { shiftKey: true })).toBe(false);
      expect(imFokus().textContent, "nicht in die verdeckte Rückfrage").toContain("Kaiserreich schließen");
      expect(await frei("Tab")).toBe(false);
      expect(imFokus().textContent).toContain("Weiterarbeiten");
      await frei("Escape");
      expect([dialog("Kaiserreich"), !!frage()]).toEqual([null, true]);
      expect(frage()!.contains(imFokus()), "jetzt ist sie vorn").toBe(true);
      await frei("Escape");
      expect(frage()).toBeNull();
    });

    it("kommt auch dann nicht vor das Esc-Menü, wenn sie erst im verdeckten Tab aufgeht", async () => {
      let lies!: (text: string) => void;
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: { readText: () => new Promise<string>((r) => (lies = r)) } });
      await menue("Leeren und aus Zwischenablage einfügen");
      await waitFor(() => expect(lies).toBeTruthy());
      await druecke("t", { ctrlKey: true });
      imFokus().blur();
      await frei("Escape");
      expect(dialog("Kaiserreich")).toBeTruthy();
      lies("Neu.");
      await waitFor(() => expect(frage("Haupttext ersetzen?")).toBeTruthy());
      await druecke("Tab", { ctrlKey: true });
      await waitFor(() => expect(frage("Haupttext ersetzen?")!.closest("[hidden]")).toBeNull());
      await frei("Escape");
      expect([dialog("Kaiserreich"), !!frage("Haupttext ersetzen?")]).toEqual([null, true]);
    });

    it("nimmt dem Esc-Menü nichts, wenn sie erst danach im selben Tab aufgeht", async () => {
      let lies!: (text: string) => void;
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: { readText: () => new Promise<string>((r) => (lies = r)) } });
      const griff = await menue("Leeren und aus Zwischenablage einfügen");
      await waitFor(() => expect(lies).toBeTruthy());
      griff.focus();
      await frei("Escape");
      await waitFor(() => expect(imFokus().textContent).toContain("Weiterarbeiten"));
      lies("Neu.");
      await waitFor(() => expect(frage("Haupttext ersetzen?")).toBeTruthy());
      await new Promise((r) => setTimeout(r));
      expect(imFokus().textContent, "der Fokus bleibt im Menü").toContain("Weiterarbeiten");
      expect(await frei("Tab", { shiftKey: true })).toBe(false);
      expect(imFokus().textContent, "Tab auch").toContain("Kaiserreich schließen");
      await frei("Escape");
      expect([dialog("Kaiserreich"), !!frage("Haupttext ersetzen?")], "Esc schließt, was oben liegt").toEqual([null, true]);
      expect(frage("Haupttext ersetzen?")!.contains(imFokus()), "jetzt ist sie vorn").toBe(true);
      await frei("Escape");
      expect(frage("Haupttext ersetzen?")).toBeNull();
      expect(imFokus(), "zurück an den Griff, nicht in das geschlossene Menü").toBe(griff);
    });

    it("lässt keine Schnellsuche hinter sich aufgehen oder stehen", async () => {
      await menue("Artikel leeren");
      await druecke("k", { ctrlKey: true });
      expect([dialog("Schnellsuche"), z.schnellsuche]).toEqual([null, false]);
      await frei("Escape");
      expect(frage()).toBeNull();
      await druecke("k", { ctrlKey: true });
      expect(await screen.findByRole("dialog", { name: "Schnellsuche" }), "ohne Rückfrage geht sie auf").toBeTruthy();
      await frei("Escape");

      // Im anderen Tab geöffnet, läge sie nach dem Wechsel unter der Rückfrage.
      await menue("Artikel leeren");
      z.flaeche.oeffne("wiki:abcdefgh12345");
      await waitFor(() => expect(frage()!.closest("[hidden]")).toBeTruthy());
      await druecke("k", { ctrlKey: true });
      await screen.findByRole("dialog", { name: "Schnellsuche" });
      await druecke("Tab", { ctrlKey: true });
      await waitFor(() => expect(dialog("Schnellsuche")).toBeNull());
      await waitFor(() => expect(frage()!.contains(imFokus())).toBe(true));
    });

    it("Esc-Menü und Schnellsuche halten Tab fest, schließen mit Esc und geben den Fokus zurück", async () => {
      const griff = await screen.findByLabelText("Weitere Schritte für diesen Artikel");
      griff.focus();
      await frei("Escape");
      await waitFor(() => expect(imFokus().textContent).toContain("Weiterarbeiten"));
      within(dialog("Kaiserreich")!).getByRole("button", { name: "Kaiserreich schließen" }).focus();
      expect(await frei("Tab")).toBe(false);
      expect(imFokus().textContent).toContain("Weiterarbeiten");
      await frei("Escape");
      expect([dialog("Kaiserreich"), imFokus()]).toEqual([null, griff]);

      await druecke("k", { ctrlKey: true });
      const suche = within(await screen.findByRole("dialog", { name: "Schnellsuche" }));
      const feld = suche.getByRole("combobox");
      await waitFor(() => expect(imFokus()).toBe(feld));
      // Von den runden Schaltern erreicht Tab nur den gewählten, hier den ersten.
      await fireEvent.click(suche.getByRole("radio", { name: "Nur Titel" }));
      expect(await frei("Tab", { shiftKey: true })).toBe(false);
      expect(imFokus()).toBe(suche.getByRole("radio", { name: "Nur Titel" }));
      expect(await frei("Tab")).toBe(false);
      expect(imFokus()).toBe(feld);
      suche.getByRole("button", { name: "Suche mit Filtern" }).focus();
      await frei("Escape");
      expect([dialog("Schnellsuche"), imFokus()]).toEqual([null, griff]);
    });

    it("gibt den Fokus an den Griff des zugeklappten Menüs zurück", async () => {
      let lies!: (text: string) => void;
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: { readText: () => new Promise<string>((r) => (lies = r)) } });
      const zurueck = async (titel: string, griff: HTMLElement) => {
        await waitFor(() => expect(frage(titel)?.contains(document.activeElement)).toBe(true));
        await frei("Escape");
        await waitFor(() => expect(frage(titel)).toBeNull());
        expect(document.activeElement, titel).toBe(griff);
      };
      await zurueck("Haupttext leeren?", await menue("Artikel leeren"));

      const griff = await menue("Leeren und aus Zwischenablage einfügen");
      // Der echte Browser nimmt einem Knopf im zugeklappten Menü den Fokus beim nächsten Zeichnen.
      const da = document.activeElement as HTMLElement;
      if (da.closest("details:not([open])") && da !== griff) da.blur();
      await waitFor(() => expect(lies).toBeTruthy());
      lies("Neu.");
      await zurueck("Haupttext ersetzen?", griff);
    });
  });

  describe("Filterleiste (0.4.2)", () => {
    const filter = {
      felder: [{ kennung: "volk", name: "Volk", werte: [{ wert: "elfen0001", text: "Elfen", anzahl: 2 }] }, { kennung: "status", name: "Status", werte: [{ wert: "aufgelöst", text: "aufgelöst", anzahl: 1 }] }],
      staende: [{ wert: "Altstand", text: "Altstand", anzahl: 2 }],
      mit_bild: 1, ohne_bild: 1, mit_datum: 0, ohne_datum: 2,
    };
    const oeffne = async () => {
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
      return within(await screen.findByRole("region", { name: "Filter" }));
    };
    beforeEach(() => {
      localStorage.removeItem("kaiserreich.filterleiste");
      const zerfallen = { ...anna, zeichen: { zeichen: "aufgeloest" as const, text: "aufgelöst" } };
      vi.mocked(ladeWikiliste).mockClear().mockResolvedValue({ kacheln: [{ artikel: zerfallen, gehoert_zu: null, kinder: [] }], gesamt: 1, artikel: 1, seite: 1, seiten: 1, filter });
    });

    it("mischt Filter, zeigt Anzahlen und merkt die Auswahl als Suche", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      const leiste = await oeffne();
      const gewaehlt = () => vi.mocked(ladeWikiliste).mock.lastCall![1].merkmale;
      // 0.4.3: eingeklappt, bis man sie öffnet; das Gerät merkt es sich.
      expect(leiste.queryByLabelText("Volk")).toBeNull();
      await fireEvent.click(leiste.getByRole("button", { name: "Filter" }));
      expect(localStorage.getItem("kaiserreich.filterleiste")).toBe("auf");
      expect(leiste.getByRole("option", { name: "Elfen (2)" })).toBeTruthy();
      expect(leiste.queryByLabelText("Datum"), "alle ohne Datum, nichts zu wählen").toBeNull();
      await fireEvent.change(leiste.getByLabelText("Volk"), { target: { value: "elfen0001" } });
      await waitFor(() => expect(gewaehlt()?.felder).toEqual({ volk: "elfen0001" }));
      await fireEvent.change(leiste.getByLabelText("Bild"), { target: { value: "ja" } });
      await waitFor(() => expect(gewaehlt()).toEqual({ felder: { volk: "elfen0001" }, bild: true }));
      expect(leiste.getByRole("button", { name: /Filter · 2 gewählt/ })).toBeTruthy();
      // Das Zeichen steht mit Text auf der Kachel.
      expect(flaeche().getByTitle("aufgelöst")).toBeTruthy();

      await fireEvent.click(leiste.getByRole("button", { name: "Als Suche merken" }));
      await fireEvent.input(leiste.getByLabelText("Name der gemerkten Suche"), { target: { value: "Elfen mit Bild" } });
      await fireEvent.click(leiste.getByRole("button", { name: "Merken" }));
      expect(await seitenleiste().findByRole("button", { name: "Elfen mit Bild" })).toBeTruthy();

      await fireEvent.click(leiste.getByRole("button", { name: "Filter zurücksetzen" }));
      await waitFor(() => expect(gewaehlt()).toEqual({}));
    });
  });

  it("nennt bei einem Verweis auf einen Artikel im Papierkorb den Papierkorb", async () => {
    vi.mocked(ladeArtikelansicht).mockImplementation(async () =>
      ansicht(anna, `<p>Anna kennt <a class="verweis fehlt im-papierkorb" href="#" data-artikel="weg000001" title="„Wega“ liegt im Papierkorb">Wega</a>.</p>`),
    );
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    await fireEvent.click(await flaeche().findByRole("link", { name: "Wega" }));
    expect(await screen.findByText(/„Wega“ liegt im Papierkorb\. Auf der Seite „Papierkorb“/)).toBeTruthy();
  });

  it("öffnet mit dem Mausrad jeden Verweis in einem neuen Tab dahinter (Schritt 9)", async () => {
    const aktiv = () => screen.getAllByRole("tab").find((t) => t.getAttribute("aria-selected") === "true")?.textContent?.trim();
    const mitte = async (el: Element) => {
      const runter = new MouseEvent("mousedown", { button: 1, bubbles: true, cancelable: true });
      el.dispatchEvent(runter);
      expect(runter.defaultPrevented, "kein Bildlauf-Kreuz über einem Verweis").toBe(true);
      await fireEvent(el, new MouseEvent("auxclick", { button: 1, bubbles: true, cancelable: true }));
    };
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    // Eine Liste auf der Startseite des Wikis.
    const vorher = tabs().length;
    await mitte((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    expect(tabs().length).toBe(vorher + 1);
    expect(aktiv(), "der jetzige Tab bleibt vorn").not.toBe("Anna");

    // Ein Verweis im Fließtext eines Artikels.
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    const bert = await flaeche().findByRole("link", { name: "Bert" });
    const imArtikel = tabs().length;
    await mitte(bert);
    expect(tabs().length).toBe(imArtikel + 1);
    expect(tabs()).toContain("Bert");
    expect(aktiv()).toBe("Anna");
    // Ein Verweis ins Leere öffnet nichts.
    await mitte(flaeche().getByRole("link", { name: "Niemand" }));
    expect(tabs().length).toBe(imArtikel + 1);

    // Schritt 10: auch Knöpfe, die einen Tab öffnen, etwa in der Seitenleiste
    // und oben im Artikel.
    const vorLeiste = tabs().length;
    await mitte(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
    expect(tabs().length).toBe(vorLeiste + 1);
    expect(tabs()).toContain("Lebewesen");
    expect(aktiv(), "auch hier bleibt der jetzige Tab vorn").toBe("Anna");
    await mitte(flaeche().getByRole("button", { name: /Bearbeiten/ }));
    expect(tabs().length).toBe(vorLeiste + 2);
    expect(aktiv()).toBe("Anna");
    // Ein gewöhnlicher Knopf ohne Ziel bleibt beim Mausrad stumm.
    const merken = flaeche().getByRole("button", { name: /Merken/ });
    const runter = new MouseEvent("mousedown", { button: 1, bubbles: true, cancelable: true });
    merken.dispatchEvent(runter);
    expect(runter.defaultPrevented).toBe(false);
    await fireEvent(merken, new MouseEvent("auxclick", { button: 1, bubbles: true, cancelable: true }));
    expect(tabs().length).toBe(vorLeiste + 2);
  });

  it("sucht mit Strg+F auf der Seite und schließt mit Esc", async () => {
    vi.mocked(ladeArtikelansicht).mockImplementation(async () => ansicht(anna, "<p>Der Rabe fliegt.</p><p>Raben und ein Rabenkopf.</p><p>Nichts.</p>"));
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    await flaeche().findByText("Der Rabe fliegt.");
    await druecke("f", { ctrlKey: true });
    const suche = within(await screen.findByRole("search", { name: "Auf der Seite suchen" }));
    const feld = suche.getByRole("textbox", { name: "Auf der Seite suchen" });
    await fireEvent.input(feld, { target: { value: "rabe" } });
    await waitFor(() => expect(suche.getByRole("status").textContent).toBe("1 von 3"));
    await fireEvent.keyDown(feld, { key: "Enter" });
    expect(suche.getByRole("status").textContent).toBe("2 von 3");
    await fireEvent.keyDown(feld, { key: "Escape" });
    expect(screen.queryByRole("search", { name: "Auf der Seite suchen" })).toBeNull();
  });

  it("zeigt die Startseite des Wikis mit Bestand, Liste und freien Plätzen", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    expect(await flaeche().findByText(/2 Artikel in 1/)).toBeTruthy();
    expect(flaeche().getByText(/Noch im Altstand: 2/)).toBeTruthy();
    expect(flaeche().getAllByRole("button", { name: /Freier Platz/ }), "Plätze bleiben frei, bis jemand sie wählt").toHaveLength(5);
    const liste = within(flaeche().getByRole("region", { name: "Kürzlich geändert" }));
    expect(liste.getByRole("link", { name: "Anna" })).toBeTruthy();
    expect(ladeZuletzt).toHaveBeenCalledWith("abcdefgh12345", 0, 50);
    expect(ladeZufall).toHaveBeenCalledWith("abcdefgh12345", 24);
  });

  it("zeigt bei „Kürzlich geändert“ jeden Artikel nur einmal, auch beim Nachladen", async () => {
    const viele = Array.from({ length: 50 }, (_, i) => ({ ...bert, kennung: `b${String(i).padStart(8, "0")}`, titel: `Bert ${i}` }));
    vi.mocked(ladeZuletzt).mockImplementation(async (_id, ab) => (ab === 0 ? [anna, ...viele.slice(0, 49)] : [viele[49], anna]));
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    const liste = within(await flaeche().findByRole("region", { name: "Kürzlich geändert" }));
    await fireEvent.click(await liste.findByRole("button", { name: "Weitere anzeigen" }));
    await waitFor(() => expect(liste.getByRole("link", { name: "Bert 49" })).toBeTruthy());
    expect(liste.getAllByRole("link", { name: "Anna" })).toHaveLength(1);
    expect(ladeZuletzt).toHaveBeenLastCalledWith("abcdefgh12345", 50, 50);
  });

  it("zeigt leere Unter-Kategorien nicht, „Stammbäume“ aber immer", async () => {
    vi.mocked(ladeWikiuebersicht).mockResolvedValue({
      ...wiki,
      kategorien: [{ ...wiki.kategorien[0], unter: [{ name: "NPC", anzahl: 2 }, { name: "Leer", anzahl: 0 }, { name: "Stammbäume", anzahl: 0 }] }],
    });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
    const verzeichnis = within(await flaeche().findByRole("navigation", { name: "Unter-Kategorien" }));
    expect(verzeichnis.getByRole("link", { name: /Stammbäume\s*0/ })).toBeTruthy();
    expect(verzeichnis.queryByRole("link", { name: /Leer/ })).toBeNull();
  });

  it("zeigt „Historikbäume“ in der Seitenleiste, auch leer oder noch gar nicht angelegt (Schritt 10)", async () => {
    vi.mocked(ladeWikiuebersicht).mockResolvedValue(wiki);
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    // Noch keine Unter-Kategorie: Ein eigener Eintrag legt sie an.
    expect(await seitenleiste().findByRole("button", { name: "Historikbäume" })).toBeTruthy();
    cleanup();
    vi.mocked(ladeWikiuebersicht).mockResolvedValue({
      ...wiki,
      kategorien: [{ ...wiki.kategorien[0], unter: [{ name: "NPC", anzahl: 2 }, { name: "Leer", anzahl: 0 }, { name: "Historikbäume", anzahl: 0 }, { name: "Stammbäume", anzahl: 0 }] }],
    });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click(await seitenleiste().findByRole("button", { name: "Unter-Kategorien von Lebewesen" }));
    const leiste = seitenleiste();
    expect(leiste.getAllByRole("button", { name: "Historikbäume" }), "nur einmal, unter ihrer Kategorie").toHaveLength(1);
    expect(leiste.getByRole("button", { name: "Stammbäume" })).toBeTruthy();
    expect(leiste.queryByRole("button", { name: "Leer" })).toBeNull();
    const verzeichnis = within(await (async () => {
      await fireEvent.click(leiste.getByRole("button", { name: "Lebewesen" }));
      return flaeche().findByRole("navigation", { name: "Unter-Kategorien" });
    })());
    expect(verzeichnis.getByRole("link", { name: /Historikbäume\s*0/ })).toBeTruthy();
  });

  it("führt über die Kategorie mit Untereinträgen zum Artikel und von dort weiter", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
    expect(screen.getByRole("heading", { name: "Lebewesen", level: 2 })).toBeTruthy();
    expect(await flaeche().findByRole("link", { name: /NPC\s*2/ })).toBeTruthy();
    expect(ladeWikiliste).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ kategorie: "lebewesen", unter: null, sortierung: "name", seite: 1, je_seite: 15 }));
    expect(tabs()).toEqual(["Lebewesen"]);

    await fireEvent.click(await flaeche().findByRole("button", { name: "1 Untereintrag" }));
    const band = within(flaeche().getByRole("region", { name: "Untereinträge von Anna" }));
    expect(await band.findByText("Nur Spielleitung")).toBeTruthy();
    expect(ladeKinder, "nur die direkten Untereinträge, aus allen Kategorien").toHaveBeenCalledWith("abcdefgh12345", "anna00001");

    await fireEvent.click(flaeche().getByRole("button", { name: "Auswählen" }));
    await fireEvent.click(band.getByRole("link", { name: /Bert/ }));
    expect(tabs(), "im Auswählmodus öffnet ein Klick keinen Artikel").toEqual(["Lebewesen"]);
    await fireEvent.click(flaeche().getAllByRole("link", { name: /Anna/ })[0]);
    expect(flaeche().getByText("1 Artikel gewählt.")).toBeTruthy();
    expect(tabs()).toEqual(["Lebewesen"]);
    await fireEvent.click(flaeche().getByRole("button", { name: "Auswählen" }));

    await fireEvent.click(flaeche().getAllByRole("link", { name: /Anna/ })[0]);
    expect(await screen.findByRole("heading", { name: "Anna", level: 1 })).toBeTruthy();
    expect(tabs()).toEqual(["Anna"]);
    expect(screen.getByText("Herrin der Mühle"), "das Feld Titel steht als Untertitel da").toBeTruthy();
    expect(screen.getByText("Inhalt · 2")).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Steckbrief" })).toBeTruthy();
    expect(screen.getAllByText(/Nur (für die )?Spielleitung/).length).toBeGreaterThan(0);

    await fireEvent.click(screen.getByRole("link", { name: "Niemand" }));
    expect(ladeArtikelansicht, "ein fehlendes Ziel führt nirgends hin").toHaveBeenCalledTimes(1);
    await fireEvent.click(screen.getByRole("link", { name: "Bert" }));
    expect(await screen.findByRole("heading", { name: "Bert", level: 1 })).toBeTruthy();
    expect(screen.getByRole("note").textContent).toContain("Nur für die Spielleitung");
    expect(screen.getByText(/Zuvor gelesen/).textContent, "der Besuchspfad").toContain("Anna");
  });

  it("zeigt Beiträge in einem Kasten, der zu Beginn eingeklappt ist", async () => {
    const basis = ansicht(anna, "<p>Anna.</p>");
    vi.mocked(ladeArtikelansicht).mockResolvedValue({
      ...basis,
      absaetze: [
        ...basis.absaetze.slice(0, 2),
        { id: "b1", html: `<h2 id="chronik">Sonderausgabe der Chronik</h2>`, nur_spielleitung: false, beitrag: true, ueberschrift: { ebene: 2, text: "Sonderausgabe der Chronik", anker: "chronik" } },
        { id: "b2", html: "<p>Neues vom Hof.</p>", nur_spielleitung: false, ueberschrift: null },
        { id: "b4", html: `<h3 id="hofnachricht">Vom Hofe</h3>`, nur_spielleitung: false, ueberschrift: { ebene: 3, text: "Vom Hofe", anker: "hofnachricht" } },
        { id: "b3", html: `<h2 id="danach">Danach</h2>`, nur_spielleitung: false, ueberschrift: { ebene: 2, text: "Danach", anker: "danach" } },
      ],
      inhalt: [...basis.inhalt, { ebene: 2, text: "Sonderausgabe der Chronik", anker: "chronik" }, { ebene: 3, text: "Vom Hofe", anker: "hofnachricht" }],
    });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    const kopf = await screen.findByRole("heading", { name: "Sonderausgabe der Chronik" });
    const kasten = kopf.closest("details")!;
    expect(kasten.open, "zu Beginn eingeklappt").toBe(false);
    expect(kasten.textContent).toContain("Neues vom Hof.");
    expect(kasten.textContent, "die nächste gleich hohe Überschrift beendet den Beitrag").not.toContain("Danach");
    const inhalt = within(screen.getByRole("navigation", { name: "Inhalt" }));
    expect(inhalt.queryByRole("link", { name: "Vom Hofe" }), "eingeklappt steht nur die Überschrift des Beitrags im Inhalt").toBeNull();
    await fireEvent.click(inhalt.getByRole("link", { name: "Sonderausgabe der Chronik" }));
    expect(kasten.open, "das Inhaltsverzeichnis klappt ihn auf").toBe(true);
    await fireEvent(kasten, new Event("toggle"));
    expect(await inhalt.findByRole("link", { name: "Vom Hofe" }), "aufgeklappt erscheinen seine Abschnitte").toBeTruthy();
  });

  it("zeigt Bilder groß und speichert sie an einem Ort nach Wahl", async () => {
    vi.mocked(sichereBild).mockResolvedValue("C:/Bilder/anna.png");
    vi.mocked(ladeArtikelansicht).mockResolvedValue({
      ...ansicht(anna, '<p><img class="bild" data-medien="karte.png" data-pfad="C:/welt/medien/karte.png" alt="Karte"></p>'),
      bild: "C:/welt/medien/anna.png",
    });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    await fireEvent.click(await screen.findByRole("button", { name: "Bild von Anna groß ansehen" }));
    const gross = within(screen.getByRole("dialog", { name: "Bild: Anna" }));
    const bild = () => gross.getByAltText("Anna") as HTMLImageElement;
    expect(bild().classList.contains("ausschnitt"), "es öffnet als ganzes Bild (0.4.8)").toBe(false);
    await fireEvent.click(gross.getByRole("button", { name: "Ausschnitt" }));
    expect(bild().classList.contains("ausschnitt"), "derselbe Ausschnitt wie im Steckbrief").toBe(true);
    await fireEvent.click(gross.getByRole("button", { name: "Ganzes Bild" }));
    expect((gross.getByAltText("Anna") as HTMLImageElement).classList.contains("ausschnitt")).toBe(false);
    await fireEvent.click(gross.getByRole("button", { name: "Speichern unter …" }));
    expect(sichereBild).toHaveBeenCalledWith("abcdefgh12345", "C:/welt/medien/anna.png");
    expect(await screen.findByText(/C:\/Bilder\/anna.png/)).toBeTruthy();
    await fireEvent.keyDown(screen.getByRole("dialog", { name: "Bild: Anna" }), { key: "Escape" });
    expect(screen.queryByRole("dialog", { name: "Bild: Anna" })).toBeNull();
    expect(screen.queryByRole("dialog", { name: "Kaiserreich" }), "Esc schließt nur das Bild").toBeNull();

    await fireEvent.click(screen.getByAltText("Karte"));
    expect(screen.getByRole("dialog", { name: "Bild: Karte" })).toBeTruthy();
  });

  it.each([
    [[1000, 1000], true],
    [[1000, 1040], true],
    [[1000, 1100], false],
    [undefined, false],
  ] as const)("rahmt ein Bild mit dem Maß %s passend (0.4.9)", async (mass, quadrat) => {
    vi.mocked(ladeArtikelansicht).mockResolvedValue({ ...ansicht(anna, "<p>Text</p>"), bild: "C:/welt/medien/anna.png", bildmitte: { x: 40, y: 20, zoom: 2 }, bildmass: mass && [...mass] });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    const knopf = await screen.findByRole("button", { name: "Bild von Anna groß ansehen" });
    // Schon bevor das Bild geladen ist.
    expect(knopf.closest(".portraet")!.classList.contains("quadrat")).toBe(quadrat);
    expect(knopf.querySelector("img")!.style.transform, "der Zoom gilt weiter").toBe("scale(2)");
    await fireEvent.click(knopf);
    await fireEvent.click(screen.getByRole("button", { name: "Ausschnitt" }));
    expect(document.querySelector("span.ausschnitt")!.classList.contains("quadrat")).toBe(quadrat);
  });

  it("zeigt im Lesemodus auf Wunsch Bild und Steckbrief", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([{ ...welt, einstellungen: { menue_hintergruende: true, wiki: { ...WIKI_VORGABEN, steckbrief_im_lesemodus: true } } }]);
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    await screen.findByRole("heading", { name: "Anna", level: 1 });
    await fireEvent.click(screen.getByRole("button", { name: "Lesemodus" }));
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect(screen.getByRole("complementary", { name: "Steckbrief" })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Lesemodus beenden" }));
  });

  it("klappt im Lesemodus Seitenleiste und Steckbrief ein und wieder aus", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    await screen.findByRole("heading", { name: "Anna", level: 1 });
    await fireEvent.click(screen.getByRole("button", { name: "Lesemodus" }));
    expect(screen.queryByRole("navigation", { name: "Seitenleiste" })).toBeNull();
    expect(screen.queryByRole("complementary", { name: "Steckbrief" })).toBeNull();
    expect(screen.queryByRole("navigation", { name: "Inhalt" })).toBeNull();
    expect(merkeSeitenleiste, "der Lesemodus ändert die gespeicherte Seitenleiste nicht").not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Lesemodus beenden" }));
    expect(screen.getByRole("navigation", { name: "Seitenleiste" })).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Steckbrief" })).toBeTruthy();

    await fireEvent.click(screen.getByRole("button", { name: "Steckbrief" }));
    expect(screen.queryByRole("complementary", { name: "Steckbrief" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Steckbrief" }));
  });

  it("zeigt ganz unten, wer den Artikel erwähnt, und klappt den Rest auf", async () => {
    const erwaehnt = (i: number) => ({ kennung: `erw${String(i).padStart(6, "0")}`, titel: `Erwähnt ${i}`, kategorie: "Welt", unter: "Orte", nur_spielleitung: false, gegenseitig: false });
    const liste = [{ ...erwaehnt(0), titel: "Bert", kennung: "bert00001", nur_spielleitung: true, gegenseitig: true }, ...Array.from({ length: 11 }, (_, i) => erwaehnt(i + 1))];
    vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) =>
      kennung === "anna00001" ? ansicht(anna, `<p>Siehe <a class="extern" href="https://example.org/karte" data-extern="1">die Karte</a>.</p>`, liste) : ansicht(bert, "<p>Bert.</p>"),
    );
    vi.mocked(oeffneAdresse).mockResolvedValue();
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
    const bereich = within(await screen.findByRole("region", { name: /Wird erwähnt in/ }));
    expect(bereich.getByRole("heading").textContent).toContain("12");
    expect(bereich.getAllByRole("listitem"), "zuerst stehen zehn da").toHaveLength(10);
    expect(bereich.getAllByRole("listitem")[0].textContent).toContain("Bert");
    expect(bereich.getAllByRole("listitem")[0].textContent, "Geheimes mit Wort").toContain("Nur Spielleitung");
    await fireEvent.click(bereich.getByRole("button", { name: "Alle 12 anzeigen" }));
    expect(bereich.getAllByRole("listitem")).toHaveLength(12);
    await fireEvent.click(bereich.getByRole("button", { name: "Weniger anzeigen" }));
    expect(bereich.getAllByRole("listitem")).toHaveLength(10);

    await fireEvent.click(screen.getByRole("link", { name: "die Karte" }));
    expect(oeffneAdresse, "Links nach außen gehen an den Browser").toHaveBeenCalledWith("https://example.org/karte");

    await fireEvent.click(bereich.getByRole("link", { name: "Bert" }));
    expect(await screen.findByRole("heading", { name: "Bert", level: 1 })).toBeTruthy();
    expect(screen.queryByRole("region", { name: /Wird erwähnt in/ }), "ohne Erwähnungen kein Abschnitt").toBeNull();
  });

  const treffer = (k: Kurz, extra: Partial<Suchtreffer> = {}): Suchtreffer => ({
    bereich: "abcdefgh12345",
    bereichsname: "Welt",
    artikel: k,
    kategorie: "Lebewesen",
    im_titel: true,
    ausschnitt: null,
    ausschnitt_geheim: false,
    ...extra,
  });

  it("sucht in der Seitenleiste beim Tippen und öffnet mit Enter", async () => {
    vi.mocked(sucheImWiki).mockResolvedValue({ treffer: [treffer(anna), treffer(bert)], gesamt: 2 });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    const feld = await seitenleiste().findByRole("combobox", { name: "Im Wiki suchen" });
    await fireEvent.input(feld, { target: { value: "an" } });
    const liste = within(await seitenleiste().findByRole("listbox", { name: "Treffer" }));
    expect((await liste.findAllByRole("option")).map((o) => o.textContent)).toEqual([expect.stringContaining("Anna"), expect.stringContaining("Bert")]);
    expect(liste.getAllByRole("option")[1].textContent, "Geheimes mit Schloss und Wort").toContain("Nur Spielleitung");
    expect(sucheImWiki).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ text: "an", umfang: "titel_und_text", anzahl: 8 }));
    // Der Schalter unter dem Feld sucht nur in Titeln.
    await fireEvent.click(seitenleiste().getByRole("radio", { name: "Nur Titel" }));
    await waitFor(() => expect(sucheImWiki).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ text: "an", umfang: "nur_titel" })));
    await fireEvent.keyDown(feld, { key: "ArrowDown" });
    await fireEvent.keyDown(feld, { key: "Enter" });
    expect(await screen.findByRole("heading", { name: "Bert", level: 1 })).toBeTruthy();
  });

  it("zeigt in der Schnellsuche vor dem Tippen, was zuletzt gelesen wurde (0.5.3)", async () => {
    vi.mocked(ladeZuletztGelesen).mockResolvedValue([{ artikel: anna, kategorie: "Lebewesen" }]);
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    druecke("k", { ctrlKey: true });
    const dialog = within(await screen.findByRole("dialog", { name: "Schnellsuche" }));
    await dialog.findByText("Anna");
    await fireEvent.keyDown(dialog.getByRole("combobox"), { key: "Enter" });
    expect(await screen.findByRole("heading", { name: "Anna", level: 1 })).toBeTruthy();
  });

  it("öffnet mit Rechtsklick ein Menü am Verweis und am Tab (0.5.3)", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    const verweis = (await flaeche().findAllByRole("link", { name: "Anna" }))[0];
    const vorher = tabs().length;
    await fireEvent.contextMenu(verweis);
    await fireEvent.click(await screen.findByRole("menuitem", { name: "In neuem Tab öffnen" }));
    expect(tabs().length).toBe(vorher + 1);
    expect(screen.queryByRole("menu")).toBeNull();

    await fireEvent.contextMenu(screen.getAllByRole("tab")[0]);
    await fireEvent.click(await screen.findByRole("menuitem", { name: "Tab anheften" }));
    await fireEvent.contextMenu(screen.getAllByRole("tab")[0]);
    await screen.findByRole("menuitem", { name: "Tab lösen" });
    await fireEvent.keyDown(screen.getByRole("menu"), { key: "Escape" });
    expect(screen.queryByRole("menu")).toBeNull();
  });

  it("holt mit Strg+Umschalt+T den zuletzt geschlossenen Tab zurück (0.5.3)", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0], { ctrlKey: true });
    await waitFor(() => expect(tabs()).toContain("Anna"));
    const mit = tabs();
    await fireEvent.contextMenu(screen.getAllByRole("tab").find((t) => t.textContent?.includes("Anna"))!);
    await fireEvent.click(await screen.findByRole("menuitem", { name: "Tab schließen" }));
    expect(tabs()).not.toContain("Anna");
    druecke("T", { ctrlKey: true, shiftKey: true });
    await waitFor(() => expect(tabs()).toEqual(mit));
  });

  it("öffnet die Schnellsuche mit Strg+K und führt zur Suche mit Filtern", async () => {
    vi.mocked(sucheImWiki).mockResolvedValue({
      treffer: [treffer(anna, { im_titel: false, ausschnitt: "Anna wohnt an der <mark>Mühle</mark>.", ausschnitt_geheim: true })],
      gesamt: 1,
    });
    vi.mocked(ladeSuchfilter).mockResolvedValue({ tags: [{ wert: "Händlerin", text: "Händlerin", anzahl: 1 }], felder: [] });
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await flaeche().findByText(/2 Artikel in 1/);
    druecke("k", { ctrlKey: true });
    const dialog = within(await screen.findByRole("dialog", { name: "Schnellsuche" }));
    const feld = dialog.getByRole("combobox", { name: "Im Wiki suchen" });
    await waitFor(() => expect(document.activeElement).toBe(feld));
    await fireEvent.keyDown(feld, { key: "Escape" });
    expect(screen.queryByRole("dialog", { name: "Schnellsuche" })).toBeNull();

    druecke("k", { ctrlKey: true });
    const wieder = within(await screen.findByRole("dialog", { name: "Schnellsuche" }));
    await fireEvent.input(wieder.getByRole("combobox"), { target: { value: "Mühle" } });
    await fireEvent.click(wieder.getByRole("button", { name: "Suche mit Filtern" }));
    expect(screen.queryByRole("dialog", { name: "Schnellsuche" })).toBeNull();
    expect(await screen.findByRole("heading", { name: "Suche", level: 2 })).toBeTruthy();
    expect(tabs()).toEqual(["Suche: Mühle"]);
    const filter = within(screen.getByRole("complementary", { name: "Filter" }));
    expect((filter.getByLabelText("Suchen nach") as HTMLInputElement).value).toBe("Mühle");
    const ergebnis = within(screen.getByRole("region", { name: "Treffer" }));
    expect(await ergebnis.findByText("Mühle", { selector: "mark" })).toBeTruthy();
    expect(ergebnis.getByText("Nur Spielleitung")).toBeTruthy();

    await fireEvent.change(filter.getByLabelText("Kategorie"), { target: { value: "lebewesen" } });
    await waitFor(() => expect(sucheImWiki).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ text: "Mühle", kategorie: "lebewesen" }), false));
    await waitFor(() => expect(ladeSuchfilter).toHaveBeenLastCalledWith("abcdefgh12345", "lebewesen"));
    await fireEvent.change(await filter.findByLabelText("Tag hinzufügen"), { target: { value: "Händlerin" } });
    await waitFor(() => expect(sucheImWiki).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ tags: ["Händlerin"] }), false));
    await fireEvent.click(filter.getByRole("switch", { name: /In allen Bereichen suchen/ }));
    await waitFor(() => expect(sucheImWiki).toHaveBeenLastCalledWith("abcdefgh12345", expect.anything(), true));

    await fireEvent.click(ergebnis.getByRole("link", { name: "Anna" }));
    expect(await screen.findByRole("heading", { name: "Anna", level: 1 })).toBeTruthy();
  });

  it("speichert einen Zufallsplatz mit eigener Überschrift", async () => {
    await bereit();
    await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
    await fireEvent.click(await flaeche().findAllByRole("button", { name: /Freier Platz/ }).then((k) => k[0]));
    expect(screen.getByRole("heading", { name: "Wiki-Einstellungen" })).toBeTruthy();
    const platz = within(screen.getByRole("group", { name: "Platz 1" }));
    await fireEvent.change(platz.getByLabelText("Kategorie"), { target: { value: "lebewesen" } });
    await waitFor(() => expect(speichereWikieinstellungen).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ zufall: [{ kategorie: "lebewesen", unter: null, frage: null }] })));
    await fireEvent.change(platz.getByLabelText("Überschrift (frei)"), { target: { value: "Wer kommt heute vorbei?" } });
    await waitFor(() =>
      expect(speichereWikieinstellungen).toHaveBeenLastCalledWith("abcdefgh12345", expect.objectContaining({ zufall: [{ kategorie: "lebewesen", unter: null, frage: "Wer kommt heute vorbei?" }] })),
    );

    vi.mocked(ladeZufall).mockResolvedValue([{ quelle: "Lebewesen › NPC", frage: "Wer kommt heute vorbei?", artikel: anna, anriss: '<p>Anna kennt <a class="verweis" href="#" data-artikel="bert00001">Bert</a>.</p>' }]);
    await fireEvent.click(seitenleiste().getByRole("button", { name: "Dashboard" }));
    const archiv = within(await flaeche().findByRole("region", { name: "Aus dem Archiv" }));
    expect(await archiv.findByText("Anna kennt Bert."), "die Vorschau ist Text, kein HTML").toBeTruthy();
    expect(archiv.queryByText(/data-artikel/)).toBeNull();
  });

  it("zeigt Spielern nur Plätze, für die es etwas gibt", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue({ ...mitSchutz, spieler: { konto: "konto0001", name: "anna", anzeigename: "Anna" } });
    vi.mocked(ladeZufall).mockResolvedValue([{ quelle: "Lebewesen › NPC", frage: null, artikel: anna, anriss: "" }]);
    vi.mocked(ladePraesentationen).mockResolvedValue({ ordner: [], ohne_ordner: [] } as never);
    await bereit();
    await fireEvent.click(await screen.findByRole("button", { name: "Öffnen" }));
    const archiv = within(await flaeche().findByRole("region", { name: "Aus dem Archiv" }));
    expect(await archiv.findByText("Lebewesen › NPC")).toBeTruthy();
    expect(archiv.queryByText(/steht noch kein Artikel/)).toBeNull();
    expect(archiv.queryByRole("button", { name: /Freier Platz/ })).toBeNull();
  });

  describe("lebende Listen", () => {
    const wert = (text: string, extra: Partial<Feldwert> = {}): Feldwert => ({ text, verweis: null, fehlt: false, rolle: null, zeit: null, nur_spielleitung: false, ...extra });
    const ergebnis = (abfrage: Listenergebnis["abfrage"] = { kategorie: "lebewesen", form: "tabelle", spalten: ["beruf"] }): Listenergebnis => ({
      abfrage,
      beschreibung: "Lebewesen · Volk: Elfen",
      spalten: [{ kennung: "beruf", name: "Beruf" }],
      zeilen: [
        { artikel: anna, zellen: [[wert("Müllerin")]] },
        { artikel: bert, zellen: [[wert("Bäcker", { rolle: "Meister" })]] },
      ],
      namen: {},
    });

    it("zeigt eingebettete Listen sortierbar und die Mitglieder unten", async () => {
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => ({
        ...ansicht(kennung === "anna00001" ? anna : bert, "<p>Text.</p>"),
        absaetze: [{ id: "l1", html: "", nur_spielleitung: false, ueberschrift: null, liste: ergebnis({ ueberschrift: "Alle Elfen", form: "tabelle", spalten: ["beruf"] }) }],
        mitglieder: [{ artikel: bert, feld: "Familie", rolle: "Erbe", zeit: null, nur_spielleitung: false }],
      }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      const tabelle = (await screen.findByRole("heading", { name: "Alle Elfen" })).parentElement!;
      const zeilen = () => within(tabelle).getAllByRole("row").slice(1).map((z) => z.textContent?.replace(/\s+/g, " ").trim());
      expect(zeilen()).toEqual(["Anna Müllerin", "Bert Bäcker (Meister)"]);
      const beruf = within(tabelle).getByRole("columnheader", { name: /Beruf/ });
      await fireEvent.click(within(beruf).getByRole("button"));
      expect(zeilen(), "nach Beruf").toEqual(["Bert Bäcker (Meister)", "Anna Müllerin"]);
      await fireEvent.click(within(beruf).getByRole("button"));
      expect(beruf.getAttribute("aria-sort")).toBe("descending");
      expect(zeilen()).toEqual(["Anna Müllerin", "Bert Bäcker (Meister)"]);

      const mitglieder = (await screen.findByRole("heading", { name: /Mitglieder/ })).parentElement!;
      expect(within(mitglieder).getAllByRole("columnheader").map((h) => h.textContent?.replace(/[▲▼]/g, "").trim())).toEqual(["Titel", "Über", "Rolle"]);
      await fireEvent.click(within(mitglieder).getByRole("link", { name: "Bert" }));
      await waitFor(() => expect(ladeArtikelansicht).toHaveBeenLastCalledWith("abcdefgh12345", "bert00001"));
    });

    it("zeigt ehemalige Mitglieder getrennt unter den aktuellen (0.4.8)", async () => {
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => ({
        ...ansicht(kennung === "anna00001" ? anna : bert, "<p>Text.</p>"),
        felder: [{ kennung: "mitgliedschaft", name: "Mitgliedschaft", werte: [wert("Orden des Schutzes", { ehemalig: true })] }],
        mitglieder: [
          { artikel: anna, feld: "Mitgliedschaft", rolle: "Botin", zeit: null, ehemalig: true, nur_spielleitung: false },
          { artikel: bert, feld: "Mitgliedschaft", rolle: null, zeit: null, nur_spielleitung: false },
        ],
      }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      const bereichMitglieder = (await screen.findByRole("heading", { name: "Mitglieder · 1" })).parentElement!;
      expect(within(bereichMitglieder).getByRole("heading", { name: "Ehemalige Mitglieder · 1" })).toBeTruthy();
      const [aktuell, ehemalig] = within(bereichMitglieder).getAllByRole("table");
      expect(within(aktuell).queryByRole("link", { name: "Anna" })).toBeNull();
      expect(within(aktuell).getByRole("link", { name: "Bert" })).toBeTruthy();
      expect(within(ehemalig).getByRole("link", { name: "Anna" })).toBeTruthy();
      expect(within(screen.getByRole("complementary", { name: "Steckbrief" })).getByText("(ehemalig)")).toBeTruthy();
    });

    // B-30: Eine Spalte mit Daten ordnet nach dem Tag, über Epochen hinweg.
    it("ordnet eine Datumsspalte nach dem Tag in der Welt (B-30)", async () => {
      const liste = ergebnis({ ueberschrift: "Gründungen", form: "tabelle", spalten: ["beruf"] });
      liste.zeilen = [
        { artikel: anna, zellen: [[wert("1 2E", { tag: -2171 })]] },
        { artikel: bert, zellen: [[wert("3000 1E", { tag: -2172 })]] },
      ];
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => ({
        ...ansicht(kennung === "anna00001" ? anna : bert, "<p>Text.</p>"),
        absaetze: [{ id: "l1", html: "", nur_spielleitung: false, ueberschrift: null, liste }],
      }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      const tabelle = (await screen.findByRole("heading", { name: "Gründungen" })).parentElement!;
      const zeilen = () => within(tabelle).getAllByRole("row").slice(1).map((z) => z.textContent?.replace(/\s+/g, " ").trim());
      await fireEvent.click(within(within(tabelle).getByRole("columnheader", { name: /Beruf/ })).getByRole("button"));
      expect(zeilen(), "3000 1E liegt vor 1 2E").toEqual(["Bert 3000 1E", "Anna 1 2E"]);
    });

    it("speichert Listen als eigene Ansicht, bearbeitet und löscht sie", async () => {
      let gespeichert: Awaited<ReturnType<typeof ladeListen>> = [{ name: "Elfen", kategorie: "lebewesen", form: "aufzaehlung" }];
      vi.mocked(ladeListen).mockImplementation(async () => structuredClone(gespeichert));
      vi.mocked(speichereListen).mockImplementation(async (_id, l) => (gespeichert = [...l].sort((a, b) => a.name.localeCompare(b.name))));
      vi.mocked(ladeLebendeListe).mockImplementation(async (_id, a) => ergebnis(a));
      vi.mocked(ladeFormular).mockResolvedValue({ felder: [{ kennung: "beruf", name: "Beruf", art: "text", optionen: [], ziel: [], mehrfach: false, mit_zeit: false, mit_rolle: false, geheim: false, vorschlaege: [] }], staende: [] });
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Listen" }));
      expect(await screen.findByRole("heading", { name: "Elfen" })).toBeTruthy();
      expect(await screen.findByText(/Lebewesen · Volk: Elfen · 2 Einträge/)).toBeTruthy();
      expect(screen.queryByRole("table"), "als Aufzählung").toBeNull();

      await fireEvent.click(screen.getByRole("button", { name: "Neue Liste" }));
      const dialog = within(await screen.findByRole("dialog", { name: "Neue Liste" }));
      await fireEvent.input(dialog.getByRole("textbox", { name: "Name der Liste" }), { target: { value: "Bäcker" } });
      await fireEvent.change(dialog.getByRole("combobox", { name: "Kategorie" }), { target: { value: "lebewesen" } });
      await fireEvent.change(await dialog.findByRole("combobox", { name: "Bedingung hinzufügen" }), { target: { value: "beruf" } });
      await fireEvent.input(dialog.getByRole("combobox", { name: "Wert für Beruf" }), { target: { value: "Bäcker" } });
      await fireEvent.click(dialog.getByRole("checkbox", { name: "Beruf" }));
      expect(await dialog.findByText("Passt auf 2 Artikel.")).toBeTruthy();
      await fireEvent.click(dialog.getByRole("button", { name: "Speichern" }));
      await waitFor(() =>
        expect(speichereListen).toHaveBeenLastCalledWith("abcdefgh12345", [
          { name: "Elfen", kategorie: "lebewesen", form: "aufzaehlung" },
          { name: "Bäcker", ueberschrift: null, kategorie: "lebewesen", unter: null, spalten: ["beruf"], form: "tabelle", bedingung: [{ feld: "beruf", wert: "Bäcker" }] },
        ]),
      );
      expect(await screen.findByRole("heading", { name: "Bäcker" })).toBeTruthy();
      expect(screen.getByRole("table")).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Löschen" }));
      await waitFor(() => expect(vi.mocked(speichereListen).mock.lastCall![1].map((l) => l.name)).toEqual(["Elfen"]));
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(gespeichert.map((l) => l.name)).toEqual(["Bäcker", "Elfen"]));
    });
  });

  describe("Stammbäume", () => {
    const baum = (): Baumansicht => ({
      kennung: "baum00001",
      titel: "Stammbaum Müller",
      roh: {
        rahmen: "gewoehnlich-gold",
        familie: "fam000001",
        personen: [
          { id: "anna00001", x: 0, y: 0 },
          { id: "bert00001", x: 200, y: 0 },
          { id: "platz-x1", name: "Unbekannte Mutter", x: 400, y: 0 },
        ],
      },
      familie: { kennung: "fam000001", titel: "Haus Müller", nur_spielleitung: false },
      personen: [
        { id: "anna00001", titel: "Anna", platzhalter: false, artikel: anna, rahmen: "hoher-adel-rot", eigener_rahmen: "hoher-adel-rot", x: 0, y: 0, symbole: [{ feld: "Volk", kennung: "elfen0001", titel: "Elfen", bild: null }] },
        { id: "bert00001", titel: "Bert", platzhalter: false, artikel: bert, rahmen: "gewoehnlich-gold", eigener_rahmen: null, x: 200, y: 0, symbole: [] },
        { id: "platz-x1", titel: "Unbekannte Mutter", platzhalter: true, artikel: null, rahmen: "gewoehnlich-gold", eigener_rahmen: null, x: 400, y: 0, symbole: [] },
      ],
      linien: [{ von: "anna00001", art: "ehe", artname: "Ehe", nach: "bert00001", name: null, eltern: false, nur_spielleitung: false, im_baum: false }],
      arten: [
        { kennung: "eltern", name: "Elternteil", gegenstueck: "kind", frei: false, eltern: true },
        { kennung: "kind", name: "Kind", gegenstueck: "eltern", frei: false, eltern: false },
        { kennung: "ehe", name: "Ehe", gegenstueck: null, frei: false, eltern: false },
      ],
    });

    /** Öffnet den Baum über den Artikel von Anna. */
    async function oeffneBaum(b: Baumansicht, bearbeiten = true) {
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => ({
        ...ansicht(kennung === "anna00001" ? anna : bert, "<p>Text.</p>"),
        ...(kennung === "anna00001" ? { ist_stammbaum: true } : {}),
        stammbaeume: [{ kennung: "baum00001", titel: "Stammbaum Müller", nur_spielleitung: false }],
      }));
      vi.mocked(ladeStammbaum).mockImplementation(async () => b);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: /Stammbaum öffnen/ }));
      expect(await screen.findByRole("heading", { name: "Stammbaum Müller" })).toBeTruthy();
      if (bearbeiten) await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
    }

    it("ändert ohne „Bearbeiten“ nichts, Verschieben und Zoomen gehen trotzdem (0.5.1)", async () => {
      vi.mocked(speichereStammbaum).mockClear();
      await oeffneBaum(baum(), false);
      const person = await screen.findByRole("button", { name: "Bert öffnen" });
      const flaecheBaum = screen.getByRole("application", { name: /Stammbaum-Fläche/ });
      expect(screen.queryByRole("button", { name: "Person hinzufügen" })).toBeNull();
      expect(screen.queryByRole("button", { name: /Rahmen, Linien und mehr/ })).toBeNull();
      const lage = () => document.querySelector<HTMLElement>(".stammbaum .ebene")!.style.transform;
      const vorher = lage();
      const ort = person.closest<HTMLElement>("[data-person]")!.style.left;
      await fireEvent.pointerDown(person, { button: 0, pointerId: 1, clientX: 100, clientY: 100 });
      await fireEvent.pointerMove(flaecheBaum, { pointerId: 1, clientX: 180, clientY: 130 });
      await fireEvent.pointerUp(flaecheBaum, { pointerId: 1, clientX: 180, clientY: 130 });
      expect(lage(), "der Ausschnitt wandert").not.toBe(vorher);
      expect(person.closest<HTMLElement>("[data-person]")!.style.left, "die Person bleibt").toBe(ort);
      await fireEvent.click(screen.getByRole("button", { name: "Größer" }));
      for (const l of document.querySelectorAll(".linie .treffer")) await fireEvent.click(l);
      expect(screen.queryByRole("dialog")).toBeNull();
      expect(speichereStammbaum).not.toHaveBeenCalled();
      await fireEvent.click(screen.getByRole("button", { name: "Bearbeiten" }));
      expect(screen.getByRole("button", { name: /Person hinzufügen/ })).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Fertig" }));
      expect(screen.queryByRole("button", { name: /Person hinzufügen/ })).toBeNull();
    });

    it("merkt Zoom und Stelle als Standard, Strg+Z nimmt das zurück (D3, D5)", async () => {
      const b = baum();
      await oeffneBaum(b);
      vi.mocked(speichereStammbaum).mockImplementation(async (_id, _k, neu) => void (b.roh = JSON.parse(JSON.stringify(neu))));
      expect(screen.queryByRole("button", { name: "Standard entfernen" })).toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Als Standard merken" }));
      expect(await screen.findByText(/öffnet sich ab jetzt so/)).toBeTruthy();
      const start = b.roh.start!;
      expect(start.zoom).toBeGreaterThan(0);
      await fireEvent.click(screen.getByRole("button", { name: "Standard entfernen" }));
      await waitFor(() => expect(b.roh.start ?? null).toBeNull());
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(b.roh.start).toEqual(start));
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(b.roh.start ?? null).toBeNull());
    });

    it("zeigt eine Person, deren Artikel im Papierkorb liegt, blass mit Hinweis", async () => {
      const b = baum();
      b.personen[1] = { ...b.personen[1], artikel: null, im_papierkorb: true };
      await oeffneBaum(b);
      const karte = screen.getByRole("button", { name: "Bert, im Papierkorb" });
      expect(karte.textContent).toContain("im Papierkorb");
      expect(karte.closest(".person")!.classList.contains("imkorb")).toBe(true);
      await fireEvent.click(karte);
      expect(await screen.findByText(/„Bert“ liegt im Papierkorb/)).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Stammbaum Müller" }), "der Baum bleibt offen").toBeTruthy();
    });

    // Fehlerbericht vom 17.12.2026, Fehler 1: Der Knopf vergaß die Person, bevor er sie öffnete.
    it("öffnet über „Artikel öffnen“ im Fenster einer Person ihren Artikel", async () => {
      await oeffneBaum(baum());
      await fireEvent.click(screen.getByRole("button", { name: "Anna: Rahmen, Linien und mehr" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Artikel öffnen" }));
      await waitFor(() => expect(screen.queryByRole("heading", { name: "Stammbaum Müller" }), "der Artikel steht jetzt vorn").toBeNull());
      expect(await flaeche().findByRole("heading", { level: 1, name: "Anna" })).toBeTruthy();
      expect(meldeFehler, "kein Fehler im Bericht").not.toHaveBeenCalled();
    });

    // P-08: Nach einem Ziehen schluckte der Knopf den ersten Klick; zurück im Baum steht derselbe Ausschnitt.
    it("öffnet den Artikel auch nach einem Ziehen und kehrt zum selben Ausschnitt zurück (P-08)", async () => {
      await oeffneBaum(baum());
      const ebene = () => document.querySelector<HTMLElement>(".ebene")!.style.transform;
      // Erst steht der eingepasste Ausschnitt, dann wird gezoomt.
      await new Promise((r) => requestAnimationFrame(() => r(null)));
      await new Promise((r) => setTimeout(r, 20));
      await fireEvent.click(screen.getByRole("button", { name: "Größer" }));
      await fireEvent.click(screen.getByRole("button", { name: "Größer" }));
      const ausschnitt = ebene();
      // Bert wird verschoben, dann über das Fenster Anna geöffnet.
      const bert = screen.getByRole("button", { name: "Bert öffnen" });
      const flaecheEl = bert.closest("[aria-label^='Stammbaum-Fläche']") as HTMLElement;
      await fireEvent.pointerDown(bert, { button: 0, clientX: 10, clientY: 10, pointerId: 1 });
      await fireEvent.pointerMove(flaecheEl, { clientX: 80, clientY: 60, pointerId: 1 });
      await fireEvent.pointerUp(flaecheEl, { clientX: 80, clientY: 60, pointerId: 1 });
      await fireEvent.click(screen.getByRole("button", { name: "Anna: Rahmen, Linien und mehr" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Artikel öffnen" }));
      expect(await flaeche().findByRole("heading", { level: 1, name: "Anna" }), "der erste Klick öffnet").toBeTruthy();
      // Zurück in den Baum: derselbe Ausschnitt.
      await fireEvent.click(await screen.findByRole("button", { name: /Stammbaum öffnen/ }));
      expect(await screen.findByRole("heading", { name: "Stammbaum Müller" })).toBeTruthy();
      await waitFor(() => expect(ebene()).toBe(ausschnitt));
    });

    // Fehlerbericht vom 17.12.2026, Fehler 2 (Fall Garvius): Ein doppeltes Zeichen hielt den ganzen Baum an.
    it("zeichnet den Baum auch, wenn eine Person ein Zeichen doppelt trägt", async () => {
      const b = baum();
      const elfen = b.personen[0].symbole[0];
      b.personen[0].symbole = [elfen, { ...elfen, feld: "Mitgliedschaft" }];
      await oeffneBaum(b);
      expect(screen.getByRole("button", { name: "Anna öffnen" })).toBeTruthy();
      expect(screen.getByRole("button", { name: "Bert öffnen" }), "die übrigen Personen erscheinen auch").toBeTruthy();
      expect(meldeFehler).not.toHaveBeenCalled();
    });

    it("öffnet den Baum aus dem Artikel, knüpft Linien, ordnet und wählt Rahmen", async () => {
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => ({
        ...ansicht(kennung === "anna00001" ? anna : bert, "<p>Text.</p>"),
        ...(kennung === "anna00001" ? { ist_stammbaum: true } : {}),
        stammbaeume: [{ kennung: "baum00001", titel: "Stammbaum Müller", nur_spielleitung: false }],
      }));
      vi.mocked(ladeStammbaum).mockImplementation(async () => baum());
      let gespeichert: Stammbaum | null = null;
      vi.mocked(speichereStammbaum).mockImplementation(async (_id, _k, b) => void (gespeichert = b));
      vi.mocked(knuepfeNeueLinie).mockResolvedValue(undefined);
      vi.mocked(loeseLinie).mockResolvedValue(false);
      vi.mocked(setzeRahmen).mockResolvedValue(undefined);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      // Unten im Artikel stehen die Stammbäume, in denen er vorkommt.
      expect(await screen.findByRole("heading", { name: /Stammbäume · 1/ })).toBeTruthy();
      await fireEvent.click(await screen.findByRole("button", { name: /Stammbaum öffnen/ }));
      expect(await screen.findByRole("heading", { name: "Stammbaum Müller" })).toBeTruthy();
      await waitFor(() => expect(ladeStammbaum).toHaveBeenCalledWith("abcdefgh12345", "anna00001"));
      expect(screen.getByRole("button", { name: "Anna öffnen" })).toBeTruthy();
      expect(screen.getByRole("button", { name: "Platzhalter Unbekannte Mutter" })).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Bearbeiten" }));
      expect(screen.getByRole("button", { name: "Platzhalter Unbekannte Mutter bearbeiten" })).toBeTruthy();
      expect(screen.getByRole("link", { name: "Volk: Elfen" })).toBeTruthy();
      const bilder = Array.from(document.querySelectorAll<HTMLImageElement>(".rahmenbild")).map((b) => b.getAttribute("src"));
      expect(bilder).toEqual(["/rahmen/hoher-adel-rot.png", "/rahmen/gewoehnlich-gold.png", "/rahmen/gewoehnlich-gold.png"]);

      // Im Baum suchen: Satzzeichen stören nicht, die Person wird hervorgehoben.
      await fireEvent.input(screen.getByRole("combobox", { name: "Person im Baum suchen" }), { target: { value: "bert." } });
      await fireEvent.submit(screen.getByRole("combobox", { name: "Person im Baum suchen" }).closest("form")!);
      await waitFor(() => expect(document.querySelector('[data-person="bert00001"]')?.classList.contains("markiert")).toBe(true));
      await fireEvent.input(screen.getByRole("combobox", { name: "Person im Baum suchen" }), { target: { value: "Zora" } });
      expect(screen.getByText("Niemand im Baum heißt so")).toBeTruthy();
      // Wer schon im Baum steht, wird beim Hinzufügen gezeigt statt verschwiegen.
      vi.mocked(sucheImWiki).mockResolvedValue({ treffer: [{ artikel: anna, kategorie: "Lebewesen", im_titel: true, ausschnitt: null, ausschnitt_geheim: false, bereich: "abcdefgh12345", bereichsname: "World of Empire" }], gesamt: 1 });
      await fireEvent.click(screen.getByRole("button", { name: "Person hinzufügen" }));
      await fireEvent.input(screen.getByRole("combobox", { name: "Vorhandenen Artikel suchen" }), { target: { value: "Anna" } });
      await fireEvent.click(await screen.findByRole("option", { name: /Anna.*steht schon im Baum/ }));
      await waitFor(() => expect(screen.queryByRole("combobox", { name: "Vorhandenen Artikel suchen" })).toBeNull());
      await waitFor(() => expect(document.querySelector('[data-person="anna00001"]')?.classList.contains("markiert")).toBe(true));

      // Ohne Ziehen: über das Zahnrad eine Linie knüpfen.
      await fireEvent.click(screen.getByRole("button", { name: "Bert: Rahmen, Linien und mehr" }));
      const fenster = within(screen.getByRole("dialog", { name: "Bert" }));
      expect(fenster.getByText("Ehe: Anna und Bert")).toBeTruthy();
      await fireEvent.change(fenster.getByRole("combobox", { name: "Linie knüpfen zu" }), { target: { value: "anna00001" } });
      await fireEvent.click(fenster.getByRole("button", { name: "Weiter" }));
      const neu = within(await screen.findByRole("dialog", { name: "Neue Linie" }));
      await fireEvent.click(neu.getByRole("radio", { name: "Anna ist Elternteil von Bert" }));
      await fireEvent.click(neu.getByRole("checkbox", { name: "Nur für die Spielleitung" }));
      await fireEvent.click(neu.getByRole("button", { name: "Linie knüpfen" }));
      await waitFor(() => expect(knuepfeNeueLinie).toHaveBeenCalledWith("abcdefgh12345", "anna00001", "bert00001", "eltern", "anna00001", null, true, null));
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(loeseLinie).toHaveBeenCalledWith("abcdefgh12345", "anna00001", "bert00001", "eltern", "anna00001", null));

      // Rahmen je Person.
      await fireEvent.click(screen.getByRole("button", { name: "Bert: Rahmen, Linien und mehr" }));
      await fireEvent.click(within(screen.getByRole("dialog", { name: "Bert" })).getByRole("radio", { name: "Kleiner Adel · Silber" }));
      await waitFor(() => expect(setzeRahmen).toHaveBeenCalledWith("abcdefgh12345", "bert00001", "kleiner-adel-silber"));
      await fireEvent.click(within(screen.getByRole("dialog", { name: "Bert" })).getByRole("button", { name: "Schließen" }));

      // Nach Generationen ordnen: verheiratete stehen nebeneinander, der Platzhalter ohne Linie darunter.
      await fireEvent.click(screen.getByRole("button", { name: "Nach Generationen ordnen" }));
      await waitFor(() => expect(gespeichert).not.toBeNull());
      const orte = Object.fromEntries((gespeichert!.personen ?? []).map((p) => [p.id, [p.x, p.y]]));
      expect(orte["anna00001"][1]).toBe(orte["bert00001"][1]);
      expect(orte["platz-x1"][1]).toBeGreaterThan(orte["anna00001"][1]);
      expect(gespeichert!.personen?.find((p) => p.id === "platz-x1")?.name).toBe("Unbekannte Mutter");

      // Ein Klick auf eine Person öffnet ihren Artikel.
      await fireEvent.click(screen.getByRole("button", { name: "Bert öffnen" }));
      await waitFor(() => expect(ladeArtikelansicht).toHaveBeenLastCalledWith("abcdefgh12345", "bert00001"));
    }, 15000);

    it("meldet eine Linie, die es schon gibt, und verliert beim Schließen nichts Getipptes (0.4.9)", async () => {
      const b = baum();
      b.arten = [...b.arten, { kennung: "eigenes", name: "Eigenes", gegenstueck: null, frei: true, eltern: false }];
      b.linien = b.linien.map((l) => (l.art === "ehe" ? { ...l, zeit: { von: 1210, bis: null } } : l));
      vi.mocked(knuepfeNeueLinie).mockResolvedValue(undefined);
      vi.mocked(loeseLinie).mockResolvedValue(false);
      await oeffneBaum(b);
      vi.mocked(knuepfeNeueLinie).mockClear();
      await fireEvent.click(screen.getByRole("button", { name: "Bert: Rahmen, Linien und mehr" }));
      await fireEvent.change(screen.getByRole("combobox", { name: "Linie knüpfen zu" }), { target: { value: "anna00001" } });
      await fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
      const neu = within(await screen.findByRole("dialog", { name: "Neue Linie" }));
      const knopf = neu.getByRole("button", { name: "Linie knüpfen" }) as HTMLButtonElement;
      await fireEvent.click(neu.getByRole("radio", { name: /^Ehe/ }));
      expect(neu.getByText(/Diese Linie gibt es schon/)).toBeTruthy();
      expect(knopf.disabled).toBe(true);
      await fireEvent.click(neu.getByRole("radio", { name: /^Eigenes/ }));
      expect(neu.queryByText(/Diese Linie gibt es schon/)).toBeNull();
      expect(knopf.disabled).toBe(false);
      await fireEvent.input(neu.getByRole("textbox", { name: "Name der Verbindung" }), { target: { value: "Schwurbruder" } });
      await druecke("Escape");
      expect(screen.getByRole("alertdialog", { name: "Eingaben verwerfen?" })).toBeTruthy();
      await druecke("Escape");
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect((neu.getByRole("textbox", { name: "Name der Verbindung" }) as HTMLInputElement).value).toBe("Schwurbruder");
      await fireEvent.click(neu.getByRole("button", { name: "Abbrechen" }));
      await fireEvent.click(screen.getByRole("button", { name: "Verwerfen" }));
      expect(screen.queryByRole("dialog")).toBeNull();
      expect(knuepfeNeueLinie).not.toHaveBeenCalled();

      // Lösen und zurückholen bringt auch den Zeitraum zurück.
      await fireEvent.click(screen.getByRole("button", { name: "Bert: Rahmen, Linien und mehr" }));
      await fireEvent.click(screen.getByRole("button", { name: "Lösen" }));
      await waitFor(() => expect(rueckKnopf().title).toContain("gelöst"));
      await druecke("Escape");
      vi.mocked(ladeStammbaum).mockResolvedValueOnce({ ...b, linien: [] });
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(knuepfeNeueLinie).toHaveBeenCalledTimes(1));
      expect(vi.mocked(knuepfeNeueLinie).mock.calls[0].at(-1)).toEqual({ von: 1210, bis: null });
    }, 15000);

    it("speichert den getippten Namen eines Platzhalters auch, wenn Esc das Fenster schließt (0.4.9)", async () => {
      let gespeichert: Stammbaum | null = null;
      vi.mocked(speichereStammbaum).mockImplementation(async (_id, _k, x) => void (gespeichert = x));
      await oeffneBaum(baum());
      await fireEvent.click(screen.getByRole("button", { name: "Platzhalter Unbekannte Mutter bearbeiten" }));
      await fireEvent.input(screen.getByRole("textbox", { name: "Name des Platzhalters" }), { target: { value: "Mutter Ida" } });
      await druecke("Escape");
      expect(screen.queryByRole("dialog")).toBeNull();
      await waitFor(() => expect(gespeichert?.personen?.find((p) => p.id === "platz-x1")?.name).toBe("Mutter Ida"));
      expect(speichereStammbaum).toHaveBeenCalledTimes(1);
    });

    it("legt aus einer Familie einen Baum an", async () => {
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => ({ ...ansicht(kennung === "anna00001" ? anna : bert, "<p>Text.</p>"), typ: "familien" }));
      vi.mocked(legeStammbaumAn).mockResolvedValue("baum00001");
      vi.mocked(ladeStammbaum).mockImplementation(async () => baum());
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: /Stammbaum anlegen/ }));
      const fenster = within(screen.getByRole("dialog", { name: "Neuer Stammbaum" }));
      expect((fenster.getByRole("textbox", { name: "Titel" }) as HTMLInputElement).value).toBe("Stammbaum Anna");
      await fireEvent.click(fenster.getByRole("radio", { name: "Hoher Adel · Gold" }));
      await fireEvent.click(fenster.getByRole("button", { name: "Anlegen" }));
      await waitFor(() => expect(legeStammbaumAn).toHaveBeenCalledWith("abcdefgh12345", "Stammbaum Anna", "hoher-adel-gold", "anna00001"));
      expect(await screen.findByRole("heading", { name: "Stammbaum Müller" })).toBeTruthy();
    });

    // Schritt 6: Verweis-Pfeil, Ansichtsschalter und Rahmen für Platzhalter.
    it("setzt einen Verweis-Pfeil, fragt nach den Kindern und öffnet den Zielbaum", async () => {
      const b = baum();
      b.personen.push({ id: "kind00001", titel: "Kind", platzhalter: false, artikel: { ...bert, kennung: "kind00001", titel: "Kind" }, rahmen: "gewoehnlich-gold", eigener_rahmen: null, x: 100, y: 330, symbole: [] });
      b.roh.personen!.push({ id: "kind00001", x: 100, y: 330 });
      b.linien.push({ von: "kind00001", art: "eltern", artname: "Elternteil", nach: "anna00001", name: null, eltern: true, nur_spielleitung: false, im_baum: false });
      b.baeume = [{ kennung: "baum00002", titel: "Stammbaum Huber", familie: null }];
      let gespeichert: Stammbaum | null = null;
      vi.mocked(speichereStammbaum).mockImplementation(async (_id, _k, x) => void (gespeichert = x));
      await oeffneBaum(b);
      await fireEvent.click(screen.getByRole("button", { name: "Anna: Rahmen, Linien und mehr" }));
      const fenster = within(screen.getByRole("dialog", { name: "Anna" }));
      await fireEvent.change(fenster.getByRole("combobox", { name: "Pfeil für" }), { target: { value: "bert00001" } });
      await fireEvent.change(fenster.getByRole("combobox", { name: "Stammbaum, in dem es weitergeht" }), { target: { value: "baum00002" } });
      await fireEvent.click(fenster.getByRole("button", { name: "Pfeil setzen" }));
      const frage = within(await screen.findByRole("dialog", { name: "Kinder im Baum" }));
      expect(frage.getByText(/Kind\./)).toBeTruthy();
      await fireEvent.click(frage.getByRole("button", { name: "Herausnehmen" }));
      await waitFor(() => expect(gespeichert).not.toBeNull());
      expect(gespeichert!.weiter).toEqual([{ personen: ["anna00001", "bert00001"], baum: "baum00002" }]);
      expect(gespeichert!.personen?.some((p) => p.id === "kind00001"), "das Kind steht nur noch im Zielbaum").toBe(false);

      // Der Pfeil steht unter dem Paar und öffnet den anderen Baum.
      vi.mocked(ladeStammbaum).mockImplementation(async () => ({ ...b, verweise: [{ personen: ["anna00001", "bert00001"], baum: "baum00002", titel: "Stammbaum Huber", wappen: "wappen/huber.png", fehlt: false }] }));
      await fireEvent.click(screen.getByRole("button", { name: "Größer" }));
      await druecke("z", { ctrlKey: true });
      const pfeil = await screen.findByRole("button", { name: "Linie geht weiter in Stammbaum Huber" });
      expect(pfeil.querySelector(".pfeilwappen")).toBeTruthy();
      await fireEvent.click(pfeil);
      await waitFor(() => expect(ladeStammbaum).toHaveBeenLastCalledWith("abcdefgh12345", "baum00002"));
    });

    it("schaltet Namen an Linien, Schriftgröße und Einrasten je Baum", async () => {
      const b = baum();
      b.linien[0] = { ...b.linien[0], name: "Bund der Rosen" };
      let gespeichert: Stammbaum | null = null;
      // Gespeichertes kommt beim nächsten Laden zurück.
      vi.mocked(speichereStammbaum).mockImplementation(async (_id, _k, x) => void ((gespeichert = x), (b.roh = x)));
      await oeffneBaum(b);
      expect(screen.getByText("Bund der Rosen")).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Namen an Linien ausblenden" }));
      await waitFor(() => expect(gespeichert?.namen_aus).toBe(true));
      await waitFor(() => expect(screen.queryByText("Bund der Rosen")).toBeNull());
      expect(screen.getByRole("button", { name: "Namen an Linien zeigen" })).toBeTruthy();
      await fireEvent.change(screen.getByRole("combobox", { name: "Schriftgröße im Baum" }), { target: { value: "140" } });
      await waitFor(() => expect(gespeichert?.textgroesse).toBe(140));
      await fireEvent.click(screen.getByRole("button", { name: "Einrasten ausschalten" }));
      await waitFor(() => expect(gespeichert?.einrasten_aus).toBe(true));
    });

    it("gibt einem Platzhalter einen eigenen Rahmen, ohne einen Artikel anzulegen", async () => {
      let gespeichert: Stammbaum | null = null;
      vi.mocked(speichereStammbaum).mockImplementation(async (_id, _k, x) => void (gespeichert = x));
      vi.mocked(setzeRahmen).mockClear();
      await oeffneBaum(baum());
      await fireEvent.click(screen.getByRole("button", { name: "Unbekannte Mutter: Rahmen, Linien und mehr" }));
      await fireEvent.click(within(screen.getByRole("dialog", { name: "Unbekannte Mutter" })).getByRole("radio", { name: "Kleiner Adel · Silber" }));
      await waitFor(() => expect(gespeichert).not.toBeNull());
      expect(gespeichert!.personen?.find((p) => p.id === "platz-x1")?.rahmen).toBe("kleiner-adel-silber");
      expect(setzeRahmen).not.toHaveBeenCalled();
    });
  });

  describe("Lese-Ecke", () => {
    let gespeichert: LeseEcke;
    const mitArtikeln = (e: LeseEcke) => ({ ...e, artikel: { anna00001: anna, bert00001: bert } });
    beforeEach(() => {
      for (const k of Object.keys(leseecken)) delete leseecken[k];
      gespeichert = { favoriten: ["bert00001"], ordner: [{ name: "Spielabend", voruebergehend: true, artikel: ["bert00001"] }] };
      vi.mocked(ladeLeseEcke).mockImplementation(async () => mitArtikeln(gespeichert));
      let n = 0;
      vi.mocked(speichereLeseEcke).mockImplementation(async (_id, e) => {
        gespeichert = { ...e, notiz: e.notiz?.map((x) => (x.id ? x : { ...x, id: `neu${++n}` })) };
        e = gespeichert;
        return mitArtikeln(e);
      });
    });

    it("merkt Artikel, legt sie in Ordner und hält Notiz und Spitznamen fest", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      // Die Lese-Ecke steht im Wiki gleich unter dem Dashboard (E-145).
      const leiste = seitenleiste();
      const eintraege = leiste.getAllByRole("button").map((b) => b.textContent?.trim());
      expect(eintraege.findIndex((t) => t?.startsWith("Lese-Ecke")), "gleich unter dem Dashboard").toBe(eintraege.indexOf("Dashboard") + 1);
      expect(await leiste.findByText("1 gemerkt")).toBeTruthy();

      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      const merken = await screen.findByRole("button", { name: /Merken/ });
      await fireEvent.click(merken);
      // „Merken“ fragt, wohin (0.4.2); nichts geschieht vor der Wahl.
      expect(gespeichert.favoriten).toEqual(["bert00001"]);
      await fireEvent.click(within(screen.getByRole("group", { name: "Wo merken?" })).getByRole("checkbox", { name: "Favoriten" }));
      await waitFor(() => expect(gespeichert.favoriten).toEqual(["bert00001", "anna00001"]));
      expect(await screen.findByRole("button", { name: /Gemerkt/ })).toBeTruthy();

      const ecke = within(screen.getByRole("region", { name: "Meine Lese-Ecke" }));
      await fireEvent.click(ecke.getByRole("button", { name: /Spielabend/ }));
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001", "anna00001"]));
      await fireEvent.input(ecke.getByRole("textbox", { name: "Neuer Ordner" }), { target: { value: "Verdächtige" } });
      await fireEvent.click(ecke.getByRole("button", { name: "Anlegen" }));
      await waitFor(() => expect(gespeichert.ordner?.map((o) => o.name)).toEqual(["Spielabend", "Verdächtige"]));

      const spitz = ecke.getByRole("textbox", { name: "Meine Spitznamen, mit Komma getrennt" });
      await fireEvent.input(spitz, { target: { value: "Müllerin, Die Flinke" } });
      await fireEvent.blur(spitz);
      await waitFor(() => expect(gespeichert.spitznamen).toEqual({ anna00001: ["Müllerin", "Die Flinke"] }));
      // Beliebig viele Notizen je Artikel. Die Spielleitung schreibt immer nur
      // für sich; „Nur für mich“ gibt es nur für Spieler (Schritt 10).
      for (const text of ["Weiß mehr, als sie sagt.", "Hat einen Hund."]) {
        await fireEvent.click(await ecke.findByRole("button", { name: "Neue Notiz" }));
        await fireEvent.input(ecke.getByRole("textbox", { name: "Meine Notiz" }), { target: { value: text } });
        expect(ecke.queryByRole("checkbox", { name: "Nur für mich" })).toBeNull();
        await fireEvent.click(ecke.getByRole("button", { name: "Notiz speichern" }));
        await waitFor(() => expect(gespeichert.notiz?.map((n) => n.text)).toContain(text));
      }
      expect(gespeichert.notiz).toEqual([
        expect.objectContaining({ artikel: "anna00001", text: "Weiß mehr, als sie sagt.", fuer_admin: false }),
        expect.objectContaining({ artikel: "anna00001", text: "Hat einen Hund.", fuer_admin: false }),
      ]);
      expect(await ecke.findByText("Hat einen Hund.")).toBeTruthy();

      // Strg+Z nimmt die letzte Änderung zurück.
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(gespeichert.notiz?.map((n) => n.text)).toEqual(["Weiß mehr, als sie sagt."]));
    }, 10000);

    it("merkt einen Artikel in mehreren und in einem neuen Ordner (0.4.2)", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: /Merken/ }));
      const wahl = within(screen.getByRole("group", { name: "Wo merken?" }));
      await fireEvent.click(await wahl.findByRole("checkbox", { name: "Spielabend" }));
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001", "anna00001"]));
      await fireEvent.input(wahl.getByRole("textbox", { name: "Neuer Ordner zum Merken" }), { target: { value: "Verdächtige" } });
      await fireEvent.click(wahl.getByRole("button", { name: "Ordner anlegen und merken" }));
      await waitFor(() => expect(gespeichert.ordner?.[1]).toEqual({ name: "Verdächtige", artikel: ["anna00001"] }));
      expect(gespeichert.favoriten, "Favoriten bleiben unberührt").toEqual(["bert00001"]);
      expect(screen.getByRole("button", { name: /Gemerkt/ })).toBeTruthy();
      await fireEvent.click(wahl.getByRole("checkbox", { name: "Spielabend" }));
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001"]));
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001", "anna00001"]));
    });

    it("holt Artikel direkt im Ordner und führt Favoriten und Notizen in der Seitenleiste (0.4.2)", async () => {
      vi.mocked(sucheImWiki).mockResolvedValue({ treffer: [{ artikel: anna, ausschnitt: null }], gesamt: 1, filter: { kategorien: [], unter: [], tags: [], staende: [], felder: [] } } as unknown as Awaited<ReturnType<typeof sucheImWiki>>);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Favoriten, Notizen und Ordner" }));
      const teile = within(await seitenleiste().findByRole("list", { name: "In der Lese-Ecke" }));
      await waitFor(() => expect(teile.getAllByRole("button").map((b) => b.textContent?.replace(/[\s\d▸]+/g, "")).filter(Boolean)).toEqual(["Favoriten", "Notizen", "Spielabend"]));
      await fireEvent.click(teile.getByRole("button", { name: "Spielabend" }));
      const feld = await screen.findByRole("combobox", { name: "Artikel in Ordner „Spielabend“ legen" });
      await fireEvent.focus(feld);
      await fireEvent.input(feld, { target: { value: "An" } });
      const treffer = await screen.findByRole("option", { name: /Anna/ });
      await fireEvent.pointerDown(treffer);
      await fireEvent.mouseDown(treffer);
      await fireEvent.click(treffer);
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001", "anna00001"]));
    });

    it("liest Weltdaten mit Vorschau ein, sammelt Prüffälle in der Lese-Ecke und nimmt alles zurück", async () => {
      const w = (kennung: string, titel: string, stand: string, extra: object = {}) => ({
        kennung, titel, name: titel, name_passt: true, stand, alt_stand: "Altstand", abgeschlossen: false, pruefen: false, grundlage: "Direkt", begruendung: "Haupttext bis 1250", alt_schlagworte: [], alt_fest: false, ...extra,
      });
      const liste = [w("kanka1", "Anna", "1252"), w("kanka2", "Bert", "1227", { abgeschlossen: true }), w("kanka3", "Clara", "Altstand", { pruefen: true, grundlage: "Prüfen" })];
      vi.mocked(pruefeWeltdaten).mockResolvedValue({ uebernahmen: liste, ohne_artikel: [[9999, "Niemand"]], neue_staende: ["1227"], doppelt: [] });
      vi.mocked(uebernimmWeltdaten).mockResolvedValue(3);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Wiki-Einstellungen" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Weltdaten-Datei wählen …" }));
      const vorschau = within(await screen.findByRole("region", { name: "Vorschau der Weltdaten" }));
      expect(vorschau.getByText(/bei 2 ändert sich der Stand/)).toBeTruthy();
      expect(vorschau.getByText(/sie kommen in die Liste der Stände: 1227/)).toBeTruthy();
      expect(vorschau.getByText(/Niemand \(9999\)/)).toBeTruthy();
      await fireEvent.click(vorschau.getByRole("radio", { name: /Prüfen \(1\)/ }));
      expect(vorschau.getByText("Clara")).toBeTruthy();
      expect(vorschau.queryByText("Anna")).toBeNull();
      await fireEvent.click(vorschau.getByRole("button", { name: "Für 3 Artikel übernehmen" }));
      await waitFor(() => expect(uebernimmWeltdaten).toHaveBeenCalledWith("abcdefgh12345", liste, ["1227"], false));
      await waitFor(() => expect(gespeichert.ordner?.find((o) => o.name === "Weltdaten prüfen")?.artikel).toEqual(["kanka3"]));
      expect(await screen.findByText(/Weltdaten eingelesen: 3 Artikel geändert/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(uebernimmWeltdaten).toHaveBeenLastCalledWith("abcdefgh12345", liste, [], true));
      await waitFor(() => expect(gespeichert.ordner?.some((o) => o.name === "Weltdaten prüfen")).toBe(false));
    });

    it("liest Familien mit Vorschau ein, legt Bäume an, ordnet sie und nimmt alles zurück", async () => {
      const person = (kennung: string, titel: string, extra: object = {}) => ({
        kennung, titel, name: titel, name_passt: true, familie: "Sturm", eltern: [], ehepartner: [], adoptiv_eltern: [], sicher: true, begruendung: "steht im Text", ...extra,
      });
      const liste = [
        person("kanka1", "Alrik", { ehepartner: [{ kennung: "kanka2", name: "Berta" }] }),
        person("kanka2", "Berta", { ehepartner: [{ kennung: "kanka1", name: "Alrik" }] }),
        person("kanka3", "Cora", { eltern: [{ kennung: "kanka1", name: "Alrik" }, { kennung: null, name: "Amme" }], sicher: false, begruendung: "erschlossen" }),
      ];
      vi.mocked(pruefeFamilien).mockResolvedValue({
        personen: liste, ohne_artikel: [], fehlerhaft: [], doppelt: [], neue_linien: 2,
        baeume: [{ familie: "Sturm", artikel: "fam000001", vorhanden: null, personen: 3, platzhalter: 1 }],
      });
      const protokoll = { linien: [["kanka1", {}], ["kanka3", {}]] as [string, unknown][], neue_baeume: ["baum00009"], ergaenzt: [] };
      vi.mocked(uebernimmFamilien).mockResolvedValue(protokoll);
      vi.mocked(nimmFamilienZurueck).mockResolvedValue(2);
      vi.mocked(ladeStammbaum).mockResolvedValue({
        kennung: "baum00009", titel: "Stammbaum Sturm", roh: { rahmen: "gewoehnlich-gold", personen: [{ id: "kanka1", x: 0, y: 0 }, { id: "kanka3", x: 200, y: 0 }] },
        familie: null, personen: [], arten: [],
        linien: [{ von: "kanka3", art: "eltern", artname: "Elternteil", nach: "kanka1", name: null, eltern: true, nur_spielleitung: false, im_baum: false }],
      });
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Wiki-Einstellungen" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Familien-Datei wählen …" }));
      const vorschau = within(await screen.findByRole("region", { name: "Vorschau der Familien" }));
      expect(vorschau.getByText(/2 Linien kommen neu dazu/)).toBeTruthy();
      expect(vorschau.getByText(/neuer Stammbaum, 3 Personen und 1 Platzhalter/)).toBeTruthy();
      expect(vorschau.getByText("Cora")).toBeTruthy();
      expect(vorschau.getByText(/Amme \(ohne Artikel\)/)).toBeTruthy();
      expect(vorschau.queryByText("Alrik"), "erst stehen nur die unsicheren da").toBeNull();
      await fireEvent.click(vorschau.getByRole("button", { name: "Für 3 Personen übernehmen" }));
      await waitFor(() => expect(uebernimmFamilien).toHaveBeenCalledWith("abcdefgh12345", liste));
      await waitFor(() => expect(speichereStammbaum).toHaveBeenCalled());
      const geordnet = vi.mocked(speichereStammbaum).mock.lastCall![2].personen!;
      expect(geordnet.find((p) => p.id === "kanka3")!.y, "das Kind steht unter dem Vater").toBeGreaterThan(geordnet.find((p) => p.id === "kanka1")!.y);
      await waitFor(() => expect(gespeichert.ordner?.find((o) => o.name === "Familien prüfen")?.artikel).toEqual(["kanka3"]));
      expect(await screen.findByText(/Familien eingelesen: 2 neue Linien, ein neuer Stammbaum/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(nimmFamilienZurueck).toHaveBeenCalledWith("abcdefgh12345", protokoll));
      await waitFor(() => expect(loescheArtikel).toHaveBeenCalledWith("abcdefgh12345", "baum00009"));
    });

    it("zeigt Ordner in Ordnern als eigene Seite und in der Seitenleiste, mit eigener Reihenfolge (0.5.1)", async () => {
      localStorage.removeItem("kaiserreich.seitenleiste");
      gespeichert = {
        favoriten: ["bert00001", "anna00001"],
        ordner: [
          { name: "Reise", artikel: ["anna00001", "bert00001"] },
          { name: "Norden", in: "Reise", artikel: ["bert00001"] },
          { name: "Burgen", in: "Norden", artikel: ["anna00001"] },
        ],
      };
      vi.mocked(ladeLeseEcke).mockImplementation(async () => ({ ...mitArtikeln(gespeichert), schlagworte: { anna00001: ["Adel"] } }));
      vi.mocked(speichereLeseEcke).mockImplementation(async (_id, e) => ({ ...mitArtikeln((gespeichert = e)), schlagworte: { anna00001: ["Adel"] } }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Favoriten, Notizen und Ordner" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Inhalt von Reise" }));
      const reise = within(seitenleiste().getByRole("list", { name: "Im Ordner Reise" }));
      expect(reise.getByRole("button", { name: "Anna" })).toBeTruthy();
      await fireEvent.click(reise.getByRole("button", { name: "Inhalt von Norden" }));
      expect(reise.getByRole("button", { name: "Burgen" })).toBeTruthy();
      expect(reise.queryByRole("button", { name: "Inhalt von Burgen" }), "ab der dritten Ebene führt der Klick auf die Seite").toBeNull();
      await fireEvent.click(seitenleiste().getByRole("button", { name: "Inhalt von Favoriten" }));
      expect(within(seitenleiste().getByRole("list", { name: "Favoriten" })).getAllByRole("button").map((b) => b.textContent?.trim())).toEqual(["Bert", "Anna"]);

      await fireEvent.click(seitenleiste().getByRole("button", { name: "Reise" }));
      expect(await flaeche().findByRole("heading", { name: "Reise" })).toBeTruthy();
      const kacheln = () => flaeche().getAllByRole("group", { name: /^(Anna|Bert)$/ }).map((g) => g.getAttribute("aria-label"));
      expect(kacheln()).toEqual(["Anna", "Bert"]);
      await fireEvent.change(flaeche().getByRole("combobox", { name: "Schlagwort" }), { target: { value: "Adel" } });
      expect(kacheln()).toEqual(["Anna"]);
      await fireEvent.change(flaeche().getByRole("combobox", { name: "Schlagwort" }), { target: { value: "" } });

      await fireEvent.click(flaeche().getByRole("button", { name: "Ordnen" }));
      await fireEvent.click(flaeche().getByRole("button", { name: "Anna nach hinten" }));
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001", "anna00001"]));
      await waitFor(() => expect(kacheln()).toEqual(["Bert", "Anna"]));
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel, "Strg+Z stellt auch die Reihenfolge wieder her").toEqual(["anna00001", "bert00001"]));

      // Ein Unterordner löst sich in den äußeren auf; nichts geht verloren.
      await fireEvent.click(within(flaeche().getByRole("list", { name: "Unterordner" })).getByRole("link", { name: /Norden/ }));
      expect(await flaeche().findByRole("heading", { name: "Norden" })).toBeTruthy();
      expect(within(flaeche().getByRole("combobox", { name: "Liegt in" })).getAllByRole("option").map((o) => o.textContent?.trim())).toEqual(["Lese-Ecke (oberste Ebene)", "Reise"]);
      await fireEvent.click(flaeche().getByRole("button", { name: "Ordner auflösen" }));
      await waitFor(() => expect(gespeichert.ordner?.map((o) => [o.name, o.in ?? null])).toEqual([["Reise", null], ["Burgen", "Reise"]]));
      expect(await flaeche().findByRole("heading", { name: "Reise" })).toBeTruthy();
    });

    it("merkt über die drei Punkte einer Kachel, ohne den Artikel zu öffnen (0.5.1)", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
      const punkte = (await flaeche().findAllByRole("button", { name: "Merken und mehr: Anna" }))[0];
      await fireEvent.click(punkte);
      let menue = within(screen.getByRole("group", { name: "Menü zu Anna" }));
      await fireEvent.click(menue.getByRole("button", { name: "Zu Favoriten hinzufügen" }));
      await waitFor(() => expect(gespeichert.favoriten).toEqual(["bert00001", "anna00001"]));
      expect(screen.queryByRole("group", { name: "Menü zu Anna" }), "danach ist das Menü zu").toBeNull();
      await fireEvent.click(punkte);
      menue = within(screen.getByRole("group", { name: "Menü zu Anna" }));
      expect(await menue.findByRole("button", { name: "Aus Favoriten entfernen" })).toBeTruthy();
      await fireEvent.click(menue.getByRole("button", { name: "In Ordner hinzufügen" }));
      await fireEvent.click(menue.getByRole("checkbox", { name: "Spielabend" }));
      await waitFor(() => expect(gespeichert.ordner?.[0].artikel).toEqual(["bert00001", "anna00001"]));
      await fireEvent.click(menue.getByRole("button", { name: "Spitznamen festlegen" }));
      await fireEvent.input(menue.getByRole("textbox", { name: "Eigene Spitznamen, mit Komma getrennt" }), { target: { value: "Müllerin" } });
      // Ein Klick daneben schließt das Menü und behält das Getippte.
      await fireEvent.pointerDown(document.body);
      await waitFor(() => expect(gespeichert.spitznamen).toEqual({ anna00001: ["Müllerin"] }));
      await fireEvent.click(punkte);
      await fireEvent.keyDown(screen.getByRole("group", { name: "Menü zu Anna" }), { key: "Escape" });
      expect(screen.queryByRole("group", { name: "Menü zu Anna" })).toBeNull();
      expect(document.activeElement).toBe(punkte);
      expect(flaeche().queryByRole("region", { name: "Meine Lese-Ecke" }), "der Artikel blieb zu").toBeNull();
    });

    it("zeigt die Lese-Ecke des Bereichs und die große Lese-Ecke im Hauptmenü", async () => {
      gespeichert = { ...gespeichert, notiz: [{ id: "n1", artikel: "anna00001", text: "Psst.", geaendert: "2026-12-10T10:00:00Z" }, { id: "n2", artikel: "anna00001", text: "Und noch etwas.", geaendert: "2026-12-11T10:00:00Z" }], spitznamen: { anna00001: ["Müllerin"] }, favoriten: ["bert00001", "weg000001"] };
      vi.mocked(ladeGrosseLeseEcke).mockImplementation(async () => [{ id: "abcdefgh12345", name: "Welt", ecke: mitArtikeln(gespeichert) }]);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: /Lese-Ecke/ }));
      expect(await screen.findByRole("heading", { name: /Favoriten · 2/ })).toBeTruthy();
      expect(screen.getByText("gelöschter Artikel")).toBeTruthy();
      expect(screen.getByText("Psst.")).toBeTruthy();
      expect(screen.getByText("Und noch etwas.")).toBeTruthy();
      expect(screen.queryByRole("heading", { name: "Pinnwände" }), "der leere Platz ist weg (0.5.7)").toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Ordner auflösen" }));
      await waitFor(() => expect(gespeichert.ordner).toEqual([]));

      // Notizen entstehen auch direkt hier, frei oder zu einem Artikel, und lassen sich ändern.
      await fireEvent.click(screen.getByRole("button", { name: "Neue Notiz" }));
      await fireEvent.input(screen.getByRole("textbox", { name: "Text der Notiz" }), { target: { value: "Für den nächsten Spielabend." } });
      await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
      await waitFor(() => expect(gespeichert.notiz?.find((n) => n.text === "Für den nächsten Spielabend.")?.artikel).toBe(""));
      expect(await screen.findByText("Freie Notizen")).toBeTruthy();
      await fireEvent.click(screen.getAllByRole("button", { name: "Bearbeiten" })[0]);
      await fireEvent.input(screen.getByRole("textbox", { name: "Text der Notiz" }), { target: { value: "Geändert." } });
      await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
      await waitFor(() => expect(gespeichert.notiz?.some((n) => n.text === "Geändert.")).toBe(true));

      if (!seitenleiste().queryByRole("button", { name: "Hauptmenü" })) await fireEvent.click(seitenleiste().getByRole("button", { name: /Allgemein/ }));
      await fireEvent.click(seitenleiste().getByRole("button", { name: "Hauptmenü" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Große Lese-Ecke" }));
      expect(await screen.findByRole("heading", { name: "Große Lese-Ecke" })).toBeTruthy();
      expect(screen.getByRole("heading", { name: "Welt" })).toBeTruthy();
    });
  });

  describe("Präsentationen", () => {
    const praesentation = (id: string, name: string, extra: Partial<Praesentation> = {}): Praesentation => ({
      id,
      name,
      art: "pptx",
      nur_spielleitung: true,
      datei: `D:/Welt/praesentationen/${id}/praesentation.pptx`,
      groesse: 2_500_000,
      hinzugefuegt: "2026-12-16T10:00:00Z",
      geaendert: "2026-12-16T10:00:00Z",
      verweise: [],
      ...extra,
    });
    const wer = praesentation("wer00001", "Wer bin ich", { verweise: [{ folie: 0, x: 30, y: 60, artikel: "anna00001" }] });
    const caer = praesentation("caer0001", "Caerlaea", { art: "pdf", nur_spielleitung: false, datei: "D:/Welt/praesentationen/caer0001/praesentation.pdf" });
    let ordnung: { ordner: { name: string; praesentationen: string[] }[]; ohne_ordner: string[] };
    const alle: Record<string, Praesentation> = {};
    beforeEach(() => {
      alle[wer.id] = structuredClone(wer);
      alle[caer.id] = structuredClone(caer);
      ordnung = { ordner: [{ name: "Sitzung 12", praesentationen: [wer.id] }], ohne_ordner: [caer.id] };
      const uebersicht = () => ({
        ordner: ordnung.ordner.map((o) => ({ name: o.name, praesentationen: o.praesentationen.map((i) => alle[i]) })),
        ohne_ordner: ordnung.ohne_ordner.map((i) => alle[i]),
      });
      vi.mocked(ladePraesentationen).mockImplementation(async () => uebersicht());
      vi.mocked(speicherePraesentationsordnung).mockImplementation(async (_id, o) => {
        ordnung = structuredClone(o);
        return o;
      });
      vi.mocked(ladePraesentation).mockImplementation(async (_id, p) => ({ ...alle[p], artikel: { anna00001: anna } }));
      vi.mocked(aenderePraesentation).mockImplementation(async (_id, p, name, nur, verweise) => {
        alle[p] = { ...alle[p], name, nur_spielleitung: nur, verweise };
        return { ...alle[p], artikel: { anna00001: anna, bert00001: bert } };
      });
      vi.mocked(wirfPraesentationWeg).mockResolvedValue("korb0001");
      vi.mocked(speicherePraesentation).mockImplementation(async (_id, p) => alle[p]);
      vi.mocked(holeAusPapierkorb).mockResolvedValue([]);
    });

    it("ordnet Präsentationen in Ordner und legt sie in den Papierkorb", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: /Präsentationen/ }));
      expect(await screen.findByRole("heading", { name: "Präsentationen" })).toBeTruthy();
      expect(screen.getByRole("region", { name: "Ordner Sitzung 12" }).textContent).toContain("Wer bin ich");
      expect(screen.getByText(/2,5 MB · nur Spielleitung/)).toBeTruthy();

      await fireEvent.input(screen.getByRole("textbox", { name: "Name des neuen Ordners" }), { target: { value: "Finale" } });
      await fireEvent.click(screen.getByRole("button", { name: "Ordner anlegen" }));
      await waitFor(() => expect(ordnung.ordner.map((o) => o.name)).toEqual(["Sitzung 12", "Finale"]));

      await fireEvent.change(await screen.findByRole("combobox", { name: "Ordner von Caerlaea" }), { target: { value: "Sitzung 12" } });
      await waitFor(() => expect(ordnung.ordner[0].praesentationen).toEqual([wer.id, caer.id]));
      await fireEvent.click(await screen.findByRole("button", { name: "Caerlaea nach oben" }));
      await waitFor(() => expect(ordnung.ordner[0].praesentationen).toEqual([caer.id, wer.id]));
      // Strg+Z nimmt das Verschieben zurück.
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(ordnung.ordner[0].praesentationen).toEqual([wer.id, caer.id]));

      // 0.5.1: Ein anderes Fenster hat inzwischen einen Ordner angelegt. Er bleibt.
      ordnung.ordner.push({ name: "Anderes Fenster", praesentationen: [] });
      await fireEvent.click(screen.getByRole("button", { name: "Caerlaea nach oben" }));
      await waitFor(() => expect(ordnung.ordner[0].praesentationen).toEqual([caer.id, wer.id]));
      expect(ordnung.ordner.map((o) => o.name)).toEqual(["Sitzung 12", "Finale", "Anderes Fenster"]);

      await fireEvent.click(screen.getByRole("button", { name: "Wer bin ich in den Papierkorb" }));
      await waitFor(() => expect(wirfPraesentationWeg).toHaveBeenCalledWith("abcdefgh12345", wer.id));
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledWith("korb0001"));
    });

    it("öffnet eine Präsentation, setzt einen Verweis auf die Folie und speichert", async () => {
      vi.stubGlobal("fetch", vi.fn(async () => new Response(new Uint8Array([80, 75, 3, 4]))));
      vi.mocked(sucheImWiki).mockResolvedValue({ treffer: [treffer(bert)], gesamt: 1 });
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: /Präsentationen/ }));
      await fireEvent.click(await screen.findByRole("link", { name: "Wer bin ich" }));
      expect(await screen.findByRole("heading", { name: "Wer bin ich" })).toBeTruthy();

      // DeckCraft im Rahmen spielen: seine Schnittstelle und seine Nachrichten.
      const rahmen = (await screen.findByTitle("Präsentations-Editor")) as HTMLIFrameElement;
      const fenster = rahmen.contentWindow!;
      let auswahl: unknown = null;
      const ausfuehren = vi.fn(async (befehl: string): Promise<unknown> => {
        if (befehl === "slide.inspect") return { shapes: [{ id: 7 }] };
        if (befehl === "shape.inspect") return { shape: { text: { paragraphs: [{ runs: [{ text: "Bert kommt.", props: {} }] }] } } };
        return null;
      });
      const ruhig = { showing: null as unknown, slideRect: [0, 0, 200, 100] };
      let auskunft = async () => ruhig;
      Object.assign(fenster, {
        deckcraft: {
          execute: ausfuehren,
          uiInspect: () => auskunft(),
          docInspect: async () => ({ selection: { slide: 0, text: auswahl }, slideSize: [720, 405], slides: [{ title: "Eins", notes: "" }] }),
        },
      });
      const gesendet = vi.spyOn(fenster, "postMessage").mockImplementation(() => {});
      const melde = (data: unknown) => window.dispatchEvent(new MessageEvent("message", { data, source: fenster }));
      melde({ type: "deckcraft:ready" });
      await waitFor(() => expect(gesendet).toHaveBeenCalledWith(expect.objectContaining({ type: "deckcraft:open", name: "Wer bin ich.pptx" }), expect.anything(), expect.anything()));
      expect(fetch).toHaveBeenCalledWith("asset://D:/Welt/praesentationen/wer00001/praesentation.pptx");

      // Der Verweis auf Folie 1 steht als Marke und in der Liste.
      expect(await screen.findByRole("button", { name: "Zum Artikel Anna" }, { timeout: 2000 })).toBeTruthy();
      expect(within(screen.getByRole("region", { name: "Verweise auf dieser Folie" })).getByRole("link", { name: "Anna" })).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: /Verweis setzen/ }));
      await fireEvent.click(screen.getByRole("button", { name: /^Stelle für den Verweis wählen/ }), { clientX: 100, clientY: 25, detail: 1 });
      const wahl = within(await screen.findByRole("dialog", { name: "Verweis auf Folie 1" }));
      await fireEvent.input(wahl.getByRole("combobox", { name: "Artikel für den Verweis" }), { target: { value: "Be" } });
      await fireEvent.click(await wahl.findByRole("option", { name: /Bert/ }));
      await waitFor(() =>
        expect(aenderePraesentation).toHaveBeenCalledWith("abcdefgh12345", wer.id, "Wer bin ich", true, [
          { folie: 0, x: 30, y: 60, artikel: "anna00001" },
          { folie: 0, x: 50, y: 25, artikel: "bert00001" },
        ], null),
      );
      expect(await screen.findByRole("button", { name: "Zum Artikel Bert" })).toBeTruthy();

      // Was ein anderes Fenster inzwischen geändert hat, bleibt beim Zurücknehmen stehen.
      alle[wer.id] = { ...alle[wer.id], name: "Umbenannt", nur_spielleitung: false, verweise: [...alle[wer.id].verweise, { folie: 2, x: 1, y: 1, artikel: "anna00001" }] };
      await fireEvent.keyDown(window, { key: "z", ctrlKey: true });
      await waitFor(() => expect(alle[wer.id].verweise.map((v) => [v.folie, v.artikel])).toEqual([[0, "anna00001"], [2, "anna00001"]]));
      expect(alle[wer.id]).toMatchObject({ name: "Umbenannt", nur_spielleitung: false });
      await waitFor(() => expect(screen.queryByRole("button", { name: "Zum Artikel Bert" })).toBeNull());
      await new Promise((r) => setTimeout(r, 20));
      alle[wer.id] = { ...alle[wer.id], name: "Wer bin ich", nur_spielleitung: true };
      await fireEvent.keyDown(window, { key: "Z", ctrlKey: true, shiftKey: true });
      await waitFor(() => expect(alle[wer.id].verweise).toHaveLength(3));
      expect(alle[wer.id]).toMatchObject({ name: "Wer bin ich", nur_spielleitung: true });

      // Speichern kommt aus DeckCraft zurück; „Speichern unter“ wird nicht übernommen.
      melde({ type: "deckcraft:dirty", dirty: true });
      await fireEvent.click(await screen.findByRole("button", { name: /^Speichern/ }));
      expect(ausfuehren).toHaveBeenCalledWith("file.save", {});
      const daten = new ArrayBuffer(8);
      melde({ type: "deckcraft:save", name: "Wer bin ich.pptx", saveAs: true, bytes: new ArrayBuffer(8) });
      melde({ type: "deckcraft:save", name: "Wer bin ich.pptx", saveAs: false, bytes: daten });
      await waitFor(() => expect(speicherePraesentation).toHaveBeenCalledTimes(1));
      expect(speicherePraesentation).toHaveBeenCalledWith("abcdefgh12345", wer.id, daten);

      // Liegt dort inzwischen eine andere Datei, warnt das erste Speichern nur.
      vi.mocked(fetch).mockImplementation(async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(24) }) as never);
      melde({ type: "deckcraft:save", name: "Wer bin ich.pptx", saveAs: false, bytes: new ArrayBuffer(8) });
      expect(await screen.findByText(/Die Folien wurden inzwischen anderswo geändert/)).toBeTruthy();
      expect(speicherePraesentation).toHaveBeenCalledTimes(1);
      melde({ type: "deckcraft:save", name: "Wer bin ich.pptx", saveAs: false, bytes: new ArrayBuffer(8) });
      await waitFor(() => expect(speicherePraesentation).toHaveBeenCalledTimes(2));
      // Was es selbst gespeichert hat, zählt nicht als fremd.
      vi.mocked(fetch).mockImplementation(async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(8) }) as never);
      melde({ type: "deckcraft:save", name: "Wer bin ich.pptx", saveAs: false, bytes: new ArrayBuffer(16) });
      await waitFor(() => expect(speicherePraesentation).toHaveBeenCalledTimes(3));
      vi.mocked(fetch).mockImplementation(async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(16) }) as never);

      // Mit markiertem Text trägt dieser den Verweis; er steckt dann in der Datei.
      auswahl = { shape: 7, anchor: [0, 0], caret: [0, 4] };
      await fireEvent.click(screen.getByRole("button", { name: /Verweis setzen/ }));
      const textwahl = within(await screen.findByRole("dialog", { name: "Verweis auf „Bert“" }));
      await fireEvent.input(textwahl.getByRole("combobox", { name: "Artikel für den Verweis" }), { target: { value: "Be" } });
      await fireEvent.click(await textwahl.findByRole("option", { name: /Bert/ }));
      await waitFor(() => expect(ausfuehren).toHaveBeenCalledWith("insert.hyperlink", { url: "https://kaiserreich.invalid/artikel/bert00001", tooltip: "Bert" }));
      // Ein Klick auf den Link in der Vorführung öffnet den Artikel in einem
      // Tab. Vollbild und Vorführung enden vorher, sonst hinge die App.
      let voll: Element | null = null;
      Object.defineProperty(document, "fullscreenElement", { configurable: true, get: () => voll });
      const verlasse = vi.fn(async () => void (voll = null));
      Object.defineProperty(document, "exitFullscreen", { configurable: true, value: verlasse });
      const bitte = vi.fn(async function (this: Element) {
        voll = this;
      });
      Object.defineProperty(Element.prototype, "requestFullscreen", { configurable: true, value: bitte });
      // Eine Auskunft von vor dem Start kommt erst danach an. Sie darf das
      // Vollbild nicht gleich wieder beenden (0.4.7).
      let antworte!: (x: typeof ruhig) => void;
      let gefragt = false;
      auskunft = () => new Promise((r) => ((antworte = r), (gefragt = true)));
      await waitFor(() => expect(gefragt).toBe(true), { timeout: 2000 });
      auskunft = async () => ({ ...ruhig, showing: { slide: 0 } });
      await fireEvent.click(screen.getByRole("button", { name: /^Vorführen/ }));
      await waitFor(() => expect(bitte).toHaveBeenCalled());
      await new Promise((r) => setTimeout(r, 50));
      antworte(ruhig);
      await new Promise((r) => setTimeout(r, 1500));
      expect(verlasse, "das Vollbild bleibt").not.toHaveBeenCalled();
      fenster.open("https://kaiserreich.invalid/artikel/bert00001", "_blank");
      expect(await screen.findByRole("heading", { name: "Bert" })).toBeTruthy();
      expect(verlasse).toHaveBeenCalled();
      Reflect.deleteProperty(document, "fullscreenElement");
      Reflect.deleteProperty(document, "exitFullscreen");
      Reflect.deleteProperty(Element.prototype, "requestFullscreen");
      auskunft = async () => ruhig;

      // Ungespeicherte Folien: Die Seite wechselt erst nach einer Antwort.
      await fireEvent.click(screen.getByRole("tab", { name: /Wer bin ich/ }));
      melde({ type: "deckcraft:dirty", dirty: true });
      await waitFor(() => expect(meldeUngespeichert).toHaveBeenLastCalledWith(true));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: /Präsentationen/ }));
      const frage = within(await screen.findByRole("alertdialog", { name: "Änderungen speichern?" }));
      expect(frage.getByText("Präsentation „Wer bin ich“")).toBeTruthy();
      await fireEvent.click(frage.getByRole("button", { name: "Speichern" }));
      melde({ type: "deckcraft:save", name: "Wer bin ich.pptx", saveAs: false, bytes: new ArrayBuffer(8) });
      await waitFor(() => expect(speicherePraesentation).toHaveBeenCalledTimes(4));
      expect(await screen.findByRole("link", { name: "Caerlaea" })).toBeTruthy();
      vi.unstubAllGlobals();
    });

    it("zeigt PDF im Betrachter und ändert Name und Sichtbarkeit", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: /Präsentationen/ }));
      await fireEvent.click(await screen.findByRole("link", { name: "Caerlaea" }));
      const rahmen = (await screen.findByTitle("PDF Caerlaea")) as HTMLIFrameElement;
      expect(rahmen.getAttribute("src")).toBe("asset://D:/Welt/praesentationen/caer0001/praesentation.pdf");
      expect(screen.queryByRole("button", { name: /Verweis setzen/ })).toBeNull();

      await fireEvent.click(screen.getByRole("button", { name: "Name und Sichtbarkeit" }));
      const dialog = within(screen.getByRole("dialog", { name: "Name und Sichtbarkeit" }));
      await fireEvent.input(dialog.getByRole("textbox", { name: "Name der Präsentation" }), { target: { value: "Caerlaea, die Stadt" } });
      await fireEvent.click(dialog.getByRole("button", { name: "Umbenennen" }));
      await waitFor(() => expect(aenderePraesentation).toHaveBeenCalledWith("abcdefgh12345", caer.id, "Caerlaea, die Stadt", false, [], null));
      expect(await screen.findByRole("heading", { name: "Caerlaea, die Stadt" })).toBeTruthy();
      expect(tabs()).toContain("Caerlaea, die Stadt");

      await fireEvent.click(screen.getByRole("button", { name: "Name und Sichtbarkeit" }));
      await fireEvent.click(within(screen.getByRole("dialog", { name: "Name und Sichtbarkeit" })).getByRole("checkbox", { name: "Nur für die Spielleitung" }));
      await waitFor(() => expect(aenderePraesentation).toHaveBeenLastCalledWith("abcdefgh12345", caer.id, "Caerlaea, die Stadt", true, [], null));
    });
  });

  describe("schreiben", () => {
    /** Was zuletzt als Entwurf abgelegt wurde (0.6.10). */
    const letzterEntwurf = () => JSON.parse(vi.mocked(merkeEntwurf).mock.lastCall?.[2] ?? "null") as import("./lib/kern").Entwurf | null;

    const entwurf = (kennung: string, titel: string, extra: Partial<Entwurf> = {}): Entwurf => ({
      kennung,
      basis: "2026-12-01T10:00:00Z",
      titel,
      typ: "lebewesen",
      unter: "NPC",
      uebergeordnet: null,
      nur_spielleitung: false,
      stand: "Altstand",
      tags: ["Händlerin"],
      bild: null,
      von: "3.1.1201",
      bis: null,
      kalender: null,
      felder: [{ kennung: "volk", werte: [{ wert: "elfen0001", rolle: null, von: null, bis: null, nur_spielleitung: false }] }],
      absaetze: [
        { id: "a1", text: "## Herkunft", nur_spielleitung: false },
        { id: "a2", text: "Anna mahlt Korn.", nur_spielleitung: false },
        { id: "a3", text: "Psst.", nur_spielleitung: true },
      ],
      quelltext: null,
      karten: [],
      schlagworte_fest: false,
      namen: { elfen0001: "Elfen" },
      ...extra,
    });

    beforeEach(() => {
      localStorage.clear();
      vi.mocked(ladeEntwurf).mockImplementation(async (_id, kennung) => (kennung === "anna00001" ? entwurf("anna00001", "Anna") : entwurf(kennung, "Clara", { absaetze: [], felder: [], stand: "Neu" })));
      vi.mocked(ladeFormular).mockResolvedValue({
        felder: [
          { kennung: "volk", name: "Volk", art: "verweis", optionen: [], ziel: ["voelker"], mehrfach: true, mit_zeit: false, mit_rolle: false, geheim: false, vorschlaege: [] },
          { kennung: "beruf", name: "Beruf", art: "text", optionen: [], ziel: [], mehrfach: false, mit_zeit: false, mit_rolle: true, geheim: false, vorschlaege: [{ wert: "Müllerin", text: "Müllerin", anzahl: 3 }] },
        ],
        staende: ["Altstand", "Neu"],
      });
      vi.mocked(ladeVorschau).mockImplementation(async (_id, texte) => texte.map((t) => (t.startsWith("## ") ? `<h2>${t.slice(3)}</h2>` : `<p>${t}</p>`)));
      vi.mocked(speichereEntwurf).mockImplementation(async (_id, e) => ({ kennung: e.kennung, basis: "2026-12-02T10:00:00Z", verschoben: false, ids: e.absaetze.map((a, i) => a.id ?? `neu${i}`) }));
      vi.mocked(sucheImWiki).mockResolvedValue({ treffer: [treffer(bert)], gesamt: 1 });
    });

    async function oeffneEditor() {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
      await screen.findByRole("textbox", { name: "Titel" });
      await screen.findByText("Anna mahlt Korn.");
    }

    // 0.6.9: Ein Ereignis aus einer Kampagne. Ohne ein Ja ändert sich im Wiki nichts.
    describe("mit Text aus einer Kampagne", () => {
      const seite = "bearbeiten:abcdefgh12345:anna00001";
      const mitgebracht = (mehr = {}) => ({ text: "Eine Spur am Bach.", geheim: true, neu: false, onfertig: vi.fn(() => Promise.resolve()), ...mehr });

      it("hängt ihn an, speichert aber erst auf Knopfdruck", async () => {
        const m = mitgebracht();
        await oeffneEditor();
        vi.mocked(speichereEntwurf).mockClear();
        mitbringsel.set(seite, m);
        expect(await screen.findByText(/noch nicht gespeichert/)).toBeTruthy();
        await new Promise((f) => setTimeout(f, 2500));
        expect(speichereEntwurf).not.toHaveBeenCalled();
        const hinweis = within(screen.getByText(/noch nicht gespeichert/).closest(".hinweis") as HTMLElement);
        await fireEvent.click(hinweis.getByRole("button", { name: "Speichern" }));
        await waitFor(() => expect(m.onfertig).toHaveBeenCalledTimes(1));
        expect(JSON.stringify(vi.mocked(speichereEntwurf).mock.lastCall)).toContain("Eine Spur am Bach.");
        expect(screen.queryByText(/noch nicht gespeichert/)).toBeNull();
      });

      it("nimmt ihn mit „Doch nicht“ wieder heraus", async () => {
        const m = mitgebracht();
        await oeffneEditor();
        vi.mocked(speichereEntwurf).mockClear();
        mitbringsel.set(seite, m);
        await fireEvent.click(await screen.findByRole("button", { name: "Doch nicht" }));
        await new Promise((f) => setTimeout(f, 2500));
        expect(speichereEntwurf).not.toHaveBeenCalled();
        expect(m.onfertig).not.toHaveBeenCalled();
        expect(screen.queryByText("Eine Spur am Bach.")).toBeNull();
      });

      it("wirft einen eigens angelegten Artikel weg, wenn man ihn unberührt verlässt", async () => {
        vi.mocked(loescheArtikel).mockResolvedValue("korb-1");
        await oeffneEditor();
        vi.mocked(speichereEntwurf).mockClear();
        mitbringsel.set(seite, mitgebracht({ neu: true }));
        await screen.findByText(/noch nicht gespeichert/);
        await druecke("w", { ctrlKey: true });
        await waitFor(() => expect(loescheArtikel).toHaveBeenCalledWith("abcdefgh12345", "anna00001"));
        expect(speichereEntwurf).not.toHaveBeenCalled();
      });
    });

    // 0.6.5: Fließtext, ein Block ohne Absatzteilung.
    it("schreibt Fließtext in einem Block und teilt ihn beim Ausschalten wieder", async () => {
      vi.mocked(ladeEntwurf).mockResolvedValue(entwurf("anna00001", "Anna", { absaetze: [{ id: "a1", text: "## Herkunft", nur_spielleitung: true }, { id: "a2", text: "Anna mahlt Korn.", nur_spielleitung: true }] }));
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Fließtext" }));
      expect(screen.queryByRole("button", { name: "Absatz hinzufügen" })).toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Text bearbeiten" }));
      const feld = screen.getByRole("textbox", { name: "Text" }) as HTMLTextAreaElement;
      expect(feld.value).toBe("## Herkunft\nAnna mahlt Korn.");
      await fireEvent.input(feld, { target: { value: `${feld.value}\n\nDann backt sie.\n` } });
      expect(feld.value, "eine neue Zeile am Ende bleibt stehen").toBe("## Herkunft\nAnna mahlt Korn.\n\nDann backt sie.\n");
      await fireEvent.blur(feld);
      const letzter = () => vi.mocked(speichereEntwurf).mock.lastCall![1];
      await fireEvent.keyDown(window, { key: "s", ctrlKey: true });
      await waitFor(() => expect(letzter().absaetze.map((a) => [a.text, a.nur_spielleitung])).toEqual([["## Herkunft\nAnna mahlt Korn.\\\n\\\nDann backt sie.", true]]));
      expect(letzter().fliesstext).toBe(true);
      await fireEvent.click(screen.getByRole("button", { name: "Fließtext" }));
      await fireEvent.keyDown(window, { key: "s", ctrlKey: true });
      await waitFor(() => expect(letzter().absaetze.map((a) => [a.text, a.nur_spielleitung])).toEqual([["## Herkunft\nAnna mahlt Korn.", true], ["Dann backt sie.", true]]));
      expect(letzter().fliesstext).toBe(false);
    });

    it("bietet Fließtext nicht an, wenn Geheimes und Offenes gemischt ist, und trennt es auch mit der Angabe weiter", async () => {
      vi.mocked(ladeEntwurf).mockResolvedValue(entwurf("anna00001", "Anna", { fliesstext: true }));
      vi.mocked(speichereEntwurf).mockClear();
      await oeffneEditor();
      expect(screen.getByRole("button", { name: "Absatz 3 bearbeiten" })).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Fließtext" }));
      await screen.findByText(/Manche Absätze sind geheim und andere nicht/);
      expect(screen.getByRole("button", { name: "Absatz 3 bearbeiten" })).toBeTruthy();
      expect(speichereEntwurf).not.toHaveBeenCalled();
    });

    // B-29: Eine unlesbare Zeit wird nicht still verworfen; die Zeile ist rot.
    it("markiert eine Feldzeile rot, deren Zeit der Kern nicht lesen kann (B-29)", async () => {
      vi.mocked(ladeFormular).mockResolvedValue({
        felder: [{ kennung: "volk", name: "Volk", art: "verweis", optionen: [], ziel: ["voelker"], mehrfach: true, mit_zeit: true, mit_rolle: false, geheim: false, vorschlaege: [] }],
        staende: ["Altstand", "Neu"],
      });
      vi.mocked(speichereEntwurf).mockRejectedValue("Im Feld „Volk“ ist die Zeit bei „Elfen“ nicht lesbar: „unsinn“ ist kein Datum in Augustiuskalender.");
      await oeffneEditor();
      await fireEvent.input(screen.getByRole("textbox", { name: "Volk: von" }), { target: { value: "unsinn" } });
      await druecke("s", { ctrlKey: true });
      expect(await screen.findByText(/ist die Zeit bei „Elfen“ nicht lesbar/)).toBeTruthy();
      const zeile = screen.getByTestId("zeitfehler");
      expect(within(zeile).getByRole("textbox", { name: "Volk: von" })).toBeTruthy();
      expect(zeile.classList.contains("zeitfehler")).toBe(true);
    });

    it("merkt „Ehemalig“ an einer Mitgliedschaft und klappt den Zeitraum auf (0.4.8)", async () => {
      vi.mocked(ladeFormular).mockResolvedValue({
        felder: [{ kennung: "volk", name: "Mitgliedschaft", art: "verweis", optionen: [], ziel: ["organisationen"], mehrfach: true, mit_zeit: true, mit_rolle: true, geheim: false, vorschlaege: [] }],
        staende: ["Altstand", "Neu"],
      });
      await oeffneEditor();
      expect(screen.queryByRole("textbox", { name: "Mitgliedschaft: von" }), "die Daten sind eingeklappt").toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Zeitraum angeben" }));
      await fireEvent.input(screen.getByRole("textbox", { name: "Mitgliedschaft: von" }), { target: { value: "1230" } });
      await fireEvent.click(screen.getByRole("button", { name: "Zeitraum: von 1230" }));
      expect(screen.queryByRole("textbox", { name: "Mitgliedschaft: von" })).toBeNull();
      await fireEvent.click(screen.getByRole("checkbox", { name: "Mitgliedschaft: ehemalig" }));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      expect(vi.mocked(speichereEntwurf).mock.lastCall![1].felder[0].werte[0]).toMatchObject({ ehemalig: true, von: "1230" });
    });

    it("ändert den Bildausschnitt gleich beim Bearbeiten, mit Zoom (0.4.8)", async () => {
      vi.mocked(ladeEntwurf).mockImplementation(async () => entwurf("anna00001", "Anna", { bild: "figuren/anna.png", bildmitte: { x: 40, y: 20 } }));
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Bildausschnitt ändern" }));
      await fireEvent.input(await screen.findByRole("slider", { name: "Zoom" }), { target: { value: "2" } });
      expect(ladeBildpfad, "der volle Pfad wird erfragt (0.5.1)").toHaveBeenCalledWith(expect.any(String), "figuren/anna.png");
      await fireEvent.click(screen.getByRole("button", { name: "Hineinzoomen" }));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      expect(vi.mocked(speichereEntwurf).mock.lastCall![1]).toMatchObject({ bildmitte: { x: 40, y: 20, zoom: 2.25 }, bildmitte_neu: true });
    });

    it("schreibt den alten Bildausschnitt nach Rückgängig wieder in die Datei (0.4.8)", async () => {
      vi.mocked(ladeEntwurf).mockImplementation(async () => entwurf("anna00001", "Anna", { bild: "figuren/anna.png", bildmitte: { x: 40, y: 20 } }));
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Bildausschnitt ändern" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Hineinzoomen" }));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      const zurueck = screen.getByRole("button", { name: "Im Editor rückgängig" }) as HTMLButtonElement;
      await waitFor(() => expect(zurueck.disabled).toBe(false), { timeout: 2000 });
      await fireEvent.click(zurueck);
      await waitFor(() => expect((screen.getByRole("button", { name: "Im Editor wiederholen" }) as HTMLButtonElement).disabled).toBe(false));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(vi.mocked(speichereEntwurf).mock.lastCall![1]).toMatchObject({ bildmitte: { x: 40, y: 20 }, bildmitte_neu: true }));
      expect(vi.mocked(speichereEntwurf).mock.lastCall![1].bildmitte!.zoom).toBeUndefined();
    });

    it("gibt einen geheimen Absatz für eine Gruppe frei, ohne den Text zu ändern (Schritt 9)", async () => {
      vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [{ kennung: "gruppe0001", name: "Runde Dienstag" }] });
      await oeffneEditor();
      // Den offenen Absatz bearbeiten: dort gibt es nichts freizugeben.
      await fireEvent.click(screen.getByText("Anna mahlt Korn."));
      expect(screen.queryByRole("button", { name: /Freigeben …/ }), "ein offener Absatz hat keine Freigabe").toBeNull();
      await fireEvent.click(screen.getByText("Psst."));
      const knoepfe = await screen.findAllByRole("button", { name: /Freigeben …/ });
      expect(knoepfe.length).toBe(1);
      await fireEvent.click(knoepfe[0]);
      await fireEvent.click(await screen.findByRole("checkbox", { name: "Runde Dienstag" }));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      const e = vi.mocked(speichereEntwurf).mock.lastCall![1];
      const psst = e.absaetze.find((x) => x.text === "Psst.")!;
      expect(psst.nur_spielleitung).toBe(true);
      expect(psst.freigabe).toEqual({ spieler: [], gruppen: ["gruppe0001"] });
      expect(e.absaetze.map((x) => x.text), "eine Freigabe ändert keinen Text").toEqual(["## Herkunft", "Anna mahlt Korn.", "Psst."]);
    });

    it("leert nach Rückfrage nur den Haupttext, Strg+Z holt ihn zurück", async () => {
      await oeffneEditor();

      await fireEvent.click(screen.getByRole("button", { name: "Leeren" }));
      await fireEvent.click(within(screen.getByRole("alertdialog", { name: "Haupttext leeren?" })).getByRole("button", { name: "Abbrechen" }));
      expect(screen.getByText("Anna mahlt Korn.")).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Leeren" }));
      await fireEvent.click(within(screen.getByRole("alertdialog", { name: "Haupttext leeren?" })).getByRole("button", { name: "Haupttext leeren" }));
      await waitFor(() => expect(screen.queryByText("Anna mahlt Korn.")).toBeNull());
      expect((screen.getByRole("textbox", { name: "Titel" }) as HTMLInputElement).value, "der Titel bleibt").toBe("Anna");

      (document.activeElement as HTMLElement | null)?.blur();
      await druecke("z", { ctrlKey: true });
      expect(await screen.findByText("Anna mahlt Korn."), "der Editor zeigt den Text wieder").toBeTruthy();
      expect(leereArtikel, "im Wiki ist nichts geschehen").not.toHaveBeenCalled();
      expect(speichereEntwurf).not.toHaveBeenCalled();
    });

    it("ersetzt den Haupttext durch die Zwischenablage, geteilt in Absätze", async () => {
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: { readText: async () => "Neu über Bert.\n\nZweiter Absatz." } });
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Leeren und einfügen" }));
      const frage = within(await screen.findByRole("alertdialog", { name: "Haupttext ersetzen?" }));
      await fireEvent.click(frage.getByRole("button", { name: "Leeren und einfügen" }));
      expect(await screen.findByText("Neu über Bert.")).toBeTruthy();
      expect(await screen.findByText("Zweiter Absatz.")).toBeTruthy();
      expect(screen.queryByText("Anna mahlt Korn.")).toBeNull();
      await waitFor(() => expect(letzterEntwurf()?.absaetze.map((a) => a.text)).toEqual(["Neu über Bert.", "Zweiter Absatz."]), { timeout: 4000 });
    });

    it("übernimmt beim Ersetzen die formatierte Fassung mit Überschriften und Absätzen (Schritt 12d+)", async () => {
      const html = "<p>Moosbart ist ein Titan.</p><hr><h3>Herkunft</h3><p>Kreggal wuchs auf.</p><p><em>„Er hört zu.“</em> — Patreus</p>";
      const eintrag = { types: ["text/html", "text/plain"], getType: async (t: string) => ({ text: async () => (t === "text/html" ? html : "Moosbart ist ein Titan.\nHerkunft\nKreggal wuchs auf.") }) };
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: { read: async () => [eintrag], readText: async () => "" } });
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Leeren und einfügen" }));
      const frage = within(await screen.findByRole("alertdialog", { name: "Haupttext ersetzen?" }));
      await fireEvent.click(frage.getByRole("button", { name: "Leeren und einfügen" }));
      await waitFor(
        () =>
          expect(letzterEntwurf()?.absaetze.map((a) => a.text)).toEqual([
            "Moosbart ist ein Titan.",
            "---",
            "### Herkunft",
            "Kreggal wuchs auf.",
            "*„Er hört zu.“* — Patreus",
          ]),
        { timeout: 4000 },
      );
    });

    it("warnt an einer Überschrift, unter der alles geheim ist, und ändert nur auf Klick (0.5.6)", async () => {
      await oeffneEditor();
      const knopf = () => screen.queryByRole("button", { name: "Überschrift auch geheim halten" });
      expect(knopf(), "unter „Herkunft“ steht noch Sichtbares").toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: "Absatz 2 bearbeiten" }));
      const block = (await screen.findByRole("textbox", { name: "Absatz 2" })).closest<HTMLElement>("section")!;
      await fireEvent.click(within(block).getByRole("checkbox", { name: /Nur Spielleitung/ }));
      expect(await screen.findByText(/Alles darunter ist geheim/)).toBeTruthy();
      await waitFor(() => expect(letzterEntwurf()?.absaetze.map((a) => a.nur_spielleitung)).toEqual([false, true, true]), { timeout: 4000 });
      await fireEvent.click(knopf()!);
      expect(knopf()).toBeNull();
      await waitFor(() => expect(letzterEntwurf()?.absaetze.map((a) => a.nur_spielleitung)).toEqual([true, true, true]), { timeout: 4000 });
    });

    it("Schreibkürzel: Strg+I kursiv, Strg+B im Editor fett statt Seitenleiste, Alt+2 Überschrift (Schritt 12d+)", async () => {
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Absatz 2 bearbeiten" }));
      const feld = (await screen.findByRole("textbox", { name: "Absatz 2" })) as HTMLTextAreaElement;
      feld.setSelectionRange(5, 10);
      await fireEvent.keyDown(feld, { key: "i", ctrlKey: true });
      expect(feld.value).toBe("Anna *mahlt* Korn.");
      feld.setSelectionRange(0, 4);
      await fireEvent.keyDown(feld, { key: "b", ctrlKey: true });
      expect(feld.value).toBe("**Anna** *mahlt* Korn.");
      expect(merkeSeitenleiste, "Strg+B schaltet im Editor nicht die Seitenleiste").not.toHaveBeenCalled();
      await fireEvent.keyDown(feld, { key: "2", altKey: true });
      expect(feld.value).toBe("### **Anna** *mahlt* Korn.");
      await fireEvent.keyDown(feld, { key: "0", altKey: true });
      expect(feld.value).toBe("**Anna** *mahlt* Korn.");
    });

    it("Überschriften-Auswahl und Trennlinie in der Werkzeugleiste (Schritt 12d+)", async () => {
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Absatz 2 bearbeiten" }));
      const feld = (await screen.findByRole("textbox", { name: "Absatz 2" })) as HTMLTextAreaElement;
      await fireEvent.click(screen.getByRole("button", { name: "Überschrift ▾" }));
      const menue = within(screen.getByRole("menu", { name: "Überschrift wählen" }));
      expect(menue.getAllByRole("menuitem").map((m) => m.textContent)).toEqual(["Überschrift 1", "Überschrift 2", "Überschrift 3", "Normaler Text"]);
      await fireEvent.click(menue.getByRole("menuitem", { name: "Überschrift 3" }));
      expect(feld.value).toBe("#### Anna mahlt Korn.");
      expect(screen.queryByRole("menu")).toBeNull();
      await fireEvent.click(screen.getByRole("button", { name: /Trennlinie/ }));
      await waitFor(
        () => expect(letzterEntwurf()?.absaetze.map((a) => a.text)).toEqual(["## Herkunft", "#### Anna mahlt Korn.", "---", "Psst."]),
        { timeout: 4000 },
      );
    });

    it("„Kleine Änderung“ gilt sofort, auch ohne neues Speichern (Schritt 12d+)", async () => {
      vi.mocked(merkeLeise).mockResolvedValue();
      await oeffneEditor();
      await fireEvent.click(screen.getByTestId("kleine-aenderung"));
      expect(merkeLeise).toHaveBeenCalledWith("anna00001", true);
    });

    it("zeigt beim Überfahren eines Artikel-Links eine Schnellansicht (Schritt 12d+)", async () => {
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) =>
        ansicht(kennung === "bert00001" ? bert : anna, "<h2>Herkunft</h2><p>Bert backt Brot.</p>"),
      );
      await bereit();
      const panel = document.createElement("div");
      panel.dataset.welt = "abcdefgh12345";
      document.body.appendChild(panel);
      const link = document.createElement("a");
      link.className = "verweis";
      link.dataset.artikel = "bert00001";
      link.textContent = "Bert";
      panel.appendChild(link);
      await fireEvent.pointerOver(link);
      expect(screen.queryByTestId("schnellansicht"), "erst nach einer Pause").toBeNull();
      const karte = await screen.findByTestId("schnellansicht", {}, { timeout: 2000 });
      expect(karte.textContent).toContain("Bert");
      expect(karte.textContent).toContain("Bert backt Brot.");
      expect(karte.textContent, "Überschriften gehören nicht in den Auszug").not.toContain("Herkunft");
      await fireEvent.pointerOut(link, { relatedTarget: document.body });
      await waitFor(() => expect(screen.queryByTestId("schnellansicht")).toBeNull());
      // Links ins Leere bekommen keine Schnellansicht.
      link.classList.add("fehlt");
      await fireEvent.pointerOver(link);
      await new Promise((r) => setTimeout(r, 700));
      expect(screen.queryByTestId("schnellansicht")).toBeNull();
      panel.remove();
    });

    it("zeigt die Schnellansicht auch im Stamm- und Historikbaum, aber nichts Gesperrtes (Schritt 12e)", async () => {
      // Was ein Spieler nicht sehen darf, lehnt der Kern ab: Dann kommt keine Karte, auch kein Titel.
      vi.mocked(ladeArtikelansicht).mockImplementation(async (_id, kennung) => {
        if (kennung === "geheim0001") throw new Error("Nicht freigegeben");
        return ansicht(kennung === "bert00001" ? bert : anna, "<p>Bert backt Brot.</p>");
      });
      await bereit();
      for (const art of ["stammbaum", "historik"]) {
        const baum = document.createElement("div");
        baum.className = art;
        document.body.appendChild(baum);
        const person = document.createElement("button");
        person.dataset.seite = "artikel:abcdefgh12345:bert00001";
        person.textContent = "Bert";
        baum.appendChild(person);
        await fireEvent.pointerOver(person);
        const karte = await screen.findByTestId("schnellansicht", {}, { timeout: 2000 });
        expect(karte.textContent, art).toContain("Bert backt Brot.");
        await fireEvent.pointerOut(person, { relatedTarget: document.body });
        await waitFor(() => expect(screen.queryByTestId("schnellansicht")).toBeNull());
        person.dataset.seite = "artikel:abcdefgh12345:geheim0001";
        person.textContent = "";
        await fireEvent.pointerOver(person);
        await new Promise((r) => setTimeout(r, 700));
        expect(screen.queryByTestId("schnellansicht"), art).toBeNull();
        await fireEvent.pointerOut(person, { relatedTarget: document.body });
        baum.remove();
      }
      // Außerhalb der Bäume bleibt es bei Links im Text: Knöpfe bekommen keine Karte.
      const knopf = document.createElement("button");
      knopf.dataset.seite = "artikel:abcdefgh12345:bert00001";
      document.body.appendChild(knopf);
      await fireEvent.pointerOver(knopf);
      await new Promise((r) => setTimeout(r, 700));
      expect(screen.queryByTestId("schnellansicht")).toBeNull();
      knopf.remove();
    });

    it("sucht und ersetzt mit Strg+H, ein Strg+Z nimmt alle Stellen zurück", async () => {
      await oeffneEditor();
      await druecke("h", { ctrlKey: true });
      const feld = within(await screen.findByRole("region", { name: "Suchen und Ersetzen" }));
      await fireEvent.input(feld.getByLabelText("Suchen"), { target: { value: "a" } });
      await fireEvent.input(feld.getByLabelText("Ersetzen durch"), { target: { value: "ä" } });
      expect(feld.getByRole("status").textContent).toBe("3 Stellen");
      expect(feld.getAllByRole("listitem")).toHaveLength(3);
      await fireEvent.click(feld.getByRole("button", { name: "Alle 3 ersetzen" }));
      expect(await screen.findByText("ännä mählt Korn.")).toBeTruthy();
      (document.activeElement as HTMLElement | null)?.blur();
      await druecke("z", { ctrlKey: true });
      expect(await screen.findByText("Anna mahlt Korn."), "ein Schritt nimmt alle drei zurück").toBeTruthy();
    });

    it("Rückgängig nach dem Ersetzen lässt spätere Arbeit stehen (B-22)", async () => {
      await oeffneEditor();
      await druecke("h", { ctrlKey: true });
      const feld = within(await screen.findByRole("region", { name: "Suchen und Ersetzen" }));
      await fireEvent.input(feld.getByLabelText("Suchen"), { target: { value: "n" } });
      await fireEvent.input(feld.getByLabelText("Ersetzen durch"), { target: { value: "N" } });
      await fireEvent.click(feld.getByRole("button", { name: /ersetzen$/ }));
      expect(await screen.findByText("ANNa mahlt KorN.")).toBeTruthy();
      // Danach wird die Überschrift von Hand weiter geändert.
      await fireEvent.click(screen.getByRole("button", { name: "Absatz 1 bearbeiten" }));
      const kopf = (await screen.findByRole("textbox", { name: "Absatz 1" })) as HTMLTextAreaElement;
      await fireEvent.input(kopf, { target: { value: "## Herkunft und Heimat" } });
      (document.activeElement as HTMLElement | null)?.blur();
      await fireEvent.click(document.body);
      await druecke("z", { ctrlKey: true });
      expect(await screen.findByText("Anna mahlt Korn."), "das Ersetzen ist zurückgenommen").toBeTruthy();
      expect(await screen.findByRole("heading", { name: "Herkunft und Heimat" }), "die spätere Änderung bleibt").toBeTruthy();
    });

    it("sucht und ersetzt auch im Quelltext (B-34)", async () => {
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Quelltext" }));
      const quelle = (await screen.findByRole("textbox", { name: "Quelltext" })) as HTMLTextAreaElement;
      await druecke("h", { ctrlKey: true });
      const feld = within(await screen.findByRole("region", { name: "Suchen und Ersetzen" }));
      await fireEvent.input(feld.getByLabelText("Suchen"), { target: { value: "Korn" } });
      await fireEvent.input(feld.getByLabelText("Ersetzen durch"), { target: { value: "Mehl" } });
      expect(feld.getByRole("status").textContent).toBe("1 Stelle");
      await fireEvent.click(feld.getByRole("button", { name: "Alle 1 ersetzen" }));
      await waitFor(() => expect(quelle.value).toContain("Anna mahlt Mehl."));
      await waitFor(() => expect(letzterEntwurf()?.quelltext).toContain("Anna mahlt Mehl."), { timeout: 4000 });
    });

    it("hält beim Verlassen den Entwurf fest, das Wiki bleibt (0.6.10)", async () => {
      await oeffneEditor();
      await fireEvent.input(screen.getByRole("textbox", { name: "Titel" }), { target: { value: "Anna die Müllerin" } });
      vi.mocked(speichereEntwurf).mockClear();
      await fireEvent.click(await seitenleiste().findByRole("button", { name: /Präsentationen/ }));
      await waitFor(() => expect(merkeEntwurf).toHaveBeenCalled(), { timeout: 500 });
      expect(speichereEntwurf, "erst mit „Fertig“").not.toHaveBeenCalled();
      expect(letzterEntwurf()!.titel).toBe("Anna die Müllerin");
      await waitFor(() => expect(screen.queryByRole("textbox", { name: "Titel" })).toBeNull());
      expect(screen.queryByRole("alertdialog")).toBeNull();
    });

    it("hält vor dem Schließen von außen den Entwurf fest und antwortet dem Kern (0.4.7)", async () => {
      await oeffneEditor();
      await fireEvent.input(screen.getByRole("textbox", { name: "Titel" }), { target: { value: "Anna die Müllerin" } });
      await waitFor(() => expect(meldeUngespeichert).toHaveBeenLastCalledWith(true));
      const name = (await vi.mocked(ladeBedienung).mock.results[0].value).fenstername;
      empfaenger<string[]>("schliessen_bitte")({ von: "app", inhalt: [name] });
      await waitFor(() => expect(vi.mocked(beantworteSchliessen).mock.calls.map((c) => c[0])).toEqual(["gehoert", "ja"]));
      expect(speichereEntwurf).not.toHaveBeenCalled();
      expect(letzterEntwurf()!.titel).toBe("Anna die Müllerin");
    });

    it("zeigt im Quelltext, was geheim ist, und gibt es beim Speichern mit (0.4.7)", async () => {
      vi.mocked(ladeEntwurf).mockImplementation(async () => {
        const x = entwurf("anna00001", "Anna");
        return { ...x, absaetze: x.absaetze.map((a, i) => ({ ...a, nur_spielleitung: i === 1 })) };
      });
      await oeffneEditor();
      await fireEvent.click(screen.getByRole("button", { name: "Quelltext" }));
      const liste = await screen.findByTestId("geheim-im-quelltext");
      expect(liste.textContent).toContain("1 Absatz ist");
      expect(liste.textContent).toContain("Anna mahlt Korn.");
      const quelle = screen.getByRole("textbox", { name: "Quelltext" });
      await fireEvent.input(quelle, { target: { value: "Neu." } });
      await waitFor(() => expect(letzterEntwurf()?.quelltext).toBe("Neu."), { timeout: 4000 });
      expect(letzterEntwurf()!.geheime_texte).toEqual(["Anna mahlt Korn."]);
    });

    it("behält den Rettungsentwurf, wenn das Speichern scheitert (B-19), im Datenordner (B-18)", async () => {
      vi.mocked(speichereEntwurf).mockRejectedValue({ art: "datei", meldung: "Der Datenträger ist voll." });
      await oeffneEditor();
      await fireEvent.input(screen.getByRole("textbox", { name: "Titel" }), { target: { value: "Anna die Müllerin" } });
      await waitFor(() => expect(merkeEntwurf).toHaveBeenCalled(), { timeout: 3000 });
      const [bereich, kennung, inhalt] = vi.mocked(merkeEntwurf).mock.lastCall!;
      expect([bereich, kennung]).toEqual(["abcdefgh12345", "anna00001"]);
      expect(JSON.parse(inhalt).titel).toBe("Anna die Müllerin");
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      expect(vergissEntwurf, "nach einem Fehler bleibt der Entwurf").not.toHaveBeenCalled();
      expect(localStorage.length, "nichts liegt offen im Fenster").toBe(0);
    });

    it("weist beim Bearbeiten auf eine neue Fassung von einem anderen Gerät hin (0.4.3)", async () => {
      const abgleich = () => vi.mocked(hoere).mock.calls.filter((c) => c[0] === "arbeitsbereiche").forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt: null }));
      await oeffneEditor();
      const basis = (await vi.mocked(ladeEntwurf).mock.results.at(-1)!.value).basis;
      vi.mocked(ladeBasis).mockClear().mockResolvedValue(basis);
      abgleich();
      await waitFor(() => expect(ladeBasis).toHaveBeenCalledWith("abcdefgh12345", "anna00001"));
      expect(screen.queryByText(/ist gerade eine neue Fassung/), "unverändert, kein Hinweis").toBeNull();
      vi.mocked(ladeBasis).mockResolvedValue("2027-01-01T10:00:00Z");
      abgleich();
      expect(await screen.findByText(/ist gerade eine neue Fassung/)).toBeTruthy();
      vi.mocked(ladeEntwurf).mockResolvedValue(entwurf("anna00001", "Anna vom Laptop", { basis: "2027-01-01T10:00:00Z" }));
      await fireEvent.click(screen.getByRole("button", { name: "Neue Fassung laden" }));
      await waitFor(() => expect((screen.getByRole("textbox", { name: "Titel" }) as HTMLInputElement).value).toBe("Anna vom Laptop"));
      expect(screen.queryByText(/ist gerade eine neue Fassung/)).toBeNull();
    });

    it("bietet einen Entwurf zu einer inzwischen geänderten Datei zum Vergleich an (B-20)", async () => {
      const alt = { ...entwurf("anna00001", "Anna"), basis: "veraltet", titel: "Anna im Entwurf", absaetze: [{ id: "a2", text: "Mein ungespeicherter Text.", nur_spielleitung: false }] };
      vi.mocked(holeEntwurf).mockResolvedValue(JSON.stringify(alt));
      vi.mocked(legeArtikelAn).mockResolvedValue("kopie0001");
      await oeffneEditor();
      const vergleich = within(await screen.findByTestId("entwurf-vergleich"));
      expect(vergleich.getByTestId("vergleich-datei").textContent).toContain("Anna mahlt Korn.");
      expect(vergleich.getByTestId("vergleich-entwurf").textContent).toContain("Mein ungespeicherter Text.");
      await fireEvent.click(vergleich.getByRole("button", { name: "Beide behalten" }));
      await waitFor(() => expect(legeArtikelAn).toHaveBeenCalledWith("abcdefgh12345", "Anna im Entwurf (Entwurf)", "lebewesen", "NPC"));
      await waitFor(() => expect(vi.mocked(speichereEntwurf).mock.calls.some(([, e]) => e.kennung === "kopie0001" && e.absaetze[0].text === "Mein ungespeicherter Text.")).toBe(true));
      expect(screen.queryByTestId("entwurf-vergleich")).toBeNull();
      await waitFor(() => expect(vergissEntwurf).toHaveBeenCalledWith("abcdefgh12345", "anna00001"));
      expect(screen.getByText("Anna mahlt Korn."), "die Datei bleibt, wie sie ist").toBeTruthy();
    });

    it("bearbeitet Text und Angaben, verlinkt mit @ und speichert", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
      const titel = (await screen.findByRole("textbox", { name: "Titel" })) as HTMLInputElement;
      expect(titel.value).toBe("Anna");
      expect(tabs()).toEqual(["Bearbeiten: Anna"]);
      expect(screen.getByRole("group", { name: "Volk" }).textContent, "Verweise zeigen den Namen").toContain("Elfen");
      expect(await screen.findByRole("heading", { name: "Herkunft" }), "formatiert dargestellt").toBeTruthy();

      // Ein Absatz wird zu Markdown; „@Be“ schlägt Bert vor.
      await fireEvent.click(screen.getByRole("button", { name: "Absatz 2 bearbeiten" }));
      const feld = (await screen.findByRole("textbox", { name: "Absatz 2" })) as HTMLTextAreaElement;
      await fireEvent.input(feld, { target: { value: "Anna mahlt Korn für @Be", selectionStart: 23, selectionEnd: 23 } });
      feld.setSelectionRange(23, 23);
      await fireEvent.input(feld);
      const vorschlaege = within(await screen.findByRole("listbox", { name: "Artikel verlinken" }));
      await waitFor(() => expect(vorschlaege.getAllByRole("option")).toHaveLength(3));
      // Neu anlegen geht in jeder Kategorie und Unter-Kategorie, die des Artikels zuerst.
      expect(vorschlaege.getAllByRole("option").map((o) => o.textContent?.replace(/\s+/g, " ").trim())).toEqual(["Bert NPC", "„Be“ neu in Lebewesen › NPC", "„Be“ neu in Lebewesen"]);
      expect(vorschlaege.getByRole("group", { name: "Neu anlegen in" })).toBeTruthy();
      await fireEvent.keyDown(feld, { key: "Enter" });
      expect(feld.value).toBe("Anna mahlt Korn für [Bert](artikel:bert00001)");

      // „@Ida“ landet per Klick direkt in der Kategorie ohne Unter-Kategorie.
      vi.mocked(legeArtikelAn).mockResolvedValue("ida000001");
      const text = "Anna mahlt Korn für [Bert](artikel:bert00001) und @Ida";
      await fireEvent.input(feld, { target: { value: text } });
      feld.setSelectionRange(text.length, text.length);
      await fireEvent.input(feld);
      const ida = await within(await screen.findByRole("group", { name: "Neu anlegen in" })).findByText("neu in Lebewesen");
      await fireEvent.click(ida.closest("li")!);
      await waitFor(() => expect(legeArtikelAn).toHaveBeenCalledWith("abcdefgh12345", "Ida", "lebewesen", null));
      await waitFor(() => expect(feld.value).toBe("Anna mahlt Korn für [Bert](artikel:bert00001) und [Ida](artikel:ida000001)"));
      feld.value = "Anna mahlt Korn für [Bert](artikel:bert00001)";
      await fireEvent.input(feld);

      // Strg+S speichert sofort, mit allen Angaben und den Absatz-IDs.
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalledTimes(1));
      const gesendet = vi.mocked(speichereEntwurf).mock.calls[0][1];
      expect(gesendet.absaetze.map((a) => a.id)).toEqual(["a1", "a2", "a3"]);
      expect(gesendet.absaetze[1].text).toContain("[Bert](artikel:bert00001)");
      expect(gesendet.absaetze[2].nur_spielleitung).toBe(true);
      expect(gesendet.tags).toEqual(["Händlerin"]);
      expect(await screen.findByText("Gespeichert")).toBeTruthy();

      // „Stand auf Neu setzen“, dann Strg+S. Von selbst kommt nichts ins Wiki (0.6.10).
      await fireEvent.click(screen.getByRole("button", { name: "Stand auf Neu setzen" }));
      expect(screen.getByText("Entwurf, noch nicht im Wiki")).toBeTruthy();
      await waitFor(() => expect(letzterEntwurf()?.stand).toBe("Neu"));
      await new Promise((r) => setTimeout(r, 2300));
      expect(speichereEntwurf).toHaveBeenCalledTimes(1);
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalledTimes(2));
      expect(vi.mocked(speichereEntwurf).mock.calls[1][1].stand).toBe("Neu");
      expect(screen.queryByRole("button", { name: "Stand auf Neu setzen" })).toBeNull();
    }, 10000);

    // B-33, U-10: Strg+S wirkt nur im Editor, der vorn ist.
    it("speichert mit Strg+S nur den Editor, der vorn ist (B-33)", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
      const titel = (await screen.findByRole("textbox", { name: "Titel" })) as HTMLInputElement;
      await fireEvent.input(titel, { target: { value: "Anna die Müllerin" } });
      // Ein neuer Tab verdeckt den Editor: Strg+S tut dort nichts.
      await druecke("t", { ctrlKey: true });
      expect(tabs()).toHaveLength(2);
      await druecke("s", { ctrlKey: true });
      await new Promise((r) => setTimeout(r, 50));
      expect(speichereEntwurf, "der verdeckte Editor speichert nicht").not.toHaveBeenCalled();
      // Wieder vorn, speichert er.
      await fireEvent.click(screen.getByRole("tab", { name: /Bearbeiten: Anna/ }));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalledTimes(1));
    });

    // B-45: Der Würfel für die Geburt kennt den Tod.
    it("würfelt die Geburt nie nach einem eingetragenen Tod (B-45)", async () => {
      vi.mocked(zufallsdatum).mockResolvedValue("3.2.1190");
      vi.mocked(ladeEntwurf).mockImplementation(async () => entwurf("anna00001", "Anna", { kalender: "kal000001" }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
      const von = (await screen.findByRole("textbox", { name: /^Beginn \(Geburt/ })) as HTMLInputElement;
      const bis = screen.getByRole("textbox", { name: /^Ende \(Tod/ }) as HTMLInputElement;
      await fireEvent.input(von, { target: { value: "1190" } });
      await fireEvent.input(bis, { target: { value: "5.1.1190" } });
      const wuerfel = screen.getAllByRole("button", { name: "Zufallsdatum" });
      await fireEvent.click(wuerfel[0]);
      await waitFor(() => expect(zufallsdatum).toHaveBeenCalled());
      const aufruf = vi.mocked(zufallsdatum).mock.calls[0];
      expect(aufruf[2]).toBe("1190");
      expect(aufruf[3], "keine Untergrenze für die Geburt").toBeNull();
      expect(aufruf[4], "der Tod ist die Obergrenze").toBe("5.1.1190");
    });

    it("legt über die Seitenleiste einen Eintrag an, löscht ihn und holt ihn zurück", async () => {
      vi.mocked(legeArtikelAn).mockResolvedValue("clara0001");
      vi.mocked(loescheArtikel).mockResolvedValue("korb-1");
      vi.mocked(holeAusPapierkorb).mockResolvedValue([]);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Neuen Eintrag anlegen" }));
      const form = within(seitenleiste().getByRole("form", { name: "Neuen Eintrag anlegen" }));
      await fireEvent.input(form.getByLabelText("Titel"), { target: { value: "Clara" } });
      await fireEvent.input(form.getByLabelText("Unter-Kategorie"), { target: { value: "NPC" } });
      await fireEvent.click(form.getByRole("button", { name: "Anlegen" }));
      await waitFor(() => expect(legeArtikelAn).toHaveBeenCalledWith("abcdefgh12345", "Clara", "lebewesen", "NPC"));
      expect(((await screen.findByRole("textbox", { name: "Titel" })) as HTMLInputElement).value).toBe("Clara");
      expect(screen.getByRole("button", { name: "Absatz hinzufügen" })).toBeTruthy();

      await fireEvent.click(screen.getByRole("button", { name: "Löschen" }));
      await waitFor(() => expect(loescheArtikel).toHaveBeenCalledWith("abcdefgh12345", "clara0001"));
      expect(await screen.findByText(/liegt im Papierkorb/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledWith("korb-1"));
    });

    it("schlägt erkannte Namen als Verweis vor und hält Schlagworte fest", async () => {
      const zentrum = (k: string, typ: string) => ({ ...kurz(k, "Zentrum"), typ });
      vi.mocked(ladeVorschlaege).mockImplementation(async (_id, _k, texte): Promise<Vorschlaege> =>
        texte[1] === "Anna mahlt Korn."
          ? {
              vorschlaege: [{ nr: 0, absatz: 1, start: 11, ende: 15, text: "Korn", ziele: [zentrum("korn00001", "welt"), zentrum("korn00002", "familien")] }],
              html: { "1": '<p>Anna mahlt <span class="vorschlag" data-vorschlag="0">Korn</span>.</p>' },
            }
          : { vorschlaege: [], html: {} },
      );
      vi.mocked(ladeVerlinkung).mockResolvedValue({ ausnahmen: [] });
      vi.mocked(speichereVerlinkung).mockImplementation(async (_id, v) => v);
      vi.mocked(speichereEntwurf).mockImplementation(async (_id, e) => ({ kennung: e.kennung, basis: "2026-12-02T10:00:00Z", verschoben: false, ids: e.absaetze.map((a) => a.id), schlagworte: ["Mühle", "Korn"] }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));

      // Der erkannte Name ist markiert; bei gleichen Namen steht die Wahl im Menü.
      const absatz = await screen.findByRole("button", { name: "Absatz 2 bearbeiten" });
      const markiert = await waitFor(() => {
        const m = absatz.querySelector("[data-vorschlag]");
        expect(m).toBeTruthy();
        return m as HTMLElement;
      });
      expect(vi.mocked(ladeVorschlaege).mock.lastCall![1]).toBe("anna00001");
      await fireEvent.click(markiert);
      const menue = within(await screen.findByRole("menu", { name: "Verweis für „Korn“" }));
      expect(screen.queryByRole("textbox", { name: "Absatz 2" }), "der Klick öffnet nicht das Bearbeiten").toBeNull();
      expect(menue.getAllByRole("menuitem").map((m) => m.textContent?.replace(/\s+/g, " ").trim())).toEqual(["Verweis auf „Zentrum“ NPC", "Verweis auf „Zentrum“ NPC", "„Korn“ nie vorschlagen"]);
      await fireEvent.click(menue.getAllByRole("menuitem")[1]);
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      expect(vi.mocked(speichereEntwurf).mock.lastCall![1].absaetze[1].text).toBe("Anna mahlt [Korn](artikel:korn00002).");

      // Das Skript hat Schlagworte vorgeschlagen; von Hand geändert sind sie festgeschrieben.
      const worte = screen.getByRole("textbox", { name: "Schlagworte, mit Komma getrennt" }) as HTMLInputElement;
      await waitFor(() => expect(worte.value).toBe("Mühle, Korn"));
      await fireEvent.input(worte, { target: { value: "Mühle, Brot" } });
      expect((screen.getByRole("checkbox", { name: "Festgeschrieben" }) as HTMLInputElement).checked).toBe(true);
      await fireEvent.input(screen.getByRole("textbox", { name: "Weitere Namen, mit Komma getrennt" }), { target: { value: "Müllerin Anna" } });
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(vi.mocked(speichereEntwurf).mock.lastCall![1]).toEqual(expect.objectContaining({ schlagworte: ["Mühle", "Brot"], schlagworte_fest: true, weitere_namen: ["Müllerin Anna"] })));
    }, 10000);

    it("wandelt eingefügten Text aus einem Chat in Absätze mit Verweisen um", async () => {
      const bertKurz = kurz("bert00001", "Bert");
      vi.mocked(ladeVorschlaege).mockImplementation(async (_id, _k, texte): Promise<Vorschlaege> => {
        const vorschlaege = texte.flatMap((t, absatz) => {
          const stellen: Vorschlaege["vorschlaege"] = [];
          let ab = 0;
          for (;;) {
            const i = t.indexOf("Bert", ab);
            if (i < 0 || t.slice(i - 1, i) === "[") break;
            const start = new TextEncoder().encode(t.slice(0, i)).length;
            stellen.push({ nr: absatz * 10 + stellen.length, absatz, start, ende: start + 4, text: "Bert", ziele: [bertKurz] });
            ab = i + 4;
          }
          return stellen;
        });
        return { vorschlaege, html: {} };
      });
      vi.mocked(speichereEntwurf).mockImplementation(async (_id, e) => ({ kennung: e.kennung, basis: "2026-12-02T10:00:00Z", verschoben: false, ids: e.absaetze.map((a) => a.id) }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Absatz hinzufügen" }));
      const feld = await screen.findByRole("textbox", { name: /^Absatz \d+$/ });
      const text = "Bert lebt im [location:4534877|Wilden Kontinent].\r\n\r\n---\r\n\r\n### Die Einigung\r\n\r\n*„Bert kam.“* — Ämtler, 1248   \n\n\n\nDanach Bert.";
      await fireEvent.paste(feld, { clipboardData: { getData: () => text, files: [] } });
      await waitFor(() => expect(screen.queryByRole("textbox", { name: /^Absatz \d+$/ })).toBeNull());
      await waitFor(() => expect(screen.getByText(/1 Name verlinkt/)).toBeTruthy(), { timeout: 3000 });
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      const texte = vi.mocked(speichereEntwurf).mock.lastCall![1].absaetze.map((a) => a.text);
      expect(texte.slice(-5)).toEqual([
        "[Bert](artikel:bert00001) lebt im [Wilden Kontinent](artikel:kanka4534877).",
        "---",
        "### Die Einigung",
        "*„Bert kam.“* — Ämtler, 1248",
        "Danach Bert.",
      ]);
    }, 10000);
  });

  describe("Liste im Editor", () => {
    it("fügt eine lebende Liste über das Formular ein und bearbeitet sie wieder", async () => {
      const block = "```liste\nkategorie = \"lebewesen\"\n```";
      vi.mocked(ladeEntwurf).mockResolvedValue({
        kennung: "anna00001", basis: "2026-12-01T10:00:00Z", titel: "Anna", typ: "familien", unter: null, uebergeordnet: null, nur_spielleitung: false, stand: "Altstand",
        tags: [], bild: null, von: null, bis: null, kalender: null, felder: [], absaetze: [{ id: "a1", text: "Text.", nur_spielleitung: false }], quelltext: null, karten: [], namen: {},
      });
      vi.mocked(ladeFormular).mockResolvedValue({ felder: [], staende: ["Altstand"] });
      vi.mocked(ladeVorschau).mockImplementation(async (_id, texte) => texte.map((t) => (t.startsWith("```liste") ? '<div class="listenblock">Lebende Liste · Lebewesen</div>' : `<p>${t}</p>`)));
      vi.mocked(ladeVorschlaege).mockResolvedValue({ vorschlaege: [], html: {} });
      vi.mocked(ladeLebendeListe).mockImplementation(async (_id, a) => ({ abfrage: a, beschreibung: "", spalten: [], zeilen: [], namen: {} }));
      vi.mocked(listenblock).mockResolvedValue(block);
      vi.mocked(listenabfrage).mockResolvedValue({ kategorie: "lebewesen", form: "tabelle" });
      vi.mocked(speichereEntwurf).mockImplementation(async (_id, e) => ({ kennung: e.kennung, basis: "2026-12-02T10:00:00Z", verschoben: false, ids: e.absaetze.map((a) => a.id) }));
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click((await flaeche().findAllByRole("link", { name: "Anna" }))[0]);
      await fireEvent.click(await screen.findByRole("button", { name: "Bearbeiten" }));

      await fireEvent.click(await screen.findByRole("button", { name: "Liste" }));
      let dialog = within(await screen.findByRole("dialog", { name: "Lebende Liste einfügen" }));
      expect(dialog.queryByRole("textbox", { name: "Name der Liste" }), "im Artikel ohne Namen").toBeNull();
      await fireEvent.change(dialog.getByRole("combobox", { name: "Kategorie" }), { target: { value: "lebewesen" } });
      await fireEvent.click(dialog.getByRole("button", { name: "Einfügen" }));
      await waitFor(() => expect(listenblock).toHaveBeenCalledWith(expect.objectContaining({ kategorie: "lebewesen", form: "tabelle" })));
      const liste = await screen.findByRole("button", { name: "Liste in Absatz 2 bearbeiten" });
      await waitFor(() => expect(liste.textContent).toContain("Lebende Liste"));

      // Familien bieten das Ausblenden der Mitglieder an.
      await fireEvent.click(screen.getByRole("checkbox", { name: "Mitglieder unten im Artikel zeigen" }));
      await druecke("s", { ctrlKey: true });
      await waitFor(() => expect(speichereEntwurf).toHaveBeenCalled());
      const gespeichert = vi.mocked(speichereEntwurf).mock.lastCall![1];
      expect(gespeichert.absaetze.map((a) => a.text)).toEqual(["Text.", block]);
      expect(gespeichert.mitglieder_verbergen).toBe(true);

      await fireEvent.click(liste);
      dialog = within(await screen.findByRole("dialog", { name: "Lebende Liste bearbeiten" }));
      expect(listenabfrage).toHaveBeenCalledWith(block);
      await fireEvent.click(dialog.getByRole("radio", { name: "Aufzählung" }));
      await fireEvent.click(dialog.getByRole("button", { name: "Übernehmen" }));
      await waitFor(() => expect(listenblock).toHaveBeenLastCalledWith(expect.objectContaining({ form: "aufzaehlung" })));
      await fireEvent.keyDown(document.body, { key: "Escape" });
    }, 10000);
  });

  describe("Verlinkung", () => {
    it("listet unverlinkte Erwähnungen, verlinkt Angehaktes und nimmt es zurück", async () => {
      const stelle = (k: string, titel: string, start: number) => ({ artikel: kurz(k, titel), absatz: 0, start, ende: start + 4, text: "Bert", ausschnitt: "kennt <mark>Bert</mark>", geheim: false });
      vi.mocked(ladeVerlinkung).mockResolvedValue({ ausnahmen: ["Hafen"], umleitung: [{ name: "Der Alte", ziel: "bert00001" }], titel: { bert00001: "Bert" } });
      vi.mocked(speichereVerlinkung).mockImplementation(async (_id, v) => ({ ...v, titel: { bert00001: "Bert" } }));
      vi.mocked(ladeUnverlinkte).mockResolvedValue([{ name: "Bert", ziele: [bert], stellen: [stelle("anna00001", "Anna", 6), stelle("clara0001", "Clara", 0)] }]);
      // Seit 0.6.11 geht Rückgängig Absatz für Absatz statt über die alten Stellen.
      const wechsel = [{ artikel: "anna00001", absatz: 0, vorher: "kennt Bert", nachher: "kennt [Bert](artikel:bert00001)", stellen: 1 }];
      vi.mocked(verlinke).mockResolvedValue({ anzahl: 1, wechsel });
      vi.mocked(wechsleVerweise).mockResolvedValue({ stellen: 1, ausgelassen: 0 });
      vi.mocked(erzeugeSchlagworte).mockResolvedValue(7);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Verlinkung" }));
      expect(await screen.findByRole("heading", { name: "Verlinkung" })).toBeTruthy();
      expect(tabs()).toEqual(["Verlinkung"]);

      await fireEvent.click(screen.getByRole("button", { name: "Wiki durchsuchen" }));
      await fireEvent.click(await screen.findByRole("checkbox", { name: "Bert in Clara" }));
      await fireEvent.click(screen.getByRole("button", { name: "Alle angehakten verlinken (1)" }));
      const gesetzt = [{ artikel: "anna00001", absatz: 0, start: 6, ende: 10, text: "Bert", ziel: "bert00001" }];
      await waitFor(() => expect(verlinke).toHaveBeenCalledWith("abcdefgh12345", gesetzt));
      expect(await screen.findByText(/Ein Verweis ist gesetzt/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(wechsleVerweise).toHaveBeenCalledWith("abcdefgh12345", wechsel, true));
      expect(entlinke).not.toHaveBeenCalled();

      // Ausnahmen und Umschreibliste.
      expect(screen.getByRole("cell", { name: "Der Alte" })).toBeTruthy();
      await fireEvent.click(screen.getByRole("button", { name: "Hafen wieder vorschlagen" }));
      await waitFor(() => expect(speichereVerlinkung).toHaveBeenLastCalledWith("abcdefgh12345", { ausnahmen: [], umleitung: [{ name: "Der Alte", ziel: "bert00001" }] }));
      // 0.5.1: Was ein anderes Fenster inzwischen eintrug, bleibt stehen.
      vi.mocked(ladeVerlinkung).mockResolvedValue({ ausnahmen: ["Fremd"], umleitung: [] });
      await fireEvent.click(screen.getByRole("button", { name: "Nie vorschlagen" }));
      await waitFor(() => expect(vi.mocked(speichereVerlinkung).mock.lastCall![1].ausnahmen).toEqual(["Fremd", "Bert"]));

      await fireEvent.click(screen.getByRole("button", { name: "Schlagworte für alle Artikel erzeugen" }));
      expect(await screen.findByText("7 Artikel haben neue Schlagworte.")).toBeTruthy();
    });

    it("setzt keinen Verweis, wenn sich die offenen Entwürfe nicht lesen lassen, und nennt Ausgelassenes (0.6.11)", async () => {
      const stelle = { artikel: kurz("anna00001", "Anna"), absatz: 0, start: 6, ende: 10, text: "Bert", ausschnitt: "kennt <mark>Bert</mark>", geheim: false };
      vi.mocked(ladeVerlinkung).mockResolvedValue({ ausnahmen: [], umleitung: [], titel: { bert00001: "Bert" } });
      vi.mocked(ladeUnverlinkte).mockResolvedValue([{ name: "Bert", ziele: [bert], stellen: [stelle] }]);
      const wechsel = [{ artikel: "anna00001", absatz: 0, vorher: "kennt Bert", nachher: "kennt [Bert](artikel:bert00001)", stellen: 1 }];
      vi.mocked(verlinke).mockResolvedValue({ anzahl: 1, wechsel });
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Verlinkung" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Wiki durchsuchen" }));
      await screen.findByRole("checkbox", { name: "Bert in Anna" });
      vi.mocked(ladeAngefangene).mockRejectedValueOnce({ meldung: "Die Datei ist gesperrt." });
      await fireEvent.click(screen.getByRole("button", { name: "Alle angehakten verlinken (1)" }));
      expect(await screen.findByText(/Es ist kein Verweis gesetzt, weil sich die Liste der offenen Entwürfe nicht lesen ließ/)).toBeTruthy();
      expect(verlinke).not.toHaveBeenCalled();
      // Beim zweiten Mal klappt es. Rückgängig trifft einen inzwischen geänderten Absatz: Die App sagt es.
      await fireEvent.click(screen.getByRole("button", { name: "Alle angehakten verlinken (1)" }));
      await waitFor(() => expect(verlinke).toHaveBeenCalledTimes(1));
      vi.mocked(wechsleVerweise).mockResolvedValue({ stellen: 0, ausgelassen: 1 });
      await druecke("z", { ctrlKey: true });
      expect(await screen.findByText(/Eine Stelle ließ sich nicht zurücknehmen, weil der Absatz inzwischen geändert wurde/)).toBeTruthy();
    });

    it("liest Schlagworte aus Dateien mit Vorschau ein und nimmt sie zurück", async () => {
      const u = (kennung: string, titel: string, name: string, schlagworte: string[]) => ({ kennung, titel, name, name_passt: name === titel, schlagworte, alt: ["Alt"], alt_fest: false });
      const anna = u("kanka1", "Anna", "Anna", ["Mühle", "Verrat"]);
      const clara = u("kanka2", "Clara", "Klara", ["Glaube"]);
      vi.mocked(ladeVerlinkung).mockResolvedValue({ ausnahmen: [] });
      vi.mocked(pruefeSchlagworte).mockResolvedValue({ uebernahmen: [anna, clara], ohne_artikel: [[9999, "Niemand"]], fehlerhaft: ["teil1.jsonl, Zeile 3: kaputt"], doppelt: [] });
      vi.mocked(uebernimmSchlagworte).mockResolvedValue(1);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Verlinkung" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Schlagworte aus Datei einlesen" }));
      const vorschau = within(await screen.findByRole("region", { name: "Vorschau der eingelesenen Schlagworte" }));
      expect(vorschau.getByText(/2 Artikel gefunden, bei 1 weicht der Name ab/)).toBeTruthy();
      expect(vorschau.getByText(/Niemand \(9999\)/)).toBeTruthy();
      expect(vorschau.getByText("1 Zeilen ließen sich nicht lesen")).toBeTruthy();
      expect((vorschau.getByRole("checkbox", { name: "Schlagworte für Clara übernehmen" }) as HTMLInputElement).checked, "abweichender Name ist abgewählt").toBe(false);
      await fireEvent.click(vorschau.getByRole("button", { name: "Für 1 Artikel übernehmen" }));
      await waitFor(() => expect(uebernimmSchlagworte).toHaveBeenCalledWith("abcdefgh12345", [anna], false));
      expect(await screen.findByText(/Ein Artikel hat jetzt festgeschriebene Schlagworte/)).toBeTruthy();
      expect(screen.queryByRole("region", { name: "Vorschau der eingelesenen Schlagworte" })).toBeNull();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(uebernimmSchlagworte).toHaveBeenLastCalledWith("abcdefgh12345", [anna], true));
    });
  });

  describe("Kategorien und Felder", () => {
    const stand = (): Aufbaustand => ({
      aufbau: {
        formatversion: 1,
        staende: ["Altstand", "Neu"],
        kategorie: [
          { kennung: "lebewesen", name: "Lebewesen", unter: ["NPC", "Leer"], feld: [{ kennung: "volk", name: "Volk", art: "verweis", ziel: ["lebewesen"] }] },
          { kennung: "orte", name: "Orte", unter: [] },
        ],
      },
      anzahl: { lebewesen: 2 },
      anzahl_unter: { "lebewesen/NPC": 2 },
    });

    beforeEach(() => {
      vi.mocked(ladeAufbau).mockResolvedValue(stand());
      vi.mocked(speichereAufbau).mockImplementation(async (_id, aufbau) => ({
        ...stand(),
        aufbau: { ...aufbau, kategorie: aufbau.kategorie!.map((k) => ({ ...k, kennung: k.kennung || "neu-kat", feld: (k.feld ?? []).map((f) => ({ ...f, kennung: f.kennung || "neues-feld" })) })) },
      }));
      vi.mocked(benenneUnterUm).mockResolvedValue(2);
    });

    it("zeigt den neuen Stand, wenn ein anderes Fenster den Aufbau inzwischen geändert hat (0.5.1)", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Kategorien und Felder" }));
      await fireEvent.input(await screen.findByRole("textbox", { name: "Name der neuen Kategorie" }), { target: { value: "Schiffe" } });
      const anders = stand();
      anders.aufbau.kategorie!.push({ kennung: "helden", name: "Helden", unter: [] });
      vi.mocked(ladeAufbau).mockResolvedValue(anders);
      vi.mocked(speichereAufbau).mockRejectedValueOnce({ art: "aufbau_inzwischen_anders", meldung: "Inzwischen anderswo geändert." });
      await fireEvent.submit(screen.getByRole("textbox", { name: "Name der neuen Kategorie" }).closest("form")!);
      expect(await screen.findByText("Inzwischen anderswo geändert.")).toBeTruthy();
      expect(vi.mocked(speichereAufbau).mock.lastCall![2], "der Stand, von dem es ausging").toEqual(stand().aufbau);
      const liste = within(screen.getByRole("region", { name: "Kategorien" }));
      expect(liste.getByText("Helden")).toBeTruthy();
      expect(liste.queryByText("Schiffe")).toBeNull();
    });

    it("zieht eine Unter-Kategorie in eine andere Kategorie, Strg+Z holt sie zurück (0.4.2)", async () => {
      vi.mocked(verschiebeUnter).mockReset().mockResolvedValue(2);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Kategorien und Felder" }));
      const orte = within(await screen.findByRole("region", { name: "Kategorien" })).getAllByRole("listitem")[1];
      const npc = (await screen.findByRole("textbox", { name: "Unter-Kategorie NPC umbenennen" })).closest("li")!;
      await fireEvent.dragStart(npc);
      await fireEvent.dragOver(orte);
      await fireEvent.drop(orte);
      await waitFor(() => expect(verschiebeUnter).toHaveBeenCalledWith("abcdefgh12345", "lebewesen", "NPC", "orte"));
      expect(await screen.findByText(/„NPC“ steht jetzt in Orte, 2 Artikel sind mitgezogen/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(verschiebeUnter).toHaveBeenLastCalledWith("abcdefgh12345", "orte", "NPC", "lebewesen", 0));

      // Dasselbe ohne Maus.
      await fireEvent.change(await screen.findByRole("combobox", { name: "NPC in eine andere Kategorie verschieben" }), { target: { value: "orte" } });
      await waitFor(() => expect(verschiebeUnter).toHaveBeenCalledTimes(3));
    });

    it("legt die Völker erst nach einer Vorschau zusammen und nimmt es zurück (0.4.2)", async () => {
      const voelker = stand();
      voelker.aufbau.kategorie![0] = { kennung: "voelker", name: "Völker", unter: ["Götter", "Sterbliche Völker", "Nicht-Spielbare Sterbliche Völker"], feld: [] };
      vi.mocked(ladeAufbau).mockResolvedValue(voelker);
      vi.mocked(speichereAufbau).mockImplementation(async (_id, aufbau) => ({ ...voelker, aufbau }));
      vi.mocked(zusammenlegenVorschau).mockResolvedValue({ bleibt: ["Elfen"], weg: ["Nebler", "Trolle"], feld_neu: true, schon_gesetzt: [] });
      const rueckweg = { kategorie: "voelker", artikel: [] };
      vi.mocked(legeZusammen).mockResolvedValue(rueckweg);
      vi.mocked(nimmZusammenlegungZurueck).mockResolvedValue(3);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Kategorien und Felder" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Zwei zusammenlegen …" }));
      const form = within(screen.getByRole("group", { name: "Unter-Kategorien zusammenlegen" }));
      expect(form.queryByRole("button", { name: "Zusammenlegen" }), "erst die Vorschau").toBeNull();
      await fireEvent.click(form.getByRole("button", { name: "Vorschau zeigen" }));
      const auftrag = { kategorie: "voelker", bleibt: "Sterbliche Völker", weg: "Nicht-Spielbare Sterbliche Völker", feld: "Spielbar", wert_bleibt: "Ja", wert_weg: "Nein" };
      await waitFor(() => expect(zusammenlegenVorschau).toHaveBeenCalledWith("abcdefgh12345", auftrag));
      expect(await form.findByText(/Danach stehen 3 Artikel in „Sterbliche Völker“/)).toBeTruthy();
      expect(legeZusammen).not.toHaveBeenCalled();
      await fireEvent.click(form.getByRole("button", { name: "Zusammenlegen" }));
      await waitFor(() => expect(legeZusammen).toHaveBeenCalledWith("abcdefgh12345", auftrag));
      expect(await screen.findByText(/die Einteilung steht im Feld „Spielbar“/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(nimmZusammenlegungZurueck).toHaveBeenCalledWith("abcdefgh12345", rueckweg));
    });

    it("stellt je Statuswert das Zeichen auf den Kacheln ein (0.4.2)", async () => {
      const mitStatus = stand();
      mitStatus.aufbau.kategorie![0].feld = [{ kennung: "status", name: "Status", art: "auswahl", optionen: ["lebendig", "ausgelöscht"] }];
      vi.mocked(ladeAufbau).mockResolvedValue(mitStatus);
      vi.mocked(speichereAufbau).mockClear();
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Kategorien und Felder" }));
      await fireEvent.click(await screen.findByRole("button", { name: "Status Auswahl" }));
      const wahl = async (wert: string) => (await screen.findByRole("combobox", { name: `Zeichen für ${wert}` })) as HTMLSelectElement;
      expect([(await wahl("lebendig")).value, (await wahl("ausgelöscht")).value]).toEqual(["keins", "ausgeloescht"]);
      await fireEvent.change(await wahl("ausgelöscht"), { target: { value: "keins" } });
      await waitFor(() => expect(vi.mocked(speichereAufbau).mock.lastCall?.[1].kategorie![0].feld![0].zeichen).toEqual({ ausgelöscht: "keins" }), { timeout: 2500 });
    });

    it("legt Kategorien und Felder an, benennt um und löscht nur Leeres", async () => {
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Kategorien und Felder" }));
      expect(await screen.findByRole("heading", { name: "Kategorien und Felder" })).toBeTruthy();
      const liste = within(screen.getByRole("region", { name: "Kategorien" }));
      expect(liste.getAllByRole("listitem").map((l) => l.textContent)).toEqual([expect.stringContaining("Lebewesen"), expect.stringContaining("Orte")]);

      // Volle Kategorie und volle Unter-Kategorie lassen sich nicht löschen, die leere schon.
      expect((screen.getByRole("button", { name: "Kategorie löschen" }) as HTMLButtonElement).disabled).toBe(true);
      expect((screen.getByRole("button", { name: "NPC löschen" }) as HTMLButtonElement).disabled).toBe(true);
      await fireEvent.click(screen.getByRole("button", { name: "Leer löschen" }));
      await waitFor(() => expect(speichereAufbau).toHaveBeenCalled());
      expect(vi.mocked(speichereAufbau).mock.lastCall![1].kategorie![0].unter).toEqual(["NPC"]);

      // Unter-Kategorie umbenennen zieht ihre Artikel mit.
      const npc = screen.getByRole("textbox", { name: "Unter-Kategorie NPC umbenennen" });
      await fireEvent.change(npc, { target: { value: "Nichtspieler" } });
      await waitFor(() => expect(benenneUnterUm).toHaveBeenCalledWith("abcdefgh12345", "lebewesen", "NPC", "Nichtspieler"));

      // Ein Feld anlegen und zur Datumsangabe machen.
      await fireEvent.click(screen.getByRole("button", { name: "Feld hinzufügen" }));
      const feld = within(await screen.findByRole("group", { name: "Feld Neues Feld" }));
      await fireEvent.input(feld.getByLabelText("Name"), { target: { value: "Krönung" } });
      await fireEvent.change(feld.getByLabelText("Art"), { target: { value: "datum" } });
      await fireEvent.click(feld.getByLabelText(/Eigener Zeitraum/));
      await waitFor(() => {
        const felder = vi.mocked(speichereAufbau).mock.lastCall![1].kategorie![0].feld!;
        expect(felder.at(-1)).toEqual(expect.objectContaining({ name: "Krönung", art: "datum", mit_zeit: true }));
      }, { timeout: 2500 });

      // Eine neue Kategorie mit gewähltem Symbol.
      await fireEvent.input(liste.getByRole("textbox", { name: "Name der neuen Kategorie" }), { target: { value: "Schiffe" } });
      await fireEvent.click(liste.getByRole("button", { name: "Anlegen" }));
      await waitFor(() => expect(vi.mocked(speichereAufbau).mock.lastCall![1].kategorie!.at(-1)).toEqual(expect.objectContaining({ kennung: "", name: "Schiffe" })));
      expect(await screen.findByRole("region", { name: "Kategorie Schiffe" })).toBeTruthy();
      expect((screen.getByRole("button", { name: "Kategorie löschen" }) as HTMLButtonElement).disabled, "leer, also löschbar").toBe(false);
      await fireEvent.click(screen.getByRole("button", { name: "Symbol wählen" }));
      await fireEvent.click(within(screen.getByRole("group", { name: "Symbol der Kategorie" })).getByRole("button", { name: "Welt › Karten" }));
      await waitFor(() => expect(vi.mocked(speichereAufbau).mock.lastCall![1].kategorie!.at(-1)!.symbol).toBe("welt--karten"));
    }, 10000);

    it("hängt Artikel auf der Kategorieseite in Mengen um und nimmt es zurück", async () => {
      vi.mocked(haengeArtikelUm).mockResolvedValue(2);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
      await fireEvent.click(await flaeche().findByRole("button", { name: "Auswählen" }));
      await fireEvent.click(screen.getByLabelText("Anna auswählen"));
      const leiste = within(screen.getByRole("region", { name: "Umhängen" }));
      expect(leiste.getByText(/1 Artikel gewählt/)).toBeTruthy();
      await fireEvent.input(leiste.getByLabelText("Ziel-Unter-Kategorie"), { target: { value: "Held" } });
      await fireEvent.click(leiste.getByRole("button", { name: "Umhängen" }));
      await waitFor(() => expect(haengeArtikelUm).toHaveBeenCalledWith("abcdefgh12345", ["anna00001"], "lebewesen", "Held"));
      expect(await screen.findByText(/umgehängt/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(haengeArtikelUm).toHaveBeenLastCalledWith("abcdefgh12345", ["anna00001"], "lebewesen", "NPC"));
    });

    it("setzt die Freigabe für gewählte Artikel in Mengen und nimmt sie zurück (Schritt 9)", async () => {
      vi.mocked(ladeKonten).mockResolvedValue({ konten: [], gruppen: [{ kennung: "gruppe0001", name: "Runde Dienstag" }] });
      const alt: [string, "alle" | "spielleiter"][] = [["anna00001", "alle"]];
      vi.mocked(setzeSichten).mockResolvedValue(alt);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
      await fireEvent.click(await flaeche().findByRole("button", { name: "Auswählen" }));
      await fireEvent.click(screen.getByLabelText("Anna auswählen"));
      const leiste = within(screen.getByRole("group", { name: "Freigabe setzen" }));
      // Nur Spielleitung, aber für eine Gruppe freigegeben.
      await fireEvent.click(await leiste.findByRole("button", { name: /Freigeben/ }));
      await fireEvent.click(await screen.findByRole("checkbox", { name: "Runde Dienstag" }));
      await fireEvent.click(leiste.getByRole("button", { name: "Freigabe setzen" }));
      const frei = { spieler: [], gruppen: ["gruppe0001"] };
      await waitFor(() => expect(setzeSichten).toHaveBeenCalledWith("abcdefgh12345", [["anna00001", frei]]));
      expect(await screen.findByText(/für die gewählten Spieler und Gruppen freigegeben/)).toBeTruthy();
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(setzeSichten).toHaveBeenLastCalledWith("abcdefgh12345", alt));

      // Für alle.
      await fireEvent.click(screen.getByLabelText("Anna auswählen"));
      await fireEvent.change(screen.getByRole("combobox", { name: "Sichtbarkeit der gewählten Artikel" }), { target: { value: "alle" } });
      await fireEvent.click(within(screen.getByRole("group", { name: "Freigabe setzen" })).getByRole("button", { name: "Freigabe setzen" }));
      await waitFor(() => expect(setzeSichten).toHaveBeenLastCalledWith("abcdefgh12345", [["anna00001", "alle"]]));
    });

    it("legt 20 gewählte Artikel nach einer Rückfrage in den Papierkorb, Strg+Z holt alle zurück", async () => {
      const figuren = Array.from({ length: 20 }, (_, i) => kurz(`figur${String(i + 1).padStart(4, "0")}`, `Figur ${i + 1}`));
      vi.mocked(ladeWikiliste).mockResolvedValue({ kacheln: figuren.map((artikel) => ({ artikel, gehoert_zu: null, kinder: [] })), gesamt: 20, artikel: 20, seite: 1, seiten: 1 });
      vi.mocked(loescheViele).mockResolvedValue(figuren.map((_, i) => `eintrag${i + 1}`));
      vi.mocked(holeAusPapierkorb).mockResolvedValue([]);
      await bereit();
      await fireEvent.click(screen.getByRole("button", { name: "Öffnen" }));
      await fireEvent.click(await seitenleiste().findByRole("button", { name: "Lebewesen" }));
      await fireEvent.click(await flaeche().findByRole("button", { name: "Auswählen" }));
      for (const f of figuren) await fireEvent.click(screen.getByLabelText(`${f.titel} auswählen`));
      const leiste = within(screen.getByRole("region", { name: "Umhängen" }));
      expect(leiste.getByText(/20 Artikel gewählt/)).toBeTruthy();

      // Abbrechen ändert nichts.
      await fireEvent.click(leiste.getByRole("button", { name: "In den Papierkorb" }));
      let frage = within(screen.getByRole("alertdialog", { name: "20 Artikel in den Papierkorb legen?" }));
      expect(frage.getAllByRole("listitem").map((l) => l.textContent)).toEqual([...figuren.slice(0, 10).map((f) => f.titel), "und 10 weitere"]);
      await fireEvent.click(frage.getByRole("button", { name: "Abbrechen" }));
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(loescheViele).not.toHaveBeenCalled();

      // Bestätigt: ein Aufruf für alle 20.
      await fireEvent.click(leiste.getByRole("button", { name: "In den Papierkorb" }));
      frage = within(screen.getByRole("alertdialog", { name: "20 Artikel in den Papierkorb legen?" }));
      await fireEvent.click(frage.getByRole("button", { name: "In den Papierkorb" }));
      await waitFor(() => expect(loescheViele).toHaveBeenCalledWith("abcdefgh12345", figuren.map((f) => f.kennung)));
      expect(loescheViele).toHaveBeenCalledTimes(1);
      expect(await screen.findByText(/20 Artikel liegen im Papierkorb/)).toBeTruthy();

      // Strg+Z holt jeden einzelnen zurück.
      await druecke("z", { ctrlKey: true });
      await waitFor(() => expect(holeAusPapierkorb).toHaveBeenCalledTimes(20));
      expect(vi.mocked(holeAusPapierkorb).mock.calls.map((c) => c[0])).toEqual(figuren.map((_, i) => `eintrag${i + 1}`));
    });
  });
});

describe("Live-Inhalte beim Spieler (Schritt 12d)", () => {
  const spieler: Schutz = { ...mitSchutz, spieler: { konto: "konto0001", name: "anna", anzeigename: "Anna" } };
  const artikel = (kennung: string, titel: string) => ({ bereich: "welt0001", kennung, titel, art: "geaendert" as const });
  const melde = (neuigkeiten: ReturnType<typeof artikel>[], erster = false) =>
    vi.mocked(hoere)
      .mock.calls.filter((c) => c[0] === "livehinweise")
      .forEach((c) => (c[1] as (n: Nachricht<unknown>) => void)({ von: "app", inhalt: { neuigkeiten, erster } }));

  it("zeigt erst „Neue Inhalte verfügbar“, nach dem Klick Hinweise, höchstens einen je Artikel", async () => {
    vi.mocked(ladeSchutz).mockResolvedValue(spieler);
    render(App);
    await screen.findByRole("button", { name: /^Weiter/ });

    melde([artikel("graf0001", "Graf")], true);
    expect(screen.queryByTestId("neue-inhalte"), "der allererste Abgleich bringt keinen Hinweis").toBeNull();

    melde([artikel("graf0001", "Graf"), artikel("hafen001", "Hafen")]);
    const leiste = await screen.findByTestId("neue-inhalte");
    expect(leiste.textContent).toContain("Neue Inhalte verfügbar");
    expect(screen.queryAllByTestId("livehinweis")).toHaveLength(0);
    // Die Leiste verschwindet nicht von selbst.
    await new Promise((r) => setTimeout(r, 50));
    expect(screen.getByTestId("neue-inhalte")).toBeTruthy();

    await fireEvent.click(within(leiste).getByRole("button", { name: "Ansehen" }));
    expect(screen.queryByTestId("neue-inhalte")).toBeNull();

    // Graf wurde eben gezeigt: Eine weitere Änderung daran bringt keinen Hinweis.
    melde([artikel("graf0001", "Graf")]);
    expect(screen.queryAllByTestId("livehinweis")).toHaveLength(0);
    melde([artikel("burg0001", "Burg")]);
    const hinweise = await screen.findAllByTestId("livehinweis");
    expect(hinweise).toHaveLength(1);
    expect(hinweise[0].textContent).toContain("Burg");
    melde([artikel("burg0001", "Burg")]);
    expect(screen.queryAllByTestId("livehinweis")).toHaveLength(1);
  });

  it("für die Spielleitung gibt es keine Live-Hinweise", async () => {
    render(App);
    await screen.findByRole("button", { name: /^Weiter/ });
    melde([artikel("graf0001", "Graf")]);
    await new Promise((r) => setTimeout(r, 20));
    expect(screen.queryByTestId("neue-inhalte")).toBeNull();
  });
});
