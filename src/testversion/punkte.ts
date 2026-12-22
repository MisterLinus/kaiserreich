// Was Linus in diesem Schritt ausprobiert. Die Kennungen stehen im
// Testprotokoll; die Texte dürfen sich ändern, die Kennungen nicht.
import type { Testeintrag } from "../lib/kern";

export interface Pruefpunkt {
  kennung: string;
  titel: string;
  so: string;
  /** Welcher Lauf dazu gehört. Die App hält ihn selbst fest. */
  lauf?: string;
  /** Nur ein Lauf mit diesem Ausgang belegt den Punkt. */
  belegt?: (l: Testeintrag) => boolean;
}

const fertig = (l: Testeintrag) => l.ausgang === "fertig";
const amLimit = (l: Testeintrag) => l.ausgang === "gescheitert" && l.angaben.startsWith("Nicht gestartet: Der Auftrag");

export const PRUEFPUNKTE: Pruefpunkt[] = [
  { kennung: "schluessel", titel: "Schlüssel eintragen", so: "In den Einstellungen unter „KI: Zugang und Kosten“. Nach dem Speichern sind nur die letzten vier Zeichen zu sehen." },
  { kennung: "verbindung", titel: "Verbindung prüfen", so: "Alle drei Modelle sind nutzbar. Das kostet nichts.", lauf: "verbindung", belegt: fertig },
  { kennung: "testfrage", titel: "Testfrage", so: "Claude antwortet, und der Preis erscheint in der Liste der Kosten.", lauf: "testfrage", belegt: fertig },
  { kennung: "preis", titel: "Preis stimmt", so: "Die Claude Console zeigt für die Testfrage ungefähr denselben Betrag. Dort kann es etwas dauern." },
  { kennung: "limit", titel: "Limit hält", so: "Limit je Auftrag auf 0,001 stellen und die Testfrage senden. Sie startet nicht. Danach das Limit wieder auf 1 stellen.", lauf: "testfrage", belegt: amLimit },
  { kennung: "probelauf", titel: "Probelauf ohne Kosten", so: "Alle Fälle verlaufen wie erwartet, und die Kosten ändern sich nicht.", lauf: "probelauf", belegt: fertig },
  { kennung: "zuruecksetzen", titel: "Zurücksetzen", so: "Danach sind Schlüssel und Kosten noch da.", lauf: "zuruecksetzen", belegt: fertig },
  { kennung: "auffrischen", titel: "Auffrischen", so: "In der normalen App einen Artikel ändern und sie schließen, dann auffrischen. Die Änderung ist in der Testwelt da.", lauf: "auffrischen", belegt: fertig },
  { kennung: "spieler", titel: "Als Spieler ansehen", so: "In der Ansicht eines Spielers gibt es die Seite zur KI nicht." },
];

/** Der neueste Lauf, der den Punkt belegt, sonst der neueste überhaupt. */
export function laufZu(p: Pruefpunkt, laeufe: Testeintrag[]): { lauf: Testeintrag | null; belegt: boolean } {
  const passende = laeufe.filter((l) => l.was === p.lauf);
  const beleg = passende.find((l) => p.belegt?.(l) ?? true);
  return { lauf: beleg ?? passende[0] ?? null, belegt: !!beleg };
}
