// Einzige Stelle, an der die Oberfläche mit dem Rust-Kern spricht.
// Alle Aufrufe laufen über diese Datei, damit sie in Tests ersetzbar bleiben.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";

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
  /** Prozent, 100 bis 200 */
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
