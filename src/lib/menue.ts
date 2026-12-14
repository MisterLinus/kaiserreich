// Die Knöpfe des Hauptmenüs. Welche erscheinen, hängt von der Rolle ab:
// Spieler sehen nur, was für sie freigegeben ist. Bis zum Admin-Schutz
// (Schritt 8) arbeitet die App immer als Spielleitung; das Spieler-Menü ist
// hier schon festgelegt, damit es dann nur noch eingeschaltet wird.

export type Rolle = "spielleitung" | "spieler";

export interface Menuepunkt {
  id: "weiter" | "wiki" | "novel" | "charakter" | "chat" | "einstellungen" | "schliessen";
  name: string;
  fuer: Rolle[];
  /** Falsch, solange es den Bereich dahinter noch nicht gibt. */
  vorhanden: boolean;
}

const ALLE: Rolle[] = ["spielleitung", "spieler"];

export const MENUEPUNKTE: Menuepunkt[] = [
  { id: "weiter", name: "Weiter", fuer: ALLE, vorhanden: true },
  { id: "wiki", name: "Wiki", fuer: ALLE, vorhanden: true },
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
