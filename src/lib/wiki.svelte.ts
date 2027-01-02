// Hilfen für das Wiki: Namen der Wiki-Seiten, Symbole und Platzhalter je
// Kategorie, Schmuckteile und Initialen. Die Bilddateien liegen unter
// src/design/wiki und lassen sich dort einzeln austauschen.

import { bogennamen, notiznamen } from "./bogennamen.svelte";
import initialmasse from "../design/wiki/initialen/initialen.json";
import { anmelderunde } from "./anmelderunde";
import { aendereLeseecke, leseecken } from "./leseecke.svelte";
import { fehlertext, ladeWikiuebersicht, speichereWikieinstellungen, WIKI_VORGABEN, type Arbeitsbereich, type Uebersicht, type Wikieinstellungen } from "./kern";

const symbole = import.meta.glob("../design/wiki/symbole/*.svg", { eager: true, query: "?url", import: "default" }) as Record<string, string>;
const platzhalter = import.meta.glob("../design/wiki/platzhalter/*.webp", { eager: true, query: "?url", import: "default" }) as Record<string, string>;
const schmuck = import.meta.glob("../design/wiki/schmuck/*.svg", { eager: true, query: "?url", import: "default" }) as Record<string, string>;
const initialen = import.meta.glob("../design/wiki/initialen/*.svg", { eager: true, query: "?url", import: "default" }) as Record<string, string>;

/** Dateiname ohne Ordner und Endung. */
const name = (pfad: string) => pfad.slice(pfad.lastIndexOf("/") + 1).replace(/\.[a-z]+$/, "");
const nachName = (alle: Record<string, string>) => Object.fromEntries(Object.entries(alle).map(([p, u]) => [name(p), u]));
const SYMBOLE = nachName(symbole);
const PLATZHALTER = nachName(platzhalter);
const SCHMUCK = nachName(schmuck);
const INITIALEN = nachName(initialen);

/** Kurzform eines Namens für Dateinamen: „Spieler Charakter“ wird „spieler-charakter“. */
export function kurzform(text: string): string {
  return text
    .toLowerCase()
    .replace(/ä/g, "ae")
    .replace(/ö/g, "oe")
    .replace(/ü/g, "ue")
    .replace(/ß/g, "ss")
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
}

/** Das Symbol einer Kategorie oder Unter-Kategorie. Ein gewähltes Symbol geht vor;
    sonst gilt das zum Namen passende, dann das der Kategorie, zuletzt „Sonstiges“. */
export function symbol(kategorie: string, unter?: string | null, gewaehlt?: string | null): string {
  if (gewaehlt && SYMBOLE[gewaehlt]) return SYMBOLE[gewaehlt];
  const k = kurzform(kategorie);
  return (unter ? SYMBOLE[`${k}--${kurzform(unter)}`] : undefined) ?? SYMBOLE[k] ?? SYMBOLE["sonstiges"];
}

/** 0.4.1: Der Name des Symbols, das ohne eigene Wahl zum Namen passt, oder
    null, wenn nur „Sonstiges“ passt. Beim Umbenennen wird es festgehalten,
    damit das Bild nicht verloren geht. */
export function symbolschluessel(kategorie: string, unter?: string | null): string | null {
  const k = kurzform(kategorie);
  if (unter && SYMBOLE[`${k}--${kurzform(unter)}`]) return `${k}--${kurzform(unter)}`;
  return SYMBOLE[k] ? k : null;
}

/** Alle Symbole, die sich für Kategorien wählen lassen, nach Namen. */
export const SYMBOLNAMEN: string[] = Object.keys(SYMBOLE).sort();
/** Adresse eines Symbols nach seinem Namen. */
export const symbolUrl = (name: string): string => SYMBOLE[name] ?? SYMBOLE["sonstiges"];
/** Lesbarer Name eines Symbols: „lebewesen--npc“ wird „Lebewesen › Npc“. */
export const symbolname = (name: string): string =>
  name
    .split("--")
    .map((t) => t.replace(/-/g, " ").replace(/ae/g, "ä").replace(/oe/g, "ö").replace(/ue/g, "ü").replace(/^./, (c) => c.toUpperCase()))
    .join(" › ");

/** Das Platzhalterbild einer Kategorie, für Artikel ohne eigenes Bild. */
/** Das Platzhalterbild einer Kategorie. 0.4.1: Passt der Name zu keinem,
    hilft das gewählte Symbol (nach einem Umbenennen festgehalten). */
export const platzhalterbild = (kategorie: string, symbol?: string | null): string | null =>
  PLATZHALTER[kurzform(kategorie)] ?? (symbol ? PLATZHALTER[symbol.split("--")[0]] : undefined) ?? null;

export const schmuckteil = (teil: "kapitelmarke" | "trennlinie" | "rahmen-ecke" | "feder"): string => SCHMUCK[teil];

const UMLAUTE: Record<string, string> = { Ä: "AE", Ö: "OE", Ü: "UE" };

/**
 * Gehört ein Absatz zum Überblick am Anfang eines Artikels, also zu kurzen
 * Zeilen wie „Lebenserwartung — ~120 Jahre“ (0.4.8)? `text` hat je Zeile einen Umbruch.
 * Endet eine Zeile wie ein Satz, muss davor eine knappe Bezeichnung stehen.
 */
export function istUeberblick(text: string): boolean {
  const zeilen = text
    .split("\n")
    .map((zeile) => zeile.trim())
    .filter(Boolean);
  return zeilen.every((zeile) => zeile.length < 100 && (!/[.!?…][“”"»«)]*$/.test(zeile) || /^[^\s.!?]+(\s[^\s.!?]+){0,2}(\s[—–-]\s|:\s)(?:[^,]|,(?=\d))*$/.test(zeile)));
}

/** Zierbuchstabe für den ersten Buchstaben eines Textes, oder null bei Ziffer, Zeichen und ß. */
export function initiale(text: string): { url: string; buchstabe: string; verhaeltnis: number } | null {
  const erster = text.trimStart().charAt(0).toUpperCase();
  if (!/^[A-ZÄÖÜ]$/.test(erster)) return null;
  const url = INITIALEN[`initiale-${UMLAUTE[erster] ?? erster}`];
  const masse = (initialmasse as { buchstaben: Record<string, { seitenverhaeltnis: number }> }).buchstaben[erster];
  return url ? { url, buchstabe: erster, verhaeltnis: masse?.seitenverhaeltnis ?? 0.86 } : null;
}

// ---------- Seiten des Wikis ----------

/** Die Kategorie-Übersicht, wahlweise nur eine Unter-Kategorie. */
export const kategorieseite = (bereich: string, kategorie: string, unter?: string | null) =>
  `kategorie:${bereich}:${kategorie}${unter ? `:${encodeURIComponent(unter)}` : ""}`;
export const artikelseite = (bereich: string, kennung: string) => `artikel:${bereich}:${kennung}`;
/** Der Bereich „KI“ (0.5.0): `auftraege`, `verlauf`, `bericht-<id>` und weitere, ohne `unter` der Anfang. */
export const kiseite = (bereich: string, unter?: string) => `ki:${bereich}${unter ? `:${unter}` : ""}`;
/** Der Editor eines Artikels. */
/** Kategorien, Unter-Kategorien und Felder eines Arbeitsbereichs. */
export const aufbauseite = (bereich: string) => `aufbau:${bereich}`;
/** Unverlinkte Erwähnungen, Ausnahmen, Umschreibliste und Schlagworte. */
export const verlinkungsseite = (bereich: string) => `verlinkung:${bereich}`;
export const listenseite = (bereich: string) => `listen:${bereich}`;
export const leseeckenseite = (bereich: string, ordner?: string) => (ordner ? `leseecke:${bereich}:${encodeURIComponent(ordner)}` : `leseecke:${bereich}`);
export const praesentationenseite = (bereich: string) => `praesentationen:${bereich}`;
/** Die Wiki-Statistiken eines Arbeitsbereichs (Schritt 13). */
/** Doppelte Artikel zusammenführen (0.4.3), wahlweise gleich mit einem davon. */
export const doppelseite = (bereich: string, kennung?: string) => `doppel:${bereich}${kennung ? `:${kennung}` : ""}`;
export const statistikseite = (bereich: string) => `statistik:${bereich}`;
/** Das Spiel „Kaiserle“ (0.4.6). */
export const raetselseite = (bereich: string) => `raetsel:${bereich}`;
/** Die Spiele (0.6.24): ohne Angabe die Übersicht, sonst eines davon. */
export const SPIELE = { hoeher: "Höher oder Tiefer", raten: "Charakterraten", wettlauf: "Wiki-Wettlauf", jahr: "Jahr schätzen", vierer: "Vierergruppen", zeitstrahl: "Zeitstrahl", blind: "Blindranking" } as const;
/** Kategorien, aus denen die Rätsel kommen. Nur dort gibt es den Haken „Nicht als Rätsel verwenden“. */
export const SPIELKATEGORIEN = ["lebewesen", "welt", "voelker", "organisationen", "familien", "ereignisse"];
export type Spielname = keyof typeof SPIELE;
export const spieleseite = (bereich: string, spiel?: Spielname) => `spiele:${bereich}${spiel ? `:${spiel}` : ""}`;
export const praesentationsseite = (bereich: string, id: string) => `praesentation:${bereich}:${id}`;
/** Die Sprecheransicht einer Präsentation, für ein eigenes Fenster. */
export const sprecherseite = (bereich: string, id: string) => `sprecher:${bereich}:${id}`;
export const stammbaumseite = (bereich: string, kennung: string) => `stammbaum:${bereich}:${kennung}`;
/** Ein Historikbaum: Zeitstrahl mit Ländern, Dynastien und Ereignissen. */
export const historikseite = (bereich: string, kennung: string) => `historik:${bereich}:${kennung}`;
export const bearbeitungsseite = (bereich: string, kennung: string) => `bearbeiten:${bereich}:${kennung}`;
/** „Kalender bearbeiten“ für einen Kalender-Artikel. */
export const kalenderseite = (bereich: string, kennung: string) => `kalender:${bereich}:${kennung}`;
/** Ein Kalender zum Durchblättern (Jahres- und Monatsansicht). */
export const kalenderansicht = (bereich: string, kennung: string) => `kalenderansicht:${bereich}:${kennung}`;
export const wikieinstellungen = (bereich: string) => `wikieinstellungen:${bereich}`;
/** Das Werkzeug für Bildausschnitte; mit Kennung gleich beim Bild dieses Artikels (0.4.1). */
export const bildausschnitt = (bereich: string, kennung?: string) => `bildausschnitt:${bereich}${kennung ? `:${kennung}` : ""}`;
/** Der Abgleich nach einem erneuten Kanka-Import. */
export const kankaabgleich = (bereich: string) => `kankaabgleich:${bereich}`;
/** Die Suchseite, wahlweise mit einem Suchtext. */
export const suchseite = (bereich: string, text = "") => `suche:${bereich}${text.trim() ? `:${encodeURIComponent(text.trim())}` : ""}`;

export type Wikiseite =
  | { art: "kategorie"; bereich: string; kategorie: string; unter: string | null }
  | { art: "artikel"; bereich: string; kennung: string }
  | { art: "bearbeiten"; bereich: string; kennung: string }
  | { art: "stammbaum"; bereich: string; kennung: string }
  | { art: "historik"; bereich: string; kennung: string }
  | { art: "kalender"; bereich: string; kennung: string }
  | { art: "kalenderansicht"; bereich: string; kennung: string }
  | { art: "praesentation"; bereich: string; kennung: string }
  | { art: "sprecher"; bereich: string; kennung: string }
  | { art: "praesentationen"; bereich: string }
  | { art: "wikieinstellungen"; bereich: string }
  | { art: "aufbau"; bereich: string }
  | { art: "verlinkung"; bereich: string }
  | { art: "listen"; bereich: string }
  | { art: "leseecke"; bereich: string; ordner?: string }
  | { art: "statistik"; bereich: string }
  | { art: "raetsel"; bereich: string }
  | { art: "spiele"; bereich: string; spiel: Spielname | null }
  | { art: "bildausschnitt"; bereich: string; kennung?: string }
  | { art: "doppel"; bereich: string; kennung?: string }
  | { art: "kankaabgleich"; bereich: string }
  | { art: "ki"; bereich: string; unter: string | null }
  | { art: "suche"; bereich: string; text: string };

/** Liest einen Seitennamen des Wikis. Andere Seiten ergeben null. */
export function leseWikiseite(seite: string): Wikiseite | null {
  const teile = seite.split(":");
  const [art, bereich] = teile;
  if (!bereich) return null;
  if (art === "kategorie" && teile[2]) {
    return { art, bereich, kategorie: teile[2], unter: teile[3] !== undefined ? decodeURIComponent(teile.slice(3).join(":")) : null };
  }
  if ((art === "artikel" || art === "bearbeiten" || art === "stammbaum" || art === "historik" || art === "kalender" || art === "kalenderansicht" || art === "praesentation" || art === "sprecher") && teile[2]) return { art, bereich, kennung: teile[2] };
  if ((art === "bildausschnitt" || art === "doppel") && teile[2]) return { art, bereich, kennung: teile[2] };
  if (art === "leseecke" && teile[2] !== undefined) return { art, bereich, ordner: decodeURIComponent(teile.slice(2).join(":")) };
  if (art === "wikieinstellungen" || art === "bildausschnitt" || art === "kankaabgleich" || art === "aufbau" || art === "verlinkung" || art === "listen" || art === "leseecke" || art === "praesentationen" || art === "statistik" || art === "raetsel" || art === "doppel") return { art, bereich };
  if (art === "spiele") return { art, bereich, spiel: Object.hasOwn(SPIELE, teile[2] ?? "") ? (teile[2] as Spielname) : null };
  if (art === "ki") return { art, bereich, unter: teile[2] || null };
  if (art === "suche") return { art, bereich, text: teile[2] !== undefined ? decodeURIComponent(teile.slice(2).join(":")) : "" };
  return null;
}

/** Der Arbeitsbereich, zu dem eine Seite gehört (auch die Startseite des Bereichs). */
export function bereichDerSeite(seite: string): string | null {
  if (seite.startsWith("bereich:")) return seite.slice("bereich:".length);
  return leseWikiseite(seite)?.bereich ?? null;
}

// ---------- Titel geöffneter Artikel ----------

/** Merkt sich die Titel geöffneter Artikel für Tabs und Besuchspfad. */
/** Zählt je Artikel hoch, wenn sich sein Text von außen ändert (Leeren,
    Zurückholen). Artikelseite und Editor laden dann neu. */
/**
 * Der Zeitfilter ist vorerst abgeschaltet (E-080): keine Weltjahr-Leiste,
 * kein Häkchen „zeitlos“. Zum Einschalten hier und im Kern
 * (`ZEITFILTER_AN` in `kern/src/wiki/zeitfilter.rs`) auf `true` stellen.
 */
export const ZEITFILTER_AN: boolean = false;

/**
 * Das oben gewählte Weltjahr (Zeitfilter). Gilt für die ganze App; `stand`
 * zählt jede Änderung, damit die Seiten neu laden.
 */
export const weltjahr = $state<{ wahl: import("./kern").Weltwahl; stand: number }>({ wahl: { text: null, blass: false, ausblenden: false }, stand: 0 });

/** Eine gemerkte Suche, die die Suchseite beim Öffnen übernimmt. */
export const suchvorlage = $state<{ bereich: string; suche: import("./kern").GemerkteSuche | null }>({ bereich: "", suche: null });

export const textstaende: Record<string, number> = $state({});
/** Der Text eines Artikels hat sich ohne den Editor geändert: Auch ein offener Editor lädt neu. */
export function stosseTextAn(bereich: string, kennung: string) {
  const k = `${bereich}:${kennung}`;
  textstaende[k] = (textstaende[k] ?? 0) + 1;
  stosseLesenAn(bereich);
}

/**
 * Zählt je Arbeitsbereich jedes Speichern, Löschen und Zurückholen. Seiten,
 * die nur anzeigen, laden dann neu. Ein offener Editor hört nicht darauf.
 */
const lesestaende: Record<string, number> = $state({});
export const lesestand = (bereich: string) => (lesestaende[bereich] ?? 0) + (lesestaende[""] ?? 0);
/** Ohne Angabe gilt es für alle Arbeitsbereiche. */
export function stosseLesenAn(bereich = "") {
  lesestaende[bereich] = (lesestaende[bereich] ?? 0) + 1;
}

export const artikeltitel = $state<Record<string, string>>({});

/** Merkt sich die Namen geöffneter Präsentationen für die Tabs. */
export const praesentationsnamen = $state<Record<string, string>>({});
/** Zu welcher Folie eine Präsentation springen soll, sobald sie offen ist (0.6.28). */
export const zurFolie = $state<Record<string, number>>({});
/** Ebenso die Namen geöffneter KI-Profile. */
export const profilnamen = $state<Record<string, string>>({});

/** Die zuletzt besuchten Artikel dieses Fensters, der neueste zuletzt. */
export const besucht = $state<{ seite: string; titel: string }[]>([]);

export function merkeBesuch(seite: string, titel: string) {
  artikeltitel[seite] = titel;
  const alt = besucht.findIndex((b) => b.seite === seite);
  if (alt >= 0) besucht.splice(alt, 1);
  besucht.push({ seite, titel });
  if (besucht.length > 6) besucht.splice(0, besucht.length - 6);
}

// ---------- Darstellung ----------

/** Wort und Farbe eines Bearbeitungsstands. */
export function standart(stand: string | null | undefined): "alt" | "neu" | "sonst" {
  const s = (stand ?? "").toLowerCase();
  if (s.startsWith("alt")) return "alt";
  if (s.startsWith("neu") || s.startsWith("fertig") || s.startsWith("aktuell")) return "neu";
  return "sonst";
}

/** Zahl in deutscher Schreibweise, etwa 1.525. */
export const zahl = (n: number) => n.toLocaleString("de-DE");

// ---------- Stand des Wikis in diesem Fenster ----------


/** Die Übersicht je Arbeitsbereich, wie sie zuletzt geladen wurde. */
export const uebersichten = $state<Record<string, Uebersicht>>({});
const laufend = new Map<string, Promise<Uebersicht>>();

/** Lädt die Übersicht eines Arbeitsbereichs neu. Gleichzeitige Aufrufe teilen sich eine Anfrage. */
export function ladeUebersicht(bereich: string): Promise<Uebersicht> {
  const schon = laufend.get(bereich);
  if (schon) return schon;
  const runde = anmelderunde();
  const anfrage: Promise<Uebersicht> = Promise.resolve(ladeWikiuebersicht(bereich))
    .then((u) => {
      // Eine Antwort aus der vorigen Anmeldung zählt nicht: neu fragen.
      if (runde !== anmelderunde()) return ladeUebersicht(bereich);
      if (u) uebersichten[bereich] = u;
      return u;
    })
    .finally(() => laufend.get(bereich) === anfrage && laufend.delete(bereich));
  laufend.set(bereich, anfrage);
  return anfrage;
}

/** Vergisst, was dieses Fenster vom Wiki gemerkt hat, wenn die Anmeldung wechselt. Vorher `neueAnmelderunde` rufen. */
export function vergissWikistand() {
  for (const merker of [uebersichten, artikeltitel, praesentationsnamen, bogennamen, notiznamen]) for (const k of Object.keys(merker)) delete merker[k];
  besucht.splice(0);
  suchvorlage.bereich = "";
  suchvorlage.suche = null;
  laufend.clear();
}

/**
 * Spieler dürfen die Wiki-Einstellungen nicht schreiben, das Wiki kommt von
 * der Spielleitung. Was sie fürs Lesen selbst einstellen (Schriftgröße,
 * Sortierung und Ähnliches), merkt sich ihr Gerät (0.4.1). App.svelte schaltet
 * das an, sobald ein Spieler angemeldet ist.
 */
export const spielergeraet = $state<{ an: boolean; werte: Record<string, Partial<Wikieinstellungen>> }>({ an: false, werte: liesSpielergeraet() });
const SPIELERGERAET = "kaiserreich.wiki-lesen";
/** Was Spieler für sich einstellen dürfen. */
export const SPIELER_DARF: (keyof Wikieinstellungen)[] = ["schriftgrad", "sortierung", "je_seite", "unterkategorien", "initialen", "steckbrief_im_lesemodus"];

function liesSpielergeraet(): Record<string, Partial<Wikieinstellungen>> {
  try {
    return JSON.parse(globalThis.localStorage?.getItem(SPIELERGERAET) ?? "{}");
  } catch {
    return {};
  }
}

/** Die Wiki-Einstellungen eines Arbeitsbereichs, mit den Vorgaben ergänzt. */
export function wikieinstellungenVon(bereich: Arbeitsbereich | null | undefined): Wikieinstellungen {
  const eigen = spielergeraet.an && bereich?.id ? (spielergeraet.werte[bereich.id] ?? {}) : {};
  // Was die Lese-Ecke mitbringt, gilt vor dem Gemerkten dieses Geräts: So wandert es auf alle Geräte (0.5.7).
  const lesen = (spielergeraet.an && bereich?.id ? leseecken[bereich.id]?.lesen : undefined) ?? {};
  const mitgebracht = Object.fromEntries(SPIELER_DARF.filter((k) => typeof lesen[k] === typeof WIKI_VORGABEN[k]).map((k) => [k, lesen[k]]));
  return { ...WIKI_VORGABEN, ...(bereich?.einstellungen?.wiki ?? {}), ...eigen, ...mitgebracht };
}

/**
 * Merkt sich, wie jemand liest (0.5.7), bei der eigenen Lese-Ecke: Sie gehört
 * zum Konto und wandert mit der persönlichen Cloud auf alle Geräte.
 */
export async function merkeLesewahl(bereich: string, werte: Record<string, unknown>): Promise<string | null> {
  try {
    await aendereLeseecke(bereich, (e) => ({ ...e, lesen: { ...(e.lesen ?? {}), ...werte } }));
    return null;
  } catch (e) {
    return fehlertext(e);
  }
}

/** Speichert geänderte Wiki-Einstellungen und übernimmt sie sofort in den Arbeitsbereich. */
export async function aendereWiki(bereich: Arbeitsbereich, aenderung: Partial<Wikieinstellungen>): Promise<string | null> {
  if (!bereich.id) return "Dieser Arbeitsbereich hat keine Kennung.";
  if (spielergeraet.an) {
    const eigen = { ...(spielergeraet.werte[bereich.id] ?? {}) } as Record<string, unknown>;
    for (const [k, v] of Object.entries(aenderung)) if ((SPIELER_DARF as string[]).includes(k)) eigen[k] = v;
    spielergeraet.werte[bereich.id] = eigen as Partial<Wikieinstellungen>;
    try {
      localStorage.setItem(SPIELERGERAET, JSON.stringify(spielergeraet.werte));
    } catch {
      // Ohne Speicher gilt es bis zum Neustart.
    }
    return merkeLesewahl(bereich.id, eigen);
  }
  const vorher = wikieinstellungenVon(bereich);
  const neu = { ...vorher, ...aenderung };
  if (bereich.einstellungen) bereich.einstellungen.wiki = neu;
  try {
    const gespeichert = await speichereWikieinstellungen(bereich.id, neu);
    if (gespeichert && bereich.einstellungen) bereich.einstellungen.wiki = gespeichert;
    return null;
  } catch (e) {
    // Abgelehnt: Die Anzeige zeigt wieder, was gespeichert ist.
    if (bereich.einstellungen) bereich.einstellungen.wiki = vorher;
    return fehlertext(e);
  }
}

/** Name einer Kategorie nach ihrer Kennung. */
export function kategoriename(bereich: string, kennung: string): string {
  return uebersichten[bereich]?.kategorien.find((k) => k.kennung === kennung)?.name ?? kennung;
}
