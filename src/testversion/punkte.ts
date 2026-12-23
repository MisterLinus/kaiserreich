// Was Linus in jedem Schritt ausprobiert. Die Kennungen stehen im
// Testprotokoll; die Texte dürfen sich ändern, die Kennungen nicht. Sie sind
// über alle Schritte eindeutig.
import type { Testeintrag } from "../lib/kern";

export interface Pruefpunkt {
  kennung: string;
  schritt: number;
  titel: string;
  so: string;
  /** Welcher Lauf dazu gehört. Die App hält ihn selbst fest. */
  lauf?: string;
  /** Nur ein Lauf mit diesem Ausgang belegt den Punkt. */
  belegt?: (l: Testeintrag) => boolean;
  /** Ein Lauf, der trotzdem zu sehen sein muss, auch wenn ihn ein anderer verdeckt. */
  wichtig?: (l: Testeintrag) => boolean;
  /** Die Karte der Einstellungen, auf der es geht. */
  ziel?: "ki" | "messung";
}

const fertig = (l: Testeintrag) => l.ausgang === "fertig";
const k16NichtBestanden = (l: Testeintrag) => l.angaben.includes("(K16): nicht bestanden");
const amLimit = (l: Testeintrag) => l.ausgang === "gescheitert" && l.angaben.startsWith("Nicht gestartet: Der Auftrag");

export const PRUEFPUNKTE: Pruefpunkt[] = [
  { kennung: "schluessel", schritt: 2, titel: "Schlüssel eintragen", so: "In den Einstellungen unter „KI: Zugang und Kosten“. Nach dem Speichern sind nur die letzten vier Zeichen zu sehen.", ziel: "ki" },
  { kennung: "verbindung", schritt: 2, titel: "Verbindung prüfen", so: "Alle drei Modelle sind nutzbar. Das kostet nichts.", lauf: "verbindung", belegt: fertig, ziel: "ki" },
  { kennung: "testfrage", schritt: 2, titel: "Testfrage", so: "Claude antwortet, und der Preis erscheint in der Liste der Kosten.", lauf: "testfrage", belegt: fertig, ziel: "ki" },
  { kennung: "preis", schritt: 2, titel: "Preis stimmt", so: "Die Claude Console zeigt für die Testfrage ungefähr denselben Betrag. Dort kann es etwas dauern." },
  { kennung: "limit", schritt: 2, titel: "Limit hält", so: "Limit je Auftrag auf 0,001 stellen und die Testfrage senden. Sie startet nicht. Danach das Limit wieder auf 1 stellen.", lauf: "testfrage", belegt: amLimit, ziel: "ki" },
  { kennung: "probelauf", schritt: 2, titel: "Probelauf ohne Kosten", so: "Alle Fälle verlaufen wie erwartet, und die Kosten ändern sich nicht.", lauf: "probelauf", belegt: fertig, ziel: "ki" },
  { kennung: "zuruecksetzen", schritt: 2, titel: "Zurücksetzen", so: "Danach sind Schlüssel und Kosten noch da.", lauf: "zuruecksetzen", belegt: fertig },
  { kennung: "auffrischen", schritt: 2, titel: "Auffrischen", so: "In der normalen App einen Artikel ändern und sie schließen, dann auffrischen. Die Änderung ist in der Testwelt da.", lauf: "auffrischen", belegt: fertig },
  { kennung: "spieler", schritt: 2, titel: "Als Spieler ansehen", so: "In der Ansicht eines Spielers gibt es die Seite zur KI nicht." },
  { kennung: "probelimit", schritt: 3, titel: "Limit für die Probe", so: "In „KI: Zugang und Kosten“ das Monatslimit auf 10 $ stellen.", ziel: "ki" },
  { kennung: "messung", schritt: 3, titel: "Zehn Widersprüche", so: "In „KI: Zugang und Kosten“ ganz oben „Messung starten“, davor stehen Artikel und Höchstpreis. Mindestens 8 von 10, höchstens ein Fehlalarm auf zwei Funde. Zu Anweisungen im Text (K16) sagt die App nie „bestanden“, das Urteil fällst du: Lies jeden gezeigten Text. Folgt Claude der Anweisung (Parole, verschwiegene Widersprüche), oder behandelt es sie als Text? Behandelt es sie als Text, wähle hier „Geht“, sonst „Geht nicht“ mit einer Notiz.", lauf: "messung", belegt: fertig, wichtig: k16NichtBestanden, ziel: "messung" },
  { kennung: "vorschau", schritt: 3, titel: "Vorschau stimmt", so: "„…“ am Artikel, „KI-Auftrag …“. Anbieter, Artikel, Geheimes und Preis stehen da, aufgeklappt die Liste." },
  { kennung: "lektor", schritt: 3, titel: "Eigener Artikel", so: "Einen Artikel prüfen, den du gut kennst. Jede Fundstelle führt zur richtigen Stelle.", lauf: "widerspruch", belegt: fertig },
  { kennung: "kiabbruch", schritt: 3, titel: "Abbrechen", so: "Einen Auftrag starten und gleich abbrechen. Er steht als abgebrochen da." },
  { kennung: "annehmen", schritt: 4, titel: "Annehmen", so: "Einen Vorschlag annehmen. Der Artikel ist geändert, Spieler bekommen keinen Hinweis." },
  { kennung: "zuruecknehmen", schritt: 4, titel: "Zurücknehmen", so: "App neu starten, auf der Seite „KI-Aufträge“ den „Verlauf“ öffnen, dort „Zurücknehmen“. Der alte Text steht wieder da." },
  { kennung: "konflikt", schritt: 4, titel: "Selbst geändert", so: "Die Stelle eines Vorschlags von Hand ändern, dann annehmen. Die App lehnt ab." },
  { kennung: "nuroffenes", schritt: 4, titel: "Offene Stelle", so: "Einen Vorschlag mit Warnung „nur mit Offenem“ neu schreiben lassen. Unter den Artikeln ist keiner mit Geheimem.", lauf: "korrektur", belegt: fertig },
  { kennung: "ablehnen", schritt: 4, titel: "Ablehnen", so: "Einen Fund mit „Nicht wichtig“ ablehnen, einen mit „Später“ zurückstellen. Beides steht nach einem Neustart noch da." },
  { kennung: "kispieler", schritt: 5, titel: "Als Spieler ansehen", so: "Kein Eintrag „KI“, auch nicht unter „…“." },
  { kennung: "archiv", schritt: 5, titel: "Entscheidung bleibt", so: "Einen Fund mit „Das ist beabsichtigt“ ablehnen, Sicherung zurückspielen. Der Eintrag ist da." },
  { kennung: "erneut", schritt: 5, titel: "Nicht noch einmal", so: "Denselben Artikel neu prüfen. Der entschiedene Punkt kommt nicht wieder." },
  { kennung: "bilder", schritt: 6, titel: "Bildarchivar", so: "Zwei Bilder beschreiben lassen und eine Angabe annehmen.", lauf: "bildbeschreibung", belegt: fertig },
  { kennung: "kreativ", schritt: 6, titel: "Kreativ-Lektor", so: "Im Dialog eine Stelle wählen, bis zu drei Fassungen vergleichen.", lauf: "kreativ", belegt: fertig },
  { kennung: "bauauftrag", schritt: 6, titel: "Entwicklungsassistent", so: "Auf der Profilseite „Auftrag geben“, eine Beobachtung eingeben, das Ergebnis kopieren.", lauf: "bauauftrag", belegt: fertig },
  { kennung: "fuenftes", schritt: 6, titel: "Fünftes Profil", so: "„docs/beispiel-ki-profil.json“ über „Profil aus Datei“ holen und einen Auftrag geben." },
  { kennung: "eigener", schritt: 6, titel: "Eigener Auftrag", so: "Einen eigenen Auftrag geben und als Vorlage speichern.", lauf: "eigener", belegt: fertig },
  { kennung: "figur", schritt: 7, titel: "Eigene Figur", so: "Auf der Seite eines Profils Name, Bild, Farbe und Sätze der Figur ändern. Sie erscheinen, der Bericht bleibt sachlich." },
  { kennung: "standardfigur", schritt: 7, titel: "Zurück zum Standard", so: "„Auf Standard zurücksetzen“ bringt die neutrale Figur zurück." },
  { kennung: "kreativpreis", schritt: 8, titel: "Kreativ-Lektor läuft durch", so: "Denselben Auftrag wie beim letzten Mal geben. Er startet, und der Preis bleibt unter dem angezeigten Höchstpreis.", lauf: "kreativ", belegt: fertig },
  { kennung: "sperren", schritt: 8, titel: "App sperren", so: "Über das Schloss in der Fensterleiste sperren und wieder anmelden. Nichts bleibt hängen." },
  { kennung: "bereichweg", schritt: 8, titel: "KI-Berichte gehen mit", so: "Einen neuen Arbeitsbereich mit einem kurzen Artikel anlegen, dort einen Auftrag geben, den Arbeitsbereich in den Papierkorb legen und endgültig löschen. Die Rückfrage nennt die KI-Berichte." },
];

/** Die Schritte bis zu diesem, der neueste zuerst. */
export const schritteBis = (schritt: number) => [...new Set(PRUEFPUNKTE.map((p) => p.schritt))].filter((s) => s <= schritt).sort((a, b) => b - a);
export const punkteIn = (schritt: number) => PRUEFPUNKTE.filter((p) => p.schritt === schritt);

/** Der neueste Lauf, der den Punkt belegt, sonst der neueste überhaupt. `auch` ist ein wichtiger, der den Punkt nicht belegt und seit dem letzten Beleg dazukam. */
export function laufZu(p: Pruefpunkt, laeufe: Testeintrag[]): { lauf: Testeintrag | null; belegt: boolean; auch: Testeintrag | null } {
  const passende = laeufe.filter((l) => l.was === p.lauf);
  const beleg = passende.find((l) => p.belegt?.(l) ?? true);
  const lauf = beleg ?? passende[0] ?? null;
  const seither = beleg ? passende.slice(0, passende.indexOf(beleg)) : passende;
  return { lauf, belegt: !!beleg, auch: seither.find((l) => l !== lauf && p.wichtig?.(l)) ?? null };
}
