// Die festen Bildplätze des Einrichtungsassistenten (Schritt 15). Die
// Grafik-Phase füllt sie mit DALL-E-Artworks: Bild als
// `public/einrichtung/<kennung>.webp` ablegen und die Kennung unter
// VORHANDEN eintragen. Fehlt ein Bild, sieht der Assistent trotzdem fertig
// aus: Der Platz zeigt dann das Logo oder bleibt leer.

export interface Bildplatz {
  kennung: string;
  wo: string;
  vorschlag: string;
}

export const BILDPLAETZE: Bildplatz[] = [
  { kennung: "willkommen", wo: "Willkommen", vorschlag: "Ein aufgeschlagenes Buch auf einem Pult, warmes Kerzenlicht" },
  { kennung: "stufe-klein", wo: "Stufenwahl: Klein", vorschlag: "Ein einzelnes Buch" },
  { kennung: "stufe-gross", wo: "Stufenwahl: Groß", vorschlag: "Ein schwerer Foliant" },
  { kennung: "stufe-voll", wo: "Stufenwahl: Vollständig", vorschlag: "Eine ganze Bibliothek" },
  { kennung: "empfohlen", wo: "Abzeichen „Empfohlen“", vorschlag: "Wachssiegel mit Rabenkopf" },
  { kennung: "lesezeichen", wo: "Fortschrittsanzeige", vorschlag: "Ein Lesezeichenband aus Stoff" },
  { kennung: "abschluss", wo: "Fertig", vorschlag: "Ein geschlossenes Buch mit Siegel" },
  { kennung: "gruppe-allgemeines", wo: "Kopfbild Allgemeines", vorschlag: "Schreibpult mit Feder" },
  { kennung: "gruppe-konto", wo: "Kopfbild Mein Konto", vorschlag: "Siegelring und Schlüssel" },
  { kennung: "gruppe-server", wo: "Kopfbild Server und Cloud", vorschlag: "Brieftauben über einem Turm" },
  { kennung: "gruppe-sicherung", wo: "Kopfbild Sicherung", vorschlag: "Eisenbeschlagene Truhe" },
  { kennung: "gruppe-darstellung", wo: "Kopfbild Darstellung", vorschlag: "Buntglasfenster" },
  { kennung: "gruppe-leistung", wo: "Kopfbild Performance", vorschlag: "Sanduhr" },
  { kennung: "gruppe-hauptmenue", wo: "Kopfbild Hauptmenü", vorschlag: "Laute vor einem Kamin" },
  { kennung: "gruppe-wiki", wo: "Kopfbild Wiki", vorschlag: "Weltkarte auf Pergament" },
  { kennung: "gruppe-tasten", wo: "Kopfbild Hotkeys", vorschlag: "Siegelstempel in einer Reihe" },
  { kennung: "gruppe-updates", wo: "Kopfbild Updates", vorschlag: "Bote mit Schriftrolle" },
  { kennung: "gruppe-statistiken", wo: "Kopfbild Statistiken", vorschlag: "Abakus und Zählsteine" },
  { kennung: "gruppe-debug", wo: "Kopfbild Debug", vorschlag: "Lupe über einem Zahnrad" },
];

/** Kennungen der Plätze, für die es schon ein Bild gibt. */
export const VORHANDEN: string[] = [];

/** Die Adresse des Bildes, oder null, wenn es noch keins gibt. */
export function bildFuer(kennung: string, vorhanden: string[] = VORHANDEN): string | null {
  return vorhanden.includes(kennung) ? `/einrichtung/${kennung}.webp` : null;
}

/** Was der Grafik-Phase noch fehlt. */
export const fehlendeBilder = (vorhanden: string[] = VORHANDEN) => BILDPLAETZE.filter((p) => !vorhanden.includes(p.kennung));
