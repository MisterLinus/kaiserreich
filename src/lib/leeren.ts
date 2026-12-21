// „Artikel leeren“: nimmt nur den Haupttext. Titel, Beiträge, Bild,
// Steckbrief und alle Felder bleiben. Der frühere Text liegt danach im
// Papierkorb; Strg+Z holt ihn zurück.
import { einfuegetext } from "./einfuegen";
import { fehlertext, holeAusPapierkorb, leereArtikel } from "./kern";
import { stosseTextAn } from "./wiki.svelte";
import type { Zustand } from "./zustand.svelte";

/** Text aus der Zwischenablage, den der Editor nach dem Öffnen einfügt
    (für „Leeren und aus Zwischenablage einfügen“ von der Artikelseite). */
export const wartendesEinfuegen = new Map<string, string>();

export const LEEREN_FRAGE = {
  titel: "Haupttext leeren?",
  text: "Der Haupttext dieses Artikels wird gelöscht. Titel, Beiträge, Bild, Steckbrief und alle Angaben bleiben, wie sie sind. Der frühere Text liegt danach im Papierkorb, Strg+Z holt ihn zurück.",
};
export const ERSETZEN_FRAGE = {
  titel: "Haupttext ersetzen?",
  text: "Der Haupttext dieses Artikels wird durch den Text aus der Zwischenablage ersetzt und gleich verlinkt. Titel, Beiträge, Bild, Steckbrief und alle Angaben bleiben, wie sie sind. Der frühere Text liegt danach im Papierkorb, Strg+Z holt ihn zurück.",
};

/**
 * Liest Text aus der Zwischenablage; leer, wenn keiner da ist. Gibt es eine
 * formatierte Fassung (etwa aus der Chat-Ansicht), werden ihre Überschriften,
 * Absätze und Hervorhebungen zu Markdown (Schritt 12d+).
 */
export async function zwischenablage(): Promise<string> {
  let text = "";
  let html: string | null = null;
  try {
    const eintraege = (await navigator.clipboard?.read?.()) ?? [];
    for (const e of eintraege) {
      if (!html && e.types.includes("text/html")) html = await (await e.getType("text/html")).text();
      if (!text && e.types.includes("text/plain")) text = await (await e.getType("text/plain")).text();
    }
  } catch {
    // Ohne Erlaubnis für die formatierte Fassung bleibt der reine Text.
  }
  if (!text) {
    try {
      text = (await navigator.clipboard?.readText?.()) ?? "";
    } catch {
      text = "";
    }
  }
  return einfuegetext(text, html);
}

/** Leert den Haupttext. `nach` läuft danach und nach Rückgängig und
    Wiederholen (etwa: den Editor neu laden). Liefert, ob geleert wurde. */
export async function leere(z: Zustand, bereich: string, kennung: string, titel: string, nach: () => void | Promise<void> = () => {}): Promise<boolean> {
  try {
    const eintrag = await leereArtikel(bereich, kennung);
    if (!eintrag) {
      z.melde(`„${titel}“ hat keinen Haupttext, nur Beiträge.`);
      return false;
    }
    let id = eintrag;
    const danach = async () => {
      stosseTextAn(bereich, kennung);
      await nach();
    };
    z.verlauf.merke({
      name: `Text von „${titel}“ geleert`,
      zurueck: async () => {
        await holeAusPapierkorb(id);
        await danach();
      },
      wieder: async () => {
        id = (await leereArtikel(bereich, kennung)) ?? id;
        await danach();
      },
    });
    stosseTextAn(bereich, kennung);
    z.melde(`Der Haupttext von „${titel}“ ist geleert und liegt im Papierkorb. Strg+Z holt ihn zurück.`);
    return true;
  } catch (f) {
    z.melde(`Der Text ließ sich nicht leeren: ${fehlertext(f)}`);
    return false;
  }
}
