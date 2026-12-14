// Einzige Stelle, an der die Oberfläche mit dem Rust-Kern spricht.
// Alle Aufrufe laufen über diese Datei, damit sie in Tests ersetzbar bleiben.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface AppInfo {
  name: string;
  version: string;
  formatversion: number;
}

export type Ortsart = "stick" | "gewaehlt" | "standard" | "vorgabe";

export interface Datenort {
  pfad: string;
  art: Ortsart;
}

export type Art = "welt" | "kampagne" | "schreibprojekt";

export interface Arbeitsbereich {
  id: string | null;
  name: string;
  art: Art | null;
  ordner: string;
  /** Gesetzt, wenn der Bereich beschädigt oder zu neu für diese App ist. */
  problem: string | null;
}

/** So meldet der Kern einen Fehler. */
export interface KernFehler {
  art: string;
  meldung: string;
}

/** Macht aus jedem Fehler einen Satz, den man anzeigen kann. */
export function fehlertext(fehler: unknown): string {
  if (typeof fehler === "object" && fehler !== null && "meldung" in fehler) {
    return String((fehler as KernFehler).meldung);
  }
  return String(fehler);
}

export const ladeAppInfo = () => invoke<AppInfo>("app_info");
export const ladeDatenort = () => invoke<Datenort>("datenort");
export const ladeArbeitsbereiche = () => invoke<Arbeitsbereich[]>("arbeitsbereiche");
export const legeArbeitsbereichAn = (name: string, art: Art) =>
  invoke<Arbeitsbereich>("arbeitsbereich_anlegen", { name, art });

// ---------- Aussehen ----------

export type Design = "system" | "hell" | "dunkel";
export type Schrift = "standard" | "serife" | "breit";

export interface Aussehen {
  design: Design;
  /** Form #rrggbb. Fehlt sie, gilt der Standardton. */
  fensterfarbe?: string | null;
  hintergrund?: string | null;
  /** 0 bis 100 */
  hintergrund_staerke: number;
  schrift: Schrift;
  /** Prozent, 50 bis 200 */
  schriftgrad: number;
  sparmodus: boolean;
  /** Angaben, die diese Oberfläche nicht kennt, wandern unverändert zurück. */
  [weitere: string]: unknown;
}

export interface AussehenAntwort {
  aussehen: Aussehen;
  /** Voller Pfad des Hintergrundbildes, falls eines gewählt ist. */
  hintergrund_pfad: string | null;
  /** Gesetzt, wenn die Einstellungsdatei nicht lesbar war und Vorgaben gelten. */
  warnung: string | null;
}

export const ladeAussehen = () => invoke<AussehenAntwort>("aussehen");
export const speichereAussehen = (aussehen: Aussehen) => invoke<AussehenAntwort>("aussehen_speichern", { aussehen });
/** Öffnet den Dateidialog. Liefert null, wenn der Nutzer abbricht. */
export const waehleHintergrund = () => invoke<AussehenAntwort | null>("hintergrund_waehlen");

/** Adresse, unter der das Fenster das Hintergrundbild laden darf. */
export function hintergrundUrl(antwort: AussehenAntwort): string | null {
  return antwort.hintergrund_pfad ? convertFileSrc(antwort.hintergrund_pfad) : null;
}

// ---------- Fenster und Bedienung ----------

export type Fenstermodus = "fenster" | "randlos" | "vollbild";

export interface Fensterangaben {
  modus: Fenstermodus;
  breite: number;
  hoehe: number;
  maximiert: boolean;
  /** Ob die Seitenleiste ausgeklappt ist. */
  seitenleiste: boolean;
  [weitere: string]: unknown;
}

/** Eigene Tastenkürzel: Name des Befehls → Taste. Leer heißt „keine Taste“. */
export type Tastenkuerzel = Record<string, string>;

export interface Bedienung {
  /** Name dieses Fensters, um eigene Nachrichten zu erkennen. */
  fenstername: string;
  hauptfenster: boolean;
  /** Seite, mit der ein gelöstes Fenster beginnt. */
  seite: string | null;
  fenster: Fensterangaben;
  tastenkuerzel: Tastenkuerzel;
}

export type Fensteraktion = "minimieren" | "maximieren" | "schliessen";

export const ladeBedienung = () => invoke<Bedienung>("bedienung");
export const setzeFenstermodus = (modus: Fenstermodus) => invoke<Fenstermodus>("fenstermodus_setzen", { modus });
export const fensterAktion = (aktion: Fensteraktion) => invoke<void>("fenster_aktion", { aktion });
/** Öffnet eine Seite in einem eigenen Fenster. */
export const loeseFenster = (seite: string, ort?: { x: number; y: number }) =>
  invoke<void>("fenster_loesen", { seite, x: ort?.x ?? null, y: ort?.y ?? null });
/** Gibt die Tabs eines gelösten Fensters ans Hauptfenster zurück und schließt es. */
export const dockeFensterAn = (seiten: string[]) => invoke<void>("fenster_andocken", { seiten });
export const speichereTastenkuerzel = (kuerzel: Tastenkuerzel) =>
  invoke<Tastenkuerzel>("tastenkuerzel_speichern", { kuerzel });
export const merkeSeitenleiste = (offen: boolean) => invoke<void>("seitenleiste_merken", { offen });

// ---------- Hauptmenü ----------

export interface Menueeinstellung {
  /** Ob die Hintergründe wechseln. */
  wechsel: boolean;
  /** Sekunden bis zum nächsten Hintergrund, 3 bis 600. */
  takt: number;
  musik: boolean;
  /** 0 bis 100 */
  lautstaerke: number;
  [weitere: string]: unknown;
}

export interface Menuehintergrund {
  /** Name des Arbeitsbereichs, zu dem der Hintergrund gehört. */
  bereich: string;
  pfad: string;
  art: "bild" | "video";
}

export interface MenueAntwort {
  einstellung: Menueeinstellung;
  hintergruende: Menuehintergrund[];
  /** Musikstücke aus dem Ordner musik/hauptmenue des Datenordners. */
  musik: string[];
  musik_ordner: string;
}

/** Die zuletzt offenen Tabs, für „Weiter“ im Hauptmenü. */
export interface Sitzung {
  formatversion: number;
  bereiche: { tabs: string[]; aktiv: number }[];
  fokus: number;
  anteil: number;
}

export const ladeHauptmenue = () => invoke<MenueAntwort>("hauptmenue");
export const speichereHauptmenue = (einstellung: Menueeinstellung) =>
  invoke<MenueAntwort>("hauptmenue_speichern", { einstellung });
/** Öffnet den Dateidialog und liefert, wie viele Hintergründe dazugekommen sind. */
export const fuegeMenueHintergruendeHinzu = (bereich: string) =>
  invoke<number>("menue_hintergruende_hinzufuegen", { bereich });
export const ladeSitzung = () => invoke<Sitzung | null>("sitzung");
export const speichereSitzung = (sitzung: Sitzung) => invoke<void>("sitzung_speichern", { sitzung });
/** Adresse, unter der das Fenster eine freigegebene Datei laden darf. */
export const dateiUrl = (pfad: string) => convertFileSrc(pfad);

/** Nachricht eines Fensters an alle Fenster der App. */
export interface Nachricht<T> {
  von: string;
  inhalt: T;
}

/** Hört auf Nachrichten anderer Fenster. Liefert eine Funktion zum Abmelden. */
export function hoere<T>(
  ereignis: "aussehen" | "tastenkuerzel" | "arbeitsbereiche" | "andocken" | "fenstermodus" | "hauptmenue",
  wenn: (nachricht: Nachricht<T>) => void,
) {
  return listen<Nachricht<T>>(ereignis, (e) => wenn(e.payload));
}
