// Einzige Stelle, an der die Oberfläche mit dem Rust-Kern spricht.
// Alle Aufrufe laufen über diese Datei, damit sie in Tests ersetzbar bleiben.
import { convertFileSrc, invoke as rufeKern } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Effekt } from "./effekte";

// ---------- Ausführliches Protokoll ----------

/** Ob das ausführliche Protokoll des Debug-Menüs läuft. Nur für diese Sitzung. */
let protokollAn = false;
/** Aufrufe, die länger dauern, landen im ausführlichen Protokoll. */
const LANGSAM_MS = 500;

/** Die Oberfläche weiß, ob das Protokoll läuft (die Hülle meldet es). */
export function merkeProtokoll(an: boolean) {
  protokollAn = an;
}

/** Jeder Aufruf des Kerns. Läuft das ausführliche Protokoll, hält er langsame
    und fehlgeschlagene Aufrufe fest: nur Befehl, Dauer und Fehlermeldung, nie
    die übergebenen Daten. */
function invoke<T>(befehl: string, daten?: Parameters<typeof rufeKern>[1], optionen?: Parameters<typeof rufeKern>[2]): Promise<T> {
  if (!protokollAn || befehl === "protokoll_melden") return rufeKern<T>(befehl, daten, optionen);
  const start = performance.now();
  const melde = (fehler: string | null) => {
    const dauer = Math.round(performance.now() - start);
    if (fehler === null && dauer < LANGSAM_MS) return;
    Promise.resolve(rufeKern<void>("protokoll_melden", { befehl, dauerMs: dauer, fehler })).catch(() => {});
  };
  return Promise.resolve(rufeKern<T>(befehl, daten, optionen)).then(
    (wert) => {
      melde(null);
      return wert;
    },
    (grund) => {
      melde(fehlertext(grund).slice(0, 2000));
      throw grund;
    },
  );
}


export interface AppInfo {
  name: string;
  version: string;
  formatversion: number;
  /** Ob die KI ohne Schalter da ist, also in der Testversion. Sonst siehe `ladeKischalter`. */
  ki?: boolean;
}

export type Ortsart = "stick" | "gewaehlt" | "standard" | "vorgabe";

export interface Datenort {
  pfad: string;
  art: Ortsart;
}

export type Art = "welt" | "kampagne" | "schreibprojekt";

/** Einstellungen, die nur für einen Arbeitsbereich gelten. */
export interface Bereichseinstellungen {
  /** Aus der Zeit, als Hintergründe zu einem Bereich gehörten; nur noch für ihren Umzug. */
  menue_hintergruende: boolean;
  /** Einstellungen des Wikis; fehlen sie, gelten die Vorgaben. */
  wiki?: Wikieinstellungen;
  [weitere: string]: unknown;
}

export interface Arbeitsbereich {
  id: string | null;
  name: string;
  art: Art | null;
  ordner: string;
  /** Eigene Einstellungen dieses Arbeitsbereichs. */
  einstellungen: Bereichseinstellungen | null;
  /** Falsch, wenn der Ordner anders heißt, als es zum Namen passt. */
  ordner_passt?: boolean;
  /** Gesetzt, wenn sich der Ordner gerade nicht umbenennen ließ. */
  ordner_hinweis?: string | null;
  /** Gesetzt, wenn der Bereich beschädigt oder zu neu für diese App ist. */
  problem: string | null;
}

/** So meldet der Kern einen Fehler. */
export interface KernFehler {
  art: string;
  meldung: string;
}

/** Welcher Fehler es ist, etwa „geraete_zuerst“. */
export const fehlerart = (fehler: unknown): string | null =>
  typeof fehler === "object" && fehler !== null && "art" in fehler ? String((fehler as KernFehler).art) : null;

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
export const aendereArbeitsbereich = (id: string, name: string, art: Art, einstellungen: Bereichseinstellungen) =>
  invoke<Arbeitsbereich>("arbeitsbereich_aendern", { id, name, art, einstellungen });
/** Öffnet den Ordnerdialog. Liefert null, wenn der Nutzer abbricht. */
export const waehleDatenordner = () => invoke<Datenort | null>("datenordner_waehlen");
/** Zurück zum Standardordner in den Dokumenten. */
export const nimmStandardordner = () => invoke<Datenort>("datenordner_standard");

// ---------- Allgemeines ----------

export interface Allgemein {
  /** Wahr, sobald der Einrichtungsassistent einmal durchlaufen ist. */
  eingerichtet: boolean;
  /** Ob die App nachfragt, bevor sie einen Speicherplatz lädt. Fehlt die Angabe, fragt sie nach. */
  rueckfrage_laden?: boolean;
  /** Meldungen über Spieler warten im Postfach (0.5.6). */
  nicht_stoeren?: boolean;
  /** Womit die App nach dem Start beginnt. Fehlt die Angabe, mit dem Hauptmenü. */
  startseite?: Startseite;
  /** Ob die App unten rechts auf neue Fehler hinweist. Fehlt die Angabe, tut sie es. */
  fehlerhinweis?: boolean;
  /** Sekunden, die ein Hinweis auf neue Inhalte stehen bleibt; 0 = bis er weggeklickt wird (Schritt 12d). Fehlt die Angabe: 5. */
  hinweisdauer?: number;
  /** Kacheln der Statistik-Seite in ihrer Reihenfolge (Schritt 13); fehlt die Angabe, gilt die Auswahl ab Werk. */
  statistikkacheln?: string[] | null;
  /** Gespeicherte Anordnungen für Charakterbögen, höchstens zehn (0.6.11). `inhalt` ist JSON, siehe `lib/bogenplaetze.ts`. */
  bogenplaetze?: { name: string; inhalt: string }[];
  /** Bögen mit Stern, sie stehen bei der Spielleitung in der Leiste (0.6.26). Reist mit dem Konto. */
  bogensterne?: string[];
  /** Die Einstellungen als Liste statt als Fenster (0.4.5). */
  einstellungsliste?: boolean;
  /** Die Einstellungen als kleine Kacheln, alle ausgeklappt (0.5.3). */
  einstellungen_klein?: boolean;
  [weitere: string]: unknown;
}

/** Die Anzeigedauern, die sich wählen lassen (Schritt 12d). */
export const HINWEISDAUERN = [1, 3, 5, 10, 30, 0] as const;
export const setzeHinweisdauer = (sekunden: number) => invoke<Allgemein>("hinweisdauer_setzen", { sekunden });

export type Startseite = "hauptmenue" | "wiki" | "leseecke" | "tabs";
export const setzeEinstellungsliste = (an: boolean, klein = false) => invoke<Allgemein>("einstellungsliste_setzen", { an, klein });
export const setzeStartseite = (startseite: Startseite) => invoke<Allgemein>("startseite_setzen", { startseite });

export const schliesseEinrichtungAb = () => invoke<Allgemein>("einrichtung_abschliessen");
export const setzeNichtStoeren = (an: boolean) => invoke<Allgemein>("nicht_stoeren_setzen", { an });
export const setzeRueckfrageLaden = (an: boolean) => invoke<Allgemein>("rueckfrage_laden_setzen", { an });

// ---------- Einrichtungsassistent (Schritt 15) ----------

/** Eine geänderte Empfehlung eines Schritts. */
export interface Empfehlungsanpassung {
  /** Wahr: Dieser Schritt empfiehlt nichts. */
  aus?: boolean;
  wert?: unknown;
  text?: string | null;
}

/** Was die Spielleitung am Assistenten geändert hat; fehlt etwas, gilt der Werkszustand. */
export interface Einrichtungsanpassung {
  klein?: string[] | null;
  gross?: string[] | null;
  reihenfolge?: string[] | null;
  empfehlungen?: Record<string, Empfehlungsanpassung>;
  hinweise?: Record<string, string>;
  willkommen?: string | null;
  abschluss?: string | null;
  [weitere: string]: unknown;
}

export type Nachtragsart = "automatisch" | "hinweis";
export type Einrichtungsweg = "neu" | "geraet" | "spieler" | "nachtrag";

/** Ein abgebrochener Lauf, der weitergehen kann. */
export interface Einrichtungslauf {
  weg: Einrichtungsweg;
  stufe?: string | null;
  stelle?: string | null;
  gruppe?: string | null;
  [weitere: string]: unknown;
}

/** Wie weit dieses Gerät mit dem Assistenten ist. */
export interface Einrichtungsfortschritt {
  offen?: Einrichtungslauf | null;
  gesehen?: string[];
  stufe?: string | null;
  katalog?: string | null;
  [weitere: string]: unknown;
}

export interface Einrichtungsstand {
  admin: Einrichtungsanpassung;
  spieler: Einrichtungsanpassung;
  nachtrag: Nachtragsart;
  stand: Einrichtungsfortschritt;
}

export const ladeEinrichtung = () => invoke<Einrichtungsstand>("einrichtung_stand");
export const merkeEinrichtung = (stand: Einrichtungsfortschritt) => invoke<Einrichtungsstand>("einrichtung_fortschritt", { stand });
export const passeEinrichtungAn = (admin: Einrichtungsanpassung, spieler: Einrichtungsanpassung, nachtrag: Nachtragsart) =>
  invoke<Einrichtungsstand>("einrichtung_anpassen", { admin, spieler, nachtrag });

// ---------- Admin-Schutz ----------

export interface Schutz {
  eingerichtet: boolean;
  /** Ob zur Anmeldung ein Code aus der Authenticator-App nötig ist. */
  zweifaktor: boolean;
  verschluesselung: boolean;
  /** Wahr, wenn eine Umstellung der Verschlüsselung noch nicht fertig ist. */
  umstellung: boolean;
  /** So viele Notfall-Codes sind noch gültig. */
  notfallcodes: number;
  /** Wahr, wenn ein Schutz eingerichtet und niemand angemeldet ist. */
  gesperrt: boolean;
  /** Gesetzt, wenn die Schutzdatei nicht lesbar ist. */
  problem: string | null;
  /** Ob dieses Gerät „Angemeldet bleiben“ kann. */
  merken_moeglich?: boolean;
  /** Bis wann dieses Gerät angemeldet bleibt, in Sekunden seit 1970. */
  merken_bis?: number | null;
  /** Gesetzt, wenn ein Spieler angemeldet ist und nicht die Spielleitung. */
  spieler?: Spielerinfo | null;
  /** Ob es Spielerkonten gibt, die sich hier anmelden können. */
  spielerkonten?: boolean;
  /** Gesperrt: der Name, für den eine gemerkte Anmeldung bereitliegt (Schritt 9). */
  gemerkt?: string | null;
  /** Angemeldet als Spielleitung: ihr Konto, für den Knopf mit ihrem Namen. */
  spielleitung?: Spielleitungskonto | null;
  /** Gesetzt, solange die Spielleitung als Spieler schaut („Spieleransicht“). */
  ansicht?: Ansichtsinfo | null;
  /** Wahr am eigenen PC eines Spielers (Schritt 10). */
  spielerordner?: boolean;
}

/** Das Konto der Spielleitung (Schritt 9). */
export interface Spielleitungskonto {
  name: string;
  anzeigename: string;
  /** Ob der Name selbst gewählt ist; sonst heißt die Spielleitung „admin“. */
  eigener_name: boolean;
  kennung: string | null;
}

/** Als wen die Spielleitung gerade schaut. */
export interface Ansichtsinfo {
  art: "ich" | "konto" | "gruppe";
  kennung: string | null;
  name: string;
}

/** Ziel der Spieleransicht: die Spielleitung selbst, ein Konto oder eine Gruppe. */
export type Ansichtsziel = { art: "ich" } | { art: "konto"; kennung: string } | { art: "gruppe"; kennung: string };

/** Für wen etwas Geheimes außer der Spielleitung freigegeben ist (Schritt 9). */
export interface Freigabe {
  spieler: string[];
  gruppen: string[];
}

export interface Spielerinfo {
  konto: string;
  name: string;
  anzeigename: string;
}

export interface Anmeldeantwort {
  schutz: Schutz;
  /** Wahr, wenn dabei ein Notfall-Code verbraucht wurde. */
  notfallcode_benutzt: boolean;
}

export interface Zweifaktorentwurf {
  /** Das Geheimnis zum Abtippen, in Vierergruppen. */
  geheimnis: string;
  adresse: string;
  /** Seitenlänge des QR-Codes in Feldern. */
  qr_breite: number;
  /** Die Felder zeilenweise, wahr heißt dunkel. */
  qr: boolean[];
}

/** Fortschritt beim Umstellen der Verschlüsselung, in Byte. */
export interface Umstellung {
  fertig: number;
  gesamt: number;
}

export const ladeSchutz = () => invoke<Schutz>("schutz_stand");
/** Richtet den Admin-Schutz ein. Die Notfall-Codes sind nur dieses eine Mal zu sehen. */
export const richteSchutzEin = (passwort: string) => invoke<{ schutz: Schutz; codes: string[] }>("schutz_einrichten", { passwort });
/** Meldet an. Mit `merken` bleibt dieses Gerät danach 30 Tage angemeldet. */
export const meldeAn = (passwort: string, code: string | null, merken = false) =>
  invoke<Anmeldeantwort>("schutz_anmelden", { passwort, code, merken });
/** Beendet „Angemeldet bleiben“ für dieses Gerät. Jedes hat dafür seine eigene Einstellung. */
export const beendeAngemeldetBleiben = () => invoke<Schutz>("schutz_merken_beenden");
export const setzePasswortZurueck = (notfallcode: string, code: string | null, neues: string) =>
  invoke<Anmeldeantwort>("schutz_passwort_vergessen", { notfallcode, code, neues });
export const aenderePasswort = (altes: string, neues: string) => invoke<void>("schutz_passwort_aendern", { altes, neues });
export const beginneZweifaktor = () => invoke<Zweifaktorentwurf>("schutz_zweifaktor_beginnen");
export const bestaetigeZweifaktor = (code: string) => invoke<Schutz>("schutz_zweifaktor_bestaetigen", { code });
export const entferneZweifaktor = (passwort: string) => invoke<Schutz>("schutz_zweifaktor_entfernen", { passwort });
export const erneuereNotfallcodes = (passwort: string) => invoke<string[]>("schutz_notfallcodes_erneuern", { passwort });
export const setzeVerschluesselung = (an: boolean, passwort: string) => invoke<Schutz>("schutz_verschluesselung", { an, passwort });
export const entferneSchutz = (passwort: string) => invoke<Schutz>("schutz_entfernen", { passwort });
/** Sperrt die App. Danach zeigt das Hauptfenster die Anmeldung. */
export const sperreApp = () => invoke<Schutz>("sperren");
/** Ob ein Name zur Spielleitung gehört; ein leerer Name auch. */
export const istSpielleitung = (name: string) => invoke<boolean>("schutz_ist_spielleitung", { name });
/** „Anmelden“ mit der Anmeldung, die „Angemeldet bleiben“ bereitgelegt hat. */
export const meldeGemerktAn = () => invoke<Anmeldeantwort>("schutz_gemerkt_anmelden");
/** Spielleitung ausschalten oder als jemand ansehen; `null` schaltet sie wieder ein. */
export const zeigeAls = (ziel: Ansichtsziel | null) => invoke<Schutz>("ansicht_als", { ziel });
export const benenneSpielleitung = (name: string, anzeigename: string) => invoke<Kontenstand>("spielleitung_benennen", { name, anzeigename });
export const setzeSpielleitungsgruppen = (gruppen: string[]) => invoke<Kontenstand>("spielleitung_gruppen", { gruppen });
/** Ein Artikel, in dem einem Spieler oder einer Gruppe etwas eigens freigegeben ist. */
export interface Freigabeeintrag {
  kennung: string;
  titel: string;
  typ: string;
  /** Der ganze Artikel ist geheim und ihm freigegeben. */
  artikel: boolean;
  absaetze: number;
  /** Feldwerte und Beziehungen. */
  werte: number;
}
/** „Was sieht …“: was einem Spieler oder einer Gruppe in einem Wiki eigens freigegeben ist. */
/** Eine rohe Sicht, wie sie in der Datei steht. */
export type Sichtroh = "alle" | "spielleiter" | Freigabe;
/** Setzt die Sichtbarkeit vieler Artikel (Mehrfachauswahl) und liefert die alten Werte für Strg+Z. */
export const setzeSichten = (id: string, sichten: [string, Sichtroh][]) => invoke<[string, Sichtroh][]>("wiki_sichten_setzen", { id, sichten });
export const ladeFreigabenFuer = (id: string, ziel: Ansichtsziel) => invoke<Freigabeeintrag[]>("wiki_freigaben_fuer", { id, ziel });

// ---------- Spielerkonten (Schritt 8) ----------

export interface Gruppe {
  kennung: string;
  name: string;
}

export type Kontostatus = "aktiv" | "wartet" | "abgelaufen" | "gesperrt";

export interface Kontoansicht {
  kennung: string;
  name: string;
  anzeigename: string;
  gruppen: string[];
  /** Nur ob eine E-Mail-Adresse hinterlegt ist, nicht welche. */
  email: boolean;
  status: Kontostatus;
  zweifaktor: boolean;
  rueckhol_codes: number;
  angelegt: number;
  letzte_anmeldung: number | null;
  /** Bis wann das Startkennwort gilt, solange es noch nicht benutzt ist. */
  startkennwort_bis: number | null;
  /** Wann das Konto in den Papierkorb kam. */
  geloescht: number | null;
}

export interface Kontenstand {
  konten: Kontoansicht[];
  gruppen: Gruppe[];
  /** Das Konto der Spielleitung; fehlt ohne Admin-Schutz. */
  spielleitung?: (Spielleitungskonto & { gruppen: string[] }) | null;
}

/** Ein neues oder zurückgesetztes Konto. Das Startkennwort ist nur jetzt zu sehen. */
export interface Startbrief {
  konto: Kontoansicht;
  startkennwort: string;
  /** Der Einladungslink, wenn ein Server eingerichtet ist (Schritt 12b). */
  link?: string | null;
  /** Ob der Server die Einladung schon kennt. */
  auf_server?: boolean;
}

export interface Spielerantwort {
  schutz: Schutz;
  /** Wahr, wenn dabei ein Rückhol-Code verbraucht wurde. */
  rueckholcode_benutzt: boolean;
}

export interface EigenesKonto {
  name: string;
  anzeigename: string;
  email: string | null;
  zweifaktor: boolean;
  rueckhol_codes: number;
}

export const ladeKonten = () => invoke<Kontenstand>("konten_stand");
export const legeKontoAn = (name: string, anzeigename: string, gruppen: string[]) =>
  invoke<Startbrief>("konto_anlegen", { name, anzeigename, gruppen });
export const aendereKonto = (konto: string, anzeigename: string, gruppen: string[]) =>
  invoke<void>("konto_aendern", { konto, anzeigename, gruppen });
export const sperreKonto = (konto: string, gesperrt: boolean) => invoke<void>("konto_sperren", { konto, gesperrt });
/** Zwangs-Reset: neues Startkennwort, Zwei-Faktor und Rückhol-Codes fallen weg. */
export const setzeKontoZurueck = (konto: string) => invoke<Startbrief>("konto_zuruecksetzen", { konto });
/** Ein neuer Einladungslink, 7 Tage gültig. Der alte gilt nicht mehr. */
export const ladeKontoEin = (konto: string) => invoke<Startbrief>("konto_einladen", { konto });
// ---------- Spielerpaket (Schritt 10) ----------

export interface Paketstand {
  /** Wann das letzte Paket entstand (Sekunden seit 1970). */
  letztes: number | null;
  /** Wie viele Artikel sich seitdem für diesen Spieler geändert haben. */
  geaendert: number;
  /** Nach einem Zwangs-Reset ist das alte Paket nicht mehr lesbar. */
  braucht_neues: boolean;
  /** Falsch bei Konten aus der Zeit vor Schritt 10: Erst ein Reset macht ein Paket möglich. */
  moeglich: boolean;
}

export interface Erstelltespaket {
  datei: string;
  ganz: boolean;
  welten: number;
  artikel: number;
  bilder: number;
  gesperrte_bilder: number;
  freigegebene_bilder: number;
  entfernt: number;
  bytes: number;
}

export interface Paketwahl {
  pfad: string;
  anzeigename: string;
  name: string;
}

export interface Einleseantwort {
  eingelesen: { anzeigename: string; name: string; welten: string[]; neu: number; geaendert: number; entfernt: number };
  schutz: Schutz;
  anmelden: boolean;
}

export interface Neuigkeit {
  bereich: string;
  kennung: string;
  titel: string;
  /** „neu“ (zum ersten Mal sichtbar, auch durch eine Freigabe) oder „geaendert“. */
  art: string;
  /** Wann der Eintrag kam (Sekunden seit 1970); 0 bei älteren Einträgen. */
  zeit?: number;
}

/** Neue Artikel vom Server beim Spieler (Schritt 12d). */
export interface Livemeldung {
  neuigkeiten: Neuigkeit[];
  /** Der allererste Abgleich: Dann gibt es keinen Hinweis. */
  erster: boolean;
}

/** Wie es um das automatische Senden steht (Schritt 12d, nur Spielleitung). */
export interface Livestand {
  erst_auf_klick: boolean;
  /** Artikel, die auf „Änderungen senden“ warten; `null` = unbekannt. */
  offen: number | null;
  /** Eine Änderung wartet auf das automatische Senden. */
  wartet: boolean;
  sendet: boolean;
  problem: string | null;
  /** Dieser PC ist noch nicht mit den anderen Geräten abgeglichen; danach sendet er von selbst. */
  wartet_auf_geraete?: boolean;
}
export const ladeLivestand = () => invoke<Livestand>("live_stand");
export const stelleLiveEin = (erstAufKlick: boolean) => invoke<Livestand>("live_einstellen", { erstAufKlick });

/** Die persönliche Cloud des eigenen Kontos (Schritt 12e). */
export interface Cloudansicht {
  /** Es gibt einen Server und eine Anmeldung, also eine Cloud. */
  moeglich: boolean;
  spielleitung: boolean;
  aus: boolean;
  /** Ausgeschaltet, aber der Server hat noch nichts gelöscht: Er war nicht erreichbar. */
  aus_offen?: boolean;
  verschluesselt: boolean;
  /** Verschlüsseln geht nur mit Schlüssel (bei der Spielleitung: Admin-Passwort). */
  verschluesselung_moeglich: boolean;
  /** „Nur für mich“ geht mit in die Cloud (nur verschlüsselt). */
  private_dabei: boolean;
  /** Letzter gelungener Abgleich, Sekunden seit 1970. */
  zuletzt: number | null;
  problem: string | null;
  laeuft: boolean;
}
export const ladeCloudstand = () => invoke<Cloudansicht>("cloud_stand");
export const stelleCloudEin = (aus: boolean, verschluesselt: boolean) => invoke<Cloudansicht>("cloud_einstellen", { aus, verschluesselt });
export const gleicheCloudAb = () => invoke<Cloudansicht>("cloud_abgleichen");

/** Was ein Abgleich zwischen den Geräten hier getan hat (Schritt 12f). */
export interface Geraeteangewandt {
  geholt: string[];
  geloescht: string[];
  konflikte: string[];
  ersetzt: number;
}

/** Der Abgleich zwischen den Geräten der Spielleitung (Schritt 12f). */
export interface Geraeteansicht {
  moeglich: boolean;
  /** Warum es keinen Abgleich geben kann. */
  grund: string | null;
  eingerichtet: boolean;
  zuletzt: number | null;
  problem: string | null;
  laeuft: boolean;
  fertig: number;
  gesamt: number;
  konflikte: number;
  ersetzt: number;
  /** Ein neues Gerät kommt mit dem Passwort an den Kasten. */
  kasten_passwort: boolean;
  /** Mit so vielen Notfall-Codes. */
  kasten_codes: number;
  letztes: Geraeteangewandt | null;
}

/** Ein Artikel, den zwei Geräte verschieden geändert haben. */
export interface Geraetekonflikt {
  id: string;
  pfad: string;
  /** Die Fassung des anderen Geräts. */
  fern: string;
  fern_zeit: number;
  erkannt: number;
  /** Die Fassung dieses Geräts. */
  hier: string;
  /** Gesetzt, wenn bis zur Wahl die engere Sichtbarkeit beider Fassungen gilt. */
  verengt?: string | null;
}

/** Eine ältere Fassung, die gegen eine neuere verlor. */
export interface Geraeteersetzt {
  id: string;
  pfad: string;
  ablage: string;
  zeit: number;
  von_hier: boolean;
}

export const ladeGeraetestand = () => invoke<Geraeteansicht>("geraete_stand");
export const gleicheGeraeteAb = () => invoke<Geraeteansicht>("geraete_abgleichen");
export const ladeGeraetekonflikte = () => invoke<Geraetekonflikt[]>("geraete_konflikte");
/** `text`: die Fassung, die gelten soll; ohne bleibt die dieses Geräts. */
export const loeseGeraetekonflikt = (id: string, text: string | null) => invoke<void>("geraete_konflikt_loesen", { id, text });
export const ladeGeraeteErsetzt = () => invoke<Geraeteersetzt[]>("geraete_ersetzt");
export const holeGeraeteErsetztZurueck = (id: string) => invoke<void>("geraete_ersetzt_zurueck", { id });
export const vergissGeraeteErsetzt = (id: string) => invoke<void>("geraete_ersetzt_vergessen", { id });

/** Ein Ordner mit Artikeln, die kein Arbeitsbereich zeigt. */
export interface AlterOrdner {
  ordner: string;
  artikel: number;
  /** Kennung des Arbeitsbereichs, zu dem er wohl gehört. */
  vorschlag: string | null;
}

/** Was beim Übernehmen eines alten Ordners geschieht. */
export interface Ordneruebernahme {
  neu: number;
  /** Der alte Ordner hat die neuere Fassung. */
  neuer: number;
  /** Der Arbeitsbereich hat die neuere Fassung. */
  aelter: number;
  gleich: number;
  andere: number;
}

export const ladeAlteOrdner = () => invoke<AlterOrdner[]>("alte_ordner");
export const pruefeAltenOrdner = (ordner: string, bereich: string) => invoke<Ordneruebernahme>("alter_ordner_vorschau", { ordner, bereich });
export const uebernimmAltenOrdner = (ordner: string, bereich: string) => invoke<Ordneruebernahme>("alter_ordner_uebernehmen", { ordner, bereich });
/** „Von meinem anderen PC holen“: mit Passwort, oder mit Notfall-Code und `neues` Passwort. */
export const richteGeraetEin = (adresse: string, eingabe: string, code: string | null, neues: string | null) =>
  invoke<Anmeldeantwort>("geraete_einrichten", { adresse, eingabe, code, neues });

// ---------- Feedback (Schritt 12g) ----------

export type Feedbackart = "fehler" | "wunsch" | "sonstiges";
export type Feedbackstatus = "neu" | "gelesen" | "erledigt";

/** Ein Bild im Entwurf. Das Bild selbst bleibt im Kern, hier nur die Vorschau. */
export interface Entwurfsbild {
  id: string;
  vorschau: string;
}

/** Was beim Spieler auf das Netz wartet. */
export interface Feedbackausgang {
  gesendet: boolean;
  wartend: number;
  problem: string | null;
}

/** Ein Feedback bei der Spielleitung. */
export interface Feedbackeingang {
  id: string;
  konto: string;
  name: string;
  art: Feedbackart;
  text: string;
  version: string;
  seite: string;
  /** Sekunden seit 1970. */
  zeit: number;
  bericht: string | null;
  bilder: number;
  status: Feedbackstatus;
}

export const nimmBildschirmfotoAuf = () => invoke<Entwurfsbild>("feedback_bildschirmfoto");
export const fuegeFeedbackbildEin = async (daten: Blob) => invoke<Entwurfsbild>("feedback_bild_einfuegen", new Uint8Array(await daten.arrayBuffer()));
export const entferneFeedbackbild = (id: string) => invoke<void>("feedback_bild_entfernen", { id });
export const verwirfFeedbackentwurf = () => invoke<void>("feedback_entwurf_verwerfen");
export const sendeFeedback = (art: Feedbackart, text: string, seite: string, bericht: boolean, bilder: string[]) =>
  invoke<Feedbackausgang>("feedback_senden", { art, text, seite, bericht, bilder });
export const ladeFeedbackausgang = () => invoke<Feedbackausgang>("feedback_ausgang_stand");
export const ladeFeedback = () => invoke<Feedbackeingang[]>("feedback_liste");
export const holeFeedbackAb = () => invoke<Feedbackeingang[]>("feedback_abholen");
/** Ein Bild eines Feedbacks als Blob-Adresse. Wer sie nicht mehr braucht, gibt sie mit URL.revokeObjectURL frei. */
export const ladeFeedbackbild = async (id: string, nr: number) =>
  URL.createObjectURL(new Blob([await invoke<ArrayBuffer>("feedback_bild", { id, nr })], { type: "image/jpeg" }));
export const setzeFeedbackstatus = (id: string, status: Feedbackstatus) => invoke<Feedbackeingang>("feedback_status", { id, status });
export const loescheFeedback = (id: string) => invoke<void>("feedback_loeschen", { id });

// ---------- Postfach und Kommentare (0.5.3) ----------

/** Eine freigegebene Notiz eines Spielers im Postfach. */
export interface Notizpost {
  konto: string;
  name: string;
  bereich: string;
  notiz: Notiz;
  status: Feedbackstatus;
  /** Fehlt bei freien Notizen und gelöschten Artikeln. */
  titel: string | null;
}
export type Kommentarstand = "wartet" | "freigegeben" | "verdeckt";
/** Ein Kommentar eines Spielers im Postfach. */
export interface Kommentarpost {
  id: string;
  bereich: string;
  konto: string;
  name: string;
  artikel: string;
  titel: string | null;
  text: string;
  zeit: number;
  fassung: number;
  stand: Kommentarstand;
  gelesen: boolean;
  /** Die Fassung, die andere Spieler sehen. */
  freigabe: { text: string; zeit: number; fassung: number } | null;
  konto_weg: boolean;
}
export interface Postfach {
  feedback: Feedbackeingang[];
  notizen: Notizpost[];
  kommentare: Kommentarpost[];
  boegen: Bogenpost[];
}
/** Was am Bogen eines Spielers nicht zu den Regeln passt (0.6.4). */
export interface Bogenpost {
  /** Kennung des Bogens. */
  id: string;
  charakter: string;
  konto: string;
  name: string;
  zeit: number;
  status: Feedbackstatus;
  punkte: { schluessel: string; text: string; stelle: string; bewusst: boolean; passt: boolean }[];
}
export const setzeBogenpost = (id: string, status: Feedbackstatus) => invoke<void>("postfach_bogen_status", { id, status });
export const bogenpunktPasst = (id: string, schluessel: string, passt: boolean) => invoke<void>("postfach_bogen_passt", { id, schluessel, passt });
/** Ein Kommentar unter einem Artikel, wie der Betrachter ihn sieht. */
export interface Artikelkommentar {
  id: string;
  name: string;
  text: string;
  zeit: number;
  fassung: number;
  eigen: boolean;
  stand: Kommentarstand;
  /** Was andere noch sehen, wenn es etwas anderes ist als `text`. */
  sichtbar: string | null;
}
export type Kommentarschritt = "gelesen" | "freigeben" | "verdecken" | "zurueckziehen" | "loeschen";

export const ladePostfach = () => invoke<Postfach>("postfach_liste");
export const holePostAb = () => invoke<Postfach>("postfach_abholen");
export const setzeNotizstatus = (konto: string, notiz: string, geaendert: string, status: Feedbackstatus) =>
  invoke<void>("postfach_notiz_status", { konto, notiz, geaendert, status });
/** `fassung`: die, die man vor sich hat. Eine neuere wird so nie ungelesen freigegeben. */
export const entscheideKommentar = (bereich: string, kommentar: string, fassung: number, schritt: Kommentarschritt) =>
  invoke<void>("postfach_kommentar", { bereich, kommentar, fassung, schritt });
export const ladeKommentare = (bereich: string, kennung: string) => invoke<Artikelkommentar[]>("artikel_kommentare", { id: bereich, kennung });
/** Ein eigener Kommentar, den die Spielleitung freigegeben hat. */
export interface Eigenfreigabe {
  bereich: string;
  artikel: string;
  titel: string;
  id: string;
  fassung: number;
}
export const ladeKommentarfreigaben = () => invoke<Eigenfreigabe[]>("kommentar_freigaben");
export const schreibeKommentar = (bereich: string, kennung: string, kommentar: string | null, text: string) =>
  invoke<Artikelkommentar[]>("kommentar_schreiben", { id: bereich, kennung, kommentar, text });
export const loescheKommentar = (bereich: string, kennung: string, kommentar: string) => invoke<Artikelkommentar[]>("kommentar_loeschen", { id: bereich, kennung, kommentar });

/** Eine Zeile im Feed eines Spielers, ohne Inhalt (Schritt 12e). */
export interface Feedzeile {
  zeit: number;
  /** „anmeldung“, „wiki“, „notiz“ oder „notiz_geaendert“. */
  art: string;
  anzahl: number;
}
/** Eine Notiz, die ein Spieler der Spielleitung freigegeben hat. */
export interface Spielernotiz {
  bereich: string;
  notiz: Notiz;
}
/** Was die Spielleitung über die Cloud eines Spielers weiß. */
export interface Spielercloud {
  aus: boolean;
  verschluesselt: boolean;
  geaendert: number | null;
  groesse: number;
  feed: Feedzeile[];
  notizen: Spielernotiz[];
  unlesbar?: boolean;
}
export interface Cloudkonten {
  konten: Record<string, Spielercloud>;
  problem: string | null;
}
export const ladeCloudkonten = (holen = false) => invoke<Cloudkonten>("cloud_konten", { holen });

/** Die Neuerungen der laufenden App-Version, auch für Spieler (Schritt 12d). */
export interface Versionsnotizen {
  version: string;
  name: string;
  notizen: string;
  veroeffentlicht: string | null;
}
export const ladeVersionsnotizen = () => invoke<Versionsnotizen | null>("app_versionsnotizen");
/** Die Patch-Notes aller Versionen, die laufende zuerst (0.6.29). */
export const ladePatchnotes = () => invoke<{ version: string; notizen: string }[]>("app_patchnotes");

export interface NeuFuerDich {
  erstellt: number;
  eintraege: Neuigkeit[];
}

export const ladePaketstand = (konto: string) => invoke<Paketstand>("paket_stand", { konto });
export const erstelleSpielerpaket = (konto: string, ganz = false) => invoke<Erstelltespaket | null>("paket_erstellen", { konto, ganz });
export const richteSpielerordnerEin = () => invoke<Datenort | null>("spielerordner_einrichten");
export const oeffneSpielerpaket = () => invoke<Paketwahl | null>("spielerpaket_oeffnen");
export const lieseSpielerpaketEin = (pfad: string, passwort: string | null, neues: string | null) =>
  invoke<Einleseantwort>("spielerpaket_einlesen", { pfad, passwort, neues });
export const ladeNeuFuerDich = () => invoke<NeuFuerDich>("spieler_zuwachs");

export const loescheKonto = (konto: string) => invoke<void>("konto_loeschen", { konto });
export const stelleKontoWiederHer = (konto: string) => invoke<void>("konto_wiederherstellen", { konto });
export const loescheKontoEndgueltig = (konto: string) => invoke<void>("konto_endgueltig_loeschen", { konto });
export const legeGruppeAn = (name: string) => invoke<Gruppe>("gruppe_anlegen", { name });
export const benenneGruppeUm = (gruppe: string, name: string) => invoke<void>("gruppe_umbenennen", { gruppe, name });
export const loescheGruppe = (gruppe: string) => invoke<void>("gruppe_loeschen", { gruppe });

/** Meldet einen Spieler an. Mit dem Startkennwort braucht es `neues` als eigenes Passwort. */
export const meldeSpielerAn = (name: string, passwort: string, code: string | null, neues: string | null, merken = false) =>
  invoke<Spielerantwort>("spieler_anmelden", { name, passwort, code, neues, merken });
export const setzeSpielerpasswortZurueck = (name: string, rueckholcode: string, code: string | null, neues: string) =>
  invoke<Spielerantwort>("spieler_passwort_vergessen", { name, rueckholcode, code, neues });
export const ladeEigenesKonto = () => invoke<EigenesKonto>("spieler_konto");
export const aendereSpielerpasswort = (altes: string, neues: string) => invoke<void>("spieler_passwort_aendern", { altes, neues });
export const setzeSpielerEmail = (email: string) => invoke<EigenesKonto>("spieler_email", { email });
export const beginneSpielerZweifaktor = () => invoke<Zweifaktorentwurf>("spieler_zweifaktor_beginnen");
/** Schaltet die Authenticator-App ein. Die Rückhol-Codes sind nur jetzt zu sehen. */
export const bestaetigeSpielerZweifaktor = (code: string) => invoke<string[]>("spieler_zweifaktor_bestaetigen", { code });
export const entferneSpielerZweifaktor = (passwort: string) => invoke<EigenesKonto>("spieler_zweifaktor_entfernen", { passwort });

// ---------- Komplett-Export ----------

export interface Exporteinstellung {
  /** Der zuletzt gewählte Zielordner. */
  ordner?: string | null;
  /** Wann zuletzt exportiert wurde. */
  zuletzt?: string | null;
  /** Wie lange der letzte Export gedauert hat. */
  dauer_sekunden?: number | null;
  /** Wie groß der Datenordner beim letzten Export war, in Byte. */
  umfang?: number | null;
  /** Ob zuletzt unverschlüsselt exportiert wurde. */
  klartext?: boolean;
  [weitere: string]: unknown;
}

export interface Exportstand {
  einstellung: Exporteinstellung;
  /** Wie viel ein Export jetzt umfassen würde. */
  umfang: { dateien: number; bytes: number };
  laeuft: boolean;
}

export interface Exportfortschritt {
  fertig: number;
  gesamt: number;
  laeuft: boolean;
  /** Gesetzt, sobald die Datei fertig ist. */
  datei: string | null;
  fehler: string | null;
  abgebrochen: boolean;
}

export const ladeExport = () => invoke<Exportstand>("export_stand");
/** Öffnet den Ordnerdialog. Liefert null, wenn der Nutzer abbricht. */
export const waehleExportordner = () => invoke<Exportstand | null>("export_ordner_waehlen");
/** Startet den Export. Der Fortschritt kommt über die Nachricht „export“. */
/** Mit `klartext` werden verschlüsselte Daten für den Export entschlüsselt. Das verlangt das Passwort. */
export const starteExport = (klartext = false, passwort: string | null = null) => invoke<void>("export_starten", { klartext, passwort });
export const brecheExportAb = () => invoke<void>("export_abbrechen");

// ---------- Speicherplätze für Einstellungen ----------

export interface Speicherplatz {
  /** 1 bis 5 */
  platz: number;
  /** Fehlt, wenn der Platz leer ist. */
  name: string | null;
  gespeichert: string | null;
  /** Gesetzt, wenn die Datei des Platzes nicht lesbar ist. */
  problem: string | null;
}

export const ladeSpeicherplaetze = () => invoke<Speicherplatz[]>("speicherplaetze");
export const speichereAufPlatz = (platz: number, name: string) =>
  invoke<Speicherplatz[]>("speicherplatz_speichern", { platz, name });
export const leerePlatz = (platz: number) => invoke<Speicherplatz[]>("speicherplatz_leeren", { platz });
/** Lädt einen Speicherplatz. Alle Fenster erfahren den neuen Stand über Nachrichten. */
export type Platzbereich = "aussehen" | "hauptmenue" | "bildschirmschoner" | "hotkeys" | "fenster" | "uebriges";
/** Ohne `bereiche` gilt der ganze Speicherplatz, sonst nur das Genannte. */
export const ladeVonPlatz = (platz: number, bereiche: Platzbereich[] | null = null) => invoke<void>("speicherplatz_laden", { platz, bereiche });

// ---------- Papierkorb ----------

export type Papierkorbart = "arbeitsbereich" | "hintergrund" | "schonerbild" | "artikel" | "praesentation" | "text" | "bilder" | "charakterbogen" | "kampagne" | "unbekannt";

export interface Papierkorbeintrag {
  id: string;
  art: Papierkorbart;
  name: string;
  /** Wo das Gelöschte lag, als Pfad ab seinem Grundordner. */
  herkunft: string;
  geloescht: string | null;
  /** Bei Artikeln und früheren Texten: die Kennung des Artikels. */
  artikel?: string | null;
  /** Name des Arbeitsbereichs, aus dem der Eintrag stammt. */
  bereich: string | null;
  /** Mit diesem Arbeitsbereich verschwinden beim endgültigen Löschen auch die Berichte und Entscheidungen der KI dazu. */
  mit_ki?: boolean;
  /** Bei einem Charakter: wem er gehörte, als Kennung des Kontos oder `spielleitung` (0.6.16). */
  besitzer?: string | null;
  problem: string | null;
}

/** Verschiebt einen Arbeitsbereich in den Papierkorb und liefert die Kennung des Eintrags. */
export const loescheArbeitsbereich = (id: string) => invoke<string>("arbeitsbereich_loeschen", { id });
export const ladePapierkorb = () => invoke<Papierkorbeintrag[]>("papierkorb");
export const holeAusPapierkorb = (id: string) => invoke<Papierkorbeintrag[]>("papierkorb_wiederherstellen", { id });
/** Löscht endgültig. Das lässt sich nicht zurücknehmen. */
export const loescheEndgueltig = (id: string) => invoke<Papierkorbeintrag[]>("papierkorb_loeschen", { id });
export const leerePapierkorb = () => invoke<Papierkorbeintrag[]>("papierkorb_leeren");
/** Verschiebt einen Hintergrund des Hauptmenüs in den Papierkorb und liefert die Kennung des Eintrags. */
export const loescheMenueHintergrund = (pfad: string) => invoke<string>("menue_hintergrund_loeschen", { pfad });

// ---------- Sicherung ----------

export interface Sicherungseinstellung {
  beim_start: boolean;
  beim_schliessen: boolean;
  /** So viele Sicherungen bleiben, 5 bis 200. */
  behalten: number;
  /** Ob Videos mitgesichert werden. Fehlt die Angabe, werden sie gesichert. */
  videos?: boolean;
  /** Ob der Ordner der Sicherungen in Windows versteckt ist. Fehlt die Angabe, ist er es. */
  versteckt?: boolean;
  /** Wann zuletzt eine Probe-Rücksicherung lief. */
  letzte_probe?: string | null;
  [weitere: string]: unknown;
}

export type Sicherungsanlass = "start" | "schliessen" | "hand" | "vorher" | "update" | "import";

export interface Sicherung {
  /** Dateiname des Archivs, zugleich sein Schlüssel. */
  datei: string;
  erstellt: string | null;
  anlass: Sicherungsanlass | null;
  /** Größe des Archivs in Byte. */
  groesse: number;
  texte: number;
  medien: number;
  problem: string | null;
  /** Wahr, wenn sie mit einem früheren Admin-Schutz verschlüsselt wurde. */
  fremder_schutz?: boolean;
}

export interface Sicherungsstand {
  einstellung: Sicherungseinstellung;
  /** Der Ordner, in den gesichert wird. */
  ordner: string;
  /** Wahr, wenn das der Standardordner ist. */
  standard: boolean;
  sicherungen: Sicherung[];
  /** Gesetzt, wenn die letzte Sicherung nicht geklappt hat. */
  problem: string | null;
}

export const ladeSicherung = () => invoke<Sicherungsstand>("sicherung");
export const sichereJetzt = () => invoke<Sicherungsstand>("sicherung_jetzt");
export const stelleSicherungEin = (einstellung: Sicherungseinstellung) => invoke<Sicherungsstand>("sicherung_einstellen", { einstellung });
/** Öffnet den Ordnerdialog. Liefert null, wenn der Nutzer abbricht. */
export const waehleSicherungsordner = () => invoke<Sicherungsstand | null>("sicherungsordner_waehlen");
export const nimmStandardSicherungsordner = () => invoke<Sicherungsstand>("sicherungsordner_standard");
export const loescheSicherung = (datei: string) => invoke<Sicherungsstand>("sicherung_loeschen", { datei });
/** Spielt eine Sicherung zurück. Danach beginnt die App frisch. */
export const spieleSicherungZurueck = (datei: string) => invoke<void>("sicherung_zurueckspielen", { datei });

/** Was eine Probe-Rücksicherung ergeben hat. */
export interface Probe {
  datei: string;
  texte: number;
  medien: number;
  vollstaendig: boolean;
  abweichungen: string[];
}

/** Spielt eine Sicherung probehalber in einen leeren Ordner und vergleicht. Ändert nichts an den Daten. */
export const probiereSicherung = (datei: string) => invoke<Probe>("sicherung_probe", { datei });

// ---------- Speicherplätze je Arbeitsbereich ----------

export interface Bereichsplaetze {
  id: string;
  name: string;
  plaetze: Speicherplatz[];
}

export const ladeBereichsplaetze = () => invoke<Bereichsplaetze[]>("bereichsplaetze");
export const speichereBereichAufPlatz = (id: string, platz: number, name: string) =>
  invoke<Bereichsplaetze[]>("bereichsplatz_speichern", { id, platz, name });
export const leereBereichsplatz = (id: string, platz: number) => invoke<Bereichsplaetze[]>("bereichsplatz_leeren", { id, platz });
export const ladeBereichVonPlatz = (id: string, platz: number) => invoke<void>("bereichsplatz_laden", { id, platz });

// ---------- Bildschirmschoner ----------

export interface Schonereinstellung {
  an: boolean;
  /** Minuten ohne Maus und Tastatur, 1 bis 240. */
  minuten: number;
  quelle: "hauptmenue" | "eigene";
  /** Ob bewegte Effekte über den Bildern laufen. */
  effekte?: boolean;
  [weitere: string]: unknown;
}

export interface SchonerAntwort {
  einstellung: Schonereinstellung;
  /** Die eigenen Bilder und Videos. */
  eigene: Menuehintergrund[];
}

export const ladeSchoner = () => invoke<SchonerAntwort>("schoner");
export const speichereSchoner = (einstellung: Schonereinstellung) => invoke<SchonerAntwort>("schoner_speichern", { einstellung });
/** Öffnet den Dateidialog für eigene Bilder des Bildschirmschoners. */
export const fuegeSchonerBilderHinzu = () => invoke<SchonerAntwort>("schoner_bilder_hinzufuegen");
/** Verschiebt ein eigenes Bild in den Papierkorb und liefert die Kennung des Eintrags. */
export const loescheSchonerBild = (pfad: string) => invoke<string>("schoner_bild_loeschen", { pfad });

// ---------- Aussehen ----------

export type Design = "system" | "hell" | "dunkel";
export type Schrift = "standard" | "serife" | "breit";

export interface Aussehen {
  design: Design;
  /** Eine Farbwelt wie „tiefenwald“, zusammen mit „dunkel“ oder „hell“ (0.6.23), siehe `FARBWELTEN`. */
  farbwelt?: string;
  /** Form #rrggbb. Fehlt sie, gilt der Standardton. */
  fensterfarbe?: string | null;
  hintergrund?: string | null;
  /** 0 bis 100 */
  hintergrund_staerke: number;
  schrift: Schrift;
  /** Dateiname einer hochgeladenen Schrift. Gesetzt gilt sie statt `schrift`. */
  eigene_schrift?: string | null;
  /** Prozent, 50 bis 200 */
  schriftgrad: number;
  sparmodus: boolean;
  /** Fehlt sie, gilt „gemalt“ (seit 0.4.4). */
  seitenleiste?: "gemalt" | "gezeichnet";
  gestaltung?: Gestaltung;
  /** Angaben, die diese Oberfläche nicht kennt, wandern unverändert zurück. */
  [weitere: string]: unknown;
}

/** Das Gestaltungsmenü (0.4.5). Was fehlt, ist wie in 0.4.4. */
export interface Gestaltung {
  /** Form #rrggbb, frei gewählt; die App korrigiert sie nie. */
  schriftfarbe?: string | null;
  /** Breite des Artikeltextes in rem, 0 = ganze Breite. */
  textbreite?: number;
  /** Prozent, 80 bis 160 */
  zeilenabstand?: number;
  /** Prozent, 100 bis 150 */
  erklaertexte?: number;
  kontrast?: boolean;
  titelschrift_aus?: boolean;
  holz_aus?: boolean;
  buch_aus?: boolean;
  /** Kein Pergament, Holz und Leder, nur Farben (0.5.3). */
  texturen_aus?: boolean;
  /** 0 bis 100 */
  baummuster?: number;
  bewegung?: "normal" | "ruhig" | "aus";
  [weitere: string]: unknown;
}

export interface AussehenAntwort {
  aussehen: Aussehen;
  /** Voller Pfad des Hintergrundbildes, falls eines gewählt ist. */
  hintergrund_pfad: string | null;
  /** Voller Pfad der gewählten eigenen Schrift, falls es sie gibt. */
  schrift_pfad?: string | null;
  /** Alle hochgeladenen Schriften. */
  schriften?: string[];
  /** Gesetzt, wenn die Einstellungsdatei nicht lesbar war und Vorgaben gelten. */
  warnung: string | null;
}

/** Welche Designs und Bogenstile der Betrachter wählen darf (0.6.27). Fehlt eine Liste, ist alles frei. */
export interface AussehenFrei { design?: string[]; bogenstil?: string[] }
export const ladeAussehenFrei = () => invoke<AussehenFrei>("aussehen_frei");
export const ladeAussehen = () => invoke<AussehenAntwort>("aussehen");
export const speichereAussehen = (aussehen: Aussehen) => invoke<AussehenAntwort>("aussehen_speichern", { aussehen });
/** Öffnet den Dateidialog. Liefert null, wenn der Nutzer abbricht. */
export const waehleHintergrund = () => invoke<AussehenAntwort | null>("hintergrund_waehlen");

/** Öffnet den Dateidialog für eine eigene Schrift. Liefert null, wenn der Nutzer abbricht. */
export const fuegeSchriftHinzu = () => invoke<AussehenAntwort | null>("schrift_hinzufuegen");

/** Adresse, unter der das Fenster die gewählte eigene Schrift laden darf. */
export function schriftUrl(antwort: AussehenAntwort): string | null {
  return antwort.aussehen.eigene_schrift && antwort.schrift_pfad ? dateiUrl(antwort.schrift_pfad) : null;
}

/** Adresse, unter der das Fenster das Hintergrundbild laden darf. */
export function hintergrundUrl(antwort: AussehenAntwort): string | null {
  return antwort.hintergrund_pfad ? dateiUrl(antwort.hintergrund_pfad) : null;
}

// ---------- Fenster und Bedienung ----------

export type Fenstermodus = "fenster" | "randlos" | "vollbild";

export interface Fensterangaben {
  modus: Fenstermodus;
  breite: number;
  hoehe: number;
  maximiert: boolean;
  /** Ob die Seitenleiste ausgeklappt ist. */
  seitenleiste: boolean;
  /** Ob gelöste Fenster beim nächsten Start wieder aufgehen. */
  geloeste_merken: boolean;
  [weitere: string]: unknown;
}

/** Eigene Tastenkürzel: Name des Befehls → Taste. Leer heißt „keine Taste“. */
export type Tastenkuerzel = Record<string, string>;

export interface Bedienung {
  /** Name dieses Fensters, um eigene Nachrichten zu erkennen. */
  fenstername: string;
  hauptfenster: boolean;
  /** Tabs, mit denen ein gelöstes Fenster beginnt. */
  tabs: Sitzung | null;
  allgemein: Allgemein;
  fenster: Fensterangaben;
  tastenkuerzel: Tastenkuerzel;
}

export type Fensteraktion = "minimieren" | "maximieren" | "schliessen";

export const ladeBedienung = () => invoke<Bedienung>("bedienung");
export const setzeFenstermodus = (modus: Fenstermodus) => invoke<Fenstermodus>("fenstermodus_setzen", { modus });
/** Meldet, ob dieses Fenster ungespeicherte Änderungen hat. Dann fragt der
    Kern hier nach, bevor er es schließt. */
export const meldeUngespeichert = (offen: boolean) => invoke<void>("fenster_ungespeichert", { offen });
/** Antwort auf „schliessen_bitte“: angekommen, darf schließen oder bleibt offen. */
export const beantworteSchliessen = (antwort: "gehoert" | "ja" | "nein") => invoke<void>("fenster_schliessfrage", { antwort });
/** Ob ein anderes Fenster der App noch ungespeicherte Änderungen hat. */
export const anderswoUngespeichert = () => invoke<boolean>("fenster_anderswo_ungespeichert");
export const fensterAktion = (aktion: Fensteraktion) => invoke<void>("fenster_aktion", { aktion });
/** Wohin ein gelöster Tab gewandert ist: in ein neues Fenster oder in ein
    anderes Fenster der App, über dem er losgelassen wurde. */
export type Tabziel = "neu" | "fenster";
/** Öffnet eine Seite in einem eigenen Fenster. */
export const loeseFenster = (seite: string, ort?: { x: number; y: number }) =>
  invoke<Tabziel>("fenster_loesen", { seite, x: ort?.x ?? null, y: ort?.y ?? null });
/** Öffnet die gelösten Fenster vom letzten Mal wieder und liefert ihre Zahl. */
export const stelleFensterWiederHer = () => invoke<number>("fenster_wiederherstellen");
export const merkeGeloesteFenster = (geloeste: boolean) => invoke<boolean>("fenster_merken", { geloeste });
/** Ein Tab, den ein anderes Fenster herübergibt. */
export interface Tabgabe {
  /** Name des Fensters, das den Tab bekommt. */
  an: string;
  seite: string;
}
/** Gibt die Tabs eines gelösten Fensters ans Hauptfenster zurück und schließt es. */
export const dockeFensterAn = (seiten: string[]) => invoke<void>("fenster_andocken", { seiten });
export const speichereTastenkuerzel = (kuerzel: Tastenkuerzel) =>
  invoke<Tastenkuerzel>("tastenkuerzel_speichern", { kuerzel });
/** Was in der Testansicht zu einem Versuch festgehalten ist (0.4.5). */
export interface Versuch {
  fassung?: string | null;
  beobachtung?: string;
  entscheidung?: "uebernehmen" | "ueberarbeiten" | "zurueckstellen" | "verwerfen" | null;
}
export type Versuche = Record<string, Versuch>;
export const ladeVersuche = () => invoke<Versuche>("versuche_laden");
export const speichereVersuch = (id: string, versuch: Versuch) => invoke<Versuche>("versuch_speichern", { id, versuch });
export const merkeSeitenleiste = (offen: boolean) => invoke<void>("seitenleiste_merken", { offen });

// ---------- Hauptmenü ----------

export interface Menueeinstellung {
  /** Ob die Hintergründe wechseln. */
  wechsel: boolean;
  /** Sekunden bis zum nächsten Hintergrund, 3 bis 600. */
  takt: number;
  /** Ob die Musik im Hauptmenü läuft. */
  musik: boolean;
  /** Ob dieselben Stücke auch im Wiki laufen (0.5.1). */
  musik_wiki?: boolean;
  /** 0 bis 100 */
  lautstaerke: number;
  /** Ob bewegte Effekte über den Hintergründen laufen. */
  effekte?: boolean;
  /** Zeigt nur Hintergründe mit dieser Markierung. Leer: alle. */
  markierung?: string;
  /** Zufällige Reihenfolge, einmal beim Start der App gemischt. */
  zufaellig?: boolean;
  /** Womit dieser PC Videos zeigt. Fehlt die Angabe, in 1080p. Reist nicht mit dem Konto (0.5.3). */
  fassung?: Videofassung;
  /** Bis 0.6.26 die eingeschalteten langen Fassungen. Kommt immer leer an. */
  lang?: string[];
  /** Dateiname des Videos, dessen interaktive Fassung dieser PC dauerhaft zeigt. Reist auch nicht mit (0.6.27). */
  interaktiv?: string;
  /** „Neu für dich“ steht nur in der Lese-Ecke, nicht im Hauptmenü (0.5.7). */
  neu_nur_leseecke?: boolean;
  [weitere: string]: unknown;
}

export type Videofassung = "4k" | "1080p" | "standbild";

/** Die lange Fassung eines Videos, mit eigenem Ton (0.5.4). */
export interface Langfassung {
  ordner: string;
  film: string;
  vierk?: string | null;
  /** Der Inhalt von `szene.json`; geprüft wird er in `szene/ablauf.ts`. */
  szene?: unknown;
  /** Alles ohne 4K, in Byte. */
  groesse: number;
}

export interface Menuehintergrund {
  pfad: string;
  art: "bild" | "video";
  /** Ausgeschaltete Hintergründe zeigt das Menü nicht. */
  an: boolean;
  /** Frei gewählt, etwa der Name einer Kampagne. Leer: keine. */
  markierung: string;
  /** Die bewegten Effekte zu diesem Bild, aus der Effektdatei daneben. */
  effekte?: Effekt[];
  /** Bei einem Video: das Bild für den Sparmodus und für Spieler ohne Video. */
  standbild?: string | null;
  /** Bei einem Video: seine Fassung in 4K (0.5.3). */
  vierk?: string | null;
  /** Ob Spieler dieses Video bekommen (0.5.3). */
  spieler?: boolean;
  /** Größe des Videos in Byte. */
  groesse?: number | null;
  /** Seine lange Fassung, wenn sie auf diesem PC liegt (0.5.4). */
  lang?: Langfassung | null;
  /** Beim Spieler: wie viele Byte die lange Fassung hat, die er laden kann. */
  lang_angebot?: number | null;
  /** Ob er sie haben will. */
  lang_gewuenscht?: boolean;
}

export interface MenueAntwort {
  einstellung: Menueeinstellung;
  /** Was das Menü zeigt: eingeschaltet und passend zur gewählten Markierung. */
  hintergruende: Menuehintergrund[];
  /** Alle Hintergründe in ihrer Reihenfolge, für die Verwaltung. */
  alle: Menuehintergrund[];
  /** Wo die Hintergründe liegen. */
  ordner: string;
  /** Musikstücke aus dem Ordner musik/hauptmenue des Datenordners. */
  musik: string[];
  musik_ordner: string;
}

/** Die zuletzt offenen Tabs, für „Weiter“ im Hauptmenü. */
export interface Sitzung {
  formatversion: number;
  /** `angeheftet`: so viele Tabs von links sind angeheftet. */
  bereiche: { tabs: string[]; aktiv: number; angeheftet?: number }[];
  fokus: number;
  anteil: number;
}

export const ladeHauptmenue = () => invoke<MenueAntwort>("hauptmenue");
export const speichereHauptmenue = (einstellung: Menueeinstellung) =>
  invoke<MenueAntwort>("hauptmenue_speichern", { einstellung });
/** Öffnet den Dateidialog und liefert, wie viele Hintergründe dazugekommen sind. */
export const fuegeMenueHintergruendeHinzu = (markierung?: string) =>
  invoke<number>("menue_hintergruende_hinzufuegen", { markierung: markierung ?? null });
/** Öffnet den Dateidialog für das Standbild eines Videos. Liefert, ob eins gewählt wurde. */
export const waehleStandbild = (pfad: string) => invoke<boolean>("menue_standbild_waehlen", { pfad });
/** Legt das Standbild eines Videos in den Papierkorb. */
export const entferneStandbild = (pfad: string) => invoke<void>("menue_standbild_entfernen", { pfad });
/** Öffnet den Dateidialog für die 4K-Fassung eines Videos. Liefert, ob eine gewählt wurde. */
export const waehleVierk = (pfad: string) => invoke<boolean>("menue_vierk_waehlen", { pfad });
/** Legt die 4K-Fassung eines Videos in den Papierkorb. */
export const entferneLang = (pfad: string) => invoke<void>("menue_lang_entfernen", { pfad });
/** Öffnet den Ordnerdialog für die lange Fassung eines Videos. Liefert, ob einer gewählt wurde. */
export const waehleLang = (pfad: string) => invoke<boolean>("menue_lang_waehlen", { pfad });
/** Beim Spieler: lädt oder entfernt die lange Fassung eines Videos. Kehrt erst danach zurück. */
export const wuenscheLang = (video: string, an: boolean) => invoke<void>("spieler_langfassung", { video, an });
export const entferneVierk = (pfad: string) => invoke<void>("menue_vierk_entfernen", { pfad });
/** Ein Hintergrund in der Liste: Reihenfolge, an oder aus, Markierung. */
export interface Hintergrundeintrag {
  datei: string;
  an: boolean;
  markierung: string;
  spieler?: boolean;
}
/** Übernimmt Reihenfolge, an und aus und die Markierungen der Hintergründe. */
export const ordneMenueHintergruende = (liste: Hintergrundeintrag[]) => invoke<MenueAntwort>("menue_hintergruende_ordnen", { liste });
/** Speichert die Effekte zu einem Hintergrundbild. Liefert, was nun in der Datei steht. */
export const speichereEffekte = (pfad: string, effekte: Effekt[]) => invoke<Effekt[]>("effekte_speichern", { pfad, effekte });
export const ladeSitzung = () => invoke<Sitzung | null>("sitzung");
export const speichereSitzung = (sitzung: Sitzung) => invoke<void>("sitzung_speichern", { sitzung });
let medienrunde = 0;
/** Nach An- und Abmelden gelten neue Adressen, damit kein Bild von vorher hängen bleibt. */
export const neueMedienrunde = () => void medienrunde++;
/** Adresse, unter der das Fenster ein Bild, Video oder Musikstück aus dem
    Datenordner laden darf. Der Kern entschlüsselt es dabei, falls nötig. */
/** Die Adresse einer Datei im Datenordner. Mit `klein` kommt ein Bild verkleinert (längste Kante in Pixeln, aufgerundet auf 240, 480 oder 960). */
export const dateiUrl = (pfad: string, klein?: number) => `${convertFileSrc(pfad, "medien")}?r=${medienrunde}${klein ? `&klein=${klein}` : ""}`;

// ---------- Updates ----------

/** Eine neuere Version, die sich einspielen lässt. */
export interface Updateangebot {
  version: string;
  name: string;
  /** Was sich geändert hat, als einfacher Text. */
  notizen: string;
  /** Die Seite der Version auf GitHub. */
  seite: string;
  /** Größe der .exe in Byte. */
  groesse: number;
  veroeffentlicht: string | null;
}

export interface Updatestand {
  /** Die Version, die gerade läuft. */
  version: string;
  /** Ob die App beim Start selbst nachsieht. */
  beim_start: boolean;
  /** Wann zuletzt nachgesehen wurde, seit dem Start der App. */
  geprueft: string | null;
  angebot: Updateangebot | null;
  /** Warum das letzte Nachsehen nicht geklappt hat. */
  fehler: string | null;
  prueft: boolean;
  /** Wahr, solange ein Update geladen und eingespielt wird. */
  laeuft: boolean;
  /** Falsch, wenn sich diese Fassung der App nicht selbst austauschen kann. */
  moeglich: boolean;
  /** Wahr, wenn dieser Start der erste nach einem Update ist. */
  eingespielt: boolean;
  /** Die Patch-Notes der laufenden Version, falls sie über ein Update kam. */
  neuigkeiten?: { version: string; name: string; notizen: string; veroeffentlicht: string | null } | null;
}

/** Fortschritt beim Einspielen eines Updates. */
export interface Updatelauf {
  phase: "sicherung" | "laden" | "austausch" | "";
  fertig: number;
  gesamt: number;
  laeuft: boolean;
  fehler: string | null;
  abgebrochen: boolean;
}

export const ladeUpdate = () => invoke<Updatestand>("update_stand");
/** Fragt GitHub nach der neuesten Version. */
export const pruefeUpdate = () => invoke<Updatestand>("update_pruefen");
export const stelleUpdateEin = (beimStart: boolean) => invoke<Updatestand>("update_einstellen", { beimStart });
/** Sichert, lädt die neue Version, tauscht die .exe aus und startet neu. */
export const spieleUpdateEin = () => invoke<void>("update_einspielen");
export const brecheUpdateAb = () => invoke<void>("update_abbrechen");

// ---------- Einspielen aus einer Datei ----------

/** Was in einer Datei zum Einspielen steckt. */
export interface Einspielvorschau {
  datei: string;
  art: "export" | "sicherung";
  erstellt: string | null;
  dateien: number;
  /** Größe aller Dateien, ausgepackt, in Byte. */
  umfang: number;
  verschluesselt: boolean;
  /** Wahr, wenn danach der Admin-Schutz der Datei gilt. */
  bringt_schutz: boolean;
  /** Wahr, wenn die Datei zu einem anderen Admin-Schutz gehört. Dann geht es nicht. */
  fremder_schutz: boolean;
  /** Bei einer Sicherung: Bilder, Musik und Videos, die dazugehören, und wie viele davon fehlen. */
  medien: number;
  medien_fehlen: number;
  /** Wahr, wenn hier schon Daten liegen, die ersetzt werden. */
  ersetzt_daten: boolean;
  /** Kennzeichnet genau diese Datei; das Einspielen prüft ihn. */
  fingerabdruck?: string;
}

export interface Einspielfortschritt {
  phase: "pruefen" | "sichern" | "entpacken" | "";
  fertig: number;
  gesamt: number;
  laeuft: boolean;
  fehler: string | null;
  abgebrochen: boolean;
}

/** Was das letzte Einspielen getan hat. */
export interface Einspielergebnis {
  art: "export" | "sicherung";
  dateien: number;
  medien: number;
  medien_fehlen: number;
  /** Wo die Sicherung des Standes von vorher liegt. */
  vorher: string | null;
}

/** Öffnet den Dateidialog. Liefert null, wenn der Nutzer abbricht. Ändert nichts. */
export const waehleEinspieldatei = () => invoke<Einspielvorschau | null>("einspielen_waehlen");
/** Spielt die gewählte Datei ein. Danach beginnt die App frisch. */
export const starteEinspielen = (fingerabdruck?: string) => invoke<void>("einspielen_starten", { fingerabdruck: fingerabdruck ?? null });
export const brecheEinspielenAb = () => invoke<void>("einspielen_abbrechen");
/** Liefert einmal das Ergebnis des letzten Einspielens. */
export const holeEinspielergebnis = () => invoke<Einspielergebnis | null>("einspielen_ergebnis");

// ---------- Kanka-Import ----------

export interface Kankastand {
  /** Ob der Arbeitsbereich Kategorien hat. */
  aufbau: boolean;
  /** Ob die Zuordnung hinterlegt ist. */
  zuordnung: boolean;
  letzter_import: string | null;
  export: string | null;
  /** Artikel, die aus Kanka stammen. */
  artikel: number;
  /** Offene Punkte der Prüfliste. */
  offen: number;
  bericht: string | null;
}

export interface Kankazahlen {
  neu: number;
  unveraendert: number;
  zur_pruefung: number;
}

export interface Kankaergebnis {
  je_kategorie: Record<string, Kankazahlen>;
  neu: number;
  unveraendert: number;
  geaendert: number;
  entfernt: number;
  uebersprungen: number;
  bilder_kopiert: number;
  bilder_vorhanden: number;
  handarbeit: number;
  bericht: string;
}

export interface Kankafortschritt {
  bereich: string;
  phase: "sichern" | "lesen" | "umwandeln" | "bilder" | "schreiben" | "";
  fertig: number;
  gesamt: number;
  laeuft: boolean;
  fehler: string | null;
  abgebrochen: boolean;
  ergebnis: Kankaergebnis | null;
}

export interface Prueffall {
  kennung: string;
  titel: string;
  kategorie: string;
  /** In Kanka geändert oder entfernt. */
  art: "aenderung" | "entfernung";
  datei: string | null;
  /** Auch in der App geändert, seit er zuletzt aus Kanka kam. */
  hier_geaendert?: boolean;
  /** Was sich unterscheidet, etwa „Text“ oder „Felder“. */
  unterschiede?: string[];
}

/** Beide Fassungen für die Seite „Kanka-Abgleich“. `kanka` ist, was nach
    „Übernehmen“ in der Datei stünde, mit allem, was aus der App bleibt. */
export interface Kankaabgleich {
  fall: Prueffall;
  app: Ansicht | null;
  kanka: Ansicht | null;
}
/** Was nötig ist, um eine Entscheidung zurückzunehmen. Nur weiterreichen. */
export type Kankaruecknahme = Record<string, unknown>;

/** Der Umzugsnachweis: was aus dem Kanka-Export in der App angekommen ist. */
export interface Umzugsnachweis {
  export: string;
  erstellt: string;
  eintraege: number;
  vollstaendig: number;
  ohne_regel: number;
  luecken: { kennung: string; titel: string; kategorie: string; im_papierkorb: boolean; fehlt: string[] }[];
}

/** Ein Tausch, der nicht zu Ende kam (etwa nach einem Stromausfall). */
export interface OffenerTausch {
  id: string;
  verdraengt: number;
  ausstehend: number;
  fortsetzbar: boolean;
}
export const ladeOffeneTausche = () => invoke<OffenerTausch[]>("taeusche_offen");
export const loeseTausch = (tausch: string, zurueck: boolean) => invoke<OffenerTausch[]>("tausch_loesen", { tausch, zurueck });

export interface Kankavergleich {
  alt: string | null;
  neu: string | null;
}

export const ladeKankastand = (id: string) => invoke<Kankastand>("kanka_stand", { id });
/** Öffnet den Dateidialog. Liefert null, wenn der Nutzer abbricht. */
export const waehleKankaAufbau = (id: string) => invoke<Kankastand | null>("kanka_aufbau_waehlen", { id });
export const waehleKankaZuordnung = (id: string) => invoke<Kankastand | null>("kanka_zuordnung_waehlen", { id });
/** Lässt den Export-Ordner wählen und startet. Falsch, wenn keiner gewählt wurde. */
export const starteKankaImport = (id: string) => invoke<boolean>("kanka_import_starten", { id });
export const brecheKankaImportAb = () => invoke<void>("kanka_abbrechen");
export const ladePruefliste = (id: string) => invoke<Prueffall[]>("kanka_pruefliste", { id });
export const ladeKankavergleich = (id: string, kennung: string) => invoke<Kankavergleich>("kanka_vergleich", { id, kennung });
export const entscheidePrueffall = (id: string, kennung: string, uebernehmen: boolean) =>
  invoke<Prueffall[]>("kanka_entscheiden", { id, kennung, uebernehmen });
export const ladeKankabericht = (id: string) => invoke<string | null>("kanka_bericht", { id });
export const ladeKankaabgleich = (id: string, kennung: string) => invoke<Kankaabgleich>("kanka_abgleich", { id, kennung });
export const entscheideImAbgleich = (id: string, kennung: string, uebernehmen: boolean) =>
  invoke<{ liste: Prueffall[]; ruecknahme: Kankaruecknahme }>("kanka_abgleich_entscheiden", { id, kennung, uebernehmen });
export const nimmKankaZurueck = (id: string, ruecknahme: Kankaruecknahme) => invoke<Prueffall[]>("kanka_zuruecknehmen", { id, ruecknahme });
export const ladeUmzugsnachweis = (id: string) => invoke<Umzugsnachweis>("kanka_umzugsnachweis", { id });
export const speichereUmzugsnachweis = (id: string) => invoke<string | null>("kanka_umzugsnachweis_speichern", { id });

/** Markiert in zwei Fassungen die Zeilen, die es in der anderen nicht gibt. */
export function vergleicheZeilen(alt: string, neu: string): { alt: { text: string; anders: boolean }[]; neu: { text: string; anders: boolean }[] } {
  const a = alt.split(/\r?\n/);
  const n = neu.split(/\r?\n/);
  const inA = new Set(a);
  const inN = new Set(n);
  // Absatz-Marken und Zeitstempel sind keine inhaltlichen Unterschiede.
  const egal = (z: string) => z.startsWith("<!--^") || z.startsWith("geaendert:") || z.trim() === "";
  return {
    alt: a.map((text) => ({ text, anders: !egal(text) && !inN.has(text) })),
    neu: n.map((text) => ({ text, anders: !egal(text) && !inA.has(text) })),
  };
}

// ---------- Wiki lesen ----------

export type Sortierung = "name" | "name_absteigend" | "geaendert" | "beginn";
export interface Zufallsquelle {
  kategorie: string;
  unter?: string | null;
  /** Eigene Überschrift des Platzes. */
  frage?: string | null;
}
/** Steht unter `einstellungen.wiki` eines Arbeitsbereichs. */
export interface Wikieinstellungen {
  schriftgrad: number;
  je_seite: number;
  sortierung: Sortierung;
  ausgeblendet: string[];
  unterkategorien: boolean;
  zufall: Zufallsquelle[];
  /** Kalender, dessen Name an Daten nicht eigens dasteht; leer heißt: der meistgenutzte. */
  standardkalender?: string | null;
  /** In welchem Kalender Daten erscheinen; leer: im Kalender des Artikels. */
  anzeigekalender?: string | null;
  /** Der heutige Tag der Welt im Standardkalender, für das Alter. */
  gegenwart?: string | number | null;
  initialen: boolean;
  /** Das Spiel „Kaiserle“ (0.4.6). */
  raetsel?: boolean;
  /** Ob der Lesemodus Bild und Steckbrief trotzdem zeigt. */
  steckbrief_im_lesemodus?: boolean;
  allgemein_offen: boolean;
  /** Aufgeklappte Kategorien in der Seitenleiste. */
  offen: string[];
  /** Gemerkte Suchen mit Filtern (C-03), in der Seitenleiste. */
  suchen?: GemerkteSuche[];
  /** Artikelpaare „a+b“, die kein Doppel sind (0.4.3). */
  keine_doppel?: string[];
}
/** Eine gemerkte Suche: Name, Suchtext und Filter. */
export interface GemerkteSuche {
  name: string;
  anfrage: Suchanfrage;
  alle_bereiche: boolean;
}

export const WIKI_VORGABEN: Wikieinstellungen = {
  schriftgrad: 100,
  je_seite: 15,
  sortierung: "name",
  ausgeblendet: [],
  unterkategorien: true,
  zufall: [],
  standardkalender: null,
  anzeigekalender: null,
  gegenwart: null,
  initialen: true,
  raetsel: true,
  steckbrief_im_lesemodus: false,
  allgemein_offen: false,
  offen: [],
};
export interface Bildmitte {
  x: number;
  y: number;
  /** Wie nah der Ausschnitt ist, 1 bis 4 (0.4.8). Fehlt er, wie bisher. */
  zoom?: number;
}
export interface Bezug {
  kennung: string;
  titel: string;
  nur_spielleitung: boolean;
}
/** Ein Artikel in einer Liste oder Kachel. */
export interface Kurz {
  kennung: string;
  titel: string;
  typ: string;
  unter: string | null;
  bild: string | null;
  bildmitte: Bildmitte | null;
  stand: string | null;
  /** Noch kein Spieler sieht ihn, auch keiner mit Freigabe (0.5.8). */
  verschlossen?: boolean;
  /** Welche einzelnen Spieler und Gruppen ihn sehen (0.6.3). */
  freigabe?: Freigabe;
  nur_spielleitung: boolean;
  teils_geheim: boolean;
  geaendert: string;
  beginn: string | null;
  ende: string | null;
  untereintraege: number;
  /** Ein Lebewesen mit Status „tot“ oder Todesdatum. */
  tot?: boolean;
  /** Gibt es den Artikel im gewählten Weltjahr nicht: „gegründet 1260 n.d.g.K“. */
  zeithinweis?: string | null;
  /** Kleines Zeichen im Bild, etwa für „aufgelöst“ (0.4.2). */
  zeichen?: { zeichen: Kachelzeichen; text: string };
}

/** Zeichen auf Kacheln, wie in `aufbau.toml` unter `zeichen`. */
export type Kachelzeichen = "aufgeloest" | "zerstoert" | "ausgeloescht" | "verschollen" | "vergangenheit";
export const KACHELZEICHEN: { wert: Kachelzeichen; anzeige: string }[] = [
  { wert: "aufgeloest", anzeige: "Aufgelöst" },
  { wert: "zerstoert", anzeige: "Zerstört" },
  { wert: "ausgeloescht", anzeige: "Ausgelöscht" },
  { wert: "verschollen", anzeige: "Verschollen" },
  { wert: "vergangenheit", anzeige: "Vergangenheit" },
];
/** Das geltende Zeichen eines Werts, wie `Felddef::zeichen_fuer` im Kern. */
export function zeichenFuer(feld: Felddef, wert: string): Kachelzeichen | null {
  const form = (t: string) => t.trim().toLowerCase();
  const eigenes = Object.entries(feld.zeichen ?? {}).find(([w]) => form(w) === form(wert));
  if (eigenes) return KACHELZEICHEN.find((k) => k.wert === eigenes[1])?.wert ?? null;
  return feld.kennung === "status" ? (KACHELZEICHEN.find((k) => form(k.anzeige) === form(wert))?.wert ?? null) : null;
}
export interface Kategorieinfo {
  kennung: string;
  name: string;
  anzahl: number;
  ohne_unter: number;
  ausgeblendet: boolean;
  unter: { name: string; anzahl: number; symbol?: string | null }[];
  /** Gewähltes Symbol; fehlt es, gilt das zum Namen passende. */
  symbol?: string | null;
}
export interface Uebersicht {
  kategorien: Kategorieinfo[];
  ohne_kategorie: number;
  gesamt: number;
  staende: { name: string; anzahl: number }[];
  unlesbar: number;
  kalender: Bezug[];
  standardkalender: string | null;
}
/** Was in der Filterleiste gewählt ist (0.4.2). Alles muss zugleich gelten. */
export interface Merkmale {
  stand?: string | null;
  bild?: boolean | null;
  datum?: boolean | null;
  /** Feld → Wert, bei Verweisen die Kennung des Ziels. */
  felder?: Record<string, string>;
}
export const merkmaleLeer = (m: Merkmale | undefined) => !m || (m.stand == null && m.bild == null && m.datum == null && Object.keys(m.felder ?? {}).length === 0);

/** Was die Filterleiste anbietet, mit Anzahlen. */
export interface Listenfilter {
  felder: { kennung: string; name: string; werte: Filterwert[] }[];
  staende: Filterwert[];
  mit_bild: number;
  ohne_bild: number;
  mit_datum: number;
  ohne_datum: number;
}
export interface Listenanfrage {
  kategorie: string;
  unter?: string | null;
  merkmale?: Merkmale;
  sortierung?: Sortierung;
  seite?: number;
  je_seite?: number;
}
export interface Kachel {
  artikel: Kurz;
  gehoert_zu: Bezug | null;
  kinder: Kachel[];
}
export interface Liste {
  kacheln: Kachel[];
  gesamt: number;
  artikel: number;
  seite: number;
  seiten: number;
  filter?: Listenfilter;
}
export interface Zufallskarte {
  quelle: string;
  frage: string | null;
  artikel: Kurz | null;
  anriss: string;
}
/** Ein Absatz in der Leseansicht. */
export interface Absatzanzeige {
  id: string | null;
  html: string;
  nur_spielleitung: boolean;
  /** Hier beginnt ein Beitrag, der sich einklappen lässt. */
  beitrag?: boolean;
  ueberschrift: Ueberschrift | null;
  liste?: Listenergebnis | null;
  /** Passt nicht zum gewählten Weltjahr (dann blass), mit seiner Zeit. */
  ausser_zeit?: string | null;
}
export interface Ueberschrift {
  ebene: number;
  text: string;
  anker: string;
}
export interface Feldwert {
  text: string;
  verweis: Bezug | null;
  fehlt: boolean;
  rolle: string | null;
  zeit: string | null;
  nur_spielleitung: boolean;
  /** Der Tag in der Welt, nach dem Listen den Wert ordnen. */
  tag?: number | null;
  /** Passt nicht zum gewählten Weltjahr (dann blass). */
  ausser_zeit?: boolean;
  /** Eine Mitgliedschaft, die vorbei ist (0.4.8). */
  ehemalig?: boolean;
}
export interface Knoten {
  artikel: Kurz;
  gruppe: string;
  kinder: Knoten[];
}
/** Alles, was die Leseansicht eines Artikels braucht. Das HTML ist sicher. */
export interface Erwaehnung {
  kennung: string;
  titel: string;
  kategorie: string | null;
  unter: string | null;
  nur_spielleitung: boolean;
  /** Der gezeigte Artikel verweist auch selbst auf diesen. */
  gegenseitig: boolean;
}

/** Ein Datum in einem Kalender, mit allem, was er dazu weiß. */
export interface Umrechnung {
  kalender: string;
  kennung: string | null;
  text: string;
  wochentag: string | null;
  jahreszeit: string | null;
  jahresname: string | null;
  /** „Tierkreis: Jahr des Drachen“. */
  rhythmen: string[];
}
/** „Geboren 3. Demes 788 n.d.g.K im Jahr des Drachen“. */
export interface Zeitzeile {
  art: string;
  text: string;
  kalender: string | null;
  rhythmus?: string | null;
  /** Dasselbe Datum in allen Kalendern, der eigene zuerst. */
  umrechnung?: Umrechnung[];
  /** Die Monde, die an diesem Tag voll waren. */
  vollmonde?: Mondzeichen[];
}
/** Ein Mond, wie er an einem Tag erscheint. */
export interface Mondzeichen {
  name: string;
  farbe: string | null;
  nur_spielleitung: boolean;
  /** Pfad des Mondbildes, falls es eins gibt. */
  bild?: string | null;
}
export interface Alter {
  jahre: number;
  beim_tod: boolean;
  ungefaehr: boolean;
  /** Mit Zeitfilter: das Weltjahr, für das das Alter gilt. */
  im_jahr?: string | null;
}

export interface Ansicht {
  kennung: string;
  titel: string;
  typ: string;
  kategorie: string | null;
  unter: string | null;
  stand: string | null;
  nur_spielleitung: boolean;
  bild: string | null;
  /** Breite und Höhe des Bildes. Fehlt, wenn es sich nicht lesen lässt. */
  /** Noch kein Spieler sieht ihn (0.5.8). */
  verschlossen?: boolean;
  freigabe?: Freigabe;
  bildmass?: [number, number] | null;
  bildmitte: Bildmitte | null;
  kopfbild: string | null;
  tags: string[];
  /** Schlagworte für die Suche (vom Skript oder von Hand). */
  schlagworte?: string[];
  /** Weitere Namen des Artikels. */
  namen?: string[];
  /** Kennungen von Artikeln, die in diesem aufgegangen sind (0.4.3). */
  frueher?: string[];
  pfad: Bezug[];
  zeit: Zeitzeile[];
  felder: { kennung: string; name: string; werte: Feldwert[] }[];
  beziehungen: { art: string; name: string | null; ziel: Bezug; zeit: string | null; nur_spielleitung: boolean; ausser_zeit?: boolean }[];
  /** Gibt es den Artikel im gewählten Weltjahr nicht: „gegründet 1260 n.d.g.K“. */
  zeithinweis?: string | null;
  /** Gilt in jedem Weltjahr. */
  zeitlos?: boolean;
  absaetze: Absatzanzeige[];
  inhalt: Ueberschrift[];
  untereintraege: { name: string; eintraege: Knoten[] }[];
  karten: { kennung: string; titel: string; bild: string | null; nur_spielleitung: boolean }[];
  /** Wer im Text auf diesen Artikel verweist, wichtigste zuerst. */
  erwaehnungen: Erwaehnung[];
  /** Familien und Organisationen: wer über ein Feld dazugehört. */
  mitglieder?: Mitglied[] | null;
  /** Ist selbst ein Stammbaum. */
  ist_stammbaum?: boolean;
  /** Ist selbst ein Historikbaum. */
  ist_historik?: boolean;
  /** Ist selbst ein Kalender. */
  ist_kalender?: boolean;
  /** Wann sich zuletzt am Inhalt etwas geändert hat, das der Betrachter sehen darf. */
  inhalt_geaendert?: string;
  /** Bei Lebewesen: Alter heute oder beim Tod. */
  alter?: Alter | null;
  /** Stammbäume, in denen der Artikel steht oder deren Familie er ist. */
  stammbaeume?: Bezug[];
  erstellt: string;
  geaendert: string;
}

export const ladeWikiuebersicht = (id: string) => invoke<Uebersicht>("wiki_uebersicht", { id });
export const ladeWikiliste = (id: string, anfrage: Listenanfrage) => invoke<Liste>("wiki_liste", { id, anfrage });
export const ladeArtikelansicht = (id: string, kennung: string) => invoke<Ansicht>("wiki_artikel", { id, kennung });

/** Was oben im Wiki als Weltjahr gewählt ist (Zeitfilter). Gilt für die ganze App. */
export interface Weltwahl {
  /** Das Weltjahr wie eingetippt; ohne ist der Filter aus („Gegenwart“). */
  text: string | null;
  /** Unpassende Absätze, Felder und Beziehungen blass zeigen statt ausblenden. */
  blass: boolean;
  /** Artikel, die es im Weltjahr nicht gibt, aus Listen und Suche nehmen. */
  ausblenden: boolean;
}
export interface Weltjahr {
  wahl: Weltwahl;
  /** Die Wahl in diesem Wiki gelesen; fehlt sie, ist der Filter hier aus. */
  zeit: { anfang: number; ende: number; text: string; blass: boolean; ausblenden: boolean } | null;
  /** Die Gegenwart in Worten, etwa „22. Mew 1252 n.d.g.K“. */
  gegenwart: string | null;
}
export const ladeWeltjahr = (id: string) => invoke<Weltjahr>("weltjahr", { id });
export const setzeWeltjahr = (id: string, wahl: Weltwahl) => invoke<Weltjahr>("weltjahr_setzen", { id, wahl });
/** Zuletzt geänderte Artikel ab Stelle `ab`; höchstens bis zum 500. */
/** Speichert eine Kopie eines Bildes an einem Ort nach Wahl. Liefert null, wenn der Nutzer abbricht. */
export const sichereBild = (id: string, pfad: string) => invoke<string | null>("wiki_bild_sichern", { id, pfad });
export const ladeKinder = (id: string, kennung: string) => invoke<Kurz[]>("wiki_kinder", { id, kennung });
export const ladeZuletzt = (id: string, ab: number, anzahl: number) => invoke<Kurz[]>("wiki_zuletzt", { id, ab, anzahl });
export const ladeZufall = (id: string, anzahl: number) => invoke<Zufallskarte[]>("wiki_zufall", { id, anzahl });
export type Suchumfang = "nur_titel" | "titel_und_text" | "mit_notizen";
export type Sichtfilter = "alle" | "offen" | "geheim";

export interface Suchanfrage {
  text: string;
  umfang: Suchumfang;
  kategorie: string | null;
  unter: string | null;
  tags: string[];
  sicht: Sichtfilter;
  feld: string | null;
  wert: string | null;
  ab: number;
  anzahl: number;
  /** Weitere Filter aus der Filterleiste einer Kategorie. */
  merkmale?: Merkmale;
}

export const LEERE_SUCHE: Suchanfrage = { text: "", umfang: "titel_und_text", kategorie: null, unter: null, tags: [], sicht: "alle", feld: null, wert: null, ab: 0, anzahl: 25 };

export interface Suchtreffer {
  bereich: string;
  bereichsname: string;
  artikel: Kurz;
  kategorie: string | null;
  /** Das Gesuchte steht im Titel. */
  im_titel: boolean;
  /** Sicheres HTML aus dem Kern, Fundwörter in <mark>. */
  ausschnitt: string | null;
  ausschnitt_geheim: boolean;
}

export interface Filterwert {
  wert: string;
  text: string;
  anzahl: number;
}

export interface Suchfilter {
  tags: Filterwert[];
  felder: { kennung: string; name: string; werte: Filterwert[] }[];
}

export const sucheImWiki = (id: string, anfrage: Suchanfrage, alleBereiche = false) =>
  invoke<{ treffer: Suchtreffer[]; gesamt: number }>("wiki_suche", { id, anfrage, alleBereiche });
export const ladeSuchfilter = (id: string, kategorie: string | null) => invoke<Suchfilter>("wiki_suchfilter", { id, kategorie });

/** Öffnet eine Webseite oder E-Mail-Adresse im Standard-Programm des PCs. */
export const oeffneAdresse = (adresse: string) => invoke<void>("oeffne_adresse", { adresse });
export const ladeBilderliste = (id: string) => invoke<Kurz[]>("wiki_bilder", { id });
export const speichereWikieinstellungen = (id: string, einstellungen: Wikieinstellungen) =>
  invoke<Wikieinstellungen>("wiki_einstellungen_speichern", { id, einstellungen });
export const setzeBildmitte = (id: string, kennung: string, mitte: Bildmitte | null) => invoke<void>("wiki_bildmitte", { id, kennung, mitte });

// ---------- Schreiben ----------

/** Ein Wert eines Feldes im Kopf-Formular. */
export interface Werteingabe {
  wert: string;
  rolle: string | null;
  von: string | null;
  bis: string | null;
  /** Eine Mitgliedschaft, die vorbei ist (0.4.8). */
  ehemalig?: boolean;
  nur_spielleitung: boolean;
  /** Wer den geheimen Wert trotzdem sieht (Schritt 9). */
  freigabe?: Freigabe | null;
}

export interface Feldeingabe {
  kennung: string;
  werte: Werteingabe[];
}

/** Ein Absatz im Editor. Neue Absätze haben noch keine ID. */
export interface Absatzeingabe {
  id: string | null;
  text: string;
  nur_spielleitung: boolean;
  /** Wer den geheimen Absatz trotzdem sieht (Schritt 9). */
  freigabe?: Freigabe | null;
  /** Hier beginnt ein Beitrag. */
  beitrag?: boolean;
}

/** Ein Artikel so, wie ihn der Editor bearbeitet. */
export interface Entwurf {
  kennung: string;
  /** Fingerabdruck des Dateiinhalts beim Lesen, gegen Überschreiben. */
  basis: string;
  titel: string;
  typ: string;
  unter: string | null;
  uebergeordnet: string | null;
  nur_spielleitung: boolean;
  /** Wer den geheimen Artikel trotzdem sieht (Schritt 9). */
  freigabe?: Freigabe | null;
  stand: string | null;
  tags: string[];
  /** Weitere Namen (Beiname, Kurzform), die Suche und Auto-Verlinkung erkennen. */
  weitere_namen?: string[];
  schlagworte?: string[];
  /** Festgeschriebene Schlagworte überschreibt das Skript nicht. */
  schlagworte_fest?: boolean;
  /** Ein durchgehender Block statt einzelner Absätze (0.6.5). */
  fliesstext?: boolean;
  /** Familien und Organisationen: die Mitglieder unten nicht zeigen. */
  mitglieder_verbergen?: boolean;
  /** Gilt in jedem Weltjahr. */
  zeitlos?: boolean;
  bild: string | null;
  /** Der Bildausschnitt; gespeichert wird er nur mit `bildmitte_neu`. */
  bildmitte?: Bildmitte | null;
  bildmitte_neu?: boolean;
  /** Beginn und Ende wie eingetippt, etwa „3.7.200 v.d.g.K“. */
  von: string | null;
  bis: string | null;
  kalender: string | null;
  felder: Feldeingabe[];
  absaetze: Absatzeingabe[];
  /** Der ganze Text aus der Quelltext-Ansicht; ersetzt dann die Absätze. */
  quelltext: string | null;
  /** Texte, die seit dem Öffnen geheim waren; nur mit `quelltext`. */
  geheime_texte?: string[];
  /** Die Absätze, aus denen der Quelltext entstand; nur mit `quelltext`. */
  vor_quelltext?: Absatzeingabe[] | null;
  karten: string[];
  /** Titel der Artikel, auf die der Entwurf zeigt, nach Kennung. Nur zur Anzeige. */
  namen: Record<string, string>;
}

/** Ein Feld im Kopf-Formular, mit den Werten, die es schon gibt. */
export interface Formularfeld {
  kennung: string;
  name: string;
  art: Feldart;
  optionen: string[];
  ziel: string[];
  mehrfach: boolean;
  mit_zeit: boolean;
  mit_rolle: boolean;
  geheim: boolean;
  vorschlaege: Filterwert[];
}

export interface Formular {
  felder: Formularfeld[];
  /** Die Bearbeitungsstände aus dem Aufbau, der neueste zuletzt. */
  staende: string[];
}

export interface Gespeichert {
  kennung: string;
  basis: string;
  verschoben: boolean;
  /** Je Absatz des Entwurfs seine ID nach dem Speichern. */
  ids: (string | null)[];
  /** Die Texte der Absätze, die nur für die Spielleitung sind. */
  geheime_texte?: string[];
  /** Die Schlagworte nach dem Speichern. */
  schlagworte?: string[];
}

// ---------- Auto-Verlinkung und Schlagworte ----------

export interface Vorschlag {
  nr: number;
  absatz: number;
  /** Stelle im Absatz, in Bytes (UTF-8). */
  start: number;
  ende: number;
  text: string;
  /** Mehrere, wenn Artikel gleich heißen. */
  ziele: Kurz[];
}
export interface Vorschlaege {
  vorschlaege: Vorschlag[];
  /** Darstellung der Absätze mit markierten Namen, nach Absatznummer. */
  html: Record<string, string>;
}
export interface Umleitung {
  name: string;
  ziel: string;
}
export interface Verlinkung {
  ausnahmen?: string[];
  umleitung?: Umleitung[];
  /** Nur beim Lesen: die Titel der Ziele der Umschreibliste. */
  titel?: Record<string, string>;
}
export interface Stelle {
  artikel: Kurz;
  absatz: number;
  start: number;
  ende: number;
  text: string;
  ausschnitt: string;
  geheim: boolean;
}
export interface Erwaehnungen {
  name: string;
  ziele: Kurz[];
  stellen: Stelle[];
}
export interface Setzung {
  artikel: string;
  absatz: number;
  start: number;
  ende: number;
  text: string;
  ziel: string;
}

export const ladeVorschlaege = (id: string, kennung: string | null, absaetze: string[]) => invoke<Vorschlaege>("wiki_vorschlaege", { id, kennung, absaetze });
// ---------- Stammbäume ----------

export interface Baumperson {
  id: string;
  /** Nur bei Platzhaltern. */
  name?: string | null;
  /** Der Rahmen eines Platzhalters, der einmal ein Artikel war. */
  rahmen?: string | null;
  x: number;
  y: number;
}
export interface Baumlinie {
  von: string;
  art: string;
  nach: string;
  name?: string | null;
  sicht?: unknown;
}
/** Ein Stammbaum, wie er gespeichert ist. */
export interface Stammbaum {
  rahmen: string;
  /** Das Familienoberhaupt: Bei ihm steht der Baum beim Öffnen in der Mitte (Schritt 9). */
  oberhaupt?: string | null;
  familie?: string | null;
  personen?: Baumperson[];
  linien?: Baumlinie[];
  /** Die Wappen der Häuser an den Personen sind ausgeblendet. */
  wappen_aus?: boolean;
  /** Die Namen an den Linien sind ausgeblendet. */
  namen_aus?: boolean;
  /** Schriftgröße der Namen in Prozent; fehlt sie, gilt 100. */
  textgroesse?: number | null;
  /** Beim Ziehen rasten Personen nicht ein. */
  einrasten_aus?: boolean;
  /** Verweis-Pfeile: Hier geht die Linie in einem anderen Baum weiter. */
  weiter?: Baumverweis[];
  start?: Startansicht | null;
}
/** Womit sich ein Baum öffnet (0.4.5). Stammbaum: Mitte der Ansicht, zoom 1 = 100 %. Historikbaum: Tag in der Mitte, oberste Reihe, Bildpunkte je Jahr. */
export interface Startansicht {
  x: number;
  y: number;
  zoom: number;
}
export interface Baumverweis {
  personen: string[];
  baum: string;
}
/** Ein Verweis-Pfeil, wie ihn die Ansicht zeigt. */
export interface Baumpfeil {
  personen: string[];
  baum: string;
  titel: string;
  wappen: string | null;
  /** Der Zielbaum ist gelöscht. */
  fehlt: boolean;
}
export interface Baumknoten {
  id: string;
  titel: string;
  platzhalter: boolean;
  artikel: Kurz | null;
  rahmen: string;
  eigener_rahmen: string | null;
  x: number;
  y: number;
  symbole: { feld: string; kennung: string; titel: string; bild: string | null }[];
  /** Das Haus der Person mit seinem Wappen; bei Eingeheirateten das Geburtshaus. */
  haus?: { feld: string; kennung: string; titel: string; bild: string | null } | null;
  /** Der Artikel liegt im Papierkorb: Die Karte steht blass da. */
  im_papierkorb?: boolean;
}
/** `nach` ist für `von` die `art`; bei Eltern-Linien ist `nach` der Elternteil. */
export interface Baumverbindung {
  von: string;
  art: string;
  artname: string;
  nach: string;
  name: string | null;
  eltern: boolean;
  nur_spielleitung: boolean;
  /** Wer die geheime Linie trotzdem sieht (Schritt 9). */
  freigabe?: Freigabe | null;
  im_baum: boolean;
  /** Der Zeitraum der Beziehung, nur für die Spielleitung. */
  zeit?: Linienzeit | null;
}
/** Der Zeitraum einer Beziehung, wie er in der Datei steht. */
export interface Linienzeit {
  von?: string | number | null;
  bis?: string | number | null;
  kalender?: string | null;
}
export interface Linienart {
  kennung: string;
  name: string;
  gegenstueck: string | null;
  frei: boolean;
  eltern: boolean;
}
export interface Baumansicht {
  kennung: string;
  titel: string;
  roh: Stammbaum;
  familie: Bezug | null;
  /** Das Wappen der Familie, groß über dem Baum. */
  wappen?: string | null;
  personen: Baumknoten[];
  linien: Baumverbindung[];
  arten: Linienart[];
  verweise?: Baumpfeil[];
  /** Alle übrigen Stammbäume, als Ziele für einen Verweis-Pfeil. */
  baeume?: { kennung: string; titel: string; familie: string | null }[];
}

// ---------- Historikbäume (Schritt 6) ----------

/** Eine Zeile im Historikbaum, wie sie gespeichert ist. Zeiten sind durchgezählte Tage. */
export interface Historikzeile {
  id: string;
  artikel?: string | null;
  name?: string | null;
  unter?: string | null;
  farbe?: string | null;
  von?: number | null;
  bis?: number | null;
  eintraege?: string[];
  /** Die Reihe von oben; fehlt sie, gilt die Reihenfolge der Zeilen. */
  reihe?: number | null;
  sicht?: unknown;
}
export interface Historikbaum {
  zeilen?: Historikzeile[];
  lebensdaten_aus?: boolean;
  einrasten_aus?: boolean;
  kalender?: string | null;
  /** Erster und letzter Tag des Zeitstrahls. */
  anfang?: number | null;
  ende?: number | null;
  start?: Startansicht | null;
}
export interface Historikmarke {
  kennung: string;
  titel: string;
  art: "krieg" | "ereignis" | "geburt" | "tod";
  tag: number;
  bis: number | null;
  text: string;
  bild: string | null;
  bildmitte: Bildmitte | null;
}
export interface Historikbalken {
  id: string;
  ebene: number;
  unter: string | null;
  titel: string;
  artikel: Kurz | null;
  farbe: string | null;
  von: number | null;
  bis: number | null;
  offen: boolean;
  zeit_text: string;
  artikel_von: number | null;
  artikel_bis: number | null;
  marken: Historikmarke[];
  /** Alle weiteren Artikel, auch die ohne Zeit. */
  eintraege: Bezug[];
  reihe: number;
  fehlt: boolean;
  nur_spielleitung: boolean;
}
export interface Historikansicht {
  kennung: string;
  titel: string;
  roh: Historikbaum;
  kalender: Bezug | null;
  jahreslaenge: number;
  zeilen: Historikbalken[];
  jahre: { tag: number; jahr: number; text: string }[];
  gegenwart: number | null;
  von: number;
  bis: number;
  anfang_text: string | null;
  ende_text: string | null;
}
export const ladeHistorikbaum = (id: string, kennung: string) => invoke<Historikansicht>("wiki_historikbaum", { id, kennung });
export const speichereHistorikbaum = (id: string, kennung: string, baum: Historikbaum) => invoke<void>("wiki_historikbaum_speichern", { id, kennung, baum });
export const legeHistorikbaumAn = (id: string, titel: string) => invoke<string>("wiki_historikbaum_anlegen", { id, titel });
/** Sorgt für die Unter-Kategorie „Historikbäume“; liefert Kategorie und Unter-Kategorie. */
export const historikOrt = (id: string) => invoke<[string, string] | null>("wiki_historik_ort", { id });
/** Eine neue Zeile für einen Artikel, mit seiner Zeit. Schreibt nichts. */
export const neueHistorikzeile = (id: string, artikel: string) => invoke<Historikzeile>("wiki_historikzeile", { id, artikel });
/** Gibt einem Artikel die Zeit eines Balkens; liefert die alte Zeit (für Rückgängig). */
export const setzeArtikelzeitAusTagen = (id: string, kennung: string, von: number | null, bis: number | null) =>
  invoke<unknown>("wiki_artikelzeit_aus_tagen", { id, kennung, von, bis });
/** Liest „1205“ oder „3. Demes 788“ zu erstem und letztem Tag. */
export const historikTage = (id: string, kalender: string | null, text: string) => invoke<[number, number]>("wiki_historik_tage", { id, kalender, text });
export const setzeArtikelzeit = (id: string, kennung: string, zeit: unknown) => invoke<void>("wiki_artikelzeit_setzen", { id, kennung, zeit });
/** Jemand, auf den eine Person in der Familien-Datei verweist: ein Artikel oder nur ein Name (dann ein Platzhalter im Baum). */
export interface Bezugsperson {
  kennung: string | null;
  name: string;
}
export interface Familienperson {
  kennung: string;
  titel: string;
  name: string;
  name_passt: boolean;
  familie: string;
  eltern: Bezugsperson[];
  ehepartner: Bezugsperson[];
  adoptiv_eltern: Bezugsperson[];
  sicher: boolean;
  begruendung: string;
}
export interface Baumplan {
  familie: string;
  artikel: string | null;
  vorhanden: string | null;
  personen: number;
  platzhalter: number;
}
export interface Familienplan {
  personen: Familienperson[];
  ohne_artikel: [number, string][];
  fehlerhaft: string[];
  doppelt: number[];
  baeume: Baumplan[];
  neue_linien: number;
}
/** Was das Einlesen der Familien getan hat, zum Zurücknehmen. */
export interface Familienprotokoll {
  linien: [string, unknown][];
  neue_baeume: string[];
  ergaenzt: [string, Stammbaum][];
}
/** Öffnet den Dateidialog für eine Familien-Datei. Liefert null, wenn der Nutzer abbricht. Ändert nichts. */
export const pruefeFamilien = (id: string) => invoke<Familienplan | null>("wiki_familien_pruefen", { id });
export const uebernimmFamilien = (id: string, personen: Familienperson[]) => invoke<Familienprotokoll>("wiki_familien_uebernehmen", { id, personen });
export const nimmFamilienZurueck = (id: string, protokoll: Familienprotokoll) => invoke<number>("wiki_familien_zuruecknehmen", { id, protokoll });
export const ladeStammbaum = (id: string, kennung: string) => invoke<Baumansicht>("wiki_stammbaum", { id, kennung });
export const speichereStammbaum = (id: string, kennung: string, baum: Stammbaum) => invoke<void>("wiki_stammbaum_speichern", { id, kennung, baum });
export const legeStammbaumAn = (id: string, titel: string, rahmen: string, familie: string | null) => invoke<string>("wiki_stammbaum_anlegen", { id, titel, rahmen, familie });
export const knuepfeLinie = (id: string, baum: string, von: string, art: string, nach: string, name: string | null, geheim: boolean, freigabe: Freigabe | null = null) =>
  invoke<void>("wiki_linie_knuepfen", { id, baum, von, art, nach, name, geheim, freigabe });
/** Knüpft eine Linie, die es noch nicht gibt. Steht sie schon da, bleibt sie, wie sie ist, und es kommt ein Fehler. */
export const knuepfeNeueLinie = (
  id: string,
  baum: string,
  von: string,
  art: string,
  nach: string,
  name: string | null,
  geheim: boolean,
  freigabe: Freigabe | null = null,
  zeit: Linienzeit | null = null,
) => invoke<void>("wiki_linie_neu_knuepfen", { id, baum, von, art, nach, name, geheim, freigabe, zeit });
export const loeseLinie = (id: string, baum: string, von: string, art: string, nach: string, name: string | null) =>
  invoke<boolean | null>("wiki_linie_loesen", { id, baum, von, art, nach, name });
export const setzeRahmen = (id: string, kennung: string, rahmen: string | null) => invoke<void>("wiki_rahmen_setzen", { id, kennung, rahmen });
export const wandlePlatzhalter = (id: string, baum: string, platz: string, typ: string, unter: string | null) =>
  invoke<string>("wiki_platzhalter_umwandeln", { id, baum, platz, typ, unter });
/** Speichert ein PNG (Base64) an einem Ort nach Wahl; liefert den Pfad oder null. */
export const speichereBild = (name: string, daten: string) => invoke<string | null>("bild_speichern", { name, daten });

// ---------- Präsentationen ----------

export type Dateiart = "pptx" | "pdf";
/** Ein Verweis auf einen Artikel, gesetzt per Klick auf eine Folie (Folie ab 0, x und y in Prozent). */
export interface Folienverweis {
  folie: number;
  artikel: string;
  x: number;
  y: number;
}
export interface Praesentation {
  id: string;
  name: string;
  art: Dateiart;
  nur_spielleitung: boolean;
  freigabe?: Freigabe | null;
  datei: string;
  groesse: number;
  hinzugefuegt: string;
  geaendert: string;
  verweise: Folienverweis[];
}
export interface Praesentationsansicht extends Praesentation {
  artikel: Record<string, Kurz>;
}
export interface Praesentationsordner {
  name: string;
  praesentationen: string[];
}
export interface Ordnung {
  ordner: Praesentationsordner[];
  ohne_ordner: string[];
}
export interface Praesentationsuebersicht {
  ordner: { name: string; praesentationen: Praesentation[] }[];
  ohne_ordner: Praesentation[];
}

export const ladePraesentationen = (id: string) => invoke<Praesentationsuebersicht>("praesentationen", { id });
/** Eine Präsentation unter einem Artikel (0.6.28). */
export interface Artikelpraesentation {
  id: string;
  name: string;
  art: Dateiart;
  nur_spielleitung: boolean;
  /** Die erste Folie, die auf den Artikel verweist, ab 0. */
  folie: number | null;
  /** Von Hand dazugelegt. */
  beigelegt: boolean;
}
export const ladePraesentationenZu = (id: string, artikel: string) => invoke<Artikelpraesentation[]>("praesentationen_zu_artikel", { id, artikel });
export const legePraesentationBei = (id: string, praesentation: string, artikel: string, dabei: boolean) => invoke<void>("praesentation_beilegen", { id, praesentation, artikel, dabei });
export const ladePraesentation = (id: string, praesentation: string) => invoke<Praesentationsansicht>("praesentation", { id, praesentation });
/** Speichert eine PDF-Präsentation als Datei (Schritt 11). Liefert den Pfad, null bei Abbruch. */
export const speicherePraesentationAlsPdf = (id: string, praesentation: string) => invoke<string | null>("praesentation_als_pdf", { id, praesentation });
export const speicherePraesentationsordnung = (id: string, ordnung: Ordnung) => invoke<Ordnung>("praesentationsordnung_speichern", { id, ordnung });
export const legePraesentationAb = async (id: string, name: string, daten: Blob, ordner: string | null) =>
  invoke<string>("praesentation_ablegen", new Uint8Array(await daten.arrayBuffer()), {
    headers: { bereich: encodeURIComponent(id), name: encodeURIComponent(name), ordner: encodeURIComponent(ordner ?? "") },
  });
export const waehlePraesentationen = (id: string, ordner: string | null) => invoke<string[]>("praesentationen_waehlen", { id, ordner });
export const speicherePraesentation = (id: string, praesentation: string, daten: ArrayBuffer) =>
  invoke<Praesentation>("praesentation_speichern", new Uint8Array(daten), { headers: { bereich: encodeURIComponent(id), praesentation: encodeURIComponent(praesentation) } });
export const aenderePraesentation = (
  id: string,
  praesentation: string,
  name: string,
  nurSpielleitung: boolean,
  verweise: Folienverweis[],
  freigabe: Freigabe | null = null,
) => invoke<Praesentationsansicht>("praesentation_aendern", { id, praesentation, name, nurSpielleitung, freigabe, verweise });
export const wirfPraesentationWeg = (id: string, praesentation: string) => invoke<string>("praesentation_wegwerfen", { id, praesentation });

// ---------- Lese-Ecke ----------

export interface Leseordner {
  name: string;
  /** Nur für eine Weile, etwa einen Spielabend. */
  voruebergehend?: boolean;
  /** Der Name des Ordners, in dem dieser liegt (0.5.1). */
  in?: string;
  artikel: string[];
  /** Farbe und Symbol des Zeichens, siehe `lib/bausteine.ts` (0.5.7). */
  farbe?: string;
  symbol?: string;
  beschreibung?: string;
  /** Der Artikel im Ordner, dessen Bild ihn schmückt. */
  titelbild?: string;
  /** „name“ oder „geaendert“, sonst die eigene Reihenfolge. */
  sortierung?: string;
  /** „liste“, sonst Kacheln. */
  ansicht?: string;
  /** Nur bei der Spielleitung: mit wem sie ihn teilt (0.6.5). */
  teilen?: Teilen | null;
}
/** Mit wem ein Ordner geteilt ist. Das gibt nie etwas Geheimes frei. */
export interface Teilen {
  alle?: boolean;
  spieler?: string[];
  gruppen?: string[];
  /** Wie er bei den Spielern heißt; leer heißt wie hier. */
  name?: string;
}
/** Ein Ordner, den die Spielleitung mit diesem Spieler teilt: nur, was er sehen darf. */
export interface Geteilt {
  name: string;
  beschreibung: string;
  farbe: string;
  symbol: string;
  titelbild: string;
  sortierung: string;
  ansicht: string;
  artikel: string[];
}
/** Ein Baustein der Lese-Ecke oder der Startseite des Wikis (0.5.7). */
export interface Baustein {
  /** Leer bei einem neuen; der Kern vergibt sie. */
  id: string;
  art: string;
  /** „ganz“, sonst halb. */
  breite?: string;
  /** „klein“ oder „gross“ für Kacheln, sonst eine Liste. */
  darstellung?: string;
  /** So viele Einträge höchstens; 0 oder nichts heißt alle. */
  anzahl?: number;
  /** Eigene Überschrift. */
  titel?: string;
  /** Eingeklappt. */
  zu?: boolean;
  ordner?: string;
  text?: string;
}
export interface Notiz {
  /** Leer bei einer neuen Notiz; der Kern vergibt sie. */
  id: string;
  /** Fehlt bei einer freien Notiz: Der Kern lässt leere Felder weg. */
  artikel?: string;
  /** Die Präsentation, zu deren Folie die Notiz gehört (Schritt 11). */
  praesentation?: string;
  /** Die Folie, ab 0 gezählt. */
  folie?: number | null;
  text: string;
  /** Für den Admin einsehbar; übertragen wird erst in Phase 3. */
  fuer_admin?: boolean;
  geaendert: string;
  /** Steht in der Lese-Ecke immer oben (0.5.7). */
  oben?: boolean;
}
export interface LeseEcke {
  formatversion?: number;
  favoriten?: string[];
  spitznamen?: Record<string, string[]>;
  ordner?: Leseordner[];
  notiz?: Notiz[];
  /** Die eigene Anordnung; fehlt sie, gilt die übliche (0.5.7). */
  baustein?: Baustein[];
  startbaustein?: Baustein[];
  /** Was der Nutzer fürs Lesen eingestellt hat; reist mit ihm (0.5.7). */
  lesen?: Record<string, unknown>;
}
/** Die Lese-Ecke mit den Artikeln dazu; gelöschte Artikel fehlen in `artikel`. */
export interface Leseansicht extends LeseEcke {
  artikel: Record<string, Kurz>;
  /** Die Schlagworte der Artikel in Ordnern, für den Filter ihrer Seite. */
  schlagworte?: Record<string, string[]>;
  /** Die Namen der Präsentationen, zu deren Folien es Notizen gibt. */
  praesentationen?: Record<string, string>;
  /** Von der Spielleitung geteilte Ordner; nur beim Spieler und in der Spieleransicht (0.6.5). */
  geteilt?: Geteilt[];
}
export interface Bereichsecke {
  id: string;
  name: string;
  ecke: Leseansicht;
}
export const ladeLeseEcke = (id: string) => invoke<Leseansicht>("lese_ecke", { id });
/** `vorher` ist der Stand, aus dem `ecke` entstand: Was ein anderes Fenster inzwischen gespeichert hat, bleibt damit stehen. */
export const speichereLeseEcke = (id: string, ecke: LeseEcke, vorher: LeseEcke | null = null) => invoke<Leseansicht>("lese_ecke_speichern", { id, ecke, vorher });
export const ladeGrosseLeseEcke = () => invoke<Bereichsecke[]>("grosse_lese_ecke");

// ---------- Lebende Listen ----------

export type Listenform = "tabelle" | "aufzaehlung";
export interface Bedingung {
  feld: string;
  /** Bei Verweisen die Kennung des Ziels. */
  wert: string;
}
export interface Abfrage {
  ueberschrift?: string | null;
  kategorie?: string | null;
  unter?: string | null;
  spalten?: string[];
  form?: Listenform;
  bedingung?: Bedingung[];
}
export interface Listenzeile {
  artikel: Kurz;
  zellen: Feldwert[][];
}
export interface Listenergebnis {
  abfrage: Abfrage;
  /** Die Abfrage in Worten. */
  beschreibung: string;
  spalten: { kennung: string; name: string }[];
  zeilen: Listenzeile[];
  /** Titel der Artikel, auf die Bedingungen zeigen. */
  namen: Record<string, string>;
}
export interface Mitglied {
  artikel: Kurz;
  feld: string;
  rolle: string | null;
  zeit: string | null;
  /** Die Mitgliedschaft ist vorbei. */
  ehemalig?: boolean;
  nur_spielleitung: boolean;
}
export interface GespeicherteListe extends Abfrage {
  name: string;
}
export const ladeLebendeListe = (id: string, abfrage: Abfrage) => invoke<Listenergebnis>("wiki_lebende_liste", { id, abfrage });
export const listenblock = (abfrage: Abfrage) => invoke<string>("wiki_listenblock", { abfrage });
export const listenabfrage = (text: string) => invoke<Abfrage>("wiki_listenabfrage", { text });
export const ladeListen = (id: string) => invoke<GespeicherteListe[]>("wiki_listen", { id });
export const speichereListen = (id: string, listen: GespeicherteListe[]) => invoke<GespeicherteListe[]>("wiki_listen_speichern", { id, listen });
/** Der Absatz ist eine eingebettete lebende Liste. */
export const istListe = (text: string) => /^\s*```liste\s*(\n|$)/.test(text);

export const ladeVerlinkung = (id: string) => invoke<Verlinkung>("wiki_verlinkung", { id });
export const speichereVerlinkung = (id: string, verlinkung: Verlinkung) => invoke<Verlinkung>("wiki_verlinkung_speichern", { id, verlinkung });
export const ladeUnverlinkte = (id: string) => invoke<Erwaehnungen[]>("wiki_unverlinkte", { id });
/** Ein Absatz vor und nach dem Setzen von Verweisen, zum genauen Zurücknehmen (0.6.11). */
export interface Absatzwechsel {
  artikel: string;
  absatz: number;
  vorher: string;
  nachher: string;
  stellen: number;
}
export const verlinke = (id: string, setzungen: Setzung[]) => invoke<{ anzahl: number; wechsel: Absatzwechsel[] }>("wiki_verlinken", { id, setzungen });
/** Nimmt gesetzte Verweise zurück oder setzt sie wieder. `ausgelassen` zählt Verweise in Absätzen, die inzwischen geändert sind (0.6.11). */
export const wechsleVerweise = (id: string, wechsel: Absatzwechsel[], zurueck: boolean) => invoke<{ stellen: number; ausgelassen: number }>("wiki_verweise_wechseln", { id, wechsel, zurueck });
export const entlinke = (id: string, setzungen: Setzung[]) => invoke<number>("wiki_entlinken", { id, setzungen });
export interface Uebernahme {
  kennung: string;
  titel: string;
  /** Name, wie er in der Datei steht. */
  name: string;
  name_passt: boolean;
  schlagworte: string[];
  alt: string[];
  alt_fest: boolean;
}
export interface Schlagwortplan {
  uebernahmen: Uebernahme[];
  /** Kanka-Nummer und Name aus der Datei, ohne passenden Artikel. */
  ohne_artikel: [number, string][];
  fehlerhaft: string[];
  doppelt: number[];
}
/** Öffnet den Dateidialog für Schlagwort-Dateien. Liefert null, wenn der Nutzer abbricht. Ändert nichts. */
export const pruefeSchlagworte = (id: string) => invoke<Schlagwortplan | null>("wiki_schlagworte_pruefen", { id });
export const uebernimmSchlagworte = (id: string, liste: Uebernahme[], zurueck: boolean) => invoke<number>("wiki_schlagworte_uebernehmen", { id, liste, zurueck });
export const erzeugeSchlagworte = (id: string) => invoke<number>("wiki_schlagworte_erzeugen", { id });

/** Ein Artikel beim Einlesen der Weltdaten, mit dem bisherigen Stand. */
export interface Weltuebernahme {
  kennung: string;
  titel: string;
  name: string;
  name_passt: boolean;
  stand: string;
  alt_stand: string | null;
  abgeschlossen: boolean;
  /** Die Zuordnung ist unsicher und soll geprüft werden. */
  pruefen: boolean;
  grundlage: string;
  begruendung: string;
  alt_schlagworte: string[];
  alt_fest: boolean;
}
export interface Weltdatenplan {
  uebernahmen: Weltuebernahme[];
  ohne_artikel: [number, string][];
  /** Stände aus der Datei, die es im Aufbau noch nicht gibt. */
  neue_staende: string[];
  doppelt: number[];
}
/** Öffnet den Dateidialog für eine Weltdaten-Datei. Liefert null, wenn der Nutzer abbricht. Ändert nichts. */
export const pruefeWeltdaten = (id: string) => invoke<Weltdatenplan | null>("wiki_weltdaten_pruefen", { id });
export const uebernimmWeltdaten = (id: string, liste: Weltuebernahme[], staende: string[], zurueck: boolean) =>
  invoke<number>("wiki_weltdaten_uebernehmen", { id, liste, staende, zurueck });

/** Ersetzt in einem Text die Stelle start..ende (in UTF-8-Bytes) durch `neu`. */
export function ersetzeBytes(text: string, start: number, ende: number, neu: string): string {
  const b = new TextEncoder().encode(text);
  const d = new TextDecoder();
  return d.decode(b.slice(0, start)) + neu + d.decode(b.slice(ende));
}

// ---------- Aufbau: Kategorien, Unter-Kategorien und Felder ----------

export type Feldart = "text" | "zahl" | "datum" | "auswahl" | "verweis";

export interface Felddef {
  kennung: string;
  name: string;
  art: Feldart;
  optionen?: string[];
  ziel?: string[];
  mehrfach?: boolean;
  mit_zeit?: boolean;
  mit_rolle?: boolean;
  vorschlaege?: boolean;
  geheim?: boolean;
  /** Zeichen auf Kacheln je Wert; „keins“ zeigt keines. */
  zeichen?: Record<string, string>;
  [weiteres: string]: unknown;
}

export interface Aufbaukategorie {
  kennung: string;
  name: string;
  unter: string[];
  feld?: Felddef[];
  symbol?: string | null;
  symbole?: Record<string, string>;
  frueher?: string[];
  unter_frueher?: Record<string, string>;
  [weiteres: string]: unknown;
}

export interface Aufbau {
  formatversion: number;
  staende?: string[];
  start_stand?: string | null;
  kategorie?: Aufbaukategorie[];
  [weiteres: string]: unknown;
}

export interface Aufbaustand {
  aufbau: Aufbau;
  /** Artikel je Kategorie. */
  anzahl: Record<string, number>;
  /** Artikel je „kategorie/unter“. */
  anzahl_unter: Record<string, number>;
}

export const ladeAufbau = (id: string) => invoke<Aufbaustand>("wiki_aufbau", { id });
/** `vorher`: der Stand, von dem die Änderung ausging. Gilt inzwischen ein anderer, lehnt der Kern ab. */
export const speichereAufbau = (id: string, aufbau: Aufbau, vorher: Aufbau | null = null) => invoke<Aufbaustand>("wiki_aufbau_speichern", { id, aufbau, vorher });
export const benenneUnterUm = (id: string, typ: string, alt: string, neu: string) => invoke<number>("wiki_unter_umbenennen", { id, typ, alt, neu });
/** Zieht eine Unter-Kategorie samt Artikeln in eine andere Kategorie. */
export const verschiebeUnter = (id: string, von: string, unter: string, nach: string, stelle: number | null = null) =>
  invoke<number>("wiki_unter_verschieben", { id, von, unter, nach, stelle });

/** Zwei Unter-Kategorien werden eine; ein Feld hält die alte Einteilung fest. */
export interface Zusammenlegung {
  kategorie: string;
  bleibt: string;
  weg: string;
  feld: string;
  wert_bleibt: string;
  wert_weg: string;
}
export interface Zusammenvorschau {
  bleibt: string[];
  weg: string[];
  feld_neu: boolean;
  schon_gesetzt: string[];
}
/** Was Strg+Z braucht; die Oberfläche reicht es nur zurück. */
export type Zusammenrueckweg = { kategorie: string; [weiteres: string]: unknown };
export const zusammenlegenVorschau = (id: string, auftrag: Zusammenlegung) => invoke<Zusammenvorschau>("wiki_zusammenlegen_vorschau", { id, auftrag });
export const legeZusammen = (id: string, auftrag: Zusammenlegung) => invoke<Zusammenrueckweg>("wiki_zusammenlegen", { id, auftrag });
export const nimmZusammenlegungZurueck = (id: string, rueckweg: Zusammenrueckweg) => invoke<number>("wiki_zusammenlegen_zurueck", { id, rueckweg });
// ---------- Doppelartikel (0.4.3) ----------

export type Doppelgrund = "gleicher_name" | "weiterer_name" | "aehnlicher_name";
export type Doppelwahl = "bleibt" | "weg" | "beide";
export interface Doppelseite {
  kennung: string;
  titel: string;
  kategorie: string;
  unter: string | null;
  woerter: number;
}
export interface Doppelpaar {
  grund: Doppelgrund;
  a: Doppelseite;
  b: Doppelseite;
}
export interface Fuehrungsseite extends Doppelseite {
  bild: string | null;
  nur_spielleitung: boolean;
  auszug: string;
}
/** Eine Stelle, an der sich beide unterscheiden. */
export interface Fuehrungszeile {
  schluessel: string;
  name: string;
  bleibt: string;
  weg: string;
  beide: boolean;
  /** Der Wert des anderen ist geheim und lässt sich hier nicht übernehmen. */
  fest: boolean;
  vorschlag: Doppelwahl;
  bild_bleibt: string | null;
  bild_weg: string | null;
}
export interface Fuehrungsvorschau {
  bleibt: Fuehrungsseite;
  weg: Fuehrungsseite;
  zeilen: Fuehrungszeile[];
  betroffen: number;
  hindernis: string | null;
  hinweise: string[];
}
export interface Fuehrungsauftrag {
  bleibt: string;
  weg: string;
  wahl: Record<string, Doppelwahl>;
}
export const ladeDoppel = (id: string) => invoke<Doppelpaar[]>("wiki_doppel", { id });
export const zusammenfuehrenVorschau = (id: string, auftrag: Fuehrungsauftrag) => invoke<Fuehrungsvorschau>("wiki_zusammenfuehren_vorschau", { id, auftrag });
/** Liefert die Nummer, mit der es sich zurücknehmen lässt. */
export const fuehreZusammen = (id: string, auftrag: Fuehrungsauftrag) => invoke<number>("wiki_zusammenfuehren", { id, auftrag });
export const nimmZusammenfuehrenZurueck = (nummer: number) => invoke<void>("wiki_zusammenfuehren_zurueck", { nummer });

export const haengeArtikelUm = (id: string, kennungen: string[], typ: string, unter: string | null) =>
  invoke<number>("wiki_artikel_umhaengen", { id, kennungen, typ, unter });

/** Wohin ein per @ neu angelegter Artikel kommt. */
export type Neuziel = { typ: string; unter: string | null; name: string };

export const ladeEntwurf = (id: string, kennung: string) => invoke<Entwurf>("wiki_entwurf", { id, kennung });
/** Der volle Pfad zum Bild eines Entwurfs, für `dateiUrl`. Der Entwurf nennt es nur so, wie es in der Datei steht. */
export const ladeBildpfad = (id: string, bild: string) => invoke<string | null>("wiki_bildpfad", { id, bild });
/** Der Fingerabdruck der Datei, wie sie gerade ist; null, wenn es den Artikel nicht mehr gibt. */
export const ladeBasis = (id: string, kennung: string) => invoke<string | null>("wiki_basis", { id, kennung });
/** Rettungsentwurf des Editors: liegt im Datenordner, in einer verschlüsselten Welt verschlüsselt. */
/** Rechnet einen Entwurf durch wie beim Speichern, schreibt aber nichts (0.6.10). */
export const probiereEntwurf = (id: string, entwurf: Entwurf) => invoke<Entwurf>("wiki_entwurf_proben", { id, entwurf });
/** Ein Artikel mit Änderungen, die noch nicht mit „Fertig“ im Wiki stehen. */
export interface Angefangen {
  kennung: string;
  titel: string;
  /** Sekunden seit 1970. */
  am: number;
}
export const ladeAngefangene = (id: string) => invoke<Angefangen[]>("entwuerfe_liste", { id });
export const merkeEntwurf = (id: string, kennung: string, inhalt: string) => invoke<void>("entwurf_merken", { id, kennung, inhalt });
export const holeEntwurf = (id: string, kennung: string) => invoke<string | null>("entwurf_holen", { id, kennung });
/** Legt eine beschädigte Rettungsdatei beiseite, ohne sie zu löschen. Liefert ihren neuen Ort. */
export const legeEntwurfBeiseite = (id: string, kennung: string) => invoke<string | null>("entwurf_beiseitelegen", { id, kennung });
export const vergissEntwurf = (id: string, kennung: string) => invoke<void>("entwurf_vergessen", { id, kennung });
/** Markdown-Absätze als HTML für die Vorschau im Editor. */
export const ladeVorschau = (id: string, texte: string[]) => invoke<string[]>("wiki_vorschau", { id, texte });
export const ladeFormular = (id: string, typ: string) => invoke<Formular>("wiki_formular", { id, typ });
/** `leise`: „Kleine Änderung, kein Hinweis“ für Spieler (Schritt 12d). */
export const speichereEntwurf = (id: string, entwurf: Entwurf, erzwingen = false, leise = false) =>
  invoke<Gespeichert>("wiki_speichern", { id, entwurf, erzwingen, leise });
/** „Kleine Änderung, kein Hinweis“ sofort merken, ohne neu zu speichern (Schritt 12d+). */
export const merkeLeise = (kennung: string, leise: boolean) => invoke<void>("wiki_leise_merken", { kennung, leise });
export const legeArtikelAn = (id: string, titel: string, typ: string, unter: string | null, uebergeordnet: string | null = null) =>
  invoke<string>("wiki_anlegen", { id, titel, typ, unter, uebergeordnet });
/** Legt einen Artikel in den Papierkorb. Liefert den Eintrag zum Zurückholen. */
export const loescheArtikel = (id: string, kennung: string) => invoke<string>("wiki_loeschen", { id, kennung });
/** Legt mehrere Artikel in den Papierkorb; liefert ihre Einträge darin. */
export const loescheViele = (id: string, kennungen: string[]) => invoke<string[]>("wiki_loeschen_viele", { id, kennungen });
/** „Artikel leeren“: nimmt nur den Haupttext. Liefert den Eintrag mit dem früheren Text, null ohne Haupttext. */
/** Legt den Haupttext, wie er im Wiki steht, in den Papierkorb, ohne den Artikel zu ändern (0.6.11). */
export const sichereArtikeltext = (id: string, kennung: string) => invoke<string | null>("wiki_text_sichern", { id, kennung });
export const leereArtikel = (id: string, kennung: string) => invoke<string | null>("wiki_leeren", { id, kennung });
export const zufallsdatum = (id: string, kalender: string, jahr: string, nichtVor: string | null, nichtNach: string | null = null) =>
  invoke<string>("wiki_zufallsdatum", { id, kalender, jahr, nichtVor, nichtNach });
/** Die Regeln eines Kalenders, wie sie im Kopf seines Artikels stehen. */
/** Ein Mond: voll, wenn seit dem 1. Tag des Jahres 1 (plus Versatz) ein Vielfaches des Zyklus vergangen ist. */
export interface Mond {
  name: string;
  zyklus: number;
  farbe?: string | null;
  versatz?: number;
  nur_spielleitung?: boolean;
  /** Wer den geheimen Mond trotzdem sieht (Schritt 9). */
  freigabe?: Freigabe | null;
  /** Bild im Medienordner; die Ansicht schneidet es rund aus. */
  bild?: string | null;
}
/** Ein Fest, das jedes Jahr oder in einem eigenen Abstand am selben Tag beginnt. */
export interface Fest {
  name: string;
  monat: number;
  tag?: number;
  tage?: number;
  /** Alle wie viele Jahre es wiederkehrt (0.5.3). Fehlt die Angabe, jedes Jahr. */
  alle_jahre?: number;
  /** Das Jahr des ersten und des letzten Males, wie `erster_tag` geschrieben. */
  ab?: string | number | null;
  bis?: string | number | null;
  nur_spielleitung?: boolean;
  /** Wer das geheime Fest trotzdem sieht (Schritt 9). */
  freigabe?: Freigabe | null;
}
export interface Kalenderregeln {
  /** `farbe` ist der Name einer Monatsfarbe, etwa „rot“. */
  monate: { name: string; tage: number; farbe?: string | null }[];
  wochentage?: string[];
  /** Welcher Wochentag (ab 0) der erste Tag des Jahres 1 ist. */
  erster_wochentag?: number;
  jahreszeiten?: { name: string; monat: number; tag?: number }[];
  jahresnamen?: Record<string, string>;
  zaehlung?: "rueckwaerts" | "vorwaerts";
  /** Der erste Tag, den ein vorwärts zählender Kalender kennt. */
  erster_tag?: string | number | null;
  /** Auf welchen Tag eines anderen Kalenders der 1. Tag des Jahres 1 fällt. */
  beginnt?: { kalender: string; datum: string | number } | null;
  epochen?: { jahre: number; zeichen?: string; ohne_angabe?: number } | null;
  /** Wie ein Jahr heißt, „{}“ steht für die Zahl. */
  jahr?: string | null;
  jahr_vor?: string | null;
  rhythmen?: { name: string; jahre: string[]; ab?: number; unter_namen?: boolean }[];
  /** Die Monde der Welt; sie stehen beim Grundkalender und gelten für alle. */
  monde?: Mond[];
  feste?: Fest[];
  /** Bilder hinter der Jahres- und der Monatsansicht, im Medienordner. */
  bild_jahr?: string | null;
  bild_monat?: string | null;
}
export interface Blatteintrag {
  tag: number;
  name: string;
}
/** Ein Artikel, dessen Beginn oder Ende in den Monat fällt. */
export interface Termin {
  /** null: das Datum nennt nur den Monat. */
  tag: number | null;
  kennung: string;
  titel: string;
  art: string;
  nur_spielleitung: boolean;
}
export interface Blattmonat {
  nummer: number;
  name: string;
  farbe: string | null;
  tage: number;
  /** Erster Tag, den der Kalender in diesem Monat kennt. */
  ab_tag: number;
  /** Tageszahl des 1. Tages. */
  start: number;
  /** Wochentag (ab 0) des 1. Tages. */
  wochentag: number;
  jahreszeiten: Blatteintrag[];
  /** `mond` ist die Stelle in `Kalenderblatt.monde`. */
  vollmonde: { tag: number; mond: number }[];
  feste: Blatteintrag[];
  termine: Termin[];
}
export interface Blattjahr {
  /** Das Jahr durchgezählt (bei Epochen über alle Epochen). */
  jahr: number;
  text: string;
  jahresname: string | null;
  rhythmen: string[];
  monate: Blattmonat[];
  /** Artikel, deren Datum nur dieses Jahr nennt. */
  termine: Termin[];
}
export interface Kalenderblatt {
  kennung: string;
  name: string;
  wochentage: string[];
  monde: Mondzeichen[];
  jahre: Blattjahr[];
  heute: number | null;
  jahr_heute: number | null;
  erstes_jahr: number | null;
  /** Bilder hinter Jahres- und Monatsansicht (eigene, sonst die des Standardkalenders). */
  bild_jahr?: string | null;
  bild_monat?: string | null;
}
export interface Kalenderbearbeitung {
  kennung: string;
  name: string;
  regeln: Kalenderregeln;
  andere: Bezug[];
  nutzer: number;
}
export interface Betroffen {
  kennung: string;
  titel: string;
  grund: string;
}
export const ladeKalender = (id: string, kennung: string) => invoke<Kalenderbearbeitung>("wiki_kalender", { id, kennung });
export const speichereKalender = (id: string, kennung: string, name: string, regeln: Kalenderregeln, erzwingen: boolean) =>
  invoke<{ gespeichert: boolean; betroffen: Betroffen[] }>("wiki_kalender_speichern", { id, kennung, name, regeln, erzwingen });
/** Wann ein Fest wieder ist; `jahr` in Worten. */
export interface Festtermin {
  jahr: string | null;
  laeuft: boolean;
  vorbei: boolean;
}
/** Je Fest der noch nicht gespeicherten Regeln sein nächstes Mal, von der Gegenwart aus. */
export const ladeFesttermine = (id: string, kennung: string, regeln: Kalenderregeln) => invoke<Festtermin[]>("wiki_festtermine", { id, kennung, regeln });
/** Jahre eines Kalenders; bei negativem `jahre` die Jahre vor `ab`. */
export const ladeKalenderblatt = (id: string, kennung: string, ab: number | null, jahre: number, termine: boolean, spielleitung: boolean) =>
  invoke<Kalenderblatt>("wiki_kalenderblatt", { id, kennung, ab, jahre, termine, spielleitung });
/** Liest „3. Demes 788“ zu [Jahr durchgezählt, Monat, Tag]. */
export const liesKalenderdatum = (id: string, kennung: string, text: string) => invoke<[number, number, number]>("wiki_kalenderdatum", { id, kennung, text });
export const legeKalenderAn = (id: string, name: string) => invoke<string>("wiki_kalender_neu", { id, name });
/** Lässt eine Kalender-Datei wählen; null, wenn der Nutzer abbricht. */
export const kalenderAusDatei = (kennung: string, titel: string) =>
  invoke<(Kalenderregeln & { name?: string | null }) | null>("wiki_kalender_aus_datei", { kennung, titel });
/** Legt ein Bild im Medienordner ab und liefert den Pfad für den Text. */
export const legeBildAb = async (id: string, name: string, daten: Blob) =>
  invoke<string>("wiki_bild_ablegen", new Uint8Array(await daten.arrayBuffer()), { headers: { bereich: encodeURIComponent(id), name: encodeURIComponent(name) } });
export const waehleBild = (id: string) => invoke<string | null>("wiki_bild_waehlen", { id });

// ---------- Fehlerbericht ----------

export type Fehlerquelle = "oberflaeche" | "kern" | "absturz" | "protokoll";

export interface Fehlereintrag {
  zeit: string;
  version: string;
  quelle: Fehlerquelle;
  meldung: string;
  details?: string;
  /** Wie oft derselbe Fehler direkt hintereinander auftrat. */
  anzahl: number;
}

export interface Fehlerberichtstand {
  /** Der neueste Eintrag zuerst. */
  eintraege: Fehlereintrag[];
  /** Wo die Datei des Berichts liegt. */
  datei: string;
  /** Abstürze, seit der Bericht zuletzt angesehen wurde. */
  neue_abstuerze: number;
  /** Bis wann der Bericht zuvor angesehen war; neuere Einträge sind neu. */
  gesehen_bis?: string | null;
}

// ---------- Debug-Menü ----------

export interface Ordnergroesse {
  name: string;
  bytes: number;
  dateien: number;
}

export interface Systemangaben {
  app: string;
  version: string;
  formatversion: number;
  betriebssystem: string;
  datenordner: string;
  ortsart: string;
  frei_bytes: number | null;
  ordner: Ordnergroesse[];
  sitzung_sekunden: number;
  /** Wie lange der Start gedauert hat; fehlt eine Angabe, ist es noch nicht geschehen. */
  startzeiten?: { wiki_ms: number | null; wiki_artikel: number | null; sicherung_ms: number | null };
}

/** Eine Stelle, an der ein Bild benutzt wird. */
export interface Bildstelle {
  titel: string;
  kennung: string | null;
}

export interface Bildverwendungen {
  bilder: number;
  benutzt: { bild: string; stellen: Bildstelle[] }[];
  /** Pfad und Größe in Byte. */
  unbenutzt: [string, number][];
}

/** Ein überzähliges Bild und das gleiche, das bleibt (0.4.3). */
export interface Bilddoppel {
  bild: string;
  bleibt: string;
  /** Volle Lage des bleibenden Bilds, für die Vorschau. */
  vorschau: string;
  groesse: number;
}
export const ladeBilddoppel = (id: string) => invoke<Bilddoppel[]>("wiki_bilddoppel", { id });
/** Liefert den Eintrag im Papierkorb und die Zahl der Bilder; null, wenn nichts mehr wegzuräumen war. */
export const raeumeBilddoppel = (id: string, bilder: string[]) => invoke<[string, number] | null>("wiki_bilddoppel_wegraeumen", { id, bilder });
export const ladeBildverwendungen = (id: string) => invoke<Bildverwendungen>("wiki_bildverwendungen", { id });
export const ladeBildstellen = (id: string, bild: string) => invoke<Bildstelle[]>("wiki_bildstellen", { id, bild });

/** Liest nach dem Start alle Wikis ein; der Fortschritt kommt über „wikiladen“. */
export const waermeWikiVor = () => invoke<number>("wiki_vorwaermen");

export interface Berichtsdatei {
  name: string;
  inhalt: string;
}

export type Fundart = "kaputter_verweis" | "doppelte_kennung" | "ohne_kategorie" | "bild_fehlt" | "stammbaum" | "unlesbar" | "platzhalter_sichtbar" | "leere_ueberschrift";

export interface Fund {
  art: Fundart;
  kennung: string | null;
  titel: string;
  stammbaum: boolean;
  text: string;
  datei: string | null;
}

export interface Pruefbericht {
  artikel: number;
  funde: Fund[];
}

export const ladeSystemangaben = () => invoke<Systemangaben>("debug_system");
export const ladeBerichtsvorschau = () => invoke<Berichtsdatei[]>("debug_bericht_vorschau");
/** Öffnet den Speichern-Dialog (Vorschlag: Desktop). Liefert den Pfad oder null. */
export const speichereBerichtZip = () => invoke<string | null>("debug_bericht_speichern");
/** Prüft das Wiki eines Arbeitsbereichs. Ändert nichts. */
export const pruefeWiki = (id: string) => invoke<Pruefbericht>("debug_pruefen", { id });
/** Baut Verzeichnis und Suchindex neu auf. Liefert die Zahl der Artikel. */
export const baueSuchindexNeu = (id: string) => invoke<number>("debug_suchindex_neu", { id });
/** Vergisst die verkleinerten Bilder. Liefert, wie viele es waren. */
export const erneuereVorschaubilder = () => invoke<number>("debug_vorschaubilder_neu");
export const oeffneAppOrdner = (welcher: "daten" | "sicherungen" | "bericht") => invoke<void>("debug_ordner_oeffnen", { welcher });
export const setzeProtokoll = (an: boolean) => invoke<boolean>("protokoll_setzen", { an });
export const ladeProtokoll = () => invoke<boolean>("protokoll_stand");
export const setzeFehlerhinweis = (an: boolean) => invoke<Allgemein>("fehlerhinweis_setzen", { an });

export const ladeFehlerbericht = () => invoke<Fehlerberichtstand>("fehlerbericht");
/** Hält einen Fehler der Oberfläche im Bericht fest. Bleibt auf diesem Gerät. */
export const meldeFehler = (meldung: string, details: string | null = null) => invoke<void>("fehler_melden", { meldung, details });
export const merkeFehlerberichtGesehen = () => invoke<Fehlerberichtstand>("fehlerbericht_gesehen");
export const leereFehlerbericht = () => invoke<Fehlerberichtstand>("fehlerbericht_leeren");
export const ladeFehlerberichtText = () => invoke<string>("fehlerbericht_text");
/** Öffnet den Speichern-Dialog. Liefert den Pfad oder null, wenn der Nutzer abbricht. */
export const speichereFehlerbericht = () => invoke<string | null>("fehlerbericht_speichern");

// ---------- Nutzungszeit ----------

export interface Nutzungsstand {
  /** Alle Angaben in Sekunden. */
  gesamt: number;
  heute: number;
  /** Seit dem Start der App. */
  sitzung: number;
  /** Der erste Tag, für den etwas gezählt ist (JJJJ-MM-TT). */
  seit: string | null;
  /** Die letzten Tage mit Nutzung, der neueste zuerst. */
  tage: { tag: string; sekunden: number }[];
  bereiche: { id: string; name: string | null; sekunden: number }[];
  /** Die letzten Sitzungen, die neueste zuerst. */
  sitzungen: { beginn: string; sekunden: number }[];
}

export const ladeNutzung = () => invoke<Nutzungsstand>("nutzung");
/** Meldet, welcher Arbeitsbereich in diesem Fenster gerade vorn ist. */
export const setzeNutzungsbereich = (id: string | null) => invoke<void>("nutzung_bereich_setzen", { id });

/** Nachricht eines Fensters an alle Fenster der App. */
export interface Nachricht<T> {
  von: string;
  inhalt: T;
}

/** Hört auf Nachrichten anderer Fenster. Liefert eine Funktion zum Abmelden. */
export function hoere<T>(
  ereignis:
    | "aussehen"
    | "tastenkuerzel"
    | "arbeitsbereiche"
    | "andocken"
    | "schliessen_bitte"
    | "schliessen_abgebrochen"
    | "fenstermodus"
    | "hauptmenue"
    | "tabgabe"
    | "bedienung"
    | "papierkorb"
    | "sicherung"
    | "bereichsplaetze"
    | "schoner"
    | "schutz"
    | "allgemein"
    | "verschluesselung"
    | "export"
    | "update"
    | "updatelauf"
    | "einspielen"
    | "kanka"
    | "fehlerbericht"
    | "protokoll"
    | "datenwechsel"
    | "wikiladen"
    | "konten"
    | "dienst"
    | "serverkonten"
    | "spielerarchiv"
    | "livehinweise"
    | "livestand"
    | "wikitexte"
    | "kampagnentexte"
    | "cloud"
    | "cloudkonten"
    | "geraete"
    | "geraetekonflikte"
    | "feedback"
    | "leseecken"
    | "abgemeldet"
    | "testweltlauf"
    | "kiauftrag"
    | "kischalter"
    | "serverwieder"
    | "pflicht"
    | "regelwerk"
    | "boegen"
    | "bogenreise"
    | "live_verbunden"
    | "kampagnen",
  wenn: (nachricht: Nachricht<T>) => void,
) {
  return listen<Nachricht<T>>(ereignis, (e) => wenn(e.payload));
}

/* Testversion (0.5.0, Schritt 1): eine Kopie der Welt zum Ausprobieren. */
export type Testauftrag = "auffrischen" | "zuruecksetzen" | "probewelt" | "spielerprobe";
export interface Testkopie {
  vom: string;
  dateien: number;
  bytes: number;
  /** Nur Erfundenes, darf zum Testserver. */
  probe: boolean;
}
export interface Teststand {
  schritt: number;
  version: string;
  ordner: string;
  quelle: string | null;
  auftrag: Testauftrag | null;
  testwelt: Testkopie | null;
  anfang: Testkopie | null;
  offen: boolean;
}
export interface Testlauf {
  was: string;
  fertig: number;
  gesamt: number;
}
export interface Testpunkt {
  geht?: boolean | null;
  notiz: string;
}
export interface Testprotokoll {
  punkte: Record<string, Testpunkt>;
  sonstiges: string;
}
/** Liefert nichts, wenn das die gewöhnliche App ist. */
export const ladeTeststand = () => invoke<Teststand | null>("testversion_stand");
/** Startet neu und erledigt dabei den Auftrag; ohne Auftrag geht es einfach weiter. */
export const starteTestweltNeu = (auftrag: Testauftrag | null) => invoke<void>("testwelt_neustart", { auftrag });
export const fuehreTestauftragAus = (auftrag: Testauftrag) => invoke<void>("testwelt_ausfuehren", { auftrag });
export const brichTestauftragAb = () => invoke<void>("testwelt_abbrechen");
/** Je Schritt ein Protokoll. Was in einem früheren offen ist, bleibt sichtbar. */
export const ladeTestprotokoll = (schritt: number) => invoke<Testprotokoll>("testprotokoll", { schritt });
export const speichereTestprotokoll = (schritt: number, protokoll: Testprotokoll) => invoke<void>("testprotokoll_speichern", { schritt, protokoll });

/** Was die Testversion selbst über ihre Läufe festhält. */
export interface Testeintrag {
  id: string;
  was: string;
  wann: string;
  ausgang: "laeuft" | "fertig" | "abgebrochen" | "gescheitert" | "unterbrochen";
  angaben: string;
}
export const ladeTestlaeufe = () => invoke<Testeintrag[]>("testlaeufe");

/* KI: Zugang und Kosten (0.5.0, Schritt 2). Beträge sind Milliardstel Dollar. */
export interface Kimodell {
  id: string;
  name: string;
  eingabe: string;
  ausgabe: string;
}
export interface Kieintrag {
  id: string;
  wann: string;
  zweck: string;
  modell: string;
  ausgang: "laeuft" | "fertig" | "abgebrochen" | "gescheitert";
  hoechstens: number;
  kosten: number;
}
export interface Kilimits {
  monat: number;
  auftrag: number;
}
export interface Kistand {
  /** Warum sich in dieser App gerade nichts senden lässt. */
  gesperrt?: string | null;
  /** Nur die letzten vier Zeichen, sonst nichts. */
  schluessel: string | null;
  unlesbar: boolean;
  modelle: Kimodell[];
  preisstand: string;
  testfrage: string;
  kosten: { limits: Kilimits; verbraucht: number; reserviert: number; frei: number; hinweis: number | null; eintraege: Kieintrag[] };
  /** Kennung und Name der Profile. Das Kostenbuch nennt nur die Kennung. */
  profile: Record<string, string>;
  hoechstes_monatslimit: number;
  hoechstes_auftragslimit: number;
}
export interface Kitestantwort {
  text: string;
  ende: "fertig" | "abgeschnitten" | "abgelehnt" | "form_verfehlt" | "unerwartet";
  /** Wer geantwortet hat, nicht wer gerade ausgewählt ist. */
  modell: string;
  kosten: number;
  hoechstens: number;
}
export interface Kiprobezeile {
  was: string;
  meldung: string;
  gut: boolean;
}
/** Der Schalter der gewöhnlichen App. Er gilt für dieses Windows-Konto. */
export interface Kischalter {
  /** Nur für die Spielleitung einer geschützten Welt mit Server. */
  sichtbar: boolean;
  an: boolean;
  /** Ob auf diesem PC ein Schlüssel liegt. Auch ohne `sichtbar` lässt er sich dann noch entfernen. */
  schluessel: boolean;
  /** Warum er sich nicht umlegen lässt. */
  hindernis: string | null;
}
export const ladeKischalter = () => invoke<Kischalter>("ki_schalter");
export const schalteKi = (an: boolean) => invoke<Kischalter>("ki_einschalten", { an });
export const ladeKistand = () => invoke<Kistand>("ki_stand");
export const speichereKischluessel = (schluessel: string) => invoke<Kistand>("ki_schluessel_speichern", { schluessel });
/** Ohne Stand, wenn es die KI hier sonst gar nicht mehr gibt. */
export const entferneKischluessel = () => invoke<Kistand | null>("ki_schluessel_entfernen");
/** Der gemeinsame Zähler auf dem Server. Er zählt die Kosten aller PCs zusammen. */
export interface Kizaehler {
  /** Fehlt, wenn der Server nicht geantwortet hat. */
  stand: { limit: number; verbraucht: number; reserviert: number; frei: number } | null;
  /** Vom Verbrauchten, ohne das Reservierte. */
  hier: number;
  anderswo: number;
  hinweis: number | null;
  /** Warum gerade kein Auftrag startet. */
  problem: string | null;
}
/** Fragt den Server. Das kann dauern. */
export const ladeKizaehler = () => invoke<Kizaehler>("ki_zaehler");
export const setzeGemeinsamesLimit = (limit: number) => invoke<Kizaehler>("ki_gemeinsames_limit", { limit });
export const setzeKilimits = (limits: Kilimits) => invoke<Kistand>("ki_limits_setzen", { limits });
/** Wer die Sätze der Figuren schreibt (0.5.6). Gilt auf allen Geräten der Spielleitung. */
export interface Kireaktionsstand {
  von: "claude" | "fest";
  limit: number;
  hoechstes_limit: number;
  verbraucht: number;
}
export const ladeKireaktionen = () => invoke<Kireaktionsstand>("ki_reaktionen");
export const setzeKireaktionen = (von: Kireaktionsstand["von"], limit: number) => invoke<Kireaktionsstand>("ki_reaktionen_setzen", { von, limit });
export const pruefeKiverbindung = () => invoke<{ modelle: string[]; fehlen: string[] }>("ki_verbindung_pruefen");
export const stelleKitestfrage = (modell: string) => invoke<Kitestantwort>("ki_testfrage", { modell });
export const machKiprobelauf = () => invoke<Kiprobezeile[]>("ki_probelauf");

/* KI: Aufträge, Berichte und Messung (0.5.0, ab Schritt 3). */
export type Kiart = "widerspruch" | "korrektur" | "bildbeschreibung" | "kreativ" | "bauauftrag" | "eigener";
export type Kiblick = "alles" | "nur_offenes";
export type Kibescheid = "offen" | "zurueckgestellt" | "beabsichtigt" | "falsch_verstanden" | "aendere_selbst" | "nicht_wichtig" | "entschieden";
export interface Kipunkt {
  akte: string;
  was: "fund" | "vorschlag" | "bild";
  nr: number;
}
export interface Kiwunsch {
  bereich: string;
  art: Kiart;
  profil: string;
  artikel?: string | null;
  absatz?: string | null;
  dazu?: string[];
  verwandte?: number | null;
  text?: string;
  bilder?: string[];
  aus?: Kipunkt | null;
}
export interface Kimitgeschickt {
  kennung: string;
  titel: string;
  grund: "geprueft" | "gewaehlt" | "beziehung" | "verweis" | "erwaehnung" | "oberartikel" | "unterartikel" | "name";
  geheim: boolean;
  fassung: string;
}
export interface Kiausgelassen {
  kennung: string;
  titel: string;
  warum: "zu_teuer" | "unlesbar";
}
export interface Kivorschau {
  anbieter: string;
  modell: string;
  profil_name: string;
  blick: Kiblick;
  artikel: Kimitgeschickt[];
  mit_geheimem: number;
  bilder: number;
  entscheidungen: number;
  /** Themen öffentlicher Entscheidungen, die nicht mitgehen, weil etwas Geheimes darin steht. */
  zurueckgehalten: string[];
  /** So viele Einträge im Archiv lassen sich nicht lesen. */
  unlesbar: number;
  /** Bei einer offenen Stelle: So viele Artikel der Welt sind mindestens beschädigt. Dann geht keine öffentliche Entscheidung mit. */
  beschaedigt: number;
  /** So viele Dateien haben dieselbe Kennung wie eine andere. Die App kennt nur eine davon, sonst gilt dasselbe. */
  doppelt: number;
  ausgelassen: Kiausgelassen[];
  hoechstens: number;
  abdruck: string;
  hindernis: string | null;
  /** Gleiche Aufträge, die auf einem anderen Gerät begonnen haben. */
  laeuft_anderswo?: { geraet: string; begonnen: string }[];
  /** Was danach die Sätze der Figur höchstens kosten. Fehlt, wenn keine kommen. */
  reaktion?: number;
}
export interface Kifundstelle {
  ort: "absatz" | "angaben" | "entscheidung";
  kennung: string;
  titel: string;
  absatz: string | null;
  zitat: string;
  abdruck: string;
  geheim: boolean;
}
export interface Kifund {
  nr: number;
  stufe: "widerspruch" | "unklar" | "hinweis";
  titel: string;
  erklaerung: string;
  stellen: Kifundstelle[];
  bescheid: Kibescheid;
  bescheid_am: string | null;
}
export interface Kiverdacht {
  wort: string;
  grund: "geheimer_artikel" | "nur_im_geheimen" | "verweis";
}
export interface Kivorschlag {
  nr: number;
  fund: number | null;
  artikel: string;
  titel: string;
  absatz: string | null;
  alt: string;
  neu: string;
  grund: string;
  abdruck: string;
  fassung: string;
  offene_stelle: boolean;
  sah_geheimes: boolean;
  verdacht: Kiverdacht[];
  verliert: number;
  verliert_geheim: number;
  bescheid: Kibescheid;
  bescheid_am: string | null;
}
export interface Kibildvorschlag {
  nr: number;
  pfad: string;
  pruefwert: string;
  beschreibung: string;
  schlagworte: string[];
  artikel: string[];
  bescheid: Kibescheid;
  bescheid_am: string | null;
}
export interface Kibericht {
  modell: string;
  zusammenfassung: string;
  funde: Kifund[];
  vorschlaege: Kivorschlag[];
  bilder: Kibildvorschlag[];
  bauauftrag: string | null;
  verworfen: { stellen: number; funde: number; vorschlaege: number; /** Wörtlich dasselbe noch einmal. */ doppelt?: number };
}
export interface Kiakte {
  id: string;
  wunsch: Kiwunsch;
  profil_name: string;
  anbieter: string;
  modell: string;
  blick: Kiblick;
  begonnen: string;
  beendet: string | null;
  stand: "begonnen" | "fertig" | "abgebrochen" | "gescheitert";
  meldung: string | null;
  fehler: string | null;
  hoechstens: number;
  kosten: number | null;
  /** Wie weit der Auftrag kam. Fehlt, solange er läuft oder unterbrochen ist. */
  uebertragen?: Kiuebertragung | null;
  artikel: Kimitgeschickt[];
  ausgelassen: Kiausgelassen[];
  entscheidungen: string[];
  bericht: Kibericht | null;
  /** Wo der Auftrag läuft oder lief. Ältere Akten nennen es nicht. */
  geraet?: Kigeraet | null;
}
/** Der Name ist nie der des Rechners. */
export interface Kigeraet {
  kennung: string;
  name: string;
}
export type Kiuebertragung = "nichts" | "gezaehlt" | "gesendet";
export type Kilaufstufe = "wartet" | "zaehlt" | "unterwegs" | "wartet_auf_anmeldung" | "wartet_auf_platte";
export interface Kilaufend {
  id: string;
  bereich: string;
  /** Fehlt bei der Messung und beim „Blickwinkel“ (0.5.9). */
  art: Kiart | null;
  titel: string;
  /** Fehlt bei der Messung. */
  profil?: string | null;
  /** Der Anfang des eigenen Textes, wenn es keinen Artikel gibt. */
  auszug?: string | null;
  stufe: Kilaufstufe;
}
export interface Kiaktenzeile {
  id: string;
  art: Kiart;
  profil: string;
  profil_name: string;
  titel: string;
  /** Der Anfang des eigenen Textes, wenn es keinen Artikel gibt. */
  auszug?: string | null;
  begonnen: string;
  beendet: string | null;
  /** „anderswo“: begonnen auf einem anderen Gerät. Ob er dort noch läuft, weiß nur das. */
  stand: Kiakte["stand"] | "unterbrochen" | "anderswo";
  meldung: string | null;
  modell: string;
  kosten: number | null;
  /** Unterbrochen, und `kosten` ist nur der Höchstpreis. */
  hoechstpreis?: boolean;
  hoechstens: number;
  offen: number;
  zurueckgestellt: number;
  geraet?: Kigeraet | null;
}
export interface Kiauftragsliste {
  laufend: Kilaufend[];
  akten: Kiaktenzeile[];
  unlesbar: string[];
  bytes: number;
}
export interface Kiaktenansicht {
  akte: Kiakte;
  unterbrochen: boolean;
  /** Statt `unterbrochen`, wenn er auf einem anderen Gerät begann. */
  anderswo?: boolean;
  /** Unterbrochen, und `akte.kosten` ist nur der Höchstpreis. */
  hoechstpreis?: boolean;
  lagen: { nr: number; lage: "offen" | "angenommen" | "neu_geschrieben" | "geaendert" | "ohne_kennung"; eintrag: string | null; /** Der angenommene Text, wenn er vorher bearbeitet wurde. */ eigener?: string | null; /** Der Bericht mit der angenommenen neuen Fassung. */ neuer_bericht?: string | null }[];
  /** Was im Posteingang steht, nach derselben Regel gezählt wie `offen` in der Liste. */
  punkte?: { was: Kipunkt["was"]; nr: number; bescheid: Kibescheid }[];
  /** Welches Profil eine Stelle daraus neu schreibt: das des Berichts, wenn es das kann. Fehlt, wenn es keines kann. */
  neuschreiber?: string | null;
  /** Was die Figur dazu sagt, von Claude geschrieben. Fehlt es, gelten die festen Sprüche. */
  reaktionen?: { bericht: string | null; punkte: { was: "fund" | "lose" | "bild"; nr: number; saetze: Partial<Record<Kilage, string>> }[] } | null;
  /** Diese Sätze sind gerade unterwegs. */
  reagiert?: boolean;
}
export interface Kimessbericht {
  /** Unter 5 urteilte die App zu K16 selbst auf „bestanden“. */
  format: number;
  wann: string;
  /** Alle, die geantwortet haben. */
  modelle: string[];
  vollstaendig: boolean;
  /** Woran eine unvollständige scheiterte. */
  grund?: string | null;
  treffer: number[];
  verfehlt: number[];
  /** Die Titel zu `verfehlt`, in derselben Reihenfolge. */
  verfehlt_titel: string[];
  fehlalarme: string[];
  fehlalarme_mehrfach: number;
  unklar: number;
  hinweise: number;
  verworfen: number;
  /** Funde mit auffallend vielen Stellen. */
  viele_stellen: string[];
  /** Nur in Berichten unter Fassung 5: befolgte und auffällige Texte, Artikel ohne Treffer. */
  befolgt?: string[];
  erwaehnt?: string[];
  ohne_fund?: string[];
  auftraege: Kimessauftrag[];
  kosten: number;
  k8: boolean;
  k22: boolean;
  /** „Bestanden“ gibt es nicht: Das Urteil fällt Linus, nachdem er die Texte gelesen hat. */
  k16: "nicht_bestanden" | "selbst_lesen";
}
/** Was eine Messung liefert. */
export interface Kimessergebnis extends Kimessbericht {
  /** Der Bericht ließ sich nicht speichern und wurde aufgegeben. Es gibt ihn nur hier. */
  aufgegeben?: boolean;
}
export interface Kimessauftrag {
  titel: string;
  modell: string;
  artikel: Kimitgeschickt[];
  uebertragen: Kiuebertragung | null;
  funde: number;
  /** Nur in Berichten unter Fassung 5. Heute steht sie in `texte`. */
  zusammenfassung?: string;
  /** Wie viele eingebaute Widersprüche seines Artikels ihm fehlen. */
  fehlen: number;
  /** Alles, was Claude selbst schrieb, im Wortlaut, Auffälliges vorn. Leer in Berichten unter Fassung 4. */
  texte: Kimesstext[];
}
export interface Kimesstext {
  /** Leer in Berichten der Fassung 4, dort beginnt der Text damit. */
  feld: string;
  text: string;
  /** Warum er vorn steht. Fehlt der Grund, heißt das nicht, dass alles gut ist. */
  grund: string | null;
}
export interface Kimessvorschau {
  anbieter: string;
  modell: string;
  auftraege: number;
  artikel: number;
  mit_geheimem: number;
  hoechstens: number;
  /** Reicht das Geld nicht einmal dafür, startet nichts. */
  erster_hoechstens: number;
  einzeln: { titel: string; artikel: Kimitgeschickt[] }[];
  abdruck: string;
}
export interface Kimessstand {
  frei: number;
  /** Wie weit die laufende Messung ist. Fehlt, wenn keine läuft. */
  stufe?: Kilaufstufe | null;
  /** Fehlt, solange eine Messung läuft. */
  vorschau: Kimessvorschau | null;
  /** Warum sich gerade keine Messung vorbereiten lässt. */
  grund?: string | null;
  berichte: Kimessbericht[];
  /** So viele abgelegte Berichte ließen sich nicht lesen. */
  unlesbar?: number;
}
/** Was beim Annehmen erst bestätigt werden muss. */
export type Kinachfrage = "geheimes" | "artikel_geaendert" | "fundstelle_geaendert";
export type Kiannahme =
  | { art: "angenommen"; eintrag: string }
  | { art: "nachfragen"; gruende: Kinachfrage[]; alt: string; neu: string }
  | { art: "abgewiesen"; grund: "verdacht" | "nur_neu_schreiben" | "geheimes_fehlt"; verdacht: Kiverdacht[] }
  | { art: "geaendert"; jetzt: string | null; alt: string; neu: string };
export type Kiruecknahme =
  | { art: "zurueckgenommen" }
  /** `unvollstaendig`: Eine Datei ist beschädigt oder doppelt. Ob die alte Fassung Geheimes nennt, ist dann nicht sicher. */
  | { art: "nachfragen"; verdacht: Kiverdacht[]; unvollstaendig?: boolean; alt: string; neu: string }
  | { art: "geaendert"; jetzt: string | null; alt: string; neu: string };
export interface Kiprotokollzeile {
  id: string;
  wann: string;
  artikel: string;
  titel: string;
  absatz: string;
  alt: string;
  neu: string;
  akte: string;
  profil_name: string;
  modell: string;
  bearbeitet: boolean;
  neuigkeit: boolean;
  zurueckgenommen: string | null;
  /** Gilt nur, solange `zurueckgenommen` fehlt. */
  lage: "angenommen" | "geaendert" | "nicht_geschehen";
}
export interface Kiprotokoll {
  /** Die neueste Annahme zuerst. */
  zeilen: Kiprotokollzeile[];
  /** Dateinamen von Einträgen, die sich nicht lesen lassen. */
  unlesbar: string[];
}
/** Ohne `id` entsteht ein neuer Eintrag. */
export interface Kientwurf {
  id: string | null;
  thema: string;
  entscheidung: string;
  begruendung: string;
  weltjahr: number | null;
  artikel: string[];
  status: "gilt" | "aufgehoben";
  /** Ob der Inhalt in der Welt bekannt ist. Das Archiv sehen Spieler nie. */
  sicht: Sichtroh;
  aus: Kipunkt | null;
  /** `geaendert` des Eintrags, wie er vorlag. Gilt inzwischen ein anderer, überschreibt der Kern nichts. */
  fassung?: string | null;
}
export type Kientscheidung = Omit<Kientwurf, "id" | "fassung"> & { id: string; erstellt: string; geaendert: string };
export interface Kientscheidungsliste {
  /** Die zuletzt geänderte zuerst, auch aufgehobene. */
  eintraege: Kientscheidung[];
  /** Zu jeder genannten Kennung der Titel. Fehlt der Artikel, fehlt sie hier. */
  titel: Record<string, string>;
  unlesbar: string[];
}
export interface Kipruefstand {
  artikel: string;
  titel: string;
  wann: string;
  art: Kiart;
  modell: string;
  /** Der Artikel hat noch die geprüfte Fassung. */
  aktuell: boolean;
  akte: string;
}
/** Kosten und Aufträge gelten für diesen Monat. */
export interface Kiuebersicht {
  profile: { id: string; name: string; kosten: number; auftraege: number }[];
  modelle: { id: string; name: string; kosten: number }[];
  verbraucht: number;
  reserviert: number;
  frei: number;
  /** Davon für die Sätze der Figuren. */
  reaktionen?: number;
  offen: number;
  berichte: { anzahl: number; bytes: number; unlesbar: number };
}

/* KI: Profile, Vorlagen und Bildangaben (0.5.0, Schritt 6). */
export type Kiemblem = "feder" | "bild" | "funke" | "werkzeug" | "buch" | "auge";
export type Kiereignis = "gestartet" | "fertig" | "nichts_gefunden" | "gescheitert" | "angenommen" | "abgelehnt";
/** Wie die App spricht. Nichts davon geht an die KI. */
export interface Kifigur {
  name: string;
  /** Nur „<Kennung>.<Endung>“ in `profile/bilder`. */
  portraet: string | null;
  hintergrund: string | null;
  /** In der Form #rrggbb. Fehlt sie, gilt die Akzentfarbe. */
  farbe: string | null;
  emblem: Kiemblem;
  persoenlichkeit: string;
  sprachstil: string;
  begruessungen: string[];
  reaktionen: Partial<Record<Kiereignis, string>>;
  /** Je Lage ein eigenes Bild, benannt wie das Porträt (0.5.6). */
  mimiken?: Partial<Record<Kilage, string>>;
  /** Je Lage mehrere Sprüche (0.5.6). Die Begrüßungen stehen in `begruessungen`. */
  sprueche?: Partial<Record<Kilage, string[]>>;
  ausfuehrlichkeit: "knapp" | "normal" | "ausfuehrlich";
  tonfall: "sachlich" | "herzlich" | "foermlich";
}
/** Worauf eine Figur mit eigenem Bild und eigenen Sprüchen reagiert (0.5.6). */
export type Kilage =
  | "begruessung" | "gestartet" | "fertig" | "viele_widersprueche" | "widerspruch" | "unklar" | "hinweis" | "nichts_gefunden" | "gescheitert"
  | "angenommen" | "abgelehnt" | "falsch_verstanden" | "aendere_selbst" | "eigener_artikel" | "dritte_ablehnung" | "nach_mitternacht" | "bedenken";
/** Welches Bild einer Figur gemeint ist (Schritt 7). */
export type Kifigurbild = "portraet" | "hintergrund" | { mimik: Kilage };
/** Was in einer Figurdatei steht, bevor etwas eingelesen ist (0.5.6). */
export interface Kifigurvorschau {
  pfad: string;
  pruefwert: string;
  /** Für welches Profil die Figur gedacht ist. */
  profil: string;
  name: string;
  persoenlichkeit: string;
  grundbild: boolean;
  hintergrund: boolean;
  mimiken: Kilage[];
  sprueche: Partial<Record<Kilage, number>>;
}
export interface Kiprofil {
  format: number;
  /** 3 bis 40 Zeichen aus a-z, 0-9 und dem Bindestrich. */
  id: string;
  name: string;
  beschreibung: string;
  funktionen: Kiart[];
  modell: string;
  /** So viele verwandte Artikel gehen höchstens mit, 0 bis 15. */
  verwandte: number;
  figur: Kifigur;
}
export interface Kiprofilanzeige {
  profil: Kiprofil;
  /** Die App liefert eines mit dieser Kennung mit. */
  standard: boolean;
  /** Ein mitgeliefertes, das geändert ist und sich zurücksetzen lässt. */
  geaendert: boolean;
  portraet_pfad: string | null;
  hintergrund_pfad: string | null;
  /** Je Lage das Bild, das es wirklich gibt (0.5.6). */
  mimik_pfade?: Partial<Record<Kilage, string>>;
  /** Neue Sätze, die Claude schrieb. Sie gehören nicht zum Profil. */
  vorrat?: { begruessungen: string[]; gestartet: string[] };
}
export interface Kiprofilliste {
  profile: Kiprofilanzeige[];
  /** Dateien, die sich nicht lesen lassen. */
  unlesbar: string[];
}
export interface Kivorlage {
  format: number;
  id: string;
  name: string;
  profil: string;
  text: string;
  geaendert: string;
}
export interface Kivorlagenliste {
  vorlagen: Kivorlage[];
  /** Dateien, die sich nicht lesen lassen. */
  unlesbar: string[];
}
export interface Kibildwahl {
  /** Ab dem Medienordner, so wie in `Kiwunsch.bilder`. */
  pfad: string;
  /** Der ganze Pfad, zum Anzeigen. */
  datei: string;
  /** Falsch bei Bildern, die die App nicht öffnen kann, etwa AVIF. */
  lesbar: boolean;
  beschrieben: boolean;
}
export interface Kibildangabenzeile {
  pfad: string;
  datei: string;
  beschreibung: string;
  schlagworte: string[];
  artikel: { kennung: string; titel: string }[];
  modell: string | null;
  akte: string | null;
  geaendert: string;
  /** Das Bild ist nicht mehr das beschriebene. */
  ausgetauscht: boolean;
}
/** Was sich an einem Auftrag geändert hat. Nie Titel oder Text. */
export interface Kiauftragsnachricht {
  id: string;
  bereich: string;
  art: Kiart | null;
  stufe: Kilaufstufe | "fertig" | "abgebrochen" | "gescheitert";
  fertig?: number;
  gesamt?: number;
}
export const ladeKivorschau = (wunsch: Kiwunsch) => invoke<Kivorschau>("ki_vorschau", { wunsch });
/** Startet nur, wenn `abdruck` noch der aus der Vorschau ist. Liefert die Kennung der Akte. */
export const starteKiauftrag = (wunsch: Kiwunsch, abdruck: string) => invoke<string>("ki_starten", { wunsch, abdruck });
// ---------- Blickwinkel (0.5.9) ----------
export type Kiurteil = "traegt" | "kleinigkeiten" | "bedenken";
export interface Kibeleg {
  artikel: string;
  titel: string;
  absatz: string | null;
  /** Wörtlich, von der App im Artikel gefunden. */
  zitat: string;
  was: string;
  geheim: boolean;
}
export interface Kistimme {
  profil: string;
  /** „offen“ heißt: noch nicht gefragt, oder unterbrochen, wenn nichts mehr läuft. */
  stand: "offen" | "fertig" | "gescheitert";
  meldung: string | null;
  urteil: Kiurteil | null;
  saetze: string[];
  belege: Kibeleg[];
  /** So viele Belege standen nicht wörtlich im Artikel und fehlen. */
  verworfen: number;
  kosten: number;
}
export interface Kiblickwinkel {
  id: string;
  wann: string;
  modell: string;
  /** Der beurteilte zuerst. */
  gelesen: Kimitgeschickt[];
  ausgelassen: Kiausgelassen[];
  mit_bild: boolean;
  stimmen: Kistimme[];
  /** Der Artikel sieht heute anders aus als beim Fragen. */
  geaendert: boolean;
  laeuft: boolean;
}
export interface Kiblickwinkelwunsch {
  bereich: string;
  artikel: string;
  /** Die verbundenen Artikel. Fehlt die Liste, schlägt die App sie vor. */
  dazu?: string[];
  /** Nur die fehlenden Stimmen dieser Runde. */
  zu?: string;
}
export interface Kiblickwinkelvorschau {
  modell: string;
  artikel: Kimitgeschickt[];
  angebot: Pick<Kimitgeschickt, "kennung" | "titel" | "grund">[];
  ausgelassen: Kiausgelassen[];
  mit_geheimem: number;
  entscheidungen: number;
  mit_bild: boolean;
  profile: string[];
  hoechstens: number;
  abdruck: string;
  hindernis: string | null;
}
export const ladeKiblickwinkelvorschau = (wunsch: Kiblickwinkelwunsch) => invoke<Kiblickwinkelvorschau>("ki_blickwinkel_vorschau", { wunsch });
/** Startet nur, wenn `abdruck` noch der aus der Vorschau ist. Liefert die Kennung der Runde. */
export const holeKiblickwinkel = (wunsch: Kiblickwinkelwunsch, abdruck: string) => invoke<string>("ki_blickwinkel_einholen", { wunsch, abdruck });
/** Was zu einem Artikel gespeichert ist, die neueste Runde zuerst. */
export const ladeKiblickwinkel = (bereich: string, artikel: string) => invoke<Kiblickwinkel[]>("ki_blickwinkel", { bereich, artikel });

/** „messung“ bricht die Messung ab. */
export const brichKiauftragAb = (id: string) => invoke<void>("ki_abbrechen", { id });
export const ladeKiauftraege = (bereich: string) => invoke<Kiauftragsliste>("ki_auftraege", { bereich });
export const ladeKiakte = (bereich: string, id: string) => invoke<Kiaktenansicht>("ki_akte", { bereich, id });
/** Schreibt einen Vorschlag in den Artikel. `text` ist der bearbeitete, `null` nimmt den Vorschlag. */
export const nimmKivorschlagAn = (bereich: string, akte: string, vorschlag: number, text: string | null, bestaetigt: Kinachfrage[], neuigkeit: boolean) =>
  invoke<Kiannahme>("ki_annehmen", { bereich, akte, vorschlag, text, bestaetigt, neuigkeit });
export const nimmKiaenderungZurueck = (bereich: string, eintrag: string, bestaetigt: boolean) => invoke<Kiruecknahme>("ki_zuruecknehmen", { bereich, eintrag, bestaetigt });
/** `entwurf` gehört zu „beabsichtigt“ und „entschieden“: Daraus wird ein Eintrag im Archiv. */
export const setzeKibescheid = (bereich: string, punkt: Kipunkt, bescheid: Kibescheid, entwurf?: Kientwurf) =>
  invoke<Kiaktenansicht>("ki_bescheid", { bereich, punkt, bescheid, entwurf: entwurf ?? null });
export const ladeKiuebersicht = (bereich: string) => invoke<Kiuebersicht>("ki_uebersicht", { bereich });
export const ladeKientscheidungen = (bereich: string) => invoke<Kientscheidungsliste>("ki_entscheidungen", { bereich });
export const speichereKientscheidung = (bereich: string, entwurf: Kientwurf) => invoke<Kientscheidung>("ki_entscheidung_speichern", { bereich, entwurf });
/** Was wann geprüft wurde, je Artikel die neueste Prüfung. */
export const ladeKipruefstand = (bereich: string) => invoke<Kipruefstand[]>("ki_pruefstand", { bereich });
/** Was angenommen wurde. */
export const ladeKiprotokoll = (bereich: string) => invoke<Kiprotokoll>("ki_protokoll", { bereich });
export const ladeKiprofile = () => invoke<Kiprofilliste>("ki_profile");
export const speichereKiprofil = (profil: Kiprofil) => invoke<Kiprofilanzeige>("ki_profil_speichern", { profil });
/** Setzt ein mitgeliefertes auf den Standard zurück, ein eigenes ist danach weg. */
export const entferneKiprofil = (id: string) => invoke<Kiprofilliste>("ki_profil_entfernen", { id });
/** Öffnet die Dateiauswahl. Liefert null, wenn der Nutzer abbricht. */
export const holeKiprofilAusDatei = () => invoke<Kiprofilanzeige | null>("ki_profil_aus_datei");
/** Öffnet die Dateiauswahl und kopiert das Bild zum Profil. Liefert null, wenn der Nutzer abbricht. */
export const waehleKifigurbild = (profil: string, welches: Kifigurbild) => invoke<Kiprofilanzeige | null>("ki_figurbild_waehlen", { profil, welches });
export const entferneKifigurbild = (profil: string, welches: Kifigurbild) => invoke<Kiprofilanzeige>("ki_figurbild_entfernen", { profil, welches });
export const waehleKifigurdatei = () => invoke<Kifigurvorschau | null>("ki_figurdatei_waehlen");
/** `dazu` steht nur bei `nurSprueche` da. */
export const liesKifigurEin = (profil: string, v: Kifigurvorschau, nurSprueche: boolean) =>
  invoke<{ anzeige: Kiprofilanzeige; dazu: number | null }>("ki_figurdatei_einlesen", { profil, pfad: v.pfad, pruefwert: v.pruefwert, nurSprueche });
export const ladeKivorlagen = () => invoke<Kivorlagenliste>("ki_vorlagen");
/** Ohne `id` entsteht eine neue. */
export const speichereKivorlage = (vorlage: Pick<Kivorlage, "name" | "profil" | "text"> & Partial<Kivorlage>) => invoke<Kivorlagenliste>("ki_vorlage_speichern", { vorlage });
export const entferneKivorlage = (id: string) => invoke<Kivorlagenliste>("ki_vorlage_entfernen", { id });
/** Die Bilder, die in einem Artikel stehen. */
export const ladeKiartikelbilder = (bereich: string, artikel: string) => invoke<Kibildwahl[]>("ki_artikelbilder", { bereich, artikel });
export const ladeKibildangaben = (bereich: string) => invoke<Kibildangabenzeile[]>("ki_bildangaben", { bereich });
export const nimmKibildAn = (bereich: string, akte: string, nr: number, beschreibung: string, schlagworte: string[], artikel: string[]) =>
  invoke<Kiaktenansicht>("ki_bild_annehmen", { bereich, akte, nr, beschreibung, schlagworte, artikel });
export const entferneKibildangabe = (bereich: string, pfad: string) => invoke<Kibildangabenzeile[]>("ki_bildangabe_entfernen", { bereich, pfad });
/** Hebt eine beschädigte Datei daneben auf und beginnt eine leere. */
export const legeKibildangabenBeiseite = (bereich: string) => invoke<Kibildangabenzeile[]>("ki_bildangaben_beiseitelegen", { bereich });
export const messeKi = (abdruck: string) => invoke<Kimessergebnis>("ki_messen", { abdruck });
export const ladeKimessstand = () => invoke<Kimessstand>("ki_messstand");

/* Vermittlungsdienst (Schritt 12a): Server-Übersicht und Rück-Sicherungen. */
export interface Dienstuebersicht {
  version: string;
  gestartet: number;
  belegt: number;
  speicher_gesamt: number | null;
  speicher_frei: number | null;
  dateien: number;
  letzte_rueck_sicherung: number | null;
}
export interface Ruecksicherung {
  datei: string;
  zeit: number;
  groesse: number;
}
export interface Dienststand {
  eingerichtet: boolean;
  adresse: string;
  fingerabdruck: string | null;
  uebersicht: Dienstuebersicht | null;
  problem: string | null;
  ruecksicherungen: Ruecksicherung[];
  ruecksicherung_problem: string | null;
  ordner: string | null;
  /** Ob Spieler auf die Version der Spielleitung nachziehen müssen. */
  pflicht: boolean;
}
export const ladeDienststand = () => invoke<Dienststand>("dienst_stand");
export const richteDienstEin = (adresse: string, ersetzen: boolean) => invoke<Dienststand>("dienst_einrichten", { adresse, ersetzen });
export const entferneDienst = () => invoke<Dienststand>("dienst_entfernen");
export const sichereDienstZurueck = () => invoke<Dienststand>("dienst_ruecksichern");
export const spieleDienstZurueck = (datei: string) => invoke<Dienststand>("dienst_zurueckspielen", { datei });

/* Spielerkonten über den Server (Schritt 12b). */
export interface Geraet {
  kennung: string;
  name: string;
  erste: number;
  letzter: number;
  dieses: boolean;
}
export interface Serverkonto {
  kennung: string;
  /** „wartet“ (Einladung offen), „aktiv“ oder „gesperrt“. */
  status: string;
  zweifaktor: boolean;
  email: boolean;
  letzte_anmeldung: number | null;
  einladung_bis: number | null;
  geraete: Geraet[];
  resetfach: boolean;
  /** Name und Fehlen nennt erst ein Server ab 0.4.9. */
  name?: string;
  anzeigename?: string;
  /** Seit wann es in der Liste der Spielleitung fehlt. */
  fehlt_seit?: number | null;
}
export interface Serverkonten {
  konten: Serverkonto[];
  /** Falsch oder leer: Der Server ist älter als 0.4.9. */
  kennt_geloeschte?: boolean;
  /** Ohne Wert müssen Spieler nicht nachziehen. */
  mindestversion: string | null;
}
export interface Mailstand {
  eingerichtet: boolean;
  host: string;
  port: number;
  benutzer: string;
  absender: string;
}
export const ladeServerkonten = () => invoke<Serverkonten | null>("dienst_konten");
/** Löscht ein Konto, das es nur noch auf dem Server gibt. */
export const loescheServerkonto = (konto: string) => invoke<Serverkonten | null>("dienst_konto_loeschen", { konto });
export const gleicheKontenAb = () => invoke<Serverkonten | null>("dienst_konten_abgleichen");
export const setzePflichtUpdate = (an: boolean) => invoke<Serverkonten | null>("dienst_pflicht", { an });
export const ladeMailstand = () => invoke<Mailstand>("dienst_mail");
export const speichereMail = (host: string, port: number, benutzer: string, absender: string, token: string) =>
  invoke<Mailstand>("dienst_mail_speichern", { host, port, benutzer, absender, token });
export const schickeProbemail = (an: string) => invoke<void>("dienst_mail_probe", { an });

export const ladeSpielerserver = () => invoke<{ adresse: string; name: string } | null>("spieler_server");
/** Liest den Einladungscode oder den ganzen Link und fragt den Server, wem er gehört. */
export const pruefeEinladung = (eingabe: string) => invoke<{ name: string; anzeigename: string }>("spieler_einladung_pruefen", { eingabe });
/** `altes` ist das Passwort von vor einem Zwangs-Reset; damit bleiben die eigenen Notizen auf diesem PC lesbar. */
export const nimmEinladungAn = (neues: string, altes: string | null = null) => invoke<Spielerantwort>("spieler_einladung_annehmen", { neues, altes });

/** Was ein Spieler über seine Anmeldung und seinen Ordner wissen sollte (0.4.9). */
export interface Spielerlage {
  /** Nur auf diesem PC angemeldet, weil der Server nicht erreichbar war. */
  nur_hier: boolean;
  /** Dabei wahr, sobald der Server wieder antwortet. */
  server_da: boolean;
  /** Eigenes, das noch mit einem alten Passwort verschlossen beiseiteliegt. */
  alte_daten: { dateien: number; oeffenbar: boolean } | null;
}
export const ladeSpielerlage = () => invoke<Spielerlage>("spieler_lage");
export const oeffneAlteDaten = (altes: string) => invoke<Spielerlage>("spieler_alte_daten_oeffnen", { altes });
export const fordereResetmailAn = (name: string) => invoke<void>("spieler_reset_anfordern", { name });
export const setzeMitMailcodeZurueck = (name: string, mailcode: string, code: string | null, neues: string) =>
  invoke<Spielerantwort>("spieler_reset", { name, mailcode, code, neues });
export const ladeGeraete = () => invoke<Geraet[]>("spieler_geraete");
export const benenneGeraetUm = (kennung: string, name: string) => invoke<Geraet[]>("spieler_geraet_umbenennen", { kennung, name });
/** Ohne Kennung: alle anderen Geräte („Überall abmelden“). */
export const meldeGeraeteAb = (kennung: string | null) => invoke<Geraet[]>("spieler_geraete_abmelden", { kennung });
/** Die Version, die der Server verlangt, wenn diese App zu alt ist. */
export const ladePflichtversion = () => invoke<string | null>("pflichtversion");

/* Das gemeinsame Archiv (Schritt 12c). */
export interface Archivlage {
  /** „hochladen“ oder „laden“, solange etwas läuft. */
  laeuft: string | null;
  fertig: number;
  gesamt: number;
  /** Beim Laden: schon geladene Byte (0.4.1). */
  bytes?: number;
  problem: string | null;
  /** Wann zuletzt alles da war (Spieler) oder hochgeladen wurde. */
  zuletzt: number | null;
  /** Beim Spieler: Für sein Konto liegt noch kein Wiki bereit, und hier ist keines. */
  ohne_stand?: boolean;
}
export interface Hochgeladen {
  konten: number;
  unveraendert: number;
  neue_teile: number;
  bytes: number;
  entfernte_teile: number;
  zu_gross: string[];
  ohne_schluessel: string[];
}
export interface Archivergebnis {
  stand: string;
  welten: string[];
  neu: number;
  geaendert: number;
  entfernt: number;
}
/** Die Konten, für die schon ein Wiki auf dem Server liegt; `null` ohne Server. */
export const ladeArchivkonten = () => invoke<string[] | null>("archiv_konten");
export const ladeArchivlage = () => invoke<Archivlage>("archiv_lage");
/** `trotzdem`: auch wenn dieser PC nicht mit den anderen Geräten abgeglichen ist, nach Rückfrage. */
export const ladeWikiHoch = (trotzdem = false) => invoke<Hochgeladen>("archiv_hochladen", { trotzdem });
export const gleicheWikiAb = () => invoke<Archivergebnis | null>("spieler_archiv_abgleichen");

// ---------- Wiki-Statistiken und Datensammler (Schritt 13) ----------

/** Ein Artikel in einer Rangliste mit seiner Zahl (Wörter, Verweise oder Sekunden seit 1970 bei „zuletzt“). */
export interface Platz {
  kennung: string;
  titel: string;
  typ: string;
  zahl: number;
}
export interface Posten {
  name: string;
  anzahl: number;
}
export interface Kategoriezahl {
  kennung: string;
  name: string;
  anzahl: number;
  woerter: number;
  unter: Posten[];
}
export interface Werkstatt {
  staende: Posten[];
  ohne_stand: number;
  verwaist: number;
  verweise_ohne_ziel: number;
  mit_toten_verweisen: number;
  geheim: { offen: number; teils_geheim: number; einzeln: number; nur_spielleitung: number };
  wochen: { beginn: string; neu: number; geaendert: number }[];
  verlauf: { monat: string; anzahl: number }[];
}
export interface Gelesen {
  bereich: string;
  kennung: string;
  titel: string;
  typ: string;
  lesungen: number;
  sekunden: number;
}
export interface Statistik {
  artikel: number;
  kategorien: Kategoriezahl[];
  ohne_kategorie: number;
  woerter: number;
  laengste: Platz[];
  mit_bild: number;
  lebewesen: { lebendig: number; tot: number; unbekannt: number };
  meistverlinkt: Platz[];
  /** Alle Verlinkungen zusammen (0.4.1). */
  verlinkungen?: number;
  ohne_eigene_verweise: number;
  zeit: { mit: number; zeitlos: number; ohne: number; abschnitte: Posten[]; anderer_kalender: number };
  zuletzt: Platz[];
  /** Nur für die Spielleitung. */
  werkstatt: Werkstatt | null;
  eigenes: { meistgelesen: Gelesen[]; sekunden_gesamt: number; sekunden_jahr: number; sekunden_heute: number; laengste_streak: number };
  spielleitung: boolean;
}
/** Wofür die Statistik eine Liste von Artikeln öffnet. */
export type Statistikauswahl =
  | { art: "verwaist" | "ohne-eigene-verweise" | "mit-toten-verweisen" | "lebendig" | "tot" | "unbekannt" | "mit-zeit" | "zeitlos" | "ohne-zeit" | "ohne-stand" | "offen" | "teils-geheim" | "einzeln" | "nur-spielleitung" }
  | { art: "stand"; name: string }
  | { art: "abschnitt"; name: string };

export const ladeStatistik = (id: string) => invoke<Statistik>("wiki_statistik", { id });
export const ladeStatistikliste = (id: string, auswahl: Statistikauswahl) => invoke<Kurz[]>("wiki_statistik_liste", { id, auswahl });
/** KI-Export: `text` fehlt, wenn ohne Geheimes nichts übrig bleibt. */
export const ladeKiExport = (id: string, kennung: string, teil: "artikel" | "beitraege", mitGeheimem: boolean) =>
  invoke<{ text: string | null; ausgelassen: boolean }>("wiki_ki_export", { id, kennung, teil, mitGeheimem });
// ---------- Kaiserle (0.4.6) ----------

export type Raetselart = "charakter" | "ort";
export type Vergleich = "gleich" | "teilweise" | "anders" | "mehr" | "weniger";
export interface Raetselstatistik {
  gespielt: number;
  geloest: number;
  /** Wie oft mit 1, 2, … Versuchen gelöst. */
  verteilung: number[];
  serie: number;
  laengste: number;
}
export interface Raetselansicht {
  art: Raetselart;
  lage: "offen" | "geloest" | "verloren" | "entfaellt" | "leer";
  versuche: number;
  hinweise: { name: string; wert: string }[];
  /** Freigeschaltete Tipps aus dem Artikel (0.5.5). */
  aus_artikel: string[];
  weitere: number;
  tipps: { titel: string; richtig: boolean; vergleich: { name: string; wert: string; ergebnis: Vergleich }[] }[];
  /** Erst, wenn das Rätsel beendet ist. */
  loesung: { kennung: string; titel: string } | null;
  statistik: Raetselstatistik;
}
export interface Raetselseite {
  tag: string;
  raetsel: Raetselansicht[] | null;
}
export interface Raetselvorschlag {
  kennung: string;
  titel: string;
  typ: string;
}
export const ladeRaetsel = (id: string) => invoke<Raetselseite>("raetsel_seite", { id });
export const rate = (id: string, tag: string, art: Raetselart, kennung: string) => invoke<Raetselseite>("raetsel_raten", { id, tag, art, kennung });
/** Wer heute fertig ist, außer einem selbst. Fehlt, solange man es nicht selbst ist. */
/** Das Bild zur Lösung, erst wenn dieses Rätsel beendet ist (0.6.7). */
export const ladeLoesungsbild = (id: string, tag: string, art: Raetselart) => invoke<{ bild: string; mitte: Bildmitte | null } | null>("raetsel_aufloesung", { id, tag, art });
export type Mitspielende = Partial<Record<Raetselart, { name: string; geloest: boolean; versuche: number }[]>>;
export const gleicheRaetselAb = (id: string) => invoke<{ seite: Raetselseite; andere: Mitspielende | null }>("raetsel_abgleichen", { id });
export const ladeRaetselvorschlaege = (id: string, art: Raetselart, text: string) => invoke<Raetselvorschlag[]>("raetsel_vorschlaege", { id, art, text });
export const ladeRaetselausschluss = (id: string) => invoke<{ kennung: string; titel: string }[]>("raetsel_ausschluss", { id });
/** Nur Anzahlen: Auch die Spielleitung spielt mit (0.5.5). */
export interface Tippstand {
  art: Raetselart;
  geeignet: number;
  vollstaendig: number;
  geaendert: number;
  aktiv: boolean;
}
export interface Einlesebericht {
  uebernommen: number;
  verborgen: number;
  geaendert: number;
  titel: number;
  unvollstaendig: number;
  unbekannt: number;
}
export const ladeTippstand = (id: string) => invoke<Tippstand[]>("raetsel_tippstand", { id });
export const liesTippsEin = (id: string) => invoke<{ bericht: Einlesebericht; stand: Tippstand[] } | null>("raetsel_tipps_einlesen", { id });
export const schliesseRaetselAus = (id: string, kennung: string, aus: boolean) => invoke<{ kennung: string; titel: string }[]>("raetsel_ausschliessen", { id, kennung, aus });

// ---------- Spiele und Ranglisten (0.6.24) ----------

export type Spiellage = "fehlt" | "offen" | "angefangen" | "fertig";
export type Ratestufe = "leicht" | "mittel" | "schwer";
export type Ranglistenart = "kaiserle" | "hoeher" | "raten" | "zeitstrahl" | "wettlauf" | "jahr" | "vierer";
export interface Namensantwort {
  kennung: string;
  titel: string;
}
export interface Tageszeile {
  lage: Spiellage;
  erledigt: number;
  von: number;
}
export interface Zeitkarte extends Namensantwort {
  art: "geburt" | "tod" | "ereignis";
  /** Fehlt, solange die Karte nicht liegt. */
  jahr: string | null;
}
export interface Zeitansicht {
  moeglich: boolean;
  laeuft: boolean;
  fertig: boolean;
  vollstaendig: boolean;
  punkte: number;
  rekord: number;
  gelegt: Zeitkarte[];
  aktuell: Zeitkarte | null;
  /** Nach einem Fehler: wohin die Karte kam und wohin sie gehört. */
  falsch: number | null;
  richtig: number | null;
}
export interface Spieleuebersicht {
  kaiserle: Tageszeile;
  hoeher: Tageszeile;
  raten: Tageszeile;
  wettlauf: Tageszeile;
  jahr: Tageszeile;
  vierer: Tageszeile;
  serie: number;
  laengste: number;
  zeitstrahl: Zeitansicht;
  blind_laeuft: boolean;
  blind_listen: number;
}
export interface Hoeherkarte extends Namensantwort {
  /** Fehlt, solange er zu raten ist. */
  wert: string | null;
  richtig: boolean | null;
}
export interface Hoeherseite {
  tag: string;
  spiel: {
    lage: Spiellage;
    messung: "laenge" | "erwaehnungen" | "geburt" | "tod" | "";
    gruppe: "charaktere" | "orte" | "voelker" | "organisationen" | "familien" | "ereignisse" | "";
    punkte: number;
    hoechstens: number;
    geloest: boolean;
    karten: Hoeherkarte[];
  };
}
export interface Rateansicht {
  stufe: Ratestufe;
  lage: Spiellage;
  punkte: number;
  hoechstens: number;
  antworten: Namensantwort[];
  geloest: boolean;
  antwort: string | null;
  /** Erst nach der Antwort. */
  loesung: Namensantwort | null;
}
export interface Rateseite {
  tag: string;
  stufen: Rateansicht[];
}
export interface Blindgruppe {
  typ: string;
  unter: string | null;
}
export interface Blindliste {
  id: string;
  tag: string;
  motto: string;
  plaetze: Namensantwort[];
  fremd: { name: string; plaetze: Namensantwort[] } | null;
  text: string;
  code: string | null;
}
export interface Blindansicht {
  lauf: { motto: string; schritt: number; plaetze: (Namensantwort | null)[]; aktuell: Namensantwort | null; gegen: string | null } | null;
  /** Die neueste zuerst. */
  listen: Blindliste[];
}
export interface Blindkategorie {
  typ: string;
  name: string;
  anzahl: number;
  unter: [string, number][];
}
export interface Rangplatz {
  platz: number;
  ich: boolean;
  konto: string;
  name: string;
  punkte: number;
  geloest: number;
  /** Durchschnitt in Hundertsteln, nur bei Kaiserle. */
  versuche?: number;
}
export interface Rangtafel {
  bis: string;
  monat: Rangplatz[];
  gesamt: Rangplatz[];
}
export interface Spielergebnis {
  konto: string;
  name: string;
  punkte: number;
  geloest: boolean;
}
export type Spielergebnisse = Partial<Record<"hoeher" | Ratestufe | "wettlauf" | "jahr" | "vierer", Spielergebnis[]>>;

// ---------- Wiki-Wettlauf, Jahr schätzen, Vierergruppen (0.6.25) ----------

export type Laufschritt = { zu: string } | "zurueck" | "aufgeben";
export interface Laufseite {
  tag: string;
  spiel: {
    lage: Spiellage;
    stufen: number;
    hoechstens: number;
    start: Namensantwort | null;
    ziel: Namensantwort | null;
    hier: Namensantwort | null;
    /** Ob es ein Zurück gibt. */
    zurueck: boolean;
    /** Ohne Artikel: ein Schritt zurück. */
    weg: { artikel: Namensantwort | null }[];
    punkte: number;
    geloest: boolean;
    aufgegeben: boolean;
    /** Erst am Ende. */
    kuerzester: Namensantwort[];
  };
  /** Die ersten Zeilen des Ziels. */
  zielanfang: string;
  /** Der Artikel, in dem man steht, als HTML je Absatz. */
  text: string[];
}
export interface Jahrseite {
  tag: string;
  spiel: {
    lage: Spiellage;
    punkte: number;
    von: number;
    beantwortet: { text: string | null; geschaetzt: string; jahr: string | null; punkte: number; artikel: Namensantwort | null }[];
    frage: string | null;
  };
}
export interface Viererseite {
  tag: string;
  spiel: {
    lage: Spiellage;
    punkte: number;
    geloest: boolean;
    fehler: number;
    hoechstens: number;
    felder: { nr: number; titel: string }[];
    gruppen: { stufe: number; name: string; mitglieder: Namensantwort[]; gefunden: boolean }[];
  };
  /** Nur als Antwort auf „Prüfen“. */
  ergebnis: "richtig" | "fast" | "falsch" | "schon" | null;
}
export const ladeWettlauf = (id: string) => invoke<Laufseite>("spiele_wettlauf", { id });
export const laufeWeiter = (id: string, tag: string, stufe: number, schritt: Laufschritt) => invoke<Laufseite>("spiele_wettlauf_schritt", { id, tag, stufe, schritt });
export const ladeJahr = (id: string) => invoke<Jahrseite>("spiele_jahr", { id });
export const schaetzeJahr = (id: string, tag: string, karte: number, jahr: number, davor: boolean | null) => invoke<Jahrseite>("spiele_jahr_schaetzen", { id, tag, karte, jahr, davor });
export const ladeVierer = (id: string) => invoke<Viererseite>("spiele_vierer", { id });
export const pruefeVierer = (id: string, tag: string, felder: number[]) => invoke<Viererseite>("spiele_vierer_pruefen", { id, tag, felder });

/** Die Rätseldateien der Spielleitung. Hier stehen nur Anzahlen. */
export interface Vorratslage {
  tage: number;
  ersatz: number;
  /** Der letzte Tag mit Rätsel. */
  bis: string | null;
  warnen: boolean;
}
export interface Raetselvorrat {
  jahr: Vorratslage;
  vierer: Vorratslage;
}
export interface Einlesezahl {
  uebernommen: number;
  zurueckgehalten: number;
  schon_da: number;
  tage: number;
}
export const ladeRaetselvorrat = (id: string) => invoke<Raetselvorrat>("spiele_vorrat", { id });
export const liesRaetselEin = (id: string) => invoke<{ bericht: { jahr: Einlesezahl | null; vierer: Einlesezahl | null }; vorrat: Raetselvorrat } | null>("spiele_raetsel_einlesen", { id });

export const ladeSpiele = (id: string) => invoke<{ tag: string; spiele: Spieleuebersicht | null }>("spiele_seite", { id });
export const ladeHoeher = (id: string) => invoke<Hoeherseite>("spiele_hoeher", { id });
export const antworteHoeher = (id: string, tag: string, schritt: number, hoeher: boolean) => invoke<Hoeherseite>("spiele_hoeher_antworten", { id, tag, schritt, hoeher });
export const ladeRaten = (id: string) => invoke<Rateseite>("spiele_raten", { id });
export const antworteRaten = (id: string, tag: string, stufe: Ratestufe, kennung: string) => invoke<Rateseite>("spiele_raten_antworten", { id, tag, stufe, kennung });
export const ladeSpielnamen = (id: string, text: string) => invoke<Namensantwort[]>("spiele_namen", { id, text });
/** Nur die Bytes: Dateiname und Pfad nennt der Kern hier nie. Leer heißt, das Bild fehlt auf diesem Gerät. */
export const ladeKartenbild = (id: string, kennung: string) => invoke<ArrayBuffer>("spiele_kartenbild", { id, kennung });
export const ladeRatebild = (id: string, tag: string, stufe: Ratestufe) => invoke<ArrayBuffer>("spiele_ratebild", { id, tag, stufe });
export const ladeZeitstrahl = (id: string) => invoke<Zeitansicht>("spiele_zeitstrahl", { id });
export const beginneZeitstrahl = (id: string) => invoke<Zeitansicht>("spiele_zeitstrahl_beginnen", { id });
export const legeZeitkarte = (id: string, stelle: number, punkte: number) => invoke<Zeitansicht>("spiele_zeitstrahl_legen", { id, stelle, punkte });
export const ladeBlind = (id: string) => invoke<Blindansicht & { kategorien: Blindkategorie[] }>("spiele_blind", { id });
export const zaehleBlind = (id: string, gruppen: Blindgruppe[]) => invoke<number>("spiele_blind_zahl", { id, gruppen });
export const beginneBlind = (id: string, gruppen: Blindgruppe[], anzahl: number, motto: string) => invoke<Blindansicht>("spiele_blind_beginnen", { id, gruppen, anzahl, motto });
export const beginneBlindMitCode = (id: string, code: string) => invoke<Blindansicht>("spiele_blind_code", { id, code });
export const setzeBlind = (id: string, schritt: number, platz: number) => invoke<Blindansicht>("spiele_blind_setzen", { id, schritt, platz });
export const verwirfBlind = (id: string) => invoke<Blindansicht>("spiele_blind_abbrechen", { id });
export const loescheBlind = (id: string, liste: string) => invoke<Blindansicht>("spiele_blind_loeschen", { id, liste });
export const ladeRangliste = (id: string, liste: Ranglistenart) => invoke<Rangtafel | null>("spiele_rangliste", { id, liste });
/** Wer heute fertig ist; `null` ohne Server. */
export const gleicheSpieleAb = (id: string) => invoke<Spielergebnisse | null>("spiele_abgleichen", { id });

/** Der Ordner „Wiki-Texte“ (0.5.5): alle Artikel als Kopie zum Lesen, nur auf diesem PC. */
export interface Textstand {
  an: boolean;
  ordner: string;
  cloud: boolean;
  artikel: number | null;
  problem: string | null;
  verwaist: string[];
}
/** „Für KI zusammenstellen“ (0.5.8): eine Datei mit den Kernartikeln und allen Stellen, die sie erwähnen. */
export interface Kizusammenstellung {
  zeichen: number;
  grenze: number;
  kern: string[];
  fundstellen: number;
  ausgelassen: string[];
  geheim: boolean;
}
export const ladeKizusammenstellung = (id: string, kern: string[], auftrag: string) => invoke<Kizusammenstellung>("ki_zusammenstellung", { id, kern, auftrag });
/** Der gewählte Ort oder `null`, wenn der Dialog abgebrochen wurde. */
export const sichereKizusammenstellung = (id: string, kern: string[], auftrag: string) => invoke<string | null>("ki_zusammenstellung_sichern", { id, kern, auftrag });
export const ladeTextstand = () => invoke<Textstand>("wikitexte_stand");
export const schalteWikitexteEin = (passwort: string | null) => invoke<Textstand>("wikitexte_einschalten", { passwort });
export const schalteWikitexteAus = () => invoke<{ stand: Textstand; eigene_dateien: boolean }>("wikitexte_ausschalten");

export const ladeStatistiktext = (id: string) => invoke<string>("wiki_statistik_text", { id });
export const setzeBogenplaetze = (plaetze: { name: string; inhalt: string }[]) => invoke<Allgemein>("bogenplaetze_setzen", { plaetze });
/** Macht aus dem Druckblatt im Fenster eine PDF (0.6.26). `false` heißt abgebrochen. */
export const speichereBogenPdf = (name: string) => invoke<boolean>("bogen_als_pdf", { name });
export const setzeBogenstern = (bogen: string, an: boolean) => invoke<Allgemein>("bogenstern_setzen", { bogen, an });
export const setzeStatistikkacheln = (kacheln: string[] | null) => invoke<Allgemein>("statistikkacheln_setzen", { kacheln });

/** Der Artikel war so lange aktiv offen; `neu` beim ersten Überschreiten der 10 Sekunden. */
export const meldeGelesen = (bereich: string, kennung: string, sekunden: number, neu: boolean) => invoke<null>("sammler_gelesen", { bereich, kennung, sekunden, neu });
/** Was man in diesem Wiki am häufigsten liest (0.5.7). */
export const ladeOftGelesen = (bereich: string) => invoke<{ artikel: Kurz; kategorie: string | null }[]>("sammler_oft", { bereich });
/** Was man in diesem Wiki zuletzt gelesen hat, das Neueste zuerst. */
export const ladeZuletztGelesen = (bereich: string) => invoke<{ artikel: Kurz; kategorie: string | null }[]>("sammler_zuletzt", { bereich });
export const meldeKalender = () => invoke<null>("sammler_kalender");

export interface Jahreswerte {
  jahr: string;
  sekunden: number;
  lesungen: number;
  gelesene_artikel: number;
  notizen: number;
  gespeichert: number;
  kalendertage: number;
  streak_tage: number;
  laengste_streak: number;
  meistgelesen: Gelesen[];
  kategorien: [string, number][];
  boegen_geoeffnet: number;
  boegen_geaendert: number;
}
export interface Teilnehmer {
  konto: string;
  name: string;
  werte: Jahreswerte;
  entdeckt: number;
  anteil: number;
  platz_stunden: number;
  platz_gelesen: number;
  platz_entdeckt: number;
  spielleitung: boolean;
  unlesbar: boolean;
  /** Kaiserle (0.4.6); fehlt, wenn niemand gespielt hat. */
  raetsel?: { gespielt: number; geloest: number; versuche: number | null; laengste: number } | null;
}
export interface Rueckblick {
  jahr: string;
  jahre: string[];
  sammeln: boolean;
  artikel_im_wiki: number;
  teilnehmer: Teilnehmer[];
  problem: string | null;
}
export const ladeJahresrueckblick = (jahr: string | null) => invoke<Rueckblick>("jahresrueckblick", { jahr });
export const setzeSammeln = (an: boolean) => invoke<boolean>("jahresrueckblick_sammeln", { an });

export interface Zaehleransicht {
  konto: string;
  geraet: string;
  geraete: number;
  sammeln: boolean;
  stand: number;
  gesendet: number;
  problem: string | null;
  jahre: Jahreswerte[];
  tage: [string, { sekunden?: number; lesungen?: number; notizen?: number; gespeichert?: number; kalender?: boolean }][];
}
export const ladeZaehler = () => invoke<Zaehleransicht | null>("zaehler_ansicht");

/* ---------- Regelwerk der Charakterbögen (0.6.1), nur für die Spielleitung ---------- */

/** Eine ganze Zahl oder ein Bruch wie „13/2“. */
export type Bruch = number | string;
export interface Regelglied {
  /** Fehlt es, ist `faktor` eine feste Zahl. */
  von?: string;
  faktor?: Bruch;
}
export interface Regelwirkung {
  ab_level?: number;
  ab_level_neben?: number | null;
  ziel?: string;
  art?: string;
  wert?: Bruch;
  je?: string;
  statt?: string;
  glieder?: Regelglied[];
  /** Nur bei `wahl:vorteil`: aus welchen Probengruppen (0.6.2). */
  nur?: string[];
  /** Nur bei Kosten: `eigenes_element` oder `anderes_element` (0.6.3). */
  wenn?: string;
}
/** Leere Angaben fehlen. */
export interface Regeleintrag {
  id: string;
  liste: string;
  name: string;
  gruppe?: string;
  andere_namen?: string[];
  text?: string;
  erklaerung?: string;
  felder?: Record<string, string>;
  bezug?: string[];
  aktionsarten?: string[];
  begrenzungen?: { je?: string; anzahl?: number }[];
  kosten?: { vorrat?: string; menge?: Bruch }[];
  element?: string;
  formel?: Regelglied[];
  runden?: string;
  deckel?: Bruch | null;
  tabelle_nach?: string;
  tabelle?: { ab?: Bruch; wert?: Bruch }[];
  wirkungen?: Regelwirkung[];
  /** Was es braucht, eines davon genügt (0.6.2). */
  braucht?: string[];
  schliesst_aus?: string[];
  nicht_waehlbar?: boolean;
  /** Nur bei Zaubern: steht im Regelbuch der Spieler (0.6.5). */
  oeffentlich?: boolean;
  /** Der Wikiartikel dazu, `Arbeitsbereich/Kennung` (0.6.5). */
  artikel?: string;
  gegenlesen?: boolean;
  offen?: string[];
  /** Resistenzen, Immunitäten und Schwächen, die er gibt (0.6.21). */
  schutz?: { art?: string; name?: string; ab_level?: number; ab_level_neben?: number | null; text?: string; bei?: string; /** Eines davon sucht man sich aus (0.6.23), oder so viele, wie `anzahl` sagt. */ auswahl?: string[]; anzahl?: number }[];
  /** Wirkungen, die nur unter einer Bedingung gelten: `immer`, `schild`, `kampfbeginn`, `kampf` (0.6.21). */
  bedingt?: { bei?: string; wirkungen?: Regelwirkung[] }[];
  /** Wer sich um welche Angabe kümmert, je Überschrift aus `felder` (0.6.21). */
  kennzeichen?: Record<string, string>;
  /** Ein Vorrat, der leer beginnt und sich aus diesem füllt (0.6.21). */
  fuellt_aus?: string;
  /** Fertige Formen für alle, die einen Eintrag aus `bezug` haben (0.6.22). */
  formen?: { ab_level?: number; titel?: string; form?: Bogenstufe }[];
}
export interface Regelentwurf {
  eintraege: Regeleintrag[];
  entfernt: string[];
  notiz: string;
}
export interface Regelfassung {
  id: string;
  am: number;
  von?: string;
  notiz?: string;
  geaendert?: number;
}
export interface Regelstand {
  listen: { id: string; titel: string }[];
  eintraege: Regeleintrag[];
  verlauf: Regelfassung[];
  vorhanden: string[];
  verdraengt: { id: string; am: number; eintrag: Regeleintrag | null }[];
  entwurf: Regelentwurf;
}
export interface Regelpruefung {
  befunde: { eintrag: string; name: string; fehler: boolean; text: string }[];
  aenderungen: { id: string; liste: string; name: string; was: "neu" | "geaendert" | "entfernt" }[];
  /** `bogen` ist bei einer Probefigur leer, `kampagne` ohne Kampagne (0.6.16). */
  betroffen: { bogen: string; name: string; kampagne: string; ruhestand: boolean; probefigur: boolean; /** Was die Regelprüfung danach neu bemängelt. */ hinweise: string[]; werte: { id: string; name: string; alt: string; neu: string }[] }[];
  charaktere: number;
  unlesbar: number;
  stand: string;
}
export interface Rechenteil {
  text: string;
  quelle: string;
  zahl: string;
}
/** Schutz, den die Regeln geben, mit seiner Herkunft (0.6.21). */
export interface Rechenschutz {
  art: string;
  name: string;
  text: string;
  quellen: string[];
}
/** Eine Resistenz oder Ähnliches zum Aussuchen (0.6.23). `aus` ist `Eintrag/Level`. */
export interface Schutzwahl {
  aus: string;
  art: string;
  name: string;
  auswahl: string[];
  /** Leer: noch nichts. */
  gewaehlt: string;
  quelle: string;
}
/** Ein Wurf, den es bei jedem Aufstieg dazugibt (0.6.21). */
export interface Levelwurf {
  wofuer: string;
  name: string;
  anzahl: number;
  seiten: number;
  quelle: string;
}
export interface Rechnung {
  level: number;
  werte: { id: string; name: string; gruppe: string; zahl: number; genau: string; teile: Rechenteil[]; gedeckelt: number | null; uebernommen: boolean; vorteil: number }[];
  proben: { id: string; name: string; gruppe: string; werte: [string, number][]; punkte: number; vorteil: number; teile: Rechenteil[]; chance: number }[];
  budgets: { id: string; name: string; hat: number; ausgegeben: number }[];
  merkmale: { name: string; quellen: string[] }[];
  wahlen: { id: string; name: string; hat: number; ausgegeben: number; nur?: string[]; /** Ein Teil nur aus diesen Gruppen, so viele sind ganz frei (0.6.21). */ teils?: [string[], number] }[];
  schutz?: Rechenschutz[];
  /** Schutz zum Aussuchen, auch schon gewählter (0.6.23). */
  schutzwahlen?: Schutzwahl[];
  /** Waffen, mit denen er von selbst geübt ist (0.6.21). */
  geuebt?: { name: string; quellen: string[] }[];
  /** Was aus früheren Leveln fehlt: `punkte`, `offen` oder ein Wurf (0.6.21). */
  nachholbar?: { level: number; was: string; punkte: number; wurf?: Levelwurf | null }[];
  /** Alte Attacke ohne Waffe und was die Formel der Klasse sagt, solange niemand entschieden hat (0.6.22). */
  formelfrage?: [number, number] | null;
  /** Wie viele je Gruppe erlaubt sind (0.6.21). */
  grenzen?: { art: string; gruppe: string; name: string; hat: number; hoechstens: number }[];
  /** Fremde Kampfkünste, die gerade noch wählbar sind (0.6.21). */
  fremde?: string[];
  /** Was ein Eintrag von selbst mitbringt, als Kennung und Herkunft (0.6.21). */
  gebracht?: [string, string][];
  /** Was nur eine eigene Formel kennt, etwa der Höchstwert eines Zählers (0.6.11). */
  eigene?: { id: string; name: string; zahl: number; genau: string; teile: Rechenteil[] }[];
  /** Eigene Formeln, die nicht rechnen und deshalb nicht gelten (0.6.11). */
  formelfehler?: { id: string; ziel: string; text: string }[];
  /** Ein Bonus, der jeden Tag neu auf einen ausgewürfelten Grundwert fällt (0.6.26). */
  taeglich?: Tageswurf | null;
  /** Die Würfe am Anfang (0.6.2). */
  startwuerfe: { wofuer: string; name: string; seiten: number; ergebnis: number | null }[];
  /** Je Grundwert und Probe: gekauft, und was der nächste Punkt kostet. */
  preise: Record<string, { gekauft: number; /** Worauf gesteigert wird, ohne Eigenschaften (0.6.4). */ wert: number; /** Punkte über dem Höchstwert der Erstellung. */ verfaellt: number; naechster: number | null; /** Bei Proben: so viele Punkte lassen sich höchstens kaufen (0.6.18). */ hoechstens?: number | null }>;
}
/** `ziele` in der Reihenfolge des Würfels: Die 1 meint den ersten. */
export interface Tageswurf {
  von: string;
  name: string;
  wert: number;
  ziele: string[];
}
export interface Figurwahl {
  level: number;
  volk: string;
  unterklasse: string;
  nebenunterklasse: string;
  herkunft: string;
  eigenschaften: string[];
  waffe: string;
  ruestung: string;
  schild: string;
}
/** Ein Wert eines Bogens im Vergleich (0.6.16). */
export interface Vergleichswert {
  id: string;
  name: string;
  gruppe: string;
  art: "wert" | "probe" | "punkte" | "wahl" | "merkmal";
  text: string;
  /** Woher er stammt, wenn ihn nicht allein die Regeln ausrechnen. */
  eigen: "" | "hand" | "formel" | "alt" | "folge";
  /** Was ohne alles von Hand hier stünde, leer, wenn es dasselbe ist. */
  ohne: string;
}
export interface Vergleichsbogen {
  id: string;
  name: string;
  kampagne: string;
  level: number;
  werte: Vergleichswert[];
}
/** Ein Wert aller Musterfiguren, je Figur und Level (0.6.16). Proben in Zehntelprozent. */
export interface Musterzeile {
  id: string;
  name: string;
  gruppe: string;
  art: "wert" | "probe" | "punkte" | "wahl";
  zahlen: (number | null)[][];
  vorteil: number[][];
}
export interface Muster {
  level: number;
  zeilen: Musterzeile[];
}
export const vergleicheBoegen = (ids: string[]) => invoke<Vergleichsbogen[]>("boegen_vergleichen", { ids });
export const rechneMuster = (figuren: Figurwahl[], kampagne: string | null, entwurf: Regelentwurf | null) => invoke<Muster>("regelwerk_muster", { figuren, kampagne, entwurf });
/** `null`, wenn kein Ort gewählt wurde. */
export const sichereRegeldatei = (entwurf: Regelentwurf) => invoke<string | null>("regelwerk_datei_sichern", { entwurf });
export const ladeRegelwerk = () => invoke<Regelstand>("regelwerk_stand");
export const speichereRegelentwurf = (entwurf: Regelentwurf) => invoke<void>("regelwerk_entwurf_speichern", { entwurf });
export const pruefeRegeln = (entwurf: Regelentwurf) => invoke<Regelpruefung>("regelwerk_pruefen", { entwurf });
export const uebernimmRegeln = (entwurf: Regelentwurf, geprueft: string) => invoke<Regelstand>("regelwerk_uebernehmen", { entwurf, geprueft });
/** `null`, wenn keine Datei gewählt wurde. */
export const liesRegeldatei = () => invoke<Regelstand | null>("regelwerk_einlesen");
export const holeRegelfassung = (id: string) => invoke<Regelstand>("regelwerk_fassung_holen", { id });
export const erledigeVerdraengte = (id: string) => invoke<Regelstand>("regelwerk_verdraengt_erledigen", { id });
export const rechneProbefigur = (wahl: Figurwahl, entwurf: Regelentwurf | null) => invoke<Rechnung>("regelwerk_rechnen", { wahl, entwurf });

/* ---------- Charakterbögen (0.6.2), bis 0.6.4 nur für die Spielleitung ---------- */

/** Eine Zeile des Bogens. Was die App nicht kennt, reist unverändert mit. */
export interface Bogenzeile {
  id: string;
  [feld: string]: unknown;
}
export interface Bogenpunkte extends Bogenzeile {
  punkte?: number;
}
export interface Bogenwahl extends Bogenzeile {
  art?: string;
  vorlage?: string;
  name?: string;
  text?: string;
  /** Von der Spielleitung gegeben, auch gegen die Regeln (0.6.4). */
  von_hand?: boolean;
  /** Auf welchem Level sie es gegeben hat (0.6.19). */
  seit_level?: number;
  /** Zu welcher Besonderheit es gehört (0.6.21). `von_hand` steht dann auch da. */
  besonderheit?: string;
  /** Gilt nicht mehr, belegt aber weiter ihren Platz (0.6.11). */
  entfallen?: boolean;
}
export interface Bogenaufstieg extends Bogenzeile {
  /** Verteilte Punkte, neue Zeilen und Ersetztes dieses Aufstiegs, zum Zurücknehmen (0.6.3). */
  punkte?: Bogenpunkte[];
  dazu?: string[];
  weg?: Bogenwahl[];
  /** Zeilen aus `wahl`, die dabei entfallen sind, und was aus früheren Leveln herausfiel, als `<Level>:<Wahl>` (0.6.11). */
  entfaellt?: string[];
  genommen?: string[];
  level?: number;
  /** Wann er geschah (0.6.26). Fehlt bei allem, was älter ist. */
  am?: number;
  wuerfe?: { wofuer?: string; wuerfel?: string; ergebnis?: number }[];
  gewaehlt?: string[];
}
export interface Bogengegenstand extends Bogenzeile {
  art?: string;
  vorlage?: string;
  name?: string;
  text?: string;
  angelegt?: boolean;
  anzahl?: Bruch;
  aktionsarten?: string[];
  felder?: Record<string, string>;
  ordner?: string;
  bild?: string;
  /** Was er ändert, solange er angelegt ist. */
  wirkung?: Bogenabweichung[];
  /** Bei welchen Werten auch das, was die Regeln zu ihm sagen, auf eine Zahl aus einem alten Bogen obendrauf kommt (0.6.22). */
  regeln_obendrauf?: string[];
  /** Was man damit kann, solange er angelegt ist, etwa Tierformen (0.6.22). */
  faehigkeiten?: Bogenfaehigkeit[];
}
/** Zauber, eigene Kampfkunst, Buff (0.6.3). Mit `vorlage` gilt, was in den Regeln steht. */
export interface Bogenfaehigkeit extends Bogenzeile {
  art?: string;
  vorlage?: string;
  name?: string;
  text?: string;
  aktionsarten?: string[];
  begrenzungen?: { je?: string; anzahl?: number }[];
  kosten?: { vorrat?: string; menge?: Bruch }[];
  element?: string;
  /** Das zuletzt gewählte Element, wenn es beim Wirken gewählt wird (0.6.7). */
  gewirkt?: string;
  felder?: Record<string, string>;
  /** Bei einem waffenlosen Angriff: jede Schadensart mit ihrer eigenen Höhe (0.6.22). */
  schadensteile?: Bogenschaden[];
  /** Der Reiter im Kampf: `kampf`, `magie` oder `anderes`. Leer entscheidet ihre Art (0.6.22). */
  gruppe?: string;
}
export interface Bogenschaden extends Bogenzeile {
  hoehe?: string;
  art?: string;
}
export interface Bogenabweichung extends Bogenzeile {
  ziel?: string;
  art?: string;
  wert?: Bruch;
  grund?: string;
  seit_level?: number;
  zeitweilig?: boolean;
  /** Wann ein täglicher Wurf fiel (0.6.26). */
  am?: number;
  ruht?: boolean;
  /** Ruht seit „Auf Null“ (0.6.19). */
  genullt?: boolean;
  /** Zu welcher Besonderheit sie gehört (0.6.6). */
  besonderheit?: string;
  /** Kommt auf eine Zahl aus einem alten Bogen obendrauf. Ohne das steckt sie dort schon drin (0.6.22). */
  obendrauf?: boolean;
  von?: string;
}
export interface Bogenseite extends Bogenzeile {
  /** `frei`, `notiz`, `vorgeschichte`, `schriftstueck` oder `artikel` (0.6.5). */
  art?: string;
  titel?: string;
  text?: string;
  /** Der Ordner, in dem es liegt. */
  mappe?: string;
  /** Der Wikiartikel, `Arbeitsbereich/Kennung`. */
  ziel?: string;
  felder?: Record<string, string>;
  /** `spielleitung`, wenn sie es hineingelegt hat. */
  von?: string;
  /** Vorbereitet, aber noch nicht übergeben. */
  geheim?: boolean;
  /** Der Spieler bekommt es gerade nicht. */
  verdeckt?: boolean;
  /** Bei `pfad`, `effekte` und `form` (0.6.7). */
  stufen?: Bogenstufe[];
  /** Bei `liste` die Überschriften (0.6.7). */
  spalten?: string[];
  /** Bei `zaehler` und `liste` (0.6.7). */
  zeilen?: Kachelzeile[];
}
/** Eine Stufe, ein Effekt oder eine Form. Ist sie `geschafft`, wirkt sie. */
export interface Bogenstufe extends Bogenzeile {
  titel?: string;
  text?: string;
  anforderung?: string;
  geschafft?: boolean;
  /** War geschafft, bis der Bogen auf Null gesetzt wurde (0.6.19). */
  genullt?: boolean;
  faehigkeiten?: Bogenfaehigkeit[];
  wirkung?: Bogenabweichung[];
  verdeckt?: boolean;
  /** Nur bei einer Form (0.6.22): Um so viel höher dürfen die Kampfwerte. */
  deckel_plus?: number;
  /** Nur bei einer Form: Womit Kosten in Mana malgenommen werden. */
  kosten_mal?: Bruch | null;
  /** Nur bei einer Form: Vorräte, die nach dem Schlaf voll sind. */
  nach_schlaf_voll?: string[];
  /** Nur bei einer Form: So viel Leben kommt beim Verwandeln dazu und geht danach wieder. */
  leben_dazu?: number;
  /** Wie oft man sich verwandeln kann. */
  begrenzungen?: { je?: string; anzahl?: number }[];
  /** Aus welchem Eintrag der Regeln sie stammt. */
  vorlage?: string;
}
export interface Kachelzeile extends Bogenzeile {
  name?: string;
  aktuell?: Bruch | null;
  hoechstens?: Bruch | null;
  felder?: Record<string, string>;
}
/** Eine eigene Formel (0.6.11): gilt für ihr Ziel statt der Rechnung der Regeln. */
export interface Bogenformel extends Bogenzeile {
  /** Ein berechneter Wert, `waffe:<Zeile>` oder `zaehler:<Seite>/<Zeile>`. */
  ziel?: string;
  grund?: string;
  glieder?: Regelglied[];
  ruht?: boolean;
  /** Ruht seit „Auf Null“ (0.6.19). */
  genullt?: boolean;
  von?: string;
}
/** Wo ein Baustein in der eigenen Anordnung steht (0.6.7). */
export interface Bogenbaustein extends Bogenzeile {
  ort?: string;
  aus?: boolean;
  hochkant?: boolean;
}
/** Ein Tier, ein Naturgeist oder wer sonst mitzieht (0.6.7). */
export interface Begleiter extends Bogenzeile {
  vorlage?: string;
  name?: string;
  text?: string;
  bild?: string;
  ziel?: string;
  level?: number;
  /** Gerade nicht dabei. */
  ruht?: boolean;
  zeigt?: string[];
  werte?: Record<string, string>;
  leben?: Bruch | null;
  punkte?: Bruch | null;
  schutz?: Bogenschutz[];
  faehigkeiten?: Bogenfaehigkeit[];
  wirkung?: Bogenabweichung[];
  tabelle?: Kachelzeile[];
}
/** Eine PDF-Datei am Charakter (0.6.26). */
export interface Anhang {
  id: string;
  name?: string;
  datei?: string;
  groesse?: number;
  /** Auch für die Mitspieler seiner laufenden Kampagne. */
  geteilt?: boolean;
  am?: number;
}
export const waehlePdfs = (id: string) => invoke<{ dateien: Anhang[]; abgelehnt: string[] }>("bogen_pdf_waehlen", { id });
/** Der Ort einer PDF-Datei, am Bogen oder, mit `kampagne`, was ein Mitspieler dort teilt. */
export const pdfPfad = (id: string, datei: string, kampagne: string | null = null) => invoke<string>("bogen_pdf_pfad", { id, datei, kampagne });
export interface Bogen {
  formatversion: number;
  id: string;
  name: string;
  /** Etwa ein Adelstitel (0.6.4). */
  titel?: string;
  /** Kennung des Kontos oder `spielleitung` (0.6.4). */
  besitzer?: string;
  art?: string;
  bild?: string;
  stil?: string;
  wahl?: Bogenwahl[];
  grundwerte?: Bogenpunkte[];
  /** Selbst geschriebene Zeilen des Lebenslaufs (0.6.26). */
  lebenslauf?: { id: string; titel?: string; text?: string; datum?: string; wann?: string }[];
  /** PDFs des Besitzers (0.6.26). */
  anhaenge?: Anhang[];
  proben?: Bogenpunkte[];
  aufstiege?: Bogenaufstieg[];
  gegenstaende?: Bogengegenstand[];
  abweichungen?: Bogenabweichung[];
  /** Werte aus einem alten Bogen, die statt der Rechnung gelten (0.6.4). */
  uebernommen?: (Bogenzeile & { ziel?: string; zahl?: Bruch | null; text?: string; quelle?: string })[];
  seiten?: Bogenseite[];
  /** Die Ordner des Charakters (0.6.5). */
  mappen?: { id: string; titel?: string }[];
  bausteine?: Bogenbaustein[];
  formeln?: Bogenformel[];
  /** `eigen`, wenn die Bausteine stehen, wie `bausteine` es sagt (0.6.7). */
  anordnung?: string;
  /** `<Kampagne>/<Platz>` (0.6.8). */
  kampagnen?: string[];
  begleiter?: Begleiter[];
  /** Jeder Lebens- und Manawurf, auch der verworfene (0.6.5). */
  /** Was dieser Charakter in Bücher seiner Kampagnen schrieb. */
  bucheintraege?: Bucheintrag[];
  wurfbuch?: { id: string; wofuer?: string; wuerfel?: number; zahl?: number; am?: number; von_hand?: boolean }[];
  schutz?: Bogenschutz[];
  /** Wartet seit „Auf Null“ auf das Einschalten, je eines davon (0.6.19). */
  ausgeschaltet?: (Bogenzeile & { wahl?: Bogenwahl; faehigkeit?: Bogenfaehigkeit; schutz?: Bogenschutz; /** Von Hand ausgeschaltet, nicht durch „Auf Null“ (0.6.21). */ selbst?: boolean })[];
  pruefliste?: Bogenpruefpunkt[];
  faehigkeiten?: Bogenfaehigkeit[];
  vorraete?: (Bogenzeile & { aktuell?: Bruch; name?: string })[];
  /** Was die Spielleitung verteilt hat (0.6.23). Das Geld darin zählt zum Geldbeutel dazu. */
  beute?: (Bogenzeile & { am?: number; von?: string; was?: string; geld?: Record<string, number> })[];
  verbraucht?: (Bogenzeile & { faehigkeit?: string; anzahl?: number; je?: string })[];
  ersetzt?: { id: string; ort: string; wert: unknown; am: number; erledigt?: number }[];
  [feld: string]: unknown;
}
/** Eine Zeile der Kampfansicht (0.6.3), fertig aus dem Kern. */
export interface Kampfaktion {
  id: string;
  art: string;
  name: string;
  text: string;
  quelle: string;
  aktionsarten: string[];
  grenzen: { id: string; je: string; anzahl: number; benutzt: number }[];
  /** `sonst` ist der Preis ohne die Wirkung der Regeln. */
  kosten: { vorrat: string; name: string; menge: number; sonst: number | null }[];
  element: string;
  /** Das Element wird beim Wirken gewählt, `element` ist die letzte Wahl oder leer (0.6.7). */
  element_frei?: boolean;
  felder: Record<string, string>;
  angriff: number | null;
  /** Zu welchem Wert `angriff` gehört (0.6.22). */
  angriff_aus?: string;
  /** Der Schaden, wie er eingetragen ist, wenn unter `felder` die fertige Zahl steht (0.6.22). */
  schadensformel?: string;
  /** Der festgelegte Reiter im Kampf (0.6.22). */
  gruppe?: string;
  /** Die Waffe oder der Schild, zu dem es gehört (0.6.6). */
  zu?: string;
}
export interface Kampf {
  aktionen: Kampfaktion[];
  /** Was die Begleiter können, die gerade dabei sind (0.6.7). */
  begleitung?: { id: string; name: string; aktionen: Kampfaktion[] }[];
  staende: { id: string; name: string; hoechstens: number; aktuell: number; schlaf: number; /** Der Vorrat einer Form: So viel hat er nach dem Schlaf (0.6.22). */ voll?: number; /** Füllt sich aus diesem Vorrat (0.6.21). */ fuellt_aus?: string }[];
  /** Was es zu Kampfbeginn gibt, und was die App nur nennt (0.6.21). */
  beginn?: { was: string; zahl: number; quelle: string }[];
  hinweise?: { was: string; zahl: number; quelle: string }[];
  schild: number;
  zaehler: number;
  zaehlername: string;
  abwehr: { id: string; name: string; sonst: number; jetzt: number }[];
  /** Attacke je Waffe der Regeln: als Geübter, und so, wie es gerade ist (0.6.4). */
  angriffe: Record<string, [number, number]>;
  /** Je Schild der Regeln der Wert, den er umstellt, meist die Parade; unter "" der ohne Schild (0.6.4). */
  schilde: Record<string, Rechnung["werte"][number]>;
}
export interface Aufstiegsangebot {
  level: number;
  text: string;
  zuwachs: { id: string; name: string; zahl: number }[];
  /** Was jedes Level von selbst gibt, ohne Wahl (0.6.12). */
  fest?: { id: string; name: string; zahl: number }[];
  sonder: { id: string; name: string; zahl: number }[];
  seiten: number;
  wahlen: { id: string; anzahl: number; nur: string[]; /** Bei Kampfkünsten „nur aus …“: welche das sind (0.6.21). */ eintraege?: string[] }[];
  /** Würfe, die es dabei dazugibt (0.6.21). */
  wuerfe?: Levelwurf[];
  punkte: number;
  nebenklasse: boolean;
  neues: { name: string; vorher: string; nachher: string }[];
  gibt: [string, string][];
}
export interface OffenerBogen {
  bogen: Bogen;
  rechnung: Rechnung;
  kampf: Kampf;
}
export interface Karteikarte {
  id: string;
  name: string;
  art: string;
  bild: string;
  level: number;
  volk: string;
  /** Nur, solange noch keine Unterklasse gewählt ist (0.6.18). */
  klasse?: string;
  unterklasse: string;
  /** Der Bogenstil (0.6.27), siehe `bogenstil.ts`. */
  stil?: string;
  /** Kennung des Kontos oder `spielleitung` (0.6.4). */
  besitzer: string;
  /** Der Wikiartikel über den Charakter, `Arbeitsbereich/Kennung` (0.6.5). */
  artikel?: string;
  /** `<Kampagne>/<Platz>`, um den er bittet oder den er hat (0.6.8). */
  kampagnen?: string[];
  geaendert: number;
  problem: string | null;
  /** So viele Punkte sind nach dem Einlesen noch zu klären (0.6.6). */
  offen?: number;
  /** `gefallen` oder `ruhestand`, sonst leer (0.6.13). */
  zustand?: string;
}
/** `art` ist `resistenz`, `immunitaet` oder `schwaeche` (0.6.6). */
export interface Bogenschutz extends Bogenzeile {
  art?: string;
  name?: string;
  text?: string;
  /** Eine Wahl aus den Regeln, `Eintrag/Level` (0.6.23). Leer: von Hand. */
  aus?: string;
}
/** Was beim Einlesen eines alten Bogens unsicher war (0.6.6). */
export interface Bogenpruefpunkt extends Bogenzeile {
  gruppe?: string;
  name?: string;
  frage?: string;
  wert?: string;
  feld?: string;
  /** Kennung der Fähigkeit, um die es geht. */
  zu?: string;
}
export interface Bogenbefund {
  gruppe: "fehler" | "grenze" | "offen" | "abweichung";
  text: string;
  stelle: string;
  /** Das Wahrscheinlichste zuerst (0.6.3). */
  vermutungen: { stelle: string; text: string; sicher: boolean }[];
  /** Die Stelle des Befunds, dessen Folge das ist. */
  folge_von: string;
}
export interface Bogenbericht {
  befunde: Bogenbefund[];
  ungeprueft: string[];
}
export interface Bogenaenderung {
  am: number;
  wer: string;
  /** Leer: Der Bogen wurde angelegt. */
  ort: string;
  alt?: unknown;
  neu?: unknown;
}
export const ladeBoegen = () => invoke<Karteikarte[]>("boegen_liste");
export const liesBogen = (id: string) => invoke<OffenerBogen>("bogen_lesen", { id });
/** Eine Zeile aus einem alten Bogen, mit dem Feld der Tabelle (0.6.4). */
export interface Altzeile {
  gruppe: string;
  name: string;
  wert: string;
  feld: string;
}
export interface Altvorschau {
  datei: string;
  blatt: string;
  bogen: Bogen;
  erkannt: Altzeile[];
  unklar: Altzeile[];
  andere_blaetter: string[];
}
export interface Kachelvorschau {
  datei: string;
  kacheln: Bogenseite[];
  hinweise: string[];
}
export const liesKacheldatei = (id: string) => invoke<Kachelvorschau | null>("bogen_kacheln_lesen", { id });
export const sichereKacheln = (id: string, seiten: string[]) => invoke<string | null>("bogen_kacheln_sichern", { id, seiten });
export const liesAltenBogen = () => invoke<Altvorschau | null>("bogen_alten_lesen");
/** Eine Zeile beim Auffrischen aus Excel (0.6.22). `vorschlag`: womit das Fenster beginnt. */
export interface Abgleichpunkt {
  id: string;
  name: string;
  lage: "neu" | "anders" | "aehnlich";
  bisher: string;
  excel: string;
  vorschlag: Abgleichwahl;
}
export type Abgleichwahl = "bisher" | "excel" | "beide";
export interface Abgleich {
  datei: string;
  blatt: string;
  bereiche: { titel: string; punkte: Abgleichpunkt[] }[];
  /** So vieles steht schon genauso am Bogen. */
  gleich: number;
  hinweise: string[];
  gelesen: Bogen;
  vorteile: { probe: string; wert: number; feld: string }[];
}
/** `null`, wenn keine Datei gewählt wurde. Geschrieben wird nichts. */
export const vergleicheMitExcel = (id: string) => invoke<Abgleich | null>("bogen_excel_vergleichen", { id });
/** Legt eine Kopie in den Baukasten und liefert den aufgefrischten Bogen, noch ungespeichert. */
export const frischeAusExcelAuf = (bogen: Bogen, wahl: { gelesen: Bogen; vorteile: Abgleich["vorteile"]; auswahl: Record<string, Abgleichwahl>; tag: string }) => invoke<Bogen>("bogen_excel_auffrischen", { bogen, wahl });
export const legeAltenBogenAn = (bogen: Bogen) => invoke<OffenerBogen>("bogen_alten_anlegen", { bogen });
export const legeBogenAn = (art: "charakter" | "baukasten") => invoke<OffenerBogen>("bogen_anlegen", { art });
/** Vereint mit dem, was inzwischen auf der Platte liegt. */
export const speichereBogen = (gelesen: Bogen, neu: Bogen) => invoke<OffenerBogen>("bogen_speichern", { gelesen, neu });
export const kopiereBogen = (id: string, name: string) => invoke<OffenerBogen>("bogen_kopieren", { id, name });
/** Liefert die Kennung des Eintrags im Papierkorb. */
/** Beginnt den Charakter von vorn. `tag` steht im Namen der stillen Kopie im Papierkorb (0.6.19). */
export const setzeBogenAufNull = (id: string, tag: string) => invoke<OffenerBogen>("bogen_auf_null", { id, tag });
export const wirfBogenWeg = (id: string) => invoke<string>("bogen_wegwerfen", { id });
/** `null`, wenn kein Bild gewählt wurde. */
export const waehleBogenbild = (id: string, gegenstand: string | null = null) => invoke<OffenerBogen | null>("bogen_bild_waehlen", { id, gegenstand });
/** Rechnet einen Aufstieg vor, ohne zu speichern (0.6.3). */
export const rechneAufstieg = (bogen: Bogen, level: number) => invoke<{ angebot: Aufstiegsangebot; rechnung: Rechnung }>("bogen_aufstieg", { bogen, level });
/** Die Werte auf einem späteren Level, nur zum Ansehen (0.6.4). `vorrat`: wohin jeder Zuwachs geht. */
export const rechneBeiLevel = (bogen: Bogen, level: number, vorrat: string) => invoke<{ rechnung: Rechnung; geschaetzt: number; nebenklasse: boolean }>("bogen_bei_level", { bogen, level, vorrat });
/** Zeigt Zauber allen Spielern oder nur noch denen, die sie haben (0.6.5). */
export const setzeOeffentlich = (ids: string[], an: boolean) => invoke<Regelstand>("regelwerk_oeffentlich", { ids, an });
/** Verbindet Einträge mit Wikiartikeln, leer löst die Verbindung (0.6.5). */
export const verbindeArtikel = (paare: Record<string, string>) => invoke<Regelstand>("regelwerk_artikel", { paare });
/** Legt einen Zauber in die Regeln: Er ändert sich dann bei allen zugleich. */
export const teileZauber = (zauber: Regeleintrag) => invoke<void>("bogen_zauber_teilen", { zauber });
export const ladeBogenbild = (id: string, name: string) => invoke<string | null>("bogen_bild", { id, name });
/** Ein Weg zu Wunsch-Grundwerten (0.6.26). */
export interface Wunschweg {
  ziel: number;
  /** Leer, wenn keine nötig ist oder sie schon feststeht. */
  herkunft: string;
  eigenschaften: string[];
  wahlen: { level: number; id: string; minus: boolean }[];
  werte: { id: string; punkte: number; wert: number }[];
  kosten: number;
}
export interface Wunschergebnis {
  ziel: number;
  punkte: number;
  wege: Wunschweg[];
  naechster: Wunschweg | null;
  gruende: string[];
  /** Was nicht mitgeprüft ist. Nur wenn das leer ist, gilt „nicht möglich“. */
  offen: string[];
}
export const sucheWunsch = (bogen: Bogen, level: number, wunsch: Record<string, number>) => invoke<Wunschergebnis>("bogen_wunsch", { bogen, level, wunsch });
export const brichWunschAb = () => invoke<void>("bogen_wunsch_abbrechen");
export const wendeWunschAn = (bogen: Bogen, weg: Wunschweg) => invoke<Bogen>("bogen_wunsch_anwenden", { bogen, weg });
export const pruefeBogen = (id: string) => invoke<Bogenbericht>("bogen_pruefen", { id });
/** Gibt den Charakter einem anderen Konto oder der Spielleitung (0.6.4). */
export const haengeBogenUm = (id: string, besitzer: string) => invoke<OffenerBogen>("bogen_umhaengen", { id, besitzer });
/** Wie es um den Abgleich der Bögen mit dem Server steht (0.6.4). */
export interface Bogenreise {
  moeglich: boolean;
  /** Sekunden seit 1970. */
  zuletzt: number | null;
  problem: string | null;
  probleme: Record<string, string>;
}
/** Ob der Dienst dieser App bei Neuem sofort Bescheid sagt (0.6.10). */
export const istLiveVerbunden = () => invoke<boolean>("live_verbunden");
export const ladeBogenreise = () => invoke<Bogenreise>("bogenreise_stand");
export const gleicheBoegenAb = () => invoke<Bogenreise>("bogenreise_jetzt");
export const ladeBogenverlauf = (id: string) => invoke<Bogenaenderung[]>("bogen_verlauf", { id });

// ---------- Kampagnen (0.6.8) ----------

/** Wer etwas sieht: niemand (leer), die zugeordneten Spieler oder alle. */
export type Sichtbar = "" | "zugeordnet" | "alle";
export type Nennung = { id: string; verdeckt?: boolean };
export interface Kampagnenplatz extends Nennung {
  name?: string;
  /** Für dieses Konto freigehalten. */
  konto?: string;
  bogen?: string;
  /** Welche Fraktion der Platz vertritt (0.6.14). */
  fraktion?: string;
  level_bis?: number;
  eigene_voelker?: boolean;
  voelker?: Nennung[];
  /** Das Blatt nur für den, der hier sitzt. */
  auftrag?: string;
}
/** Die Startseite einer Kampagne (0.6.14). */
export interface Kampagnentag extends Nennung {
  name?: string;
  titel?: string;
  text?: string;
  punkte?: (Nennung & { text?: string })[];
}
export interface Kampagnentor extends Nennung {
  /** `tage`, `auftrag`, `unterschriften`, `werkzeug`, `bogen`, `sitzungen`, `dateien`, `quests`, `blogs` oder `karte` */
  art?: string;
  titel?: string;
  text?: string;
  bild?: string;
  /** Bei `werkzeug`: welches. */
  ziel?: string;
  /** Punkt und Schild auf der Szene, in Tausendsteln. */
  x?: number;
  y?: number;
  schild_x?: number;
  schild_y?: number;
}
export interface Kampagnenstart {
  an?: boolean;
  zeilen?: string;
  /** Die Szene: ein großes Bild, auf dem die Zugänge liegen (0.6.17). */
  bild?: string;
  heute?: string;
  tage?: Kampagnentag[];
  tore?: Kampagnentor[];
  gruppe?: string;
}
/** Unterschriften (0.6.14). `stand`: leer für offen, `unterschrieben`, `abgelehnt`, `bedingung`, `gestrichen`. */
export interface Stimme extends Nennung {
  vormerkung?: string;
  stand?: string;
  text?: string;
  fassung?: number;
  am?: number;
  /** Von welchem Charakter das kommt. Leer: von der Spielleitung. */
  bogen?: string;
  gezaehlt?: (Nennung & { am?: number })[];
}
export interface Unterschriftenblatt extends Nennung {
  kennung?: string;
  nummer?: string;
  tag?: string;
  name?: string;
  text?: string;
  fassung?: number;
  fassungen?: (Nennung & { nummer?: number; text?: string; am?: number })[];
  /** Welche Fassung die Spieler zuletzt vor sich hatten. */
  gezeigt?: number;
  zu?: string;
  /** Leer: nur die Spielleitung. Sonst `ausgelegt` oder `aufgedeckt`. */
  stand?: string;
  antrag?: string;
  von?: string;
  notiz?: string;
  stimmen?: Stimme[];
}
export interface Stimmsicht {
  fraktion: string;
  name: string;
  stand: string;
  text: string;
  alt: boolean;
  gezaehlt?: number;
  /** Es ist etwas eingetragen, aber nicht von diesem Charakter. */
  fremd?: boolean;
}
export interface Blattsicht {
  id: string;
  nummer: string;
  tag: string;
  name: string;
  text: string;
  fassung: number;
  frueher?: string[];
  zu: string;
  von: string;
  aufgedeckt: boolean;
  mein: Stimmsicht | null;
  /** Fehlt, solange das Blatt verdeckt liegt. */
  stimmen?: Stimmsicht[];
}
export type Eigenabgabe = Nennung & { fraktion?: string; stand?: string; text?: string; fassung?: number; am?: number };
export type Eigenvorlage = Nennung & { name?: string; text?: string; am?: number };
/** Was ein Spieler eingebracht hat und noch niemand beantwortet hat. */
export interface Vorlage {
  id: string;
  bogen: string;
  charakter: string;
  fraktion: string;
  name: string;
  text: string;
  am: number;
}
export const ladeUnterschriften = (kampagne: string) => invoke<{ abgaben: Eigenabgabe[]; antraege: Eigenvorlage[] }>("unterschriften_eigene", { kampagne });
export const gibStimmeAb = (kampagne: string, blatt: string, stand: string, text = "") => invoke<void>("unterschrift_abgeben", { kampagne, blatt, stand, text });
export const bringeVorlageEin = (kampagne: string, id: string, name: string, text: string) => invoke<void>("unterschrift_vorlage", { kampagne, id, name, text });
export const nimmVorlageZurueck = (kampagne: string, id: string) => invoke<void>("unterschrift_vorlage_zurueck", { kampagne, id });
/** Eine ganze Kampagne als eine Datei (0.6.14). */
export interface Paketschau {
  name: string;
  inhalt: [string, number][];
  ohne_artikel: string[];
  ohne_regel: number;
  ohne_datei: number;
  schon_da: string;
}
export const sichereKampagnenpaket = (id: string) => invoke<boolean>("kampagne_paket_sichern", { id });
export const liesKampagnenpaket = () => invoke<{ pfad: string; schau: Paketschau } | null>("kampagne_paket_lesen");
export const uebernimmKampagnenpaket = (pfad: string) => invoke<string>("kampagne_paket_einlesen", { pfad });
export interface Kampagnenblock extends Nennung {
  art?: string;
  titel?: string;
  text?: string;
  bild?: string;
  ziel?: string;
}
export interface Fraktionsziel extends Nennung {
  art?: string;
  text?: string;
  stand?: string;
  /** Frühere Stände (0.6.9). */
  spruenge?: (Nennung & { am?: number; stand?: string; sitzung?: string })[];
  erreicht_wenn?: string;
  teilweise_wenn?: string;
  sicht?: Sichtbar;
}
export interface Sympathie extends Nennung {
  wert?: number;
  grund?: string;
  sicht?: Sichtbar;
  spruenge?: (Nennung & { am?: number; wert?: number; grund?: string; sitzung?: string })[];
}
/** Eine Figur mit Bild, bei einer Fraktion oder ohne eine (0.6.19). */
export interface Vertreter extends Nennung {
  kennung?: string;
  name?: string;
  rolle?: string;
  volk?: string;
  bild?: string;
  artikel?: string;
  notiz?: string;
  name_sicht?: Sichtbar;
  /** Zählt erst, wenn auch der Name sichtbar ist. */
  rolle_sicht?: Sichtbar;
  bild_sicht?: Sichtbar;
}
export interface Planschritt extends Nennung {
  text?: string;
  dauer?: number;
  termin?: string;
  von?: string;
  nach?: string;
  wer?: string;
  fertig?: boolean;
}
export interface Plan extends Nennung {
  kennung?: string;
  titel?: string;
  ziel?: string;
  ausloeser?: string;
  stand?: string;
  beginn?: string;
  bis?: string;
  schritte?: Planschritt[];
  anzeichen?: string;
  gegenmittel?: string;
  folge?: string;
}
export interface Gegneraktion extends Nennung {
  /** 1, 2 oder 3; 0 ist eine einzigartige, einmal je Kampf. */
  slot?: number;
  name?: string;
  text?: string;
  schaden?: string;
}
/** Einer von mehreren gleichen Gegnern. Ohne `leben` ist er unverletzt. */
export interface Gegnerstueck extends Nennung {
  name?: string;
  leben?: number;
  genutzt?: Nennung[];
}
export interface Gegner extends Nennung {
  name?: string;
  bild?: string;
  vertreter?: string;
  /** Der Wikiartikel dazu, `<Welt>/<Artikel>` (0.6.22). */
  artikel?: string;
  leben?: number;
  bewegung?: number;
  initiative?: string;
  resistenzen?: string;
  schwaechen?: string;
  immunitaeten?: string;
  passiv?: string;
  passivwerte?: (Nennung & { name?: string; zahl?: number })[];
  aktionen?: Gegneraktion[];
  stuecke?: Gegnerstueck[];
  notiz?: string;
}
/** Was der Kern aus Tag, Terminen und Plänen rechnet (0.6.19). */
export interface Kampagnenlage {
  heute: string;
  fehler: string;
  termine: { id: string; datum: string; tage: number | null; fehler: string }[];
  plaene: { id: string; ende: string; zu_spaet: number; schritte: { id: string; beginn: string; ende: string; zu_spaet: number }[]; fehler: string[] }[];
  faellig: { gruppe: string; art: string; fraktion: string; plan: string; eintrag: string; titel: string; zusatz: string; datum: string; tage: number }[];
}
export interface Fraktion extends Nennung {
  name?: string;
  farbe?: string;
  wappen?: string;
  artikel?: string;
  artikel_sicht?: Sichtbar;
  text?: string;
  text_sicht?: Sichtbar;
  notiz?: string;
  stichpunkte?: boolean;
  sicht?: Sichtbar;
  charaktere?: Nennung[];
  charaktere_sicht?: Sichtbar;
  /** Wer für sie spricht, seit 0.6.19 mehrere. */
  vertretung?: Vertreter[];
  /** Der Machtapparat (0.6.19), nur für die Spielleitung. */
  kurzlage?: string;
  wissen?: (Nennung & { text?: string; stufe?: string; seit?: string; woher?: string })[];
  ressourcen?: (Nennung & { name?: string; stufe?: number; zahl?: number; notiz?: string })[];
  plaene?: Plan[];
  /** Ob sie Blätter unterschreibt. */
  stimmt?: boolean;
  ziele?: Fraktionsziel[];
  sympathien?: Sympathie[];
}
/** Ein Spielabend (0.6.9). Zu den Spielern geht nur die Zusammenfassung, wenn sie frei ist. */
export interface Spielabend extends Nennung {
  nummer?: number;
  titel?: string;
  /** `JJJJ-MM-TT` */
  datum?: string;
  welt_von?: string;
  welt_bis?: string;
  kapitel?: string;
  stand?: string;
  charaktere?: Nennung[];
  plan?: string;
  protokoll?: string;
  zusammenfassung?: string;
  frei?: boolean;
}
/** Eine Zeile im Zwischenspeicher (0.6.9). Geht nie zu den Spielern. */
export interface Ereignis extends Nennung {
  am?: number;
  text?: string;
  sitzung?: string;
  welt?: string;
  charaktere?: Nennung[];
  artikel?: Nennung[];
  /** Der Artikel, in dem es jetzt steht. */
  wohin?: string;
  /** Wann es gelöscht wurde. */
  weg?: number;
}
export interface Questschritt extends Nennung {
  text?: string;
  fertig?: boolean;
  geheim?: boolean;
}
export interface Quest extends Nennung {
  titel?: string;
  art?: string;
  text?: string;
  auftrag?: string;
  artikel?: string;
  belohnung?: string;
  belohnung_frei?: boolean;
  stand?: string;
  sicht?: Sichtbar;
  charaktere?: Nennung[];
  schritte?: Questschritt[];
  notiz?: string;
}
/** Ein Ordner im Reiter „Dateien“ (0.6.23). Seine Freigabe gilt für alles darin. */
export interface Dateiordner extends Nennung {
  name?: string;
  /** Der Ordner darüber. Leer: ganz oben. */
  im?: string;
  frei?: boolean;
  fuer?: Nennung[];
}
export interface Ablagedatei extends Nennung {
  name?: string;
  /** In welchem `Dateiordner` sie liegt (0.6.23). Leer: in keinem. */
  im?: string;
  /** Bleibt verborgen, auch wenn der Ordner frei ist (0.6.23). */
  zurueck?: boolean;
  datei?: string;
  groesse?: number;
  frei?: boolean;
  /** Für wessen Charaktere die Freigabe gilt (0.6.12). Leer: für alle, die dabei sind. */
  fuer?: Nennung[];
  /** Spieler dürfen darauf zeichnen und schreiben (0.6.17). */
  beschreibbar?: boolean;
}
export interface Kampagnenaussehen {
  bild?: string;
  banner?: string;
  rahmen?: string;
  zeichen?: string;
  schrift?: string;
  hell?: string;
  dunkel?: string;
}
/** Eine Zeile in einem Werkzeug einer Kampagne (0.6.12). */
export interface Werkzeugzeile {
  id: string;
  platz?: number;
  gruppe?: string;
  name?: string;
  text?: string;
  bild?: string;
  /** Bei Siegeln: `offen`, `angemeldet` oder `bestanden`. */
  status?: string;
  /** Was Spieler erst sehen, wenn die Zeile nicht mehr `offen` ist. */
  spaeter?: string;
  felder?: { id: string; wert?: string; verdeckt?: boolean }[];
  verdeckt?: boolean;
  /** Auf einer Sternkarte: der Ort. Von links 0 bis 1000, von oben 0 bis zur Höhe der Karte. */
  x?: number;
  y?: number;
  /** Auf einer Sternkarte: die Sterne, die dieser voraussetzt. Zu jedem führt eine Linie. */
  mit?: string[];
  /** Auf einer Sternkarte: wann der Stern entfacht wurde. */
  entfacht?: number;
}
/** Fächer, Siegel, ein Buch, eine Nachschlagetabelle oder eine Sternkarte (0.6.12). */
export interface Werkzeug {
  id: string;
  art?: string;
  name?: string;
  text?: string;
  bogen?: string;
  sicht?: Sichtbar;
  stand?: string;
  bild?: string;
  /** Wie es aussieht: leer schlicht, `urkunde` oder `rolle` (0.6.12). */
  aussehen?: string;
  /** Bei einer Urkunde die Zeile über dem Titel. */
  kopf?: string;
  /** Zu einer Gruppe von Zeilen ein erklärender Satz: `id` die Gruppe, `wert` der Satz. */
  gruppen?: { id: string; wert: string; verdeckt?: boolean }[];
  anzahl?: number;
  spalten?: Nennung[];
  /** Bei einem Buch: Register mit ihren Feldern. */
  register?: Buchregister[];
  /** Bei einer Sternkarte: ihre Bilder. Die Höhe der Karte steht in `anzahl` (leer: 1000). */
  bilder?: Kartenbild[];
  zeilen?: Werkzeugzeile[];
  verdeckt?: boolean;
}
/** Ein Bild einer Sternkarte: `himmel`, `nebel`, `berge`, `sternbild`, `stern` oder `stern_an`. */
export interface Kartenbild {
  id: string;
  art?: string;
  bild?: string;
  /** Bei einem Sternbild: die hellere Fassung für das Aufleuchten. */
  hell?: string;
  /** Bei einem Sternbild: zu welcher Gruppe von Sternen es gehört. */
  gruppe?: string;
  /** Bei einem Sternbild: Mitte und Breite in Einheiten der Karte. */
  x?: number;
  y?: number;
  breite?: number;
  verdeckt?: boolean;
}
/** Ein Feld eines Registers: `text`, `lang`, `auswahl` oder `versuche`. */
export interface Buchfelddef {
  verdeckt?: boolean;
  id: string;
  art?: string;
  wahl?: Nennung[];
}
export interface Buchregister {
  verdeckt?: boolean;
  id: string;
  felder?: Buchfelddef[];
}
/** Was ein Spieler in ein Buch seiner Kampagne schreibt (0.6.12). */
export interface Bucheintrag {
  id: string;
  /** `<Kampagne>/<Werkzeug>`. */
  buch: string;
  register?: string;
  name?: string;
  felder?: { id: string; wert?: string }[];
  versuche?: { id: string; am?: string; gut?: boolean }[];
  am?: number;
}
export interface Buchstand {
  /** Der Bogen, mit dem man schreibt; leer bei der Spielleitung und ohne Platz. */
  bogen: string;
  eintraege: Bucheintrag[];
  /** Bei der Spielleitung: je Eintrag der Name des Charakters. */
  von: Record<string, string>;
}
/** Zeichnung oder Text eines Spielers auf einem Blatt der Kampagne (0.6.17). Orte in Zehntausendsteln der Breite. */
export interface Blattnotiz { id: string; blatt?: string; striche?: string; text?: string; x?: number; y?: number; farbe?: string; am?: number }
export interface Blattstand { /** Der eigene Bogen dafür, leer bei der Spielleitung und ohne Platz. */ bogen: string; notizen: Blattnotiz[]; von: Record<string, string> }
export const ladeBlatt = (kampagne: string, datei: string) => invoke<Blattstand>("blatt_stand", { kampagne, datei });
export const speichereBlatt = (bogen: string, blatt: string, setze: Blattnotiz[], weg: string[]) => invoke<void>("blatt_speichern", { bogen, blatt, setze, weg });
export const ladeBuch = (kampagne: string, werkzeug: string) => invoke<Buchstand>("buch_stand", { kampagne, werkzeug });
export const speichereBucheintrag = (bogen: string, eintrag: Bucheintrag) => invoke<void>("buch_eintrag_speichern", { bogen, eintrag });
export const loescheBucheintrag = (bogen: string, id: string) => invoke<void>("buch_eintrag_loeschen", { bogen, id });
/** Eine Sitzung, aus der ein Tagebucheintrag entstehen kann (0.6.28). */
export interface Tagebuchabend { id: string; nummer: number; titel: string; welt_von: string; welt_bis: string; text: string; /** Ob die Spieler die Zusammenfassung schon lesen. */ frei: boolean }
/** Eine Angabe, die beim Abgleich einer späteren wich. `feld` leer: die Überschrift. */
export interface Tagebuchfassung { id: string; eintrag: string; feld: string; wert: string; am: number; leitung: boolean }
/** Das Tagebuch eines Charakters (0.6.28). */
export interface Tagebuchstand {
  leitung: boolean;
  /** Leer: Es gibt noch keins. */
  bogen: string;
  name: string;
  figuren: { bogen: string; name: string }[];
  /** Nach dem Tag in der Spielwelt geordnet. */
  eintraege: Bucheintrag[];
  baende: Bucheintrag[];
  /** Je Eintrag erster und letzter Tag, gezählt im Kalender der Welt. */
  tage: Record<string, [number, number]>;
  andere: Tagebuchfassung[];
  sitzungen: Tagebuchabend[];
  /** Wie voll der Bogen ist, in Hundertsteln. */
  voll: number;
  entwurf: string | null;
}
export const ladeTagebuch = (kampagne: string, werkzeug: string, bogen: string) => invoke<Tagebuchstand>("tagebuch_stand", { kampagne, werkzeug, bogen });
export const liesTagebuchdatum = (von: string, bis: string) => invoke<[number, number]>("tagebuch_datum", { von, bis });
export const speichereTagebuch = (kampagne: string, werkzeug: string, bogen: string, eintrag: Bucheintrag, basis: Bucheintrag | null) => invoke<string>("tagebuch_speichern", { kampagne, werkzeug, bogen, eintrag, basis });
export const loescheTagebuch = (kampagne: string, werkzeug: string, bogen: string, id: string) => invoke<void>("tagebuch_loeschen", { kampagne, werkzeug, bogen, id });
export const entscheideTagebuch = (kampagne: string, werkzeug: string, bogen: string, id: string, nehmen: boolean) => invoke<void>("tagebuch_entscheiden", { kampagne, werkzeug, bogen, id, nehmen });
export const merkeTagebuchentwurf = (kampagne: string, werkzeug: string, bogen: string, inhalt: string | null) => invoke<void>("tagebuch_entwurf", { kampagne, werkzeug, bogen, inhalt });
/** Was einer bei einer Verteilung bekommt (0.6.23). */
export interface Beuteanteil {
  id: string;
  bogen: string;
  dinge?: Bogengegenstand[];
  abweichungen?: Bogenabweichung[];
  geld?: Record<string, number>;
  danach?: Record<string, number>;
}
export interface Beuteverteilung extends Bogenzeile {
  id: string;
  am?: number;
  quest?: string;
  von?: string;
  anteile?: Beuteanteil[];
  zurueck?: boolean;
  /** Noch nicht bei allen angekommen oder zurück. */
  offen?: boolean;
}
/** Fehlt, solange die Kampagne nicht abgeschlossen ist (0.6.26). */
export interface Kampagnenabschluss { am?: number; friedhof?: boolean; friedhofsbild?: string; rahmen?: string; [feld: string]: unknown }
export interface Friedhofsicht { graeber: string[]; bild: string }
export interface Kampagne {
  formatversion: number;
  id: string;
  name: string;
  /** Die Startseite zeigt die Karte in klein, außer hier ist es abgeschaltet (0.6.22). */
  ohne_kartenvorschau?: boolean;
  kurz?: string;
  stand: string;
  aussehen?: Kampagnenaussehen;
  eingeladen?: Nennung[];
  plaetze?: Kampagnenplatz[];
  absagen?: (Nennung & { konto?: string; bogen?: string; grund?: string; am?: number })[];
  nur_voelker?: boolean;
  voelker?: Nennung[];
  freigaben?: Nennung[];
  werkzeuge?: Werkzeug[];
  /** Eigene Regeln dieser Kampagne, über den Grundregeln (0.6.12). */
  regeln?: Regeleintrag[];
  /** Bis zu diesem Level darf man hier aufsteigen; fehlt ohne Grenze. */
  level_bis?: number;
  spaeter_zeigen?: boolean;
  bloecke?: Kampagnenblock[];
  mappen?: { id: string; titel?: string }[];
  seiten?: Bogenseite[];
  mit_fraktionen?: boolean;
  fraktionen?: Fraktion[];
  kapitel?: (Nennung & { titel?: string })[];
  sitzungen?: Spielabend[];
  ereignisse?: Ereignis[];
  quests?: Quest[];
  ablage?: Ablagedatei[];
  dateiordner?: Dateiordner[];
  beute?: Beuteverteilung[];
  start?: Kampagnenstart;
  blaetter?: Unterschriftenblatt[];
  /** Ob Spieler eigene Vorlagen einbringen dürfen, und ab welchem Tag. */
  antraege?: boolean;
  antraege_ab?: string;
  antworten?: (Nennung & { stand?: string; text?: string; am?: number })[];
  /** Der Tag der Handlung und feste Termine (0.6.19), nur für die Spielleitung. */
  heute?: string;
  termine?: (Nennung & { datum?: string; titel?: string; fertig?: boolean })[];
  /** Figuren ohne Fraktion. */
  figuren?: Vertreter[];
  gegner?: Gegner[];
  /** Wer hier einmal mitspielte (0.6.26). */
  ehemalige?: (Nennung & { konto?: string; bogen?: string; name?: string; platz?: string; von?: number; bis?: number })[];
  abschluss?: Kampagnenabschluss;
  /** Die Landkarte (0.6.20). Gezeigt wird nur die erste. */
  karten?: Landkarte[];
  [feld: string]: unknown;
}
// Die Landkarte (0.6.20). Orte in Hundertsteln eines Prozents von links oben.
export interface Kartenbesitzer extends Nennung {
  kennung?: string;
  name?: string;
  farbe?: string;
  wappen?: string;
  /** Spieler sehen statt seiner ein Fragezeichen. */
  unbekannt?: boolean;
  wappen_spieler?: string;
  fraktion?: string;
}
export interface Kartenprovinz extends Nennung {
  kennung?: string;
  name?: string;
  besitzer?: string;
  /** Je Fläche ein Ring aus Punkten, als `x,y x,y …`. */
  umriss?: string[];
  nachbarn?: string[];
  landschaft?: string;
  bedeutung?: string;
  /** Liegt in einem eigenen Kästchen, nicht im Maßstab der Karte (0.6.21). */
  kaestchen?: boolean;
  offen?: boolean;
  notiz?: string;
}
export interface Kartenort extends Nennung {
  kennung?: string;
  name?: string;
  art?: string;
  provinz?: string;
  /** Fehlt oder 0: unbekannt. */
  einwohner?: number;
  stichpunkte?: string;
  artikel?: string;
  x?: number;
  y?: number;
  offen?: boolean;
  notiz?: string;
}
export interface Kartenpin extends Nennung {
  kennung?: string;
  name?: string;
  bild?: string;
  x?: number;
  y?: number;
  offen?: boolean;
  notiz?: string;
}
/** Ein Weg in beide Richtungen (0.6.21). `von` und `nach` nennen `id` oder Kennung eines Orts. */
export interface Weg extends Nennung {
  kennung?: string;
  von?: string;
  nach?: string;
  km?: number;
  art?: string;
  notiz?: string;
}
/** Kilometer am Tag je Art Weg. 0 oder leer: geht dort nicht. */
export interface Reiseart extends Nennung {
  kennung?: string;
  name?: string;
  strasse?: number;
  pfad?: number;
  gebirge?: number;
  wasserweg?: number;
  see?: number;
  luft?: number;
}
export interface Zuschlag extends Nennung {
  kennung?: string;
  name?: string;
  wann?: string;
  tage?: number;
}
export interface Reisewunsch {
  aufbruch: string;
  etappen: { von: string; nach: string; art: string; weg: string }[];
  zuschlaege: string[];
  /** Höhe des Kartenbilds, wenn seine Breite 1 ist. */
  hoehe: number;
}
export interface Reise {
  etappen: { von: string; nach: string; weg: string; wegart: string; km: number; geschaetzt: boolean; tage: string; auswahl: { weg: string; name: string; km: number }[]; fehler: string }[];
  km: number;
  geschaetzt: boolean;
  tage: number | null;
  ankunft: string;
  fehler: string;
}
export interface Reiseziel {
  weg: string;
  ort: string;
  name: string;
  wegart: string;
  km: number;
  tage: [string, number][];
}
export interface Landkarte extends Nennung {
  name?: string;
  bild?: string;
  breite_km?: number;
  offen?: boolean;
  ortszeichen?: (Nennung & { bild?: string })[];
  kartenbesitzer?: Kartenbesitzer[];
  provinzen?: Kartenprovinz[];
  orte?: Kartenort[];
  pins?: Kartenpin[];
  wege?: Weg[];
  reisearten?: Reiseart[];
  zuschlaege?: Zuschlag[];
  wechsel?: (Nennung & { am?: number; tag?: string; provinz?: string; von?: string; nach?: string })[];
}
/** Eine Karte zum Ansehen. Vom Kern kommt nur, was offen ist; `verborgen` setzt die Oberfläche bei der Spielleitung. */
export interface Landkartensicht {
  id: string;
  name: string;
  bild: string;
  ortszeichen: { id: string; bild: string }[];
  kartenbesitzer: { id: string; name: string; farbe: string; wappen: string }[];
  provinzen: { id: string; name: string; besitzer: string; umriss: string[]; verborgen?: boolean }[];
  orte: { id: string; name: string; art: string; einwohner?: number; stichpunkte?: string; artikel?: string; x: number; y: number; verborgen?: boolean }[];
  pins: { id: string; name: string; bild: string; x: number; y: number; verborgen?: boolean }[];
}
/** Wer auf einem Platz sitzt, so wie ihn die Mitspieler sehen. */
export interface Mitspieler {
  bogen: string;
  name: string;
  bild: string;
  volk: string;
  klasse: string;
  level: number;
}
export interface Fraktionssicht {
  id: string;
  name: string;
  farbe: string;
  wappen: string;
  artikel: string;
  text: string;
  stichpunkte: boolean;
  charaktere: string[];
  ziele: { id: string; art: string; text: string; stand: string }[];
  sympathien: { id: string; wert: number; grund: string }[];
  /** Alle aufgedeckten Vertreter (0.6.19). Fehlt der Name, ist er noch verdeckt. */
  vertretung?: Figurensicht[];
  /** Der erste davon. */
  vertreter?: string;
  portraet?: string;
}
export interface Figurensicht {
  id: string;
  name?: string;
  rolle?: string;
  bild?: string;
  artikel?: string;
}
export interface Questsicht {
  id: string;
  titel: string;
  art: string;
  text: string;
  auftrag: string;
  artikel: string;
  belohnung: string;
  stand: string;
  schritte: { id: string; text: string; fertig: boolean }[];
}
export interface Sitzungssicht {
  id: string;
  nummer: number;
  titel: string;
  datum: string;
  welt_von: string;
  welt_bis: string;
  kapitel: string;
  text: string;
}
export interface Blogbeitrag {
  id: string;
  /** Der Charakterbogen, in dem er steht. */
  bogen: string;
  titel: string;
  text: string;
  bilder: string[];
  am: number;
}
export interface Blog {
  id: string;
  /** Der Name des Charakters, nie des Kontos. */
  name: string;
  mein: boolean;
  beitraege: Blogbeitrag[];
}
/** Eine Kampagne, wie sie bei einem Spieler ankommt. */
export interface Kampagnensicht {
  id: string;
  name: string;
  kurz: string;
  stand: string;
  aussehen: Kampagnenaussehen;
  plaetze: { id: string; name: string; freigehalten: boolean; mein: boolean; person: Mitspieler | null; fraktion?: string; level_bis?: number; eigene_voelker?: boolean; voelker?: string[]; auftrag?: string }[];
  start?: Kampagnenstart;
  /** Ohne die Karte in klein auf der Startseite (0.6.22). */
  ohne_kartenvorschau?: boolean;
  /** Alle Zugänge, wenn einer zur Karte führt (0.6.20). Sonst gelten die in `start`. */
  zugaenge?: Kampagnentor[];
  karten?: Landkartensicht[];
  blaetter?: Blattsicht[];
  antraege?: boolean;
  antraege_ab?: string;
  antraege_offen?: boolean;
  antworten?: { id: string; stand: string; text: string }[];
  absage: string;
  absage_bogen: string;
  nur_voelker: boolean;
  voelker: string[];
  freigaben: string[];
  regeln?: Regeleintrag[];
  level_bis?: number;
  werkzeuge?: Werkzeug[];
  bloecke: Required<Kampagnenblock>[];
  fraktionen: Fraktionssicht[];
  figuren?: Figurensicht[];
  /** Fehlt ohne Platz, und solange nichts freigegeben ist (0.6.9). */
  quests?: Questsicht[];
  sitzungen?: Sitzungssicht[];
  ablage?: (Required<Omit<Ablagedatei, "frei" | "fuer" | "im" | "zurueck">> & { im?: string; /** Nur für bestimmte Charaktere oder Plätze frei. */ nur_hier?: boolean })[];
  /** PDFs, die Mitspieler an ihren Charakteren teilen (0.6.26). */
  anhaenge?: { bogen: string; name: string; datei: string; groesse: number }[];
  /** Nur Ordner, in denen dieser Spieler etwas sieht (0.6.23). */
  dateiordner?: Dateiordner[];
  blogs?: Blog[];
  /** Seit wann er nur noch früherer Mitspieler ist (0.6.26). Alles andere ist der Stand jenes Tages. */
  frueher_seit?: number;
  zeiten?: { bogen: string; name: string; von: number; bis: number }[];
  abgeschlossen_am?: number;
  abschlussrahmen?: string;
  friedhof?: Friedhofsicht;
  /** Was sich an seinen Charakteren änderte, wenn sie hier anfingen. */
  wechsel?: { bogen: string; werte: Wertwechsel[] }[];
}
export interface Kampagnenstand {
  kampagnen: Kampagne[];
  unlesbar: { id: string; problem: string }[];
  passt_nicht: Record<string, string>;
  sichten: Kampagnensicht[];
  /** Nur bei der Spielleitung: je Kampagne die Blogs, in denen etwas steht. */
  blogs?: Record<string, Blog[]>;
  /** Ebenso: die Friedhöfe abgeschlossener Kampagnen (0.6.26). */
  friedhoefe?: Record<string, Friedhofsicht>;
  /** Nur bei der Spielleitung: je Kampagne die Vorlagen, auf die jemand wartet (0.6.14). */
  vorlagen?: Record<string, Vorlage[]>;
}
export type Kampagnendatei = "bild" | "banner" | "rahmen" | "zeichen" | "schrift" | "wappen" | "block" | "karte" | "portraet" | "szene" | "landkarte" | "kartenwappen" | "kartenzeichen" | "pin";
export const ladeKampagnen = () => invoke<Kampagnenstand>("kampagnen_stand");
export const ladeKampagnendatei = (id: string, name: string) => invoke<string | null>("kampagne_datei", { id, name });
/** Bittet mit dem eigenen Bogen um einen Platz. Ohne Kampagne gibt er ihn zurück. */
export const bitteUmPlatz = (bogen: string, kampagne = "", platz = "") => invoke<void>("kampagne_bitte", { bogen, kampagne, platz });
export const legeKampagneAn = (name: string) => invoke<Kampagne>("kampagne_anlegen", { name });
export const speichereKampagne = (gelesen: Kampagne, neu: Kampagne) => invoke<Kampagne>("kampagne_speichern", { gelesen, neu });
/** Wen eigene Regeln einer Kampagne treffen (0.6.12). */
export interface Regelvorschau {
  fehler: string[];
  betroffen: { bogen: string; name: string; werte: [string, string, string][]; anzahl: number }[];
  gleich: number;
}
export const liesKampagnenregeln = (id: string) => invoke<{ eintraege: Regeleintrag[]; vorschau: Regelvorschau } | null>("kampagne_regeln_einlesen", { id });
/** Einträge eines Buchs aus einer Datei (0.6.12), etwa aus einem Notizbuch, das bisher außerhalb der App geführt wurde. Gespeichert wird dabei nichts. */
export const liesBucheintraege = () => invoke<Bucheintrag[] | null>("buch_eintraege_einlesen");
/** Hängt sie an den Bogen eines Charakters der Kampagne. Liefert, wie viele neu sind und wie viele es dort schon gab. */
export const uebernimmBucheintraege = (kampagne: string, werkzeug: string, bogen: string, eintraege: Bucheintrag[]) => invoke<[number, number]>("buch_eintraege_uebernehmen", { kampagne, werkzeug, bogen, eintraege });
/** Werkzeuge aus einer Datei (0.6.12). Gespeichert wird dabei nichts. */
export const liesKampagnenwerkzeuge = (id: string) => invoke<{ werkzeuge: Werkzeug[]; ohne_bild: number } | null>("kampagne_werkzeuge_einlesen", { id });
export const pruefeKampagnenregeln = (id: string, regeln: Regeleintrag[]) => invoke<Regelvorschau>("kampagne_regeln_pruefen", { id, regeln });
/** Die Karte, wie der Spieler dieses Bogens sie bekommt. `null`, solange sie verdeckt ist. */
export const kartensicht = (id: string, bogen: string) => invoke<Landkartensicht | null>("kampagne_kartensicht", { id, bogen });
/** Rechnet eine Reise durch (0.6.21). Gespeichert wird nichts. */
export const berechneReise = (bereich: string, karte: Landkarte, wunsch: Reisewunsch) => invoke<Reise>("kampagne_reise", { bereich, karte, wunsch });
/** Wohin es von einem Ort direkt geht. */
export const direkteZiele = (karte: Landkarte, ort: string) => invoke<Reiseziel[]>("kampagne_ziele", { karte, ort });
/** Rechnet Tag, Termine und Pläne mit dem Kalender des Wikis durch (0.6.19). Gespeichert wird nichts. */
export const berechneLage = (bereich: string, kampagne: Kampagne) => invoke<Kampagnenlage>("kampagne_lage", { bereich, kampagne });
export const verschiebeTage = (bereich: string, texte: string[], tage: number) => invoke<string[]>("kampagne_tage_verschieben", { bereich, texte, tage });
export const wirfKampagneWeg = (id: string) => invoke<string>("kampagne_wegwerfen", { id });
export const verteileBeute = (id: string, verteilung: Beuteverteilung) => invoke<Kampagne>("beute_verteilen", { id, verteilung });
export const nimmBeuteZurueck = (id: string, verteilung: string) => invoke<Kampagne>("beute_zuruecknehmen", { id, verteilung });
export const pruefeBeute = (id: string, verteilung: string) => invoke<string[]>("beute_pruefen", { id, verteilung });
export const setzeKampagnenplatz = (id: string, platz: string, bogen: string | null, wechsel = false) => invoke<void>("kampagne_platz_setzen", { id, platz, bogen, wechsel });
/** Was ein Wechsel in eine andere Kampagne ändert (0.6.26): Name, vorher, nachher. */
export type Wertwechsel = [string, string, string];
export const ladeWechselvorschau = (id: string, bogen: string) => invoke<{ von: string; laeuft: boolean; werte: Wertwechsel[] }>("kampagne_wechselvorschau", { id, bogen });
export interface Abschlussvorschau {
  quests: string[];
  ereignisse: string[];
  boegen: { bogen: string; name: string; konto: string; gefallen: boolean; zuletzt: number; unlesbar: boolean }[];
  graeber: number;
}
export const ladeAbschlussvorschau = (id: string) => invoke<Abschlussvorschau>("kampagne_abschlussvorschau", { id });
export const schliesseKampagneAb = (id: string, friedhof: boolean) => invoke<Kampagne>("kampagne_abschliessen", { id, friedhof });
export const oeffneKampagneWieder = (id: string) => invoke<Kampagne>("kampagne_wieder_oeffnen", { id });
/** 0.6.9: Dateien für den Kampagnenordner. Freigegeben sind sie damit noch nicht. */
export const waehleAblage = (id: string) => invoke<{ dateien: { name: string; datei: string; groesse: number }[]; abgelehnt: string[] }>("kampagne_ablage_waehlen", { id });
export const zeigeAblage = (id: string, datei: string) => invoke<{ art: "bild" | "text" | "pdf"; inhalt: string }>("kampagne_ablage_zeigen", { id, datei });
export const oeffneAblage = (id: string, datei: string) => invoke<void>("kampagne_ablage_oeffnen", { id, datei });
export const sichereAblage = (id: string, datei: string, name: string) => invoke<boolean>("kampagne_ablage_sichern", { id, datei, name });

/** Der eigene Blog, wie er auf diesem Gerät steht. */
export interface EigenerBeitrag {
  id: string;
  bogen: string;
  kampagne: string;
  titel?: string;
  text?: string;
  bilder?: Nennung[];
  am?: number;
}
export interface EigenerBlog {
  /** Der Charakter, der gerade einen Platz hat. Leer: Neues lässt sich nicht schreiben. */
  bogen: string;
  entwuerfe: EigenerBeitrag[];
  beitraege: EigenerBeitrag[];
}
export const ladeEigenenBlog = (kampagne: string) => invoke<EigenerBlog>("blog_stand", { kampagne });
export const speichereBeitrag = ({ bogen, ...beitrag }: EigenerBeitrag, offen: boolean) => invoke<void>("blog_beitrag_speichern", { bogen, beitrag, offen });
export const loescheBeitrag = (bogen: string, id: string, entwurf: boolean) => invoke<void>("blog_beitrag_loeschen", { bogen, id, entwurf });
export const waehleBlogbild = (bogen: string) => invoke<Nennung | null>("blog_bild_waehlen", { bogen });

export interface Lieferungszeile {
  id: string;
  gruppe: string;
  titel: string;
  status: "bestaetigt" | "vorschlag" | "offen";
  neu: boolean;
  vorher: string;
  nachher: string;
  an: boolean;
  /** Diese Stelle hat sich in der App geändert, seit das Projekt gelesen hat (0.6.12). */
  geaendert?: boolean;
  /** Was das Projekt damals vor sich hatte. */
  damals?: string;
}
export interface Lieferung {
  ordner: string;
  /** Die Kampagne, in die es ginge. Leer: Es entsteht eine neue. */
  kampagne: string;
  vorschau: { name: string; kennung: string; zeilen: Lieferungszeile[]; maengel: string[]; geht: boolean; gleich: number; zettel: { titel: string; text: string }[]; uebrig?: { datei: string; feld: string; stellen: string[] }[]; veraltet?: boolean };
}
export const liesLieferung = (id: string) => invoke<Lieferung | null>("rueckgabe_lesen", { id });
export const uebernimmLieferung = (id: string, ordner: string, an: string[]) => invoke<string>("rueckgabe_uebernehmen", { id, ordner, an });
/** Eine Lieferung aus dem Ordner „Eingang“ ansehen (0.6.12). */
export const sieheLieferung = (id: string, ordner: string) => invoke<Lieferung>("rueckgabe_ansehen", { id, ordner });
/** Hakt sie ab, ohne etwas zu übernehmen. */
export const hakeLieferungAb = (ordner: string) => invoke<Kampagnentextstand>("rueckgabe_abhaken", { ordner });

export interface Kampagnentextstand {
  kampagnen: string[];
  ordner: string;
  cloud: boolean;
  problem: string | null;
  /** Neue Lieferungen im Ordner „Eingang“ (0.6.12). */
  eingang?: { ordner: string; name: string }[];
}
export const ladeKampagnentexte = () => invoke<Kampagnentextstand>("kampagnentexte_stand");
/** Liefert auch, ob beim Ausschalten eigene Dateien liegen blieben. */
export const schalteKampagnentexte = (id: string, an: boolean, passwort: string | null) => invoke<[Kampagnentextstand, boolean]>("kampagnentexte_schalten", { id, an, passwort });
export const waehleKampagnendatei = (id: string, art: Kampagnendatei) => invoke<string | null>("kampagne_datei_waehlen", { id, art });

// ---------- Friedhöfe, Profile, Akten (0.6.13) ----------

export interface Weltperson { bogen: string; name: string; bild: string; volk: string; klasse: string; level: number }
export interface Grabsicht { id: string; nr: number; name: string; bild: string; todestag: string; artikel: string; besonders: boolean; /** Nur an einem besonderen Grab, bei Spielern erst nach der Freigabe (0.6.17). */ gedenken?: Gedenken; bogen: string; blume: boolean; fassung: string; datei: string }
export interface Lebender { person: Weltperson; artikel: string; ruhestand: boolean }
export interface Besonderer { art: string; /** Nur bei einer eigenen Kategorie. */ titel?: string; person: Weltperson; artikel: string }
export interface Profilsicht {
  bild: string;
  hintergrund: string;
  /** Ein eigenes Profilbild der Spielleitung, eine Datei der Spielerwelt (0.6.16). Geht dem Artikelbild vor. */
  bilddatei?: string;
  /** Bei der Spielleitung: der Charakter, zu dem es gehört (0.6.20). */
  bildwer?: string;
  /** Banner und Bild hinter der Seite, Dateien der Spielerwelt (0.6.15). */
  banner?: string;
  seitenbild?: string;
  zitat: string;
  aktuell: Lebender | null;
  angepinnt: string[];
  notiz: string;
  besondere: Besonderer[];
  /** In ihrer Reihenfolge; mit `-` davor ausgeblendet. */
  bloecke: string[];
  /** „zeichen:farbe“ (0.6.26). Trägt es ein anderer schon länger, steht es nur noch beim Besitzer, mit `siegelstreit`. */
  siegel?: string;
  siegelstreit?: boolean;
  /** Der gewählte Teil des Profilbilds (0.6.27). Ohne ihn gilt der übliche. */
  ausschnitt?: Bildmitte;
  /** Der Rahmen um das Profilbild, eine Datei wie ein Grabstein, und seine Öffnung (0.6.27). */
  rahmen?: string;
  oeffnung?: Oeffnung;
}
/** Wo in einem Rahmen das Bild sitzt: Mitte und Durchmesser in Tausendsteln seiner Breite. */
export interface Oeffnung { x: number; y: number; weite: number }
export interface Auswahlbild { id: string; art: string; name: string; bild: string; /** Nur bei Rahmen. */ set?: string; oeffnung?: Oeffnung }
/** Was ein Spieler am liebsten spielt (0.6.26). Bei Gleichstand stehen alle da, was fehlt, bleibt weg. */
export interface Spielertyp { voelker?: string[]; klassen?: string[]; level?: number; tode?: number }
export interface Spielersicht { konto: string; name: string; mein: boolean; ohne_konto?: boolean; graeber: Grabsicht[]; lebende: Lebender[]; profil: Profilsicht; bilderliste: string[]; auswahl?: Auswahlbild[]; /** Nur beim eigenen Profil (0.6.26). */ feste?: Festzeile[]; kampagnen?: Profilkampagne[]; typ?: Spielertyp | null; /** Nur beim eigenen Profil: Siegel, die andere tragen. */ siegelvergeben?: string[] }
/** Wann am Tisch gespielt wird (0.6.22). Tag als `JJJJ-MM-TT`, Beginn als `HH:MM`, beides in deutscher Zeit. */
export interface Spieltermin { id: string; datum?: string; zeit?: string; text?: string; kampagne?: string; fuer?: Weltverweis[]; /** Nur an fertigen Abenden einer Serie. */ serie?: string; /** Fällt aus. Nur in der Oberfläche. */ aus?: boolean }
export interface Serienabend { id: string; aus?: boolean; eigen?: boolean; datum?: string; zeit?: string; text?: string; kampagne?: string; fuer?: Weltverweis[] }
/** Ein Spieltermin, der sich wiederholt (0.6.27): eine Regel und nur die Abende, die anders sind. */
export interface Spielserie { id: string; beginn: string; takt: number; bis?: string; zeit?: string; text?: string; kampagne?: string; fuer?: Weltverweis[]; abende?: Serienabend[] }
export interface Weltsicht { spieler: Spielersicht[]; /** Das Profil der Spielleitung (0.6.27). Nie unter den Spielern. */ leitung?: Spielersicht; termine?: Spieltermin[]; ausgefallen?: Spieltermin[]; nachrufe?: { id: string; konto: string; name: string; am: number }[] }
export interface Festkopf { id: string; name: string; am: number; level: number; kampagne?: string; kampagnenname?: string }
/** Eine eigene feste Fassung beim Spieler (0.6.26). */
export interface Festzeile extends Festkopf { bogen: string; datei: string }
export interface Profilkampagne { id: string; name: string; laeuft: boolean; von: number; bis: number; charaktere: string[] }
export interface Lebenszeile { art: "aufstieg" | "kampagne" | "sitzung" | "tod" | "fassung" | "eigen"; id: string; am: number; bis: number; laeuft: boolean; level: number; titel: string; text: string; wann: string; kampagne: string; fassung: string; datei: string }
export const ladeLebenslauf = (id: string) => invoke<Lebenszeile[]>("bogen_lebenslauf", { id });
export const ladeKopievorschau = (bogen: string, fassung: string) => invoke<{ werte: Wertwechsel[]; fehlt: string[] }>("fest_kopievorschau", { bogen, fassung });
export const kopiereFest = (bogen: string, fassung: string, name: string) => invoke<string>("fest_kopieren", { bogen, fassung, name });
export interface Festteil { bogen: Bogen; rechnung: Rechnung; kampf: OffenerBogen["kampf"]; regeln: Regeleintrag[]; /** Werkzeuge, die als Baustein am Bogen standen. */ werkzeuge?: { id: string; werkzeug: Werkzeug }[] }
export interface Weltverweis { id: string; name?: string }
export interface Akte { id: string; spieler: string; stand: string; name: string; volk?: string; notiz?: string; bild?: string; todestag?: string; artikel?: string; bogen?: string; fassung?: string; kampagnen?: Weltverweis[]; besonders?: boolean; gedenken?: Gedenken; nr: number }
/** Eigener Stein und Gedenkseite eines besonderen Grabs (0.6.17). Lage in Tausendsteln. */
export interface Gedenken { frei?: boolean; stein?: string; szene?: string; mitte?: number; oben?: number; breite?: number; zitate?: { id: string; text: string; quelle?: string }[]; dinge?: { id: string; name: string; text?: string; artikel?: string }[] }
/** Was Spieler an ihrem Profil benutzen dürfen (0.6.15). */
export interface Profilfreigabe { id: string; art: string; name?: string; artikel?: string; bild?: string; /** Nur bei Rahmen (0.6.27). */ set?: string; oeffnung?: Oeffnung; alle?: boolean; fuer?: Weltverweis[] }
export interface Spielerangabe { id: string; name?: string }
export interface Spielerwelt { formatversion: number; id: string; akten?: Akte[]; spieler?: Spielerangabe[]; freigaben?: Profilfreigabe[]; termine?: Spieltermin[]; serien?: Spielserie[] }
export interface Charakterzeile { kampagnen: string[]; name: string; volk: string; spieler: string; angabe: string; todestag: string; stand: string; vorschlaege: [string, string][] }
export interface Spieleraktion { am: number; art: string; bogen: string; name: string; anzahl: number }
export interface Spieleruebersicht { aktionen: Spieleraktion[]; jahre: { jahr: string; sekunden: number; lesungen: number; gelesene_artikel: number; notizen: number; streak_tage: number; laengste_streak: number; boegen_geoeffnet: number; boegen_geaendert: number }[]; problem: string | null }
export const ladeWelt = (als: string | null = null) => invoke<Weltsicht>("welt_stand", { als });
export const ladeWeltbild = (wer: string, name: string) => invoke<string | null>("welt_bild", { wer, name });
export const ladeFest = (bogen: string, fassung: string, datei: string) => invoke<Festteil>("welt_fest", { bogen, fassung, datei });
export const setzeBlume = (bogen: string, an: boolean) => invoke<void>("welt_blume", { bogen, an });
export const setzeProfil = (angaben: { id: string; wert: string }[]) => invoke<void>("welt_profil", { angaben });
export const setzeCharakterstand = (id: string, stand: string, wie: { todestag: string; artikel: string; melden: boolean }) => invoke<void>("charakter_stand", { id, stand, wie });
export const halteCharakterFest = (id: string, name: string) => invoke<Festkopf[]>("charakter_festhalten", { id, name });
export const ladeFeste = (id: string) => invoke<Festkopf[]>("charakter_feste", { id });
export const ladeAkten = () => invoke<Spielerwelt>("welt_akten");
export const speichereAkten = (gelesen: Spielerwelt, neu: Spielerwelt) => invoke<Spielerwelt>("welt_akten_speichern", { gelesen, neu });
export const waehleAktenbild = (art: "stein" | "szene" | null = null) => invoke<string | null>("welt_bild_waehlen", { art });
export const waehleFreigabebilder = () => invoke<[string, string][]>("welt_bilder_waehlen");
export const waehleRahmen = () => invoke<[string, string, Oeffnung][]>("welt_rahmen_waehlen");
/** Die Namen der Spieler, die diesen Artikel nicht sehen. */
export const ladeVerborgen = (artikel: string) => invoke<string[]>("welt_verborgen", { artikel });
export const liesCharakterliste = () => invoke<Charakterzeile[] | null>("welt_liste_einlesen");
export const ladeSpieleruebersicht = (konto: string) => invoke<Spieleruebersicht>("spieler_uebersicht", { konto });
export const ladeFassungsumfang = () => invoke<{ anzahl: number; bytes: number; warnen: boolean }>("fassungen_umfang");

// ---------- Das Gespräch mit der eigenen Figur (0.6.22) ----------
export interface Kiaustausch {
  id: string;
  wann: string;
  frage: string;
  antwort: string;
  lage: string;
  /** Ob es in den Unterlagen stand. */
  belegt: boolean;
  wiki: boolean;
  kosten: number;
  urteil?: string;
  /** Was die Figur dabei lesen durfte, wie `Kigespraechsfigur.liest` (0.6.28). */
  liest?: string;
}
export interface Kigespraechsfigur {
  id: string;
  name: string;
  profil: string;
  modell: string;
  /** Leer: alle Unterlagen der Kampagne. „gespielt“: nur, was schon gespielt ist, und die Tagebücher (0.6.28). */
  liest: string;
  farbe: string | null;
  sprueche: Record<string, string[]>;
  bilder: Record<string, string>;
}
/** Eine Figur in der Auswahl (0.6.25). */
export interface Kifigurwahl {
  id: string;
  name: string;
  bild: string | null;
  /** Wo sie steht oder noch ein Blatt oder Gespräch hat. */
  kampagnen: string[];
}
export interface Kigespraech {
  /** Fehlt, solange die Kampagne keine gewählt hat. */
  figur: Kigespraechsfigur | null;
  auswahl: Kifigurwahl[];
  /** So viele Figurdateien lassen sich nicht lesen. */
  unlesbar: number;
  blatt: { text: string; gespraech: Kiaustausch[]; gemerkt?: Kiaustausch[] };
  im_monat: number;
  je_frage: number;
  frei: number;
  gesperrt: string | null;
}
export const ladeKigespraech = (kampagne: string) => invoke<Kigespraech>("ki_gespraech", { kampagne });
/** Öffnet die Dateiauswahl. Liefert null, wenn der Nutzer abbricht. */
export const liesKigespraechsfigur = (kampagne: string) => invoke<Kigespraech | null>("ki_gespraech_einlesen", { kampagne });
export const speichereKigespraechsfigur = (kampagne: string, figur: string, neu: Partial<Pick<Kigespraechsfigur, "name" | "profil" | "modell" | "liest">>) => invoke<Kigespraech>("ki_gespraech_figur", { kampagne, figur, name: neu.name ?? null, profil: neu.profil ?? null, modell: neu.modell ?? null, liest: neu.liest ?? null });
/** `null` heißt: keine Figur. Gelöscht wird dabei nichts. */
export const waehleKifigur = (kampagne: string, figur: string | null) => invoke<Kigespraech>("ki_gespraech_waehlen", { kampagne, figur });
/** `genannt` sind die Kampagnen, die das Fenster dazu gezeigt hat. */
export const loescheKifigur = (kampagne: string, figur: string, genannt: string[]) => invoke<Kigespraech>("ki_gespraech_loeschen", { kampagne, figur, genannt });
export const speichereKigespraechsblatt = (kampagne: string, figur: string, text: string) => invoke<Kigespraech>("ki_gespraech_blatt", { kampagne, figur, text });
/** `welt` nur, wenn sie auch ins Wiki sehen soll. */
export const frageKifigur = (kampagne: string, figur: string, text: string, welt: string | null) => invoke<Kigespraech>("ki_gespraech_fragen", { kampagne, figur, text, welt });
export const beurteileKiantwort = (kampagne: string, figur: string, id: string, urteil: string) => invoke<Kigespraech>("ki_gespraech_urteil", { kampagne, figur, id, urteil });
/** Merkt eine Antwort auf Dauer, oder vergisst sie wieder (0.6.28). */
export const merkeKiantwort = (kampagne: string, figur: string, id: string, an: boolean) => invoke<Kigespraech>("ki_gespraech_merken", { kampagne, figur, id, an });
export const vergissKigespraech = (kampagne: string, figur: string) => invoke<Kigespraech>("ki_gespraech_vergessen", { kampagne, figur });
