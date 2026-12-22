// Was Linus in diesem Schritt ausprobiert. Die Kennungen stehen im
// Testprotokoll; die Texte dürfen sich ändern, die Kennungen nicht.
export interface Pruefpunkt {
  kennung: string;
  titel: string;
  so: string;
}

export const PRUEFPUNKTE: Pruefpunkt[] = [
  { kennung: "anmelden", titel: "Anmelden", so: "Passwort und Code gelten wie in der normalen App." },
  { kennung: "welt", titel: "Welt vollständig", so: "Artikel, Bilder, Stammbaum und Suche zeigen dasselbe wie in der normalen App." },
  { kennung: "kennzeichen", titel: "Kennzeichnung", so: "Das Band ist bei Anmeldung, Hauptmenü, Vollbild und in gelösten Fenstern da, in einer Präsentation die Marke in der Ecke." },
  { kennung: "zuruecksetzen", titel: "Zurücksetzen", so: "Einen Artikel ändern, einen anderen löschen, dann zurücksetzen. Beide sind wieder wie vorher." },
  { kennung: "auffrischen", titel: "Auffrischen", so: "In der normalen App etwas ändern und sie schließen, dann auffrischen. Die Änderung ist in der Testwelt da." },
  { kennung: "nebeneinander", titel: "Beide nebeneinander", so: "Beide Apps sind gleichzeitig offen. Eine Änderung in der Testwelt erscheint nicht in der echten Welt." },
  { kennung: "spieler", titel: "Als Spieler ansehen", so: "Die Ansicht eines Spielers öffnet sich wie gewohnt." },
  { kennung: "taskleiste", titel: "Taskleiste", so: "Symbol und Name unterscheiden sich deutlich von der normalen App." },
];
