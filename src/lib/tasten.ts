// Tastenkürzel: welche Befehle es gibt, wie eine gedrückte Taste heißt und
// welche Taste welchen Befehl auslöst. Gespeichert werden nur Abweichungen
// von den Vorgaben (siehe Tastenkuerzel in kern.ts).
import type { Tastenkuerzel } from "./kern";

export interface Befehl {
  id: string;
  name: string;
  gruppe: "Bearbeiten" | "Tabs" | "Ansicht" | "Seiten" | "Schreiben";
  /** Taste ab Werk. Leer heißt: keine. */
  vorgabe: string;
}

export const BEFEHLE: Befehl[] = [
  { id: "bearbeiten.zurueck", name: "Rückgängig", gruppe: "Bearbeiten", vorgabe: "Strg+Z" },
  { id: "bearbeiten.wieder", name: "Wiederholen", gruppe: "Bearbeiten", vorgabe: "Strg+Y" },
  { id: "bearbeiten.sichern", name: "Jetzt sichern", gruppe: "Bearbeiten", vorgabe: "Strg+Umschalt+B" },
  { id: "artikel.bearbeiten", name: "Artikel bearbeiten", gruppe: "Bearbeiten", vorgabe: "Strg+E" },
  { id: "artikel.neu", name: "Neuer Eintrag", gruppe: "Bearbeiten", vorgabe: "Strg+N" },
  { id: "artikel.favorit", name: "Artikel merken oder nicht mehr merken (Favorit)", gruppe: "Bearbeiten", vorgabe: "Strg+D" },
  { id: "app.sperren", name: "App sperren", gruppe: "Bearbeiten", vorgabe: "Strg+L" },
  { id: "tab.neu", name: "Neuer Tab", gruppe: "Tabs", vorgabe: "Strg+T" },
  { id: "tab.schliessen", name: "Tab schließen", gruppe: "Tabs", vorgabe: "Strg+W" },
  { id: "tab.wiederoeffnen", name: "Geschlossenen Tab wieder öffnen", gruppe: "Tabs", vorgabe: "Strg+Umschalt+T" },
  { id: "tab.anheften", name: "Tab anheften oder lösen", gruppe: "Tabs", vorgabe: "" },
  { id: "tab.naechster", name: "Nächster Tab", gruppe: "Tabs", vorgabe: "Strg+Tab" },
  { id: "tab.voriger", name: "Voriger Tab", gruppe: "Tabs", vorgabe: "Strg+Umschalt+Tab" },
  { id: "tab.zurueck", name: "Im Tab eine Seite zurück", gruppe: "Tabs", vorgabe: "Alt+Links" },
  { id: "tab.vor", name: "Im Tab eine Seite vor", gruppe: "Tabs", vorgabe: "Alt+Rechts" },
  { id: "tab.neuladen", name: "Tab neu laden", gruppe: "Tabs", vorgabe: "F5" },
  { id: "tab.nachlinks", name: "Tab nach links rücken", gruppe: "Tabs", vorgabe: "Strg+Umschalt+Bild auf" },
  { id: "tab.nachrechts", name: "Tab nach rechts rücken", gruppe: "Tabs", vorgabe: "Strg+Umschalt+Bild ab" },
  { id: "tab.hinueber", name: "Tab in die andere Hälfte schieben", gruppe: "Tabs", vorgabe: "Strg+Umschalt+M" },
  { id: "tab.loesen", name: "Tab in ein eigenes Fenster lösen", gruppe: "Tabs", vorgabe: "Strg+Umschalt+N" },
  { id: "fenster.andocken", name: "Gelöstes Fenster wieder andocken", gruppe: "Tabs", vorgabe: "Strg+Umschalt+A" },
  { id: "ansicht.teilen", name: "Ansicht teilen oder zusammenführen", gruppe: "Ansicht", vorgabe: "Strg+Umschalt+S" },
  { id: "ansicht.wechseln", name: "In die andere Hälfte wechseln", gruppe: "Ansicht", vorgabe: "F6" },
  { id: "ansicht.seitenleiste", name: "Seitenleiste ein- oder ausblenden", gruppe: "Ansicht", vorgabe: "Strg+B" },
  { id: "ansicht.hauptmenue", name: "Hauptmenü zeigen oder verlassen", gruppe: "Ansicht", vorgabe: "Strg+Umschalt+H" },
  { id: "ansicht.lesemodus", name: "Lesemodus ein oder aus", gruppe: "Ansicht", vorgabe: "F9" },
  { id: "ansicht.vollbild", name: "Vollbild ein oder aus", gruppe: "Ansicht", vorgabe: "F11" },
  // Die ganze Oberfläche kleiner oder größer (0.6.11).
  { id: "ansicht.kompakt", name: "Kompakte Ansicht ein oder aus", gruppe: "Ansicht", vorgabe: "" },
  { id: "ansicht.kleiner", name: "Alles kleiner", gruppe: "Ansicht", vorgabe: "Strg+Minus" },
  { id: "ansicht.groesser", name: "Alles größer", gruppe: "Ansicht", vorgabe: "Strg+Plus" },
  { id: "ansicht.normalgross", name: "Normale Größe", gruppe: "Ansicht", vorgabe: "Strg+0" },
  { id: "wiki.suche", name: "Schnellsuche im Wiki", gruppe: "Ansicht", vorgabe: "Strg+K" },
  { id: "seite.suchen", name: "Auf der Seite suchen", gruppe: "Ansicht", vorgabe: "Strg+F" },
  { id: "editor.ersetzen", name: "Im Editor suchen und ersetzen", gruppe: "Bearbeiten", vorgabe: "Strg+H" },
  { id: "debug.oeffnen", name: "Debug-Menü öffnen (nur Admin)", gruppe: "Ansicht", vorgabe: "Strg+Umschalt+D" },
  { id: "meldungen.ruhe", name: "Nicht stören ein oder aus (nur Admin)", gruppe: "Ansicht", vorgabe: "" },
  // Fünf Speicherplätze der Einstellungen, etwa einer für den Spielabend (0.5.6).
  ...[1, 2, 3, 4, 5].map((n): Befehl => ({ id: `platz.laden:${n}`, name: `Speicherplatz ${n} der Einstellungen laden (nur Admin)`, gruppe: "Ansicht", vorgabe: `Strg+Umschalt+${n}` })),
];

/** Wie die Werkzeugleiste im Editor formatiert. */
export type Format = "fett" | "kursiv" | "ueberschrift" | "ueberschrift1" | "ueberschrift2" | "ueberschrift3" | "normal" | "liste" | "verweis" | "gedicht" | "mittig";

/**
 * Schreibkürzel (Schritt 12d+): Sie gelten nur in einem Textfeld des Editors
 * und gehen dort den übrigen Kürzeln vor. Strg+B ist darum im Editor fett und
 * sonst die Seitenleiste.
 */
export const SCHREIBBEFEHLE: (Befehl & { format: Format })[] = [
  { id: "schreiben.fett", name: "Fett", gruppe: "Schreiben", vorgabe: "Strg+B", format: "fett" },
  { id: "schreiben.kursiv", name: "Kursiv", gruppe: "Schreiben", vorgabe: "Strg+I", format: "kursiv" },
  { id: "schreiben.ueberschrift1", name: "Überschrift 1", gruppe: "Schreiben", vorgabe: "Alt+1", format: "ueberschrift1" },
  { id: "schreiben.ueberschrift2", name: "Überschrift 2", gruppe: "Schreiben", vorgabe: "Alt+2", format: "ueberschrift2" },
  { id: "schreiben.ueberschrift3", name: "Überschrift 3", gruppe: "Schreiben", vorgabe: "Alt+3", format: "ueberschrift3" },
  { id: "schreiben.normal", name: "Normaler Text (Überschrift aufheben)", gruppe: "Schreiben", vorgabe: "Alt+0", format: "normal" },
  { id: "schreiben.liste", name: "Aufzählung", gruppe: "Schreiben", vorgabe: "Strg+Umschalt+L", format: "liste" },
  { id: "schreiben.verweis", name: "Verweis auf einen Artikel", gruppe: "Schreiben", vorgabe: "Strg+Umschalt+K", format: "verweis" },
];

/** Das Format, das eine Taste in einem Textfeld des Editors auslöst. */
export function schreibformat(taste: string, eigene: Tastenkuerzel): Format | null {
  const id = belegung(SCHREIBBEFEHLE, eigene).get(taste);
  return SCHREIBBEFEHLE.find((b) => b.id === id)?.format ?? null;
}

const SEITENVORGABEN: Record<string, string> = { einstellungen: "Strg+," };

/** Der Befehl, der eine bestimmte Seite öffnet. Ihm kann jede Taste gegeben werden. */
export function seitenbefehl(seite: string, titel: string): Befehl {
  return { id: `seite:${seite}`, name: `Seite „${titel}“ öffnen`, gruppe: "Seiten", vorgabe: SEITENVORGABEN[seite] ?? "" };
}

const NAMEN: Record<string, string> = {
  " ": "Leertaste",
  "+": "Plus",
  "-": "Minus",
  Enter: "Eingabe",
  Escape: "Esc",
  Backspace: "Rück",
  Delete: "Entf",
  Insert: "Einfg",
  Home: "Pos1",
  End: "Ende",
  PageUp: "Bild auf",
  PageDown: "Bild ab",
  ArrowLeft: "Links",
  ArrowRight: "Rechts",
  ArrowUp: "Hoch",
  ArrowDown: "Runter",
  Tab: "Tab",
};

type Tastendruck = Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "altKey" | "shiftKey">;

/** Macht aus einem Tastendruck einen Namen wie "Strg+Umschalt+S". Liefert
    null, solange nur Strg, Alt oder Umschalt gedrückt sind. */
export function tasteAus(e: Tastendruck): string | null {
  let name: string | undefined;
  // Manche Tastendrücke kommen ohne Taste, etwa beim Wählen aus einer
  // Vorschlagsliste. Sie sind kein Kürzel.
  if (typeof e.key !== "string") return null;
  const ziffer = /^(?:Digit|Numpad)(\d)$/.exec(e.code ?? "");
  if (ziffer) name = ziffer[1];
  else if (/^F\d{1,2}$/.test(e.key)) name = e.key;
  else if (e.key in NAMEN) name = NAMEN[e.key];
  else if (e.key.length === 1) name = e.key.toUpperCase();
  if (!name) return null;
  return [e.ctrlKey && "Strg", e.altKey && "Alt", e.shiftKey && "Umschalt", name].filter(Boolean).join("+");
}

const SCHREIBTASTEN = new Set(["Strg+C", "Strg+V", "Strg+X", "Strg+A", "Strg+Z", "Strg+Y", "Strg+Umschalt+Z"]);

/** Prüft, ob eine Taste als Kürzel taugt. Liefert den Grund, wenn nicht. */
export function pruefeTaste(taste: string): string | null {
  const teile = taste.split("+");
  const strg = teile.includes("Strg");
  const alt = teile.includes("Alt");
  const fTaste = /^F\d{1,2}$/.test(teile[teile.length - 1]);
  if (strg && alt) return "Strg und Alt zusammen gehen nicht, weil das auf deutschen Tastaturen AltGr ist.";
  if (taste === "Alt+F4") return "Alt+F4 schließt unter Windows immer das Fenster.";
  if (SCHREIBTASTEN.has(taste)) return `${taste} bleibt dem Schreiben vorbehalten (Kopieren, Einfügen, Rückgängig).`;
  if (!strg && !alt && !fTaste) return "Bitte mit Strg oder Alt kombinieren oder eine F-Taste nehmen.";
  return null;
}

/** Die Taste, die für einen Befehl gilt: die eigene, sonst die Vorgabe. */
export function tasteFuer(befehl: Befehl, eigene: Tastenkuerzel): string {
  return befehl.id in eigene ? eigene[befehl.id] : befehl.vorgabe;
}

/** Tabelle Taste → Befehl. Bei doppelter Belegung gewinnt die selbst vergebene, sonst der frühere Befehl. */
export function belegung(befehle: Befehl[], eigene: Tastenkuerzel): Map<string, string> {
  const tabelle = new Map<string, string>();
  // Selbst vergebene Tasten zuerst: Eine neue Vorgabe nimmt niemandem seine Taste weg (0.5.6).
  for (const selbst of [true, false]) {
    for (const befehl of befehle) {
      if (befehl.id in eigene !== selbst) continue;
      const taste = tasteFuer(befehl, eigene);
      if (taste && !tabelle.has(taste)) tabelle.set(taste, befehl.id);
    }
  }
  return tabelle;
}

/** Der andere Befehl, der diese Taste schon hat. */
export function belegtVon(taste: string, fuer: string, befehle: Befehl[], eigene: Tastenkuerzel): Befehl | null {
  return befehle.find((b) => b.id !== fuer && tasteFuer(b, eigene) === taste) ?? null;
}

/** Trägt eine Taste ein. Entspricht sie der Vorgabe, wird der Eintrag entfernt. */
export function mitTaste(eigene: Tastenkuerzel, befehl: Befehl, taste: string): Tastenkuerzel {
  const neu = { ...eigene };
  if (taste === befehl.vorgabe) delete neu[befehl.id];
  else neu[befehl.id] = taste;
  return neu;
}

/** Kürzel des eingebauten Browsers, die in der App nichts tun sollen
    (neu laden, drucken, Seitensuche, Zoom und Ähnliches). */
export const GESPERRT = new Set([
  "F3",
  "F5",
  "F7",
  "F12",
  "Strg+F5",
  "Umschalt+F5",
  "Strg+R",
  "Strg+Umschalt+R",
  "Strg+P",
  "Strg+Umschalt+P",
  "Strg+F",
  "Strg+G",
  "Strg+Umschalt+G",
  "Strg+J",
  "Strg+U",
  "Strg+S",
  "Strg+O",
  "Strg+N",
  "Strg+H",
  "Strg+D",
  "Strg+E",
  "Strg+L",
  "Strg+Plus",
  "Strg+Minus",
  "Strg+0",
  "Strg+Umschalt+I",
  "Strg+Umschalt+J",
  "Strg+Umschalt+C",
  "Alt+Links",
  "Alt+Rechts",
]);

/** Ob eine Seite gerade vorn ist (B-33): Ihr Tab ist nicht verdeckt, und bei
    geteilter Ansicht liegt sie in der aktiven Hälfte. Tasten, die einen
    Inhalt ändern, wirken nur dort. `anker` ist ein Element der Seite. */
export function istVorn(anker: Element | null | undefined): boolean {
  if (!anker?.isConnected) return false;
  if (anker.closest("[hidden]")) return false;
  const bereich = anker.closest<HTMLElement>("[data-bereich]");
  return !bereich || bereich.dataset.aktiv !== "false";
}
