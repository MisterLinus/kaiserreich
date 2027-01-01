// Die Kategorien der Einstellungen (0.5.6): neun für die Spielleitung, vier
// für Spieler. Hier steht auch, wohin ein Knopf anderswo in der App führt.
export const KATEGORIEN = [
  { id: "konto", name: "Mein Konto" },
  { id: "aussehen", name: "App-Design" },
  { id: "start", name: "Start und Hauptmenü" },
  { id: "tasten", name: "Tastenkürzel" },
  { id: "daten", name: "Sicherung und Daten" },
  { id: "server", name: "Server und Geräte" },
  { id: "spieler", name: "Spieler" },
  { id: "sicherheit", name: "Sicherheit" },
  { id: "ki", name: "KI" },
  { id: "app", name: "Über die App" },
] as const;
export type Kategorie = (typeof KATEGORIEN)[number]["id"];

/** Ein Spieler sieht sein Konto und was nur sein Gerät betrifft. */
export const NUR_SPIELER: Kategorie[] = ["konto", "aussehen", "start", "app"];

/** Ziele, die eine Stelle innerhalb einer Kategorie meinen. */
export const ABSCHNITTE: Record<string, Kategorie> = {
  datenordner: "daten",
  fenster: "aussehen",
  schoner: "start",
  speicher: "daten",
  sicherung: "daten",
  jahresrueckblick: "spieler",
  updates: "app",
  debug: "app",
  fehlerbericht: "app",
  messung: "ki",
};
