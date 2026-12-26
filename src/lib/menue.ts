// Die Knöpfe des Hauptmenüs. Welche erscheinen, hängt von der Rolle ab:
// Spieler sehen nur, was für sie freigegeben ist. Bis zum Admin-Schutz
// (Schritt 8) arbeitet die App immer als Spielleitung; das Spieler-Menü ist
// hier schon festgelegt, damit es dann nur noch eingeschaltet wird.

export type Rolle = "spielleitung" | "spieler";

export interface Menuepunkt {
  id: "weiter" | "wiki" | "penpaper" | "leseecke" | "novel" | "charakter" | "chat" | "einstellungen" | "schliessen";
  name: string;
  fuer: Rolle[];
  /** Falsch, solange es den Bereich dahinter noch nicht gibt. */
  vorhanden: boolean;
}

const ALLE: Rolle[] = ["spielleitung", "spieler"];

export const MENUEPUNKTE: Menuepunkt[] = [
  { id: "weiter", name: "Weiter", fuer: ALLE, vorhanden: true },
  { id: "wiki", name: "Wiki", fuer: ALLE, vorhanden: true },
  // Spieler sehen es, sobald sie Regeln haben (0.6.4).
  { id: "penpaper", name: "Pen & Paper", fuer: ALLE, vorhanden: true },
  { id: "leseecke", name: "Große Lese-Ecke", fuer: ALLE, vorhanden: true },
  { id: "novel", name: "Novel", fuer: ALLE, vorhanden: false },
  { id: "charakter", name: "Eigener Charakter", fuer: ["spieler"], vorhanden: false },
  { id: "chat", name: "Chat", fuer: ["spieler"], vorhanden: false },
  { id: "einstellungen", name: "Einstellungen", fuer: ALLE, vorhanden: true },
  { id: "schliessen", name: "App schließen", fuer: ALLE, vorhanden: true },
];

/** Die Knöpfe, die eine Rolle im Hauptmenü sieht. Was es noch nicht gibt, fehlt. */
export function menuepunkte(rolle: Rolle, auchKuenftige = false): Menuepunkt[] {
  return MENUEPUNKTE.filter((p) => p.fuer.includes(rolle) && (p.vorhanden || auchKuenftige));
}

/** Einmal beim Start der App gewürfelt: Bis zum nächsten Start bleibt die
    zufällige Reihenfolge der Hintergründe dieselbe. */
const STARTWURF = Math.random();

/** Eine feste Zahl zwischen 0 und 1 für einen Text und einen Wurf. */
function streuwert(text: string, wurf: number): number {
  let h = 2166136261 ^ Math.floor(wurf * 4294967295);
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
  h = Math.imul(h ^ (h >>> 15), 2246822507);
  h = Math.imul(h ^ (h >>> 13), 3266489909);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}

/**
 * Mischt Hintergründe nach dem Wurf beim Start. Jeder Hintergrund bekommt
 * seinen festen Platz aus seinem Pfad: Kommt einer dazu oder fällt einer
 * weg, bleiben die anderen in ihrer Reihenfolge.
 */
export function mische<T extends { pfad: string }>(liste: readonly T[], wurf = STARTWURF): T[] {
  return [...liste].sort((a, b) => streuwert(a.pfad, wurf) - streuwert(b.pfad, wurf) || a.pfad.localeCompare(b.pfad));
}

/**
 * Was der Sparmodus zeigt: keine Videos, sondern ihre Standbilder. Ein Video
 * ohne Standbild fällt weg. So lädt die App dort nie eine Videodatei.
 */
export function ohneVideos<T extends { pfad: string; art: "bild" | "video"; standbild?: string | null }>(liste: readonly T[]): T[] {
  return liste.flatMap((h) => (h.art === "bild" ? [h] : h.standbild ? [{ ...h, pfad: h.standbild, art: "bild" as const, effekte: [] }] : []));
}

/** Der Dateiname eines Hintergrunds. */
export const hintergrundname = (pfad: string) => pfad.split(/[\\/]/).pop() ?? pfad;

/** Ob dieser PC statt des Videos seine lange Fassung zeigt (0.5.4). */
export function zeigtLang(h: { pfad: string; art: "bild" | "video"; lang?: unknown }, gewaehlt: readonly string[] | undefined): boolean {
  return h.art === "video" && !!h.lang && !!gewaehlt?.includes(hintergrundname(h.pfad));
}

/**
 * Die Videodateien, die für eine gewählte Fassung in Frage kommen, die beste
 * zuerst. Startet keine, bleibt das Standbild (0.5.3).
 */
export function filmstufen(film: { pfad: string; vierk?: string | null }, fassung: "4k" | "1080p" | "standbild"): string[] {
  if (fassung === "standbild") return [];
  return fassung === "4k" && film.vierk ? [film.vierk, film.pfad] : [film.pfad];
}
