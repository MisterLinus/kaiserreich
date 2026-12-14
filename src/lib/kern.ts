// Einzige Stelle, an der die Oberfläche mit dem Rust-Kern spricht.
// Alle Aufrufe laufen über diese Datei, damit sie in Tests ersetzbar bleiben.
import { invoke } from "@tauri-apps/api/core";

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
