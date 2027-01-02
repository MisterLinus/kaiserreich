// Gemeinsamer Stand eines Fensters: was der Kern gemeldet hat und was alle
// Seiten und Leisten davon brauchen. App.svelte legt ihn an; alle anderen
// holen ihn sich mit holeZustand().
import type { Tabzug } from "./tabzug";
import { liegengeblieben } from "./schreibstand.svelte";
import { getContext, setContext } from "svelte";
import { bewegungVon, kompaktgrad, naechsteGroesse, wendeAussehenAn } from "../design/aussehen";
import { ungespeichert } from "./ungespeichert.svelte";
import { Arbeitsflaeche, seiteAus } from "./arbeitsflaeche.svelte";
import { bereichsseite, EINSTELLUNGEN, FEEDBACK, GROSSE_LESEECKE, istPenPaper, CHARAKTERE, START } from "./seiten";
import { artikelseite, bearbeitungsseite, bereichDerSeite, leseWikiseite, kategorieseite, ladeUebersicht, leseeckenseite, uebersichten, vergissWikistand } from "./wiki.svelte";
import { dieseAnmeldung, neueAnmelderunde } from "./anmelderunde";
import { wartendesEinfuegen } from "./leeren";
import { artikelnamen } from "./artikelnamen.svelte";
import { mitbringsel } from "./mitbringsel.svelte";
import { Hinweisbremse, sammle, type Livehinweis } from "./livehinweise";
import { Verlauf } from "./verlauf.svelte";
import { ladeLeseecke, leseecken, merkeAenderung, vergissLeseecken } from "./leseecke.svelte";
import { FAVORITEN, legeArtikel, nimmArtikel } from "./leseordner";
import type { Effekt } from "./effekte";
import type { Eigenfreigabe, Einrichtungsanpassung, Einrichtungsstand, Livemeldung, Neuigkeit, Spielercloud } from "./kern";
import { zaehleNeues } from "./postfach";
import { merkeFreigaben, neueFreigaben } from "./kommentarfreigaben";
import { neueNotizen, notizsatz } from "./spielernotizen";
import { freigabeliste, ladeFreigabeliste, vergissFreigaben } from "./freigaben.svelte";
import { KATALOG, neueSchritte, OHNE_UMGEBUNG, type Rolle } from "./einrichtung/katalog";
import {
  ladeEinrichtung,
  merkeEinrichtung,
  zeigeAls as zeigeAlsImKern,
  type Ansichtsziel,
  aendereArbeitsbereich,
  holeAusPapierkorb,
  ladeSchoner,
  ladeSicherung,
  waermeWikiVor,
  legeArbeitsbereichAn,
  loescheArbeitsbereich,
  loescheMenueHintergrund,
  loescheSchonerBild,
  sichereJetzt,
  speichereSchoner,
  type Art,
  type Bereichseinstellungen,
  type SchonerAntwort,
  type Schonereinstellung,
  type Sicherungsstand,
  dockeFensterAn,
  fehlertext,
  hintergrundUrl,
  schriftUrl,
  hoere,
  historikOrt,
  ladeAppInfo,
  ladeArbeitsbereiche,
  ladeAussehen,
  setzeBogenplaetze,
  setzeBogenstern,
  speichereAussehen,
  ladeBedienung,
  ladeDatenort,
  ladeHauptmenue,
  ladeSitzung,
  loeseFenster,
  merkeGeloesteFenster,
  merkeSeitenleiste,
  nimmStandardordner,
  schliesseEinrichtungAb,
  anderswoUngespeichert,
  beantworteSchliessen,
  fensterAktion,
  stelleFensterWiederHer,
  waehleDatenordner,
  setzeFenstermodus,
  speichereEffekte,
  ordneMenueHintergruende,
  type Hintergrundeintrag,
  speichereHauptmenue,
  speichereSitzung,
  speichereTastenkuerzel,
  type AppInfo,
  type Arbeitsbereich,
  type Aussehen,
  type AussehenAntwort,
  type Datenort,
  type Fensterangaben,
  type Fenstermodus,
  type MenueAntwort,
  type Menueeinstellung,
  type Sitzung,
  type Tabgabe,
  type Tastenkuerzel,
  ladeSchutz,
  ladePostfach,
  ladeKiauftraege,
  ladeKischalter,
  ladeRegelwerk,
  ladeKommentarfreigaben,
  type Kischalter,
  ladeSpielerlage,
  holeEinspielergebnis,
  ladeFehlerbericht,
  ladeUpdate,
  neueMedienrunde,
  ladeSpeicherplaetze,
  ladeVonPlatz,
  setzeNichtStoeren,
  setzeRueckfrageLaden,
  setzeStartseite,
  setzeEinstellungsliste,
  setzeFehlerhinweis,
  setzeProtokoll,
  ladeProtokoll,
  merkeProtokoll,
  type Startseite,
  type Uebersicht,
  sperreApp,
  type Allgemein,
  type Anmeldeantwort,
  type Spielerantwort,
  type Bedienung,
  type Einspielergebnis,
  type Schutz,
  type Updatestand,
} from "./kern";
import type { Suchumfang } from "./kern";

export class Zustand {
  info = $state<AppInfo | null>(null);
  ort = $state<Datenort | null>(null);
  bereiche = $state<Arbeitsbereich[]>([]);
  aussehen = $state<AussehenAntwort | null>(null);
  /** Zählt hoch, wenn ein anderes Fenster das Aussehen geändert hat. */
  aussehenFremd = $state(0);
  /** Gesetzt, wenn der Kern beim Start nicht antwortet. */
  fehler = $state<string | null>(null);
  /** Kurze Meldung über etwas, das gerade nicht geklappt hat. */
  meldung = $state<string | null>(null);
  /** Kurze Nachricht, meist über etwas, das geklappt hat, etwa „Rückgängig: …“. */
  notiz = $state<string | null>(null);
  notizArt = $state<"erfolg" | "info" | "fehler">("erfolg");
  /** Was ein Klick auf die Nachricht öffnet (0.4.3), etwa die Liste des Feedbacks. */
  notizZiel = $state<{ text: string; tu: () => void } | null>(null);
  /** Rückgängig und Wiederholen für dieses Fenster. */
  verlauf = new Verlauf();
  /** Einstellungen und eigene Bilder des Bildschirmschoners. */
  schoner = $state<SchonerAntwort | null>(null);
  /** Wahr, solange der Bildschirmschoner zu sehen ist. */
  schonerAktiv = $state(false);
  /** Wahr, solange das Hauptmenü nur seinen Hintergrund zeigt (Kino-Modus). */
  kinoAktiv = $state(false);
  /** Ob die Menümusik gerade spielt, und wie man sie nach einem Klick anstößt. */
  musikLaeuft = $state(false);
  musikStart: (() => void) | null = null;
  /** Zeigt das Hauptmenü eine lange Fassung mit eigenem Ton? Dann schweigt die Menümusik (0.5.4). */
  filmMitTon = $state(false);
  /** Zählt hoch, wenn sich Sicherungen, Speicherplätze oder der Papierkorb geändert haben. */
  gesichertesStand = $state(0);
  /** Der Admin-Schutz: ob er eingerichtet ist und ob die App gerade gesperrt ist. */
  schutz = $state<Schutz | null>(null);
  /** Ob die App nachfragt, bevor sie einen Speicherplatz lädt. */
  rueckfrageLaden = $state(true);
  /** Meldungen über Spieler warten im Postfach (0.5.6). */
  nichtStoeren = $state(false);
  /** Womit die App nach dem Start beginnt. */
  startseite = $state<Startseite>("hauptmenue");
  /** Ob die App unten rechts auf neue Fehler hinweist. */
  fehlerhinweis = $state(true);
  /** Ob das ausführliche Protokoll in dieser Sitzung läuft. */
  protokoll = $state(false);
  /** Wer die App gerade benutzt: der Admin oder ein angemeldeter Spieler (Schritt 8). */
  get rolle(): "admin" | "spieler" {
    // In der Spieleransicht (Schritt 9) verhält sich die App für die
    // Spielleitung wie für einen Spieler: nichts zum Ändern, kein Debug-Menü.
    return this.#rolle ?? (this.schutz?.spieler || this.schutz?.ansicht ? "spieler" : "admin");
  }
  /** Nur für Prüfungen: eine Rolle vorgeben, ohne dass jemand angemeldet ist. */
  set rolle(rolle: "admin" | "spieler") {
    this.#rolle = rolle;
  }
  #rolle = $state<"admin" | "spieler" | null>(null);
  /** Was über Updates bekannt ist. */
  update = $state<Updatestand | null>(null);
  /** Die Version, deren Hinweis für diesen Lauf weggeklickt wurde. */
  updateSpaeter = $state<string | null>(null);
  /** Wahr, wenn es seit dem letzten Blick in den Fehlerbericht einen Absturz gab. */
  absturzHinweis = $state(false);
  /** Wie weit das Einlesen der Wikis nach dem Start ist; `null`, wenn nichts läuft. */
  wikiLaden = $state<{ fertig: number; gesamt: number } | null>(null);
  /** Ein neuer Wiki-Stand kommt vom Server (Schritt 12c). */
  archivLaden = $state<{ fertig: number; gesamt: number } | null>(null);
  /** Ein großer Abgleich mit den anderen Geräten (Schritt 12f), etwa der erste. */
  geraeteLaden = $state<{ fertig: number; gesamt: number } | null>(null);
  /** Schritt 12g: wie viel Feedback der Spieler die Spielleitung noch nicht gelesen hat. */
  postNeu = $state(0);
  /** Eigene Kommentare, die die Spielleitung freigegeben hat, seit man zuletzt hinsah. */
  kommentarfreigaben = $state<Eigenfreigabe[]>([]);
  /** 0.5.0: offene Punkte aus den Berichten der KI, je Arbeitsbereich. */
  kioffen = $state<Record<string, number>>({});
  /** 0.5.0: der Schalter der KI. `null` in der Testversion und für alle, die ihn nicht haben. */
  kischalter = $state<Kischalter | null>(null);
  /**
   * Live-Inhalte beim Spieler (Schritt 12d): Artikel für die Leiste „Neue
   * Inhalte verfügbar“. Sie verschwindet nie von selbst.
   */
  neueInhalte = $state<Neuigkeit[]>([]);
  /** Wahr, sobald der Spieler die Leiste angeklickt hat: Ab dann kommen Hinweise. Gilt für diese Sitzung. */
  liveAn = $state(false);
  /** Die Hinweise unten rechts. */
  livehinweise = $state<Livehinweis[]>([]);
  /** Sekunden, die ein Hinweis stehen bleibt; 0 = bis er weggeklickt wird. */
  hinweisdauer = $state(5);
  /** Kacheln der Statistik-Seite (Schritt 13); null = ab Werk. */
  statistikkacheln = $state<string[] | null>(null);
  /** Gespeicherte Anordnungen für Charakterbögen (0.6.11). */
  bogenplaetze = $state.raw<{ name: string; inhalt: string }[]>([]);
  bogensterne = $state.raw<string[]>([]);
  #bremse = new Hinweisbremse();
  #hinweisNr = 0;
  /**
   * Ob das Wiki beim Start vorgelesen ist (Schritt 11). Solange es läuft,
   * bleibt „Weiter“ im Hauptmenü grau; scheitert es, geht es trotzdem weiter.
   */
  wikiVorgelesen = $state<"laeuft" | "fertig" | "fehler">("fertig");
  /** Wie viele neue Fehler es in dieser Sitzung gab, seit jemand hingesehen hat. */
  neueFehler = $state(0);
  /** Wie viele Fehlerberichte gerade offen sind; dann braucht es keinen Hinweis. */
  berichtOffen = 0;
  /** Ab wann ein Fehler als neu gilt: Start, letzter Blick oder letztes Wegklicken. */
  #fehlerNeuAb = Date.now();
  /** Die Kategorie, mit der die Einstellungen das nächste Mal aufgehen. */
  einstellungenZiel = $state<string | null>(null);
  /** Zu diesem Absatz rollt die Artikelseite, sobald sie geladen ist. */
  absatzziel = $state<{ seite: string; absatz: string } | null>(null);
  /** Wonach im Wiki gesucht wurde, wenn ein Texttreffer einen Artikel öffnet (0.6.16). */
  suchziel = $state<{ seite: string; text: string } | null>(null);
  #updateGemeldet = false;
  #frisch: Promise<void> | null = null;
  #nochmal = false;
  #notizUhr: ReturnType<typeof setTimeout> | null = null;

  fenstername = $state("main");
  hauptfenster = $state(true);
  /** Warum die Anmeldung mitten in der Sitzung von außen endete. Steht auf der Anmeldeseite. */
  abmeldegrund = $state<string | null>(null);
  modus = $state<Fenstermodus>("fenster");
  seitenleiste = $state(true);
  /** Die Schnellsuche (Strg+K) ist offen. */
  schnellsuche = $state(false);
  /** Die Suche auf der Seite (Strg+F) ist offen. */
  seitensuche = $state(false);
  /** Zählt jedes Strg+F, damit das Suchfeld den Fokus bekommt. */
  seitensucheRuf = $state(0);
  /** Zählt jedes Strg+H; der offene Editor zeigt dann „Suchen und Ersetzen“. */
  ersetzenRuf = $state(0);
  /** Zählt jeden Ruf nach dem Lesemodus; der Artikel, der vorn ist, schaltet um. */
  lesemodusRuf = $state(0);
  /** Das Kürzel „Neuer Eintrag“ wartet auf das Formular in der Seitenleiste. */
  neuWunsch = $state(false);
  /** Worin Suchfeld, Schnellsuche und Suchseite suchen. Gilt für alle drei. */
  suchumfang = $state<Suchumfang>("titel_und_text");
  kuerzel = $state<Tastenkuerzel>({});
  /** Wohin ein gezogener Tab gerade fallen würde. */
  tabzug = $state<Tabzug | null>(null);
  /** Wahr, solange die Einstellungen auf einen Tastendruck warten. */
  nimmtTasteAuf = $state(false);

  flaeche = $state(new Arbeitsflaeche());

  /** Ob gerade das Hauptmenü oder die Arbeitsfläche zu sehen ist. */
  ansicht = $state<"menue" | "arbeit">("menue");
  /** Hintergründe, Musik und Einstellungen des Hauptmenüs. */
  menue = $state<MenueAntwort | null>(null);
  /** Was beim letzten Mal offen war. „Weiter“ stellt es wieder her. */
  sitzung = $state<Sitzung | null>(null);
  /** Wahr, sobald in diesem Lauf der App die Arbeitsfläche betreten wurde. */
  begonnen = $state(false);
  /** Ob gelöste Fenster beim nächsten Start wieder aufgehen. */
  geloesteMerken = $state(true);
  /** Ob die Einstellungen als Liste erscheinen (0.4.5). */
  einstellungsliste = $state(false);
  einstellungenKlein = $state(false);
  /** Wahr, solange der Einrichtungsassistent zu sehen ist. */
  einrichtung = $state(false);
  /** Wahr, wenn der Assistent zum ersten Mal läuft. */
  ersteinrichtung = $state(false);
  /** Wahr, wenn im Assistenten „Ich bin Spieler“ gewählt ist (Schritt 10).
      Bleibt beim Wechsel in den neuen Datenordner stehen. */
  spielerweg = $state(false);
  /** Der Spieler hat bestätigt, wo seine Daten liegen. Übersteht den frischen Aufbau danach. */
  spielerort = $state(false);
  /** Womit der Assistent beginnt (Schritt 15): erster Start, erneut aus den
      Einstellungen, fortsetzen, Nachtrag nach einem Update, nur eine Gruppe
      oder als Vorschau, die nichts ändert. */
  einrichtungStart = $state<Einrichtungsstart>({ art: "neu" });
  /** Anpassung und Fortschritt des Assistenten, wie zuletzt geladen. */
  einrichtungsstand = $state<Einrichtungsstand | null>(null);
  /** Wahr, wenn nach einem Update neue Schritte warten und nur ein Hinweis erscheinen soll. */
  nachtragHinweis = $state(false);
  #vorVollbild: Fenstermodus = "fenster";
  #abmelden: (() => void)[] = [];
  /** Zählt jedes Abmelden, damit späte Anmeldungen nicht übrig bleiben. */
  #hoerrunde = 0;

  get bereit(): boolean {
    return this.info !== null && this.ort !== null;
  }

  /** Wahr, solange ein Admin-Schutz eingerichtet und niemand angemeldet ist. */
  get gesperrt(): boolean {
    return this.schutz?.gesperrt === true;
  }

  /** Effekte und Videos ruhen: bei der Bewegung „ruhig“ oder „aus“ (0.4.5). */
  get ruhig(): boolean {
    return bewegungVon(this.aussehen?.aussehen) !== "normal";
  }

  /** Nichts bewegt sich von selbst, auch kein Wechsel der Hintergründe. */
  get steht(): boolean {
    return bewegungVon(this.aussehen?.aussehen) === "aus";
  }

  /** Löschen, Leeren und Ersetzen sind nur für den Admin. */
  get darfVerwalten(): boolean {
    return this.rolle === "admin";
  }

  get #darfKi(): boolean {
    return this.rolle === "admin" && !this.gesperrt && !this.schutz?.ansicht;
  }

  /** Die KI ist nur für den Admin: in der Testversion immer, sonst erst, wenn er sie auf diesem Gerät einschaltet. */
  get mitKi(): boolean {
    return this.#darfKi && (this.info?.ki === true || (this.kischalter?.sichtbar === true && this.kischalter.an));
  }

  /** Ob die Einstellungen die Kategorie der KI zeigen: Dort steht auch der Schalter. Ohne ihn bleibt sie, solange hier noch ein Schlüssel liegt. */
  get mitKischalter(): boolean {
    return this.mitKi || (this.#darfKi && (this.kischalter?.sichtbar === true || this.kischalter?.schluessel === true));
  }

  /** Fragt nach, ob es den Schalter der KI hier gibt. Wer ihn nicht haben darf, fragt gar nicht erst. */
  async ladeKischalter() {
    const runde = ++this.#schalterrunde;
    let stand: Kischalter | null = null;
    if (this.#darfKi && this.info && !this.info.ki) {
      try {
        stand = (await ladeKischalter()) ?? null;
      } catch {
        // Dann gibt es sie hier nicht.
      }
    }
    if (runde === this.#schalterrunde) this.kischalter = stand;
  }
  #schalterrunde = 0;

  /** Regelwerk, Rechenprobe und „Regeln ändern“ sind nur für die Spielleitung. */
  get darfRegeln(): boolean {
    return this.#darfKi;
  }

  /** Der Arbeitsbereich „Pen & Paper“ (0.6.1). Spieler sehen ihn, sobald Regeln
      bei ihnen angekommen sind (0.6.4). Die Spieleransicht zeigt ihn so, wie
      der angesehene Spieler ihn hat (0.6.13). */
  get darfPenPaper(): boolean {
    return this.#darfKi || (this.#alsSpieler && this.regelnDa);
  }
  get #alsSpieler(): boolean {
    return this.rolle === "spieler" && !!(this.schutz?.spieler || this.schutz?.ansicht) && !this.gesperrt;
  }
  /** Ob beim angemeldeten oder angesehenen Spieler Regeln liegen. */
  regelnDa = $state(false);
  async pruefeRegeln() {
    if (!this.#alsSpieler) return void (this.regelnDa = false);
    let da = false;
    try {
      da = !!(await ladeRegelwerk())?.eintraege?.length;
    } catch {
      // Dann gibt es den Bereich noch nicht.
    }
    this.regelnDa = da && this.#alsSpieler;
  }

  /** Das Debug-Menü ist nur für den Admin. Spieler sehen es nie. */
  get darfDebug(): boolean {
    return this.rolle === "admin" && !this.gesperrt;
  }

  #uebernimmBedienung(bedienung: Bedienung) {
    this.fenstername = bedienung.fenstername;
    this.hauptfenster = bedienung.hauptfenster;
    this.modus = bedienung.fenster.modus;
    this.seitenleiste = bedienung.fenster.seitenleiste;
    this.kuerzel = bedienung.tastenkuerzel;
    this.geloesteMerken = bedienung.fenster.geloeste_merken;
    this.rueckfrageLaden = bedienung.allgemein.rueckfrage_laden !== false;
    this.nichtStoeren = bedienung.allgemein.nicht_stoeren === true;
    this.startseite = bedienung.allgemein.startseite ?? "hauptmenue";
    this.fehlerhinweis = bedienung.allgemein.fehlerhinweis !== false;
    this.hinweisdauer = bedienung.allgemein.hinweisdauer ?? 5;
    this.statistikkacheln = bedienung.allgemein.statistikkacheln ?? null;
    this.bogenplaetze = bedienung.allgemein.bogenplaetze ?? [];
    this.bogensterne = bedienung.allgemein.bogensterne ?? [];
    this.einstellungsliste = bedienung.allgemein.einstellungsliste === true;
    this.einstellungenKlein = bedienung.allgemein.einstellungen_klein === true;
  }

  /** Nach dem Start: gleich zur gewählten Startseite statt ins Hauptmenü. */
  #beginneMitStartseite() {
    if (!this.hauptfenster || this.begonnen || this.einrichtung || this.ansicht !== "menue") return;
    const welten = this.bereiche.filter((b) => b.art === "welt" && b.id);
    if (this.startseite === "tabs") this.weiter();
    else if (this.startseite === "wiki") this.oeffneWiki();
    else if (this.startseite === "leseecke") this.oeffneSeite(welten.length === 1 ? leseeckenseite(welten[0].id!) : GROSSE_LESEECKE);
  }

  async lade() {
    // Was erst nach einem Wechsel der Anmeldung eintrifft, gehört nicht mehr hierher.
    const gilt = dieseAnmeldung();
    // Das Aussehen zuerst, damit die App gleich im richtigen Design erscheint.
    ladeAussehen()
      .then((a) => this.uebernimmAussehen(a))
      .catch(() => {});
    try {
      this.schutz = (await ladeSchutz()) ?? null;
      if (this.gesperrt) {
        // Vor dem Tor bleibt keine Nachricht aus der vorigen Anmeldung stehen.
        this.notiz = null;
        this.notizZiel = null;
        this.meldung = null;
        // Gesperrt gibt der Kern nichts aus den Welten heraus. Geladen wird
        // nur, was das Fenster für die Anmeldung braucht.
        const [info, ort, bedienung] = await Promise.all([ladeAppInfo(), ladeDatenort(), ladeBedienung()]);
        this.#uebernimmBedienung(bedienung);
        this.bereiche = [];
        this.menue = null;
        this.schoner = null;
        this.info = info;
        this.ort = ort;
        this.#hoereZu();
        return;
      }
      const [info, ort, bereiche, bedienung] = await Promise.all([
        ladeAppInfo(),
        ladeDatenort(),
        ladeArbeitsbereiche(),
        ladeBedienung(),
      ]);
      this.bereiche = bereiche;
      this.#uebernimmBedienung(bedienung);
      this.ladePostzahl();
      // Ein gelöstes Fenster schreibt mit, wenn das Protokoll schon läuft.
      if (!bedienung.hauptfenster) this.ladeProtokoll();
      if (bedienung.tabs) this.flaeche = Arbeitsflaeche.aus(bedienung.tabs);
      if (bedienung.hauptfenster) {
        this.sitzung = await ladeSitzung().catch(() => null);
        // Beim allerersten Start führt der Assistent durch die Einrichtung.
        if (!bedienung.allgemein.eingerichtet) {
          this.einrichtungStart = { art: "erst" };
          this.einrichtung = true;
          this.ersteinrichtung = true;
        }
        this.#pruefeEinrichtung(bedienung.allgemein.eingerichtet);
      } else {
        // Gelöste Fenster zeigen gleich ihre Seite, kein Hauptmenü.
        this.ansicht = "arbeit";
        this.begonnen = true;
      }
      this.menue = await ladeHauptmenue().catch(() => null);
      this.schoner = await Promise.resolve(ladeSchoner()).catch(() => null);
      if (bedienung.hauptfenster) {
        // Die Wikis werden gleich im Hintergrund gelesen, auch bei Spielern;
        // ein Balken zeigt, wie weit. Bis dahin wartet „Weiter“.
        this.wikiVorgelesen = "laeuft";
        Promise.resolve(waermeWikiVor()).then(
          () => {
            this.wikiVorgelesen = "fertig";
            this.#pruefeKommentare();
          },
          () => (this.wikiVorgelesen = "fehler"),
        );
      }
      if (bedienung.hauptfenster && this.rolle === "admin") {
        // Hat die letzte Sicherung nicht geklappt, soll das nicht untergehen.
        Promise.resolve(ladeSicherung())
          .then((stand) => gilt() && this.#pruefeSicherung(stand))
          .catch(() => {});
        Promise.resolve(ladeUpdate())
          .then((stand) => this.#uebernimmUpdate(stand))
          .catch(() => {});
        Promise.resolve(ladeFehlerbericht())
          .then((stand) => gilt() && (this.absturzHinweis = (stand?.neue_abstuerze ?? 0) > 0))
          .catch(() => {});
        this.#fehlerNeuAb = Date.now();
        Promise.resolve(holeEinspielergebnis())
          .then((ergebnis) => gilt() && this.#meldeEingespielt(ergebnis))
          .catch(() => {});
      }
      this.info = info;
      this.ort = ort;
      void this.ladeKischalter();
      void this.pruefeRegeln();
      this.#beginneMitStartseite();
    } catch (e) {
      this.fehler = fehlertext(e);
      return;
    }
    this.#hoereZu();
  }

  /** Bleibt mit den anderen Fenstern der App auf demselben Stand. */
  #hoereZu() {
    const fremd = (von: string) => von !== this.fenstername;
    const anmeldungen = [
      hoere<{ fertig: number; gesamt: number }>("wikiladen", (n) => {
        this.wikiLaden = n.inhalt.gesamt > 0 && n.inhalt.fertig < n.inhalt.gesamt ? n.inhalt : null;
      }),
      hoere<Livemeldung>("livehinweise", (n) => this.nimmLivemeldung(n.inhalt)),
      // Die Cloud oder ein anderes Fenster hat die Lese-Ecke geändert: frisch laden.
      hoere<string[]>("leseecken", (n) => {
        if (fremd(n.von)) for (const b of n.inhalt) if (leseecken[b]) ladeLeseecke(b).catch(() => {});
      }),
      hoere<{ laeuft: string | null; fertig: number; gesamt: number }>("spielerarchiv", (n) => {
        const l = n.inhalt;
        this.archivLaden = l.laeuft === "laden" && l.gesamt > 0 && l.fertig < l.gesamt ? { fertig: l.fertig, gesamt: l.gesamt } : null;
      }),
      // Schritt 12f: Ein großer Abgleich mit den anderen Geräten zeigt einen Balken.
      hoere<{ laeuft: boolean; fertig: number; gesamt: number }>("geraete", (n) => {
        const l = n.inhalt;
        this.geraeteLaden = l.laeuft && l.gesamt >= 20 && l.fertig < l.gesamt ? { fertig: l.fertig, gesamt: l.gesamt } : null;
      }),
      hoere<{ konflikte: string[]; ersetzt: number; nachzuegler?: Record<string, number> }>("geraetekonflikte", (n) => {
        if (!this.hauptfenster) return;
        for (const [name, zahl] of Object.entries(n.inhalt.nachzuegler ?? {})) {
          this.melde(
            `Der Arbeitsbereich „${name}“ ist gelöscht. ${zahl === 1 ? "Ein Artikel, der" : `${zahl} Artikel, die`} auf einem anderen Gerät noch geändert ${zahl === 1 ? "wurde, liegt" : "wurden, liegen"} mit im Papierkorb.`,
          );
        }
        if (!n.inhalt.konflikte.length && !n.inhalt.ersetzt) return;
        const k = n.inhalt.konflikte.length;
        this.melde(
          k > 0
            ? `${k === 1 ? "Ein Artikel wurde" : `${k} Artikel wurden`} auf zwei Geräten verschieden geändert. Unter Einstellungen › Server und Geräte wählst du, welche Fassung gilt.`
            : "Von Dateien, die zwei Geräte geändert haben, gilt die neuere. Die andere Fassung liegt unter „Gesichertes“.",
        );
      }),
      // 0.4.1: Ein Spieler hat der Spielleitung eine Notiz geschrieben.
      hoere<Record<string, Spielercloud>>("cloudkonten", (n) => {
        if (!this.hauptfenster || this.gesperrt || this.rolle !== "admin") return;
        const wer = neueNotizen(n.inhalt);
        if (!wer.length) return;
        if (this.nichtStoeren) return this.ladePostzahl();
        const gilt = dieseAnmeldung();
        ladeFreigabeliste().then(() => {
          if (!gilt()) return;
          const namen = wer.map((k) => freigabeliste.spieler.find((s) => s.kennung === k)?.name ?? "Ein Spieler");
          this.melde(notizsatz([...new Set(namen)]), { text: "Postfach öffnen", tu: () => this.oeffneSeite(FEEDBACK) });
        });
      }),
      // Schritt 12g: Neues Feedback der Spieler ist da, oder die Zahl hat sich geändert.
      hoere<{ namen: string[]; kommentare?: string[]; boegen?: string[]; neu: number }>("feedback", (n) => {
        // Vor dem Tor weiß niemand, wer gleich davorsitzt.
        if (this.gesperrt) return;
        this.postNeu = n.inhalt.neu;
        const von = (namen: string[] | undefined) => [...new Set(namen ?? [])].join(", ");
        const [feedback, kommentare, boegen] = [von(n.inhalt.namen), von(n.inhalt.kommentare), von(n.inhalt.boegen?.map((b) => b || "ohne Namen"))];
        if ((feedback || kommentare || boegen) && !this.nichtStoeren && this.hauptfenster && this.rolle === "admin") {
          const saetze = [feedback && `Neues Feedback von ${feedback}.`, kommentare && `Neuer Kommentar von ${kommentare}, wartet auf deine Freigabe.`, boegen && `Am Charakterbogen passt etwas nicht zu den Regeln: ${boegen}.`];
          this.melde(saetze.filter(Boolean).join(" "), { text: "Postfach öffnen", tu: () => this.oeffneSeite(FEEDBACK) });
        }
      }),
      // 0.4.9: Nur auf diesem PC angemeldet, und der Server antwortet wieder.
      hoere<null>("serverwieder", () => {
        if (!this.hauptfenster || this.gesperrt) return;
        this.melde("Der Server ist wieder erreichbar. Melde dich neu an, damit neue Inhalte und die Cloud wieder ankommen.", {
          text: "Neu anmelden",
          tu: () => void this.sperre(),
        });
      }),
      hoere<AussehenAntwort>("aussehen", (n) => {
        if (!fremd(n.von)) return;
        this.uebernimmAussehen(n.inhalt);
        this.aussehenFremd++;
      }),
      hoere<Tastenkuerzel>("tastenkuerzel", (n) => {
        if (fremd(n.von)) this.kuerzel = n.inhalt;
      }),
      hoere<null>("arbeitsbereiche", (n) => {
        if (fremd(n.von)) this.ladeBereiche().catch(() => {});
        this.#pruefeKommentare();
        // Mit dem Wiki kommen auch geteilte Ordner an oder fallen weg (0.6.5).
        if (this.rolle === "spieler") for (const b of Object.keys(leseecken)) ladeLeseecke(b).catch(() => {});
      }),
      // Ein gelöstes Fenster gibt seine Tabs ans Hauptfenster zurück.
      hoere<string[]>("andocken", (n) => {
        if (!this.hauptfenster) return;
        this.betrete();
        for (const seite of n.inhalt) this.flaeche.oeffne(seite);
      }),
      hoere<string[]>("schliessen_bitte", (n) => {
        if (n.inhalt.includes(this.fenstername)) void this.#schliessenVonAussen();
      }),
      // Ein anderes Fenster bleibt offen, also auch die App: Was hier schon
      // verworfen war, gilt wieder als offen.
      hoere<null>("schliessen_abgebrochen", () => ungespeichert.behalteAlles()),
      // Ein Speicherplatz wurde geladen: Darstellung des Fensters und Schalter.
      hoere<Fensterangaben>("bedienung", (n) => {
        this.geloesteMerken = n.inhalt.geloeste_merken;
        if (!this.hauptfenster) return;
        this.modus = n.inhalt.modus;
        this.seitenleiste = n.inhalt.seitenleiste;
      }),
      // Ein Tab wurde aus einem anderen Fenster über diesem losgelassen.
      hoere<Tabgabe>("tabgabe", (n) => {
        if (n.inhalt.an !== this.fenstername) return;
        this.betrete();
        this.flaeche.oeffne(n.inhalt.seite);
      }),
      hoere<MenueAntwort>("hauptmenue", (n) => {
        if (fremd(n.von)) this.menue = n.inhalt;
      }),
      hoere<SchonerAntwort>("schoner", (n) => {
        if (fremd(n.von)) this.schoner = n.inhalt;
      }),
      hoere<Sicherungsstand>("sicherung", (n) => {
        this.gesichertesStand++;
        if (this.hauptfenster) this.#pruefeSicherung(n.inhalt);
      }),
      hoere<null>("papierkorb", () => void this.gesichertesStand++),
      hoere<Schutz>("schutz", (n) => {
        // Sperren und Entsperren laufen über „datenwechsel“ und die Anmeldung selbst.
        if (!this.gesperrt && !n.inhalt.gesperrt) this.schutz = n.inhalt;
        void this.ladeKischalter();
        void this.pruefeRegeln();
      }),
      hoere<null>("regelwerk", () => void (this.rolle === "spieler" && this.pruefeRegeln())),
      hoere<null>("kischalter", () => void this.ladeKischalter()),
      // Der Server hat die Anmeldung beendet. Gleich folgt „datenwechsel“ und
      // zeigt die Anmeldung; bis dahin wird Angefangenes noch still gespeichert.
      hoere<string>("abgemeldet", (n) => {
        this.abmeldegrund = n.inhalt;
        for (const w of ungespeichert.offen()) if (w.still) void w.sichere().catch(() => false);
      }),
      hoere<Allgemein>("allgemein", (n) => {
        this.rueckfrageLaden = n.inhalt.rueckfrage_laden !== false;
        const ruhteBisher = this.nichtStoeren;
        this.nichtStoeren = n.inhalt.nicht_stoeren === true;
        // Ein anderes Fenster oder ein Speicherplatz hat die Ruhe beendet.
        if (ruhteBisher && !this.nichtStoeren) this.ladePostzahl();
        this.startseite = n.inhalt.startseite ?? "hauptmenue";
        this.fehlerhinweis = n.inhalt.fehlerhinweis !== false;
        this.hinweisdauer = n.inhalt.hinweisdauer ?? 5;
        this.statistikkacheln = n.inhalt.statistikkacheln ?? null;
        this.bogenplaetze = n.inhalt.bogenplaetze ?? [];
        this.bogensterne = n.inhalt.bogensterne ?? [];
        this.einstellungsliste = n.inhalt.einstellungsliste === true;
        this.einstellungenKlein = n.inhalt.einstellungen_klein === true;
      }),
      hoere<boolean>("protokoll", (n) => this.#uebernimmProtokoll(n.inhalt === true)),
      hoere<null>("fehlerbericht", () => void this.#zaehleNeueFehler()),
      hoere<Updatestand>("update", (n) => this.#uebernimmUpdate(n.inhalt)),
      hoere<null>("bereichsplaetze", () => void this.gesichertesStand++),
      // Anderer Datenordner oder zurückgespielte Sicherung: alles neu laden.
      hoere<null>("datenwechsel", () => {
        if (this.hauptfenster) void this.#beginneFrisch();
      }),
      // Das Hauptfenster wurde in „Randlos“ verkleinert und ist nun ein Fenster.
      hoere<Fenstermodus>("fenstermodus", (n) => {
        if (this.hauptfenster) this.modus = n.inhalt;
      }),
    ];
    const runde = this.#hoerrunde;
    for (const anmeldung of anmeldungen) {
      Promise.resolve(anmeldung)
        // Wurde inzwischen schon abgemeldet, gilt das auch für diese.
        .then((ab) => (runde === this.#hoerrunde ? void this.#abmelden.push(ab) : ab()))
        .catch(() => {});
    }
  }

  beende() {
    this.#hoerrunde++;
    for (const ab of this.#abmelden.splice(0)) ab();
  }

  /** Speichert die Anordnungen für Charakterbögen (0.6.11). Sie reisen mit der Cloud. */
  async speichereBogenplaetze(plaetze: { name: string; inhalt: string }[]) {
    this.bogenplaetze = (await setzeBogenplaetze(plaetze)).bogenplaetze ?? [];
  }

  /** Der Stern am Bogen (0.6.26). Er wirkt sofort und wird zurückgenommen, wenn das Speichern scheitert. */
  async setzeBogenstern(bogen: string, an: boolean) {
    const ohne = (l: string[]) => l.filter((x) => x !== bogen);
    this.bogensterne = an ? [...ohne(this.bogensterne), bogen] : ohne(this.bogensterne);
    try {
      this.bogensterne = (await setzeBogenstern(bogen, an)).bogensterne ?? [];
    } catch (e) {
      this.bogensterne = an ? ohne(this.bogensterne) : [...ohne(this.bogensterne), bogen];
      this.melde(fehlertext(e), undefined, "fehler");
    }
  }

  // ---------- Kompakte Ansicht (0.6.11) ----------
  /** Wahr, solange die kompakte Ansicht gilt. Dann steht daneben, welche Größe vorher galt. */
  get kompakt(): boolean {
    return typeof this.aussehen?.aussehen.vor_kompakt === "number";
  }
  async #setzeGroesse(schriftgrad: number, vor: number | null, kompaktGrad?: number) {
    const jetzt = this.aussehen?.aussehen;
    if (!jetzt) return;
    const { vor_kompakt: _, ...rest } = jetzt;
    const neu: Aussehen = { ...rest, schriftgrad, ...(vor === null ? {} : { vor_kompakt: vor }), ...(kompaktGrad === undefined ? {} : { kompakt_grad: kompaktGrad }) };
    try {
      this.uebernimmAussehen(await speichereAussehen(neu));
    } catch {
      // Dann bleibt es, wie es ist.
    }
  }
  /** Ein Klick macht alles klein, der nächste stellt genau die vorige Größe wieder her. */
  schalteKompakt() {
    const a = this.aussehen?.aussehen;
    if (!a) return;
    if (typeof a.vor_kompakt === "number") return void this.#setzeGroesse(a.vor_kompakt, null);
    return void this.#setzeGroesse(kompaktgrad(a), a.schriftgrad);
  }
  /** Eine Stufe kleiner (-1) oder größer (1), oder zurück auf 100 % (0). In der kompakten Ansicht ist das danach ihre Größe. */
  stufeGroesse(richtung: -1 | 0 | 1) {
    const a = this.aussehen?.aussehen;
    if (!a) return;
    if (richtung === 0) return void this.#setzeGroesse(100, null);
    const neu = naechsteGroesse(a.schriftgrad, richtung);
    if (neu === a.schriftgrad) return;
    const vor = typeof a.vor_kompakt === "number" ? a.vor_kompakt : null;
    return void this.#setzeGroesse(neu, vor, vor === null ? undefined : neu);
  }

  uebernimmAussehen(antwort: AussehenAntwort) {
    wendeAussehenAn(antwort.aussehen, hintergrundUrl(antwort), undefined, schriftUrl(antwort));
    this.aussehen = antwort;
  }

  /** Beim Spieler: Ist einer seiner Kommentare neu freigegeben? */
  #pruefeKommentare() {
    if (!this.hauptfenster || this.rolle !== "spieler" || this.schutz?.ansicht) return;
    const gilt = dieseAnmeldung();
    Promise.resolve(ladeKommentarfreigaben())
      .then((l) => gilt() && (this.kommentarfreigaben = neueFreigaben(l ?? [])))
      .catch(() => {});
  }

  /** Der Hinweis dazu ist gesehen; mit `seite` geht es gleich zum Kommentar. */
  schliesseKommentarhinweis(ansehen: boolean) {
    const liste = this.kommentarfreigaben;
    merkeFreigaben($state.snapshot(liste));
    this.kommentarfreigaben = [];
    const f = liste[liste.length - 1];
    if (ansehen && f) this.oeffneSeite(artikelseite(f.bereich, f.artikel));
  }

  async ladeBereiche() {
    const gilt = dieseAnmeldung();
    const bereiche = await ladeArbeitsbereiche();
    if (gilt()) this.bereiche = bereiche;
  }

  #uebernimmUpdate(stand: Updatestand | null | undefined) {
    if (!stand) return;
    this.update = stand;
    // Nach einem Update sagt die App einmal, dass es geklappt hat.
    if (stand.eingespielt && this.hauptfenster && !this.gesperrt && !this.#updateGemeldet) {
      this.#updateGemeldet = true;
      this.melde(
        stand.neuigkeiten
          ? `Kaiserreich wurde auf Version ${stand.version} aktualisiert. Was neu ist, steht unter Einstellungen › Über die App.`
          : `Kaiserreich wurde auf Version ${stand.version} aktualisiert.`,
      );
    }
  }

  /** Sagt einmal, was das Einspielen aus einer Datei getan hat. */
  #meldeEingespielt(e: Einspielergebnis | null | undefined) {
    if (!e) return;
    const saetze = [`${e.art === "export" ? "Der Export" : "Die Sicherung"} ist eingespielt: ${e.dateien === 1 ? "1 Datei" : `${e.dateien} Dateien`}${e.medien > 0 ? ` und ${e.medien} Bilder, Musikstücke und Videos` : ""}.`];
    if (e.medien_fehlen > 0) saetze.push(`${e.medien_fehlen} Bilder, Musikstücke oder Videos lagen nicht neben der Sicherung und fehlen.`);
    if (e.vorher) saetze.push(`Der Stand von vorher liegt als Sicherung hier: ${e.vorher}`);
    this.melde(saetze.join(" "));
  }

  /** Öffnet die Einstellungen gleich in einer bestimmten Kategorie. */
  oeffneEinstellungen(kategorie: string) {
    this.einstellungenZiel = kategorie;
    this.oeffneSeite(EINSTELLUNGEN);
  }

  #pruefeSicherung(stand: Sicherungsstand) {
    if (stand.problem) this.meldung = `Die letzte Sicherung hat nicht geklappt: ${stand.problem}`;
  }

  // ---------- Live-Inhalte (Schritt 12d) ----------

  /** Neue Artikel vom Server: in die Leiste oder, nach dem Klick darauf, als Hinweis. */
  nimmLivemeldung(m: Livemeldung, jetzt = Date.now()) {
    // Beim allerersten Laden ist alles neu; dafür braucht es keinen Hinweis.
    if (!this.hauptfenster || this.rolle !== "spieler" || m.erster || m.neuigkeiten.length === 0) return;
    if (!this.liveAn) {
      this.neueInhalte = sammle(this.neueInhalte, m.neuigkeiten);
      return;
    }
    const { einzeln, sammel } = this.#bremse.verteile(m.neuigkeiten, jetzt);
    if (sammel > 0) this.#zeigeHinweis({ nr: 0, artikel: null, anzahl: sammel });
    for (const a of einzeln) this.#zeigeHinweis({ nr: 0, artikel: a, anzahl: 1 });
  }

  #zeigeHinweis(h: Livehinweis) {
    const nr = ++this.#hinweisNr;
    this.livehinweise = [...this.livehinweise, { ...h, nr }].slice(-5);
    if (this.hinweisdauer > 0) setTimeout(() => this.schliesseHinweis(nr), this.hinweisdauer * 1000);
  }

  schliesseHinweis(nr: number) {
    this.livehinweise = this.livehinweise.filter((h) => h.nr !== nr);
  }

  /** Klick auf einen Hinweis: zur Stelle, beim Sammelhinweis zu „Neu für dich“. */
  folgeHinweis(h: Livehinweis) {
    this.schliesseHinweis(h.nr);
    if (h.artikel) this.oeffneSeite(artikelseite(h.artikel.bereich, h.artikel.kennung));
    else this.zumMenue();
  }

  /** Klick auf „Neue Inhalte verfügbar“: Ab jetzt kommen Hinweise, und die App zeigt, was neu ist. */
  zeigeNeueInhalte(jetzt = Date.now()) {
    const neu = this.neueInhalte;
    this.neueInhalte = [];
    this.liveAn = true;
    this.#bremse.merke(neu, jetzt);
    if (neu.length === 1) this.oeffneSeite(artikelseite(neu[0].bereich, neu[0].kennung));
    else this.zumMenue();
  }

  /** „Schließen“: Die Inhalte sind trotzdem da, nur ohne Einzelhinweise. */
  schliesseNeueInhalte() {
    this.neueInhalte = [];
  }

  /** Wie viel im Postfach neu ist. Nur die Spielleitung hat eins. Beim Start
      sagt ein Hinweis, was seit dem letzten Mal liegen blieb (0.5.3). */
  ladePostzahl() {
    if (this.rolle !== "admin") {
      this.postNeu = 0;
      return;
    }
    const gilt = dieseAnmeldung();
    ladePostfach()
      .then(zaehleNeues)
      .catch(() => 0)
      .then((neu) => {
        if (!gilt()) return;
        this.postNeu = neu;
        if (neu > 0 && this.hauptfenster && !this.nichtStoeren && !this.notiz) {
          this.melde(neu === 1 ? "Im Postfach liegt etwas Neues." : `Im Postfach liegt Neues: ${neu}.`, { text: "Postfach öffnen", tu: () => this.oeffneSeite(FEEDBACK) }, "info");
        }
      });
  }

  /** Zählt, was in den Berichten der KI noch offen ist. Gezählt hat es der Kern. */
  ladeKioffen(bereich: string) {
    if (!this.mitKi) {
      this.kioffen = {};
      return;
    }
    const runde = (this.#kirunde[bereich] = (this.#kirunde[bereich] ?? 0) + 1);
    ladeKiauftraege(bereich)
      .then((l) => {
        // Inzwischen kann neu gezählt werden, oder die App ist gesperrt.
        if (runde === this.#kirunde[bereich] && this.mitKi) this.kioffen[bereich] = l.akten.reduce((n, a) => n + a.offen, 0);
      })
      .catch(() => {});
  }
  #kirunde: Record<string, number> = {};

  /** Zeigt kurz eine Nachricht, meist über etwas, das geklappt hat. */
  melde(text: string, ziel: { text: string; tu: () => void } | null = null, art: "erfolg" | "info" | "fehler" = "erfolg") {
    this.notiz = text;
    this.notizArt = art;
    this.notizZiel = ziel;
    if (this.#notizUhr) clearTimeout(this.#notizUhr);
    this.#notizUhr = setTimeout(() => (this.notiz = null), 8000);
  }

  /** Vergisst, was dieses Fenster für die bisherige Anmeldung gemerkt hat. */
  #vergissGemerktes() {
    this.kommentarfreigaben = [];
    neueAnmelderunde();
    vergissLeseecken();
    vergissWikistand();
    vergissFreigaben();
    this.postNeu = 0;
    this.neueFehler = 0;
    this.#schalterrunde++;
    this.kischalter = null;
    wartendesEinfuegen.clear();
    mitbringsel.clear();
    artikelnamen.vergiss();
    liegengeblieben.vergiss();
  }

  /** Lädt nach einem großen Wechsel der Daten alles neu und zeigt das Hauptmenü. */
  #beginneFrisch(): Promise<void> {
    // Kommt die Aufforderung, während schon neu geladen wird, folgt danach
    // genau ein weiterer Durchgang, damit der letzte Stand sicher ankommt.
    if (this.#frisch) {
      this.#nochmal = true;
      return this.#frisch;
    }
    this.#frisch = (async () => {
      this.beende();
      this.#vergissGemerktes();
      this.verlauf.leere();
      this.flaeche = new Arbeitsflaeche();
      this.sitzung = null;
      this.begonnen = false;
      this.einrichtung = false;
      // Neue Anmeldung, neue Sitzung: Live-Hinweise erst wieder nach dem Klick.
      this.liveAn = false;
      this.neueInhalte = [];
      this.livehinweise = [];
      this.#bremse.vergiss();
      neueMedienrunde();
      if (this.hauptfenster) this.ansicht = "menue";
      await this.lade();
      while (this.#nochmal) {
        this.#nochmal = false;
        this.beende();
        this.#vergissGemerktes();
        await this.lade();
      }
    })().finally(() => (this.#frisch = null));
    return this.#frisch;
  }

  // ---------- Admin-Schutz ----------

  /** Nach gelungener Anmeldung: alles laden, was vorher gesperrt war. */
  async nachAnmeldung(antwort: Anmeldeantwort | Spielerantwort) {
    this.meldung = null;
    this.abmeldegrund = null;
    await this.#beginneFrisch();
    void this.#meldeAlteDaten().catch(() => {});
    if ("rueckholcode_benutzt" in antwort && antwort.rueckholcode_benutzt) {
      this.melde("Ein Rückhol-Code wurde verbraucht. Unter Einstellungen › Mein Konto siehst du, wie viele noch gelten.");
    }
    if ("notfallcode_benutzt" in antwort && antwort.notfallcode_benutzt) {
      const uebrig = antwort.schutz.notfallcodes;
      this.melde(
        uebrig > 0
          ? `Ein Notfall-Code wurde verbraucht. Es sind noch ${uebrig} übrig.`
          : "Dein letzter Notfall-Code ist verbraucht. Erzeuge unter Einstellungen › Sicherheit neue.",
      );
    }
  }

  /** Liegen nach einem neuen Kontoschlüssel alte Notizen verschlossen da, sagt die App das (0.4.9). */
  async #meldeAlteDaten() {
    if (!this.hauptfenster || !this.schutz?.spieler || !this.schutz.spielerordner) return;
    const gilt = dieseAnmeldung();
    const lage = await Promise.resolve(ladeSpielerlage()).catch(() => null);
    if (!gilt() || !lage?.alte_daten) return;
    this.melde("Deine alten Notizen und Favoriten liegen noch verschlossen auf diesem PC. Unter Einstellungen › Mein Konto steht, wie du sie öffnest.", {
      text: "Mein Konto öffnen",
      tu: () => this.oeffneEinstellungen("konto"),
    });
  }

  /** Vor allem, was die ganze Arbeitsfläche neu aufbaut oder schließt:
      speichert oder fragt nach. Falsch heißt: hier bleiben. */
  async darfVerlassen(): Promise<boolean> {
    if (!(await ungespeichert.pruefe())) return false;
    if (this.hauptfenster && (await Promise.resolve(anderswoUngespeichert()).catch(() => false)) === true) {
      ungespeichert.behalteAlles();
      this.melde("In einem anderen Fenster der App gibt es ungespeicherte Änderungen. Speichere sie dort zuerst.");
      return false;
    }
    return true;
  }

  /** Tut, wofür gerade gefragt wurde. Scheitert es, gilt auch Verworfenes wieder als offen. */
  async #verlasse<T>(tat: () => Promise<T>): Promise<T> {
    try {
      return await tat();
    } catch (e) {
      ungespeichert.behalteAlles();
      throw e;
    }
  }

  /** Schließt dieses Fenster, beim Hauptfenster die App. */
  async schliesseFenster() {
    if (!(await ungespeichert.pruefe())) return;
    await this.sichereSitzung();
    await this.#verlasse(async () => fensterAktion("schliessen")).catch(() => {});
  }

  /** Das Fenster soll von außen schließen (Alt+F4, Taskleiste). */
  async #schliessenVonAussen() {
    void Promise.resolve(beantworteSchliessen("gehoert")).catch(() => {});
    const frei = await ungespeichert.pruefe();
    if (frei) await this.sichereSitzung();
    await Promise.resolve(beantworteSchliessen(frei ? "ja" : "nein")).catch(() => {});
  }

  /** Sperrt die App. Ohne Admin-Schutz gibt es nichts zu sperren. */
  async sperre() {
    if (!this.schutz?.eingerichtet) {
      this.melde("Zum Sperren richte zuerst unter Einstellungen › Sicherheit ein Admin-Passwort ein.");
      return;
    }
    if (!(await this.darfVerlassen())) return;
    await this.sichereSitzung();
    this.abmeldegrund = null;
    await this.#versuche(async () => {
      await this.#verlasse(sperreApp);
      await this.#beginneFrisch();
    });
  }

  /**
   * Spielleitung ausschalten oder das Wiki als ein Spieler oder eine Gruppe
   * ansehen (Schritt 9); `null` schaltet die Spielleitung wieder ein. Die
   * offenen Tabs bleiben und zeigen danach die neue Sicht.
   */
  async zeigeAls(ziel: Ansichtsziel | null) {
    if (!(await this.darfVerlassen())) return;
    await this.sichereSitzung();
    const offen = this.begonnen;
    await this.#versuche(async () => {
      this.schutz = await this.#verlasse(() => zeigeAlsImKern(ziel));
      await this.#beginneFrisch();
      if (offen) this.weiter();
    });
  }

  setzeStartseite(startseite: Startseite) {
    this.startseite = startseite;
    return this.#versuche(async () => {
      this.startseite = (await setzeStartseite(startseite)).startseite ?? "hauptmenue";
    });
  }

  setzeEinstellungsliste(an: boolean, klein = false) {
    this.einstellungsliste = an;
    this.einstellungenKlein = klein;
    return this.#versuche(async () => void (await setzeEinstellungsliste(an, klein)));
  }

  setzeFehlerhinweis(an: boolean) {
    this.fehlerhinweis = an;
    if (!an) this.vergissNeueFehler();
    return this.#versuche(async () => {
      this.fehlerhinweis = (await setzeFehlerhinweis(an)).fehlerhinweis !== false;
    });
  }

  #uebernimmProtokoll(an: boolean) {
    this.protokoll = an;
    merkeProtokoll(an);
  }

  /** Schaltet das ausführliche Protokoll für diese Sitzung ein oder aus. */
  setzeProtokoll(an: boolean) {
    this.#uebernimmProtokoll(an);
    return this.#versuche(async () => this.#uebernimmProtokoll((await setzeProtokoll(an)) === true));
  }

  /** Fragt, ob das Protokoll läuft (etwa in einem gelösten Fenster). */
  ladeProtokoll() {
    Promise.resolve(ladeProtokoll())
      .then((an) => this.#uebernimmProtokoll(an === true))
      .catch(() => {});
  }

  /** Zählt die Fehler, die seit dem letzten Blick dazukamen. Einträge des
      ausführlichen Protokolls sind keine Fehler und zählen nicht. */
  async #zaehleNeueFehler() {
    if (!this.hauptfenster || !this.fehlerhinweis || !this.darfDebug) return;
    if (this.berichtOffen > 0) return void (this.neueFehler = 0);
    const gilt = dieseAnmeldung();
    const stand = await Promise.resolve(ladeFehlerbericht()).catch(() => null);
    if (!stand || !gilt()) return;
    const gesehen = stand.gesehen_bis ? Date.parse(stand.gesehen_bis) : 0;
    const ab = Math.max(this.#fehlerNeuAb, Number.isNaN(gesehen) ? 0 : gesehen);
    this.neueFehler = stand.eintraege.filter((e) => e.quelle !== "protokoll" && Date.parse(e.zeit) > ab).length;
  }

  /** Der Hinweis auf neue Fehler wurde weggeklickt oder der Bericht angesehen. */
  vergissNeueFehler() {
    this.neueFehler = 0;
    this.#fehlerNeuAb = Date.now();
  }

  /** Öffnet das Debug-Menü, wenn es erlaubt ist. */
  oeffneDebug() {
    if (this.darfDebug) this.oeffneEinstellungen("debug");
  }

  /** Beim Ausschalten sagt ein Hinweis, was inzwischen gekommen ist. */
  setzeNichtStoeren(an: boolean) {
    this.nichtStoeren = an;
    return this.#versuche(async () => {
      this.nichtStoeren = (await setzeNichtStoeren(an)).nicht_stoeren === true;
      if (!this.nichtStoeren) this.ladePostzahl();
    });
  }

  /** Lädt einen Speicherplatz der Einstellungen per Taste (0.5.6). Die Tasten
      selbst bleiben, wie sie sind, sonst wäre der Rückweg womöglich weg. */
  async ladePlatz(nr: number) {
    if (this.rolle !== "admin" || this.gesperrt) return;
    const gilt = dieseAnmeldung();
    try {
      const platz = (await ladeSpeicherplaetze()).find((p) => p.platz === nr);
      if (!gilt()) return;
      if (!platz?.name || platz.problem) {
        this.melde(platz?.problem ? `Speicherplatz ${nr} ist nicht lesbar.` : `Speicherplatz ${nr} ist leer. Du belegst ihn unter Einstellungen › Sicherung und Daten.`, null, "info");
        return;
      }
      const lade = async () => {
        this.#platzfrage = null;
        try {
          await ladeVonPlatz(nr, ["aussehen", "hauptmenue", "bildschirmschoner", "fenster", "uebriges"]);
          if (gilt()) this.melde(`„${platz.name}“ ist geladen.`);
        } catch (e) {
          if (gilt()) this.meldung = `Speicherplatz ${nr} ließ sich nicht laden: ${fehlertext(e)}`;
        }
      };
      const gefragt = this.#platzfrage;
      if (!this.rueckfrageLaden || (gefragt?.nr === nr && Date.now() - gefragt.wann < 8000)) return void (await lade());
      this.#platzfrage = { nr, wann: Date.now() };
      this.melde(`„${platz.name}“ laden? Die jetzigen Einstellungen werden ersetzt. Dieselbe Taste noch einmal lädt.`, { text: "Laden", tu: () => void lade() }, "info");
    } catch (e) {
      if (gilt()) this.meldung = fehlertext(e);
    }
  }
  #platzfrage: { nr: number; wann: number } | null = null;

  setzeRueckfrageLaden(an: boolean) {
    this.rueckfrageLaden = an;
    return this.#versuche(async () => {
      this.rueckfrageLaden = (await setzeRueckfrageLaden(an)).rueckfrage_laden !== false;
    });
  }

  // ---------- Rückgängig ----------

  async zurueck() {
    const gilt = dieseAnmeldung();
    try {
      const schritt = await this.verlauf.zurueck();
      if (schritt) this.melde(`Rückgängig gemacht: ${schritt.name}`);
    } catch (e) {
      if (gilt()) this.meldung = `Das ließ sich nicht rückgängig machen: ${fehlertext(e)}`;
    }
  }

  async wiederhole() {
    const gilt = dieseAnmeldung();
    try {
      const schritt = await this.verlauf.wieder();
      if (schritt) this.melde(`Wiederholt: ${schritt.name}`);
    } catch (e) {
      if (gilt()) this.meldung = `Das ließ sich nicht wiederholen: ${fehlertext(e)}`;
    }
  }

  async #nachBereichen() {
    await this.ladeBereiche();
    await this.#ladeMenueNeu();
  }

  /** Holt die Bilder des Hauptmenüs neu; klappt es nicht, bleibt der alte Stand. */
  async #ladeMenueNeu() {
    const gilt = dieseAnmeldung();
    const menue = await ladeHauptmenue().catch(() => this.menue);
    if (gilt()) this.menue = menue;
  }

  async #ladeSchonerNeu() {
    const gilt = dieseAnmeldung();
    const schoner = await Promise.resolve(ladeSchoner()).catch(() => this.schoner);
    if (gilt()) this.schoner = schoner;
  }

  /** Legt einen Arbeitsbereich an. Rückgängig legt ihn in den Papierkorb. */
  async legeBereichAn(name: string, art: Art) {
    const neu = await legeArbeitsbereichAn(name, art);
    await this.ladeBereiche();
    let eintrag = "";
    if (neu.id) {
      const id = neu.id;
      this.verlauf.merke({
        name: `Arbeitsbereich „${neu.name}“ angelegt`,
        zurueck: async () => {
          eintrag = await loescheArbeitsbereich(id);
          await this.#nachBereichen();
        },
        wieder: async () => {
          await holeAusPapierkorb(eintrag);
          await this.#nachBereichen();
        },
      });
    }
    return neu;
  }

  /** Ändert Name, Art und Einstellungen eines Arbeitsbereichs. */
  async aendereBereich(bereich: Arbeitsbereich, name: string, art: Art, einstellungen: Bereichseinstellungen) {
    if (!bereich.id || !bereich.art || !bereich.einstellungen) return null;
    const id = bereich.id;
    const vorher = { name: bereich.name, art: bereich.art, einstellungen: bereich.einstellungen };
    const neu = await aendereArbeitsbereich(id, name, art, einstellungen);
    await this.#nachBereichen();
    this.verlauf.merke({
      name: `Arbeitsbereich „${neu.name}“ geändert`,
      zurueck: async () => {
        await aendereArbeitsbereich(id, vorher.name, vorher.art, vorher.einstellungen);
        await this.#nachBereichen();
      },
      wieder: async () => {
        await aendereArbeitsbereich(id, name, art, einstellungen);
        await this.#nachBereichen();
      },
    });
    return neu;
  }

  /** Verschiebt einen Arbeitsbereich in den Papierkorb. */
  async loescheBereich(bereich: Arbeitsbereich) {
    if (!bereich.id) return;
    const id = bereich.id;
    let eintrag = await loescheArbeitsbereich(id);
    await this.#nachBereichen();
    this.verlauf.merke({
      name: `Arbeitsbereich „${bereich.name}“ gelöscht`,
      zurueck: async () => {
        await holeAusPapierkorb(eintrag);
        await this.#nachBereichen();
      },
      wieder: async () => {
        eintrag = await loescheArbeitsbereich(id);
        await this.#nachBereichen();
      },
    });
    this.melde(`„${bereich.name}“ liegt jetzt im Papierkorb.`);
  }

  /** Verschiebt einen Hintergrund des Hauptmenüs oder ein Bild des
      Bildschirmschoners in den Papierkorb. */
  async loescheBild(pfad: string, wovon: "hauptmenue" | "schoner") {
    const loesche = wovon === "hauptmenue" ? loescheMenueHintergrund : loescheSchonerBild;
    const nachher = async () => {
      await this.#ladeMenueNeu();
      await this.#ladeSchonerNeu();
    };
    let eintrag = await loesche(pfad);
    await nachher();
    const datei = pfad.split(/[\\/]/).pop() ?? pfad;
    this.verlauf.merke({
      name: `Bild „${datei}“ entfernt`,
      zurueck: async () => {
        await holeAusPapierkorb(eintrag);
        await nachher();
      },
      wieder: async () => {
        eintrag = await loesche(pfad);
        await nachher();
      },
    });
  }

  /** „Jetzt sichern“. */
  async sichere() {
    try {
      const stand = await sichereJetzt();
      this.gesichertesStand++;
      this.meldung = null;
      this.melde(`Gesichert nach ${stand.ordner}`);
    } catch (e) {
      this.meldung = fehlertext(e);
    }
  }

  speichereSchoner(einstellung: Schonereinstellung) {
    return this.#versuche(async () => {
      this.schoner = await speichereSchoner(einstellung);
    });
  }

  async ladeSchoner() {
    this.schoner = await ladeSchoner();
  }

  async #versuche(tat: () => Promise<void>) {
    const gilt = dieseAnmeldung();
    try {
      await tat();
      if (gilt()) this.meldung = null;
    } catch (e) {
      if (gilt()) this.meldung = fehlertext(e);
    }
  }

  setzeModus(modus: Fenstermodus) {
    return this.#versuche(async () => {
      if (modus === "vollbild" && this.modus !== "vollbild") this.#vorVollbild = this.modus;
      this.modus = await setzeFenstermodus(modus);
    });
  }

  schalteVollbild() {
    return this.setzeModus(this.modus === "vollbild" ? this.#vorVollbild : "vollbild");
  }

  schalteSeitenleiste() {
    this.seitenleiste = !this.seitenleiste;
    return this.#versuche(() => merkeSeitenleiste(this.seitenleiste));
  }

  speichereKuerzel(kuerzel: Tastenkuerzel) {
    return this.#versuche(async () => {
      this.kuerzel = await speichereTastenkuerzel(kuerzel);
    });
  }

  /** Löst einen Tab in ein eigenes Fenster. */
  loese(bereich: number = this.flaeche.fokus, nr?: number, ort?: { x: number; y: number }) {
    return this.#versuche(async () => {
      const tab = nr ?? this.flaeche.aktiverTab(bereich).nr;
      const seite = this.flaeche.bereiche[bereich]?.tabs.find((t) => t.nr === tab)?.seite;
      if (!seite || !(await ungespeichert.pruefe([tab]))) return;
      const letzter = this.flaeche.alleSeiten.length === 1;
      await this.#verlasse(() => loeseFenster(seite, ort));
      // Erst entfernen, wenn der Tab wirklich woanders angekommen ist.
      this.flaeche.entnimm(bereich, tab);
      // Ein gelöstes Fenster ohne Tabs hat nichts mehr zu zeigen.
      if (letzter && !this.hauptfenster) await fensterAktion("schliessen");
    });
  }

  setzeGeloesteMerken(an: boolean) {
    return this.#versuche(async () => {
      this.geloesteMerken = await merkeGeloesteFenster(an);
    });
  }

  /** Öffnet den Einrichtungsassistenten (Schritt 15). */
  oeffneEinrichtung(start: Einrichtungsstart) {
    this.einrichtungStart = start;
    this.nachtragHinweis = false;
    this.einrichtung = true;
  }

  /** Nach dem Start: Ein abgebrochener Lauf fragt nach „fortsetzen?“, neue
      Schritte nach einem Update kommen als Nachtrag oder als Hinweis. Kennt
      das Gerät noch keinen Stand des Katalogs, merkt es sich den heutigen. */
  async #pruefeEinrichtung(eingerichtet: boolean) {
    if (this.schutz?.ansicht || this.gesperrt) return;
    let stand: Einrichtungsstand | null = null;
    try {
      stand = await ladeEinrichtung();
    } catch {
      return;
    }
    this.einrichtungsstand = stand;
    if (!stand) return;
    if (!eingerichtet) {
      if (stand.stand.offen && !this.spielerweg) this.einrichtungStart = { art: "erst" };
      return;
    }
    if (this.einrichtung) return;
    if (stand.stand.offen) {
      this.oeffneEinrichtung({ art: "fortsetzen" });
      return;
    }
    const rolle: Rolle = this.rolle;
    const neu = neueSchritte(rolle, rolle === "admin" ? stand.admin : stand.spieler, stand.stand, OHNE_UMGEBUNG);
    if (neu.length > 0) {
      if (stand.nachtrag === "hinweis") this.nachtragHinweis = true;
      else this.oeffneEinrichtung({ art: "nachtrag" });
    } else if (!stand.stand.katalog) {
      merkeEinrichtung({ ...stand.stand, katalog: KATALOG.stand })
        .then((s) => (this.einrichtungsstand = s))
        .catch(() => {});
    }
  }

  /** Beendet den Einrichtungsassistenten und merkt, dass er durchlaufen ist. */
  async beendeEinrichtung() {
    this.einrichtung = false;
    this.ersteinrichtung = false;
    await this.#versuche(async () => void (await schliesseEinrichtungAb()));
  }

  /** Nach „Ort wählen“ im Spielerweg (Schritt 10): Die App arbeitet jetzt im
      neuen Ordner „Kaiserreich-Daten“. Der Assistent gilt dort gleich als
      durchlaufen, denn nach dem Einlesen ist der Spieler kein Admin mehr
      und dürfte das nicht mehr festhalten. Er bleibt trotzdem offen. */
  async wechsleNachSpielerordner() {
    await this.#beginneFrisch();
    await this.#versuche(async () => void (await schliesseEinrichtungAb()));
    this.spielerweg = true;
    this.spielerort = true;
    this.einrichtung = true;
    this.ersteinrichtung = true;
  }

  /** Beendet den Spielerweg des Assistenten, ohne etwas zu speichern. */
  beendeSpielerweg() {
    this.einrichtung = false;
    this.ersteinrichtung = false;
    this.spielerweg = this.spielerort = false;
  }

  /** Stellt die App auf einen anderen Datenordner um und beginnt dort frisch.
      Liefert false, wenn der Nutzer den Dialog abbricht. */
  async wechsleDatenordner(wie: "waehlen" | "standard"): Promise<boolean> {
    if (!(await this.darfVerlassen())) return false;
    const neu = await this.#verlasse(() => (wie === "waehlen" ? waehleDatenordner() : nimmStandardordner()));
    if (!neu) {
      ungespeichert.behalteAlles();
      return false;
    }
    await this.#beginneFrisch();
    return true;
  }

  /** Wechselt vom Hauptmenü auf die Arbeitsfläche. Beim ersten Mal kommen
      die Tabs vom letzten Mal zurück. */
  betrete() {
    if (!this.begonnen && this.hauptfenster) {
      if (this.sitzung) this.flaeche = Arbeitsflaeche.aus(this.sitzung);
      // Auch die gelösten Fenster vom letzten Mal kommen zurück.
      Promise.resolve(stelleFensterWiederHer()).catch(() => {});
    }
    this.begonnen = true;
    this.ansicht = "arbeit";
  }

  /** Öffnet die Unter-Kategorie „Stammbäume“ einer Welt, wo immer sie steht. */
  async #zeigeStammbaeume(bereich: string) {
    const finde = (u: Uebersicht | null | undefined) => u?.kategorien.find((k) => k.unter.some((x) => x.name.trim().toLowerCase() === "stammbäume"));
    // Die gemerkte Übersicht kann veraltet sein; im Zweifel frisch nachsehen.
    const k = finde(uebersichten[bereich]) ?? finde(await ladeUebersicht(bereich).catch(() => null));
    if (!k) {
      this.meldung = "In dieser Welt gibt es keine Unter-Kategorie „Stammbäume“. Lege sie unter „Kategorien und Felder“ an.";
      return;
    }
    const unter = k.unter.find((x) => x.name.trim().toLowerCase() === "stammbäume")!.name;
    const seite = kategorieseite(bereich, k.kennung, unter);
    if (this.ansicht === "menue") this.oeffneSeite(seite);
    else this.flaeche.zeige(seite);
  }

  /** Öffnet die Unter-Kategorie „Historikbäume“; für die Spielleitung legt sie sie an, wenn sie fehlt. */
  async #zeigeHistorikbaeume(bereich: string) {
    const finde = (u: Uebersicht | null | undefined) => u?.kategorien.find((k) => k.unter.some((x) => x.name.trim().toLowerCase() === "historikbäume"));
    let k = finde(uebersichten[bereich]) ?? finde(await ladeUebersicht(bereich).catch(() => null));
    if (!k && this.darfVerwalten) {
      try {
        await historikOrt(bereich);
        k = finde(await ladeUebersicht(bereich).catch(() => null));
      } catch (f) {
        this.meldung = fehlertext(f);
        return;
      }
    }
    if (!k) {
      this.meldung = "In dieser Welt gibt es noch keine Historikbäume.";
      return;
    }
    const unter = k.unter.find((x) => x.name.trim().toLowerCase() === "historikbäume")!.name;
    const seite = kategorieseite(bereich, k.kennung, unter);
    if (this.ansicht === "menue") this.oeffneSeite(seite);
    else this.flaeche.zeige(seite);
  }

  /** „Weiter“ im Hauptmenü. */
  weiter() {
    this.betrete();
  }

  /** „Wiki“ im Hauptmenü: zur einzigen Welt, sonst zur Übersicht. */
  oeffneWiki() {
    const welten = this.bereiche.filter((b) => b.art === "welt" && b.id);
    this.oeffneSeite((welten.length === 1 && bereichsseite(welten[0])) || START);
  }

  /** Betritt die Arbeitsfläche und holt eine Seite nach vorn. */
  oeffneSeite(seite: string) {
    this.betrete();
    this.flaeche.bringe(seite);
  }

  /** Der Tab, aus dem es in den Bereich „Pen & Paper“ ging. */
  #vorPenPaper: number | null = null;
  oeffnePenPaper() {
    if (!istPenPaper(this.flaeche.aktiveSeite)) this.#vorPenPaper = this.flaeche.aktiverTab().nr;
    this.oeffneSeite(CHARAKTERE);
  }

  /** Zurück dorthin, wo man vor „Pen & Paper“ war, sonst zur letzten Seite außerhalb davon. */
  verlassePenPaper() {
    const f = this.flaeche;
    const da = f.bereiche.findIndex((b) => b.tabs.some((t) => t.nr === this.#vorPenPaper && !istPenPaper(t.seite)));
    if (da >= 0) return f.waehle(da, this.#vorPenPaper!);
    const tab = f.aktiverTab();
    const eigene = [...tab.zurueck].reverse().map(seiteAus).find((s) => !istPenPaper(s));
    if (eigene) return f.zeige(eigene);
    const andere = f.bereiche[f.fokus]?.tabs.filter((t) => !istPenPaper(t.seite)).at(-1);
    if (andere) f.waehle(f.fokus, andere.nr);
    else f.zeige(START);
  }

  zumMenue() {
    if (this.hauptfenster) this.ansicht = "menue";
  }

  /** Merkt sich die offenen Tabs für das nächste Mal. */
  sichereSitzung() {
    if (!this.begonnen) return Promise.resolve();
    return speichereSitzung(this.flaeche.abbild()).catch(() => {});
  }

  async ladeMenue() {
    this.menue = await ladeHauptmenue();
  }

  /** Ordnet die Hintergründe des Hauptmenüs neu. */
  async ordneHintergruende(liste: Hintergrundeintrag[]) {
    this.menue = await ordneMenueHintergruende(liste);
  }

  /** Speichert die Effekte eines Hintergrundbildes und lädt die Bilder neu. */
  async speichereEffekte(pfad: string, effekte: Effekt[]) {
    const gespeichert = await speichereEffekte(pfad, effekte);
    await this.#ladeMenueNeu();
    await this.#ladeSchonerNeu();
    return gespeichert;
  }

  speichereMenue(einstellung: Menueeinstellung) {
    return this.#versuche(async () => {
      this.menue = await speichereHauptmenue(einstellung);
    });
  }

  /** Gibt alle Tabs dieses gelösten Fensters ans Hauptfenster zurück. */
  dockeAn() {
    if (this.hauptfenster) return Promise.resolve();
    return this.#versuche(async () => {
      if (await ungespeichert.pruefe()) await this.#verlasse(() => dockeFensterAn(this.flaeche.alleSeiten));
    });
  }

  /** Lädt den aktiven Tab neu und holt dafür frische Daten vom Kern. */
  ladeNeu() {
    return this.#versuche(async () => {
      this.uebernimmAussehen(await ladeAussehen());
      await this.ladeBereiche();
      this.flaeche.ladeNeu();
    });
  }

  /** Nimmt einen Artikel zu den Favoriten oder wieder heraus (0.5.7). */
  async merkeFavorit(bereich: string, kennung: string) {
    const ecke = leseecken[bereich] ?? (await ladeLeseecke(bereich).catch(() => undefined));
    if (!ecke) return;
    const da = ecke.favoriten?.includes(kennung) ?? false;
    const name = da ? "Nicht mehr gemerkt" : "Gemerkt";
    await merkeAenderung(this, bereich, name, (e) => (da ? nimmArtikel(e, kennung, FAVORITEN) : legeArtikel(e, kennung, null, FAVORITEN)), da ? "Aus den Favoriten genommen. Strg+Z nimmt es zurück." : "Zu den Favoriten gelegt. Strg+Z nimmt es zurück.");
  }

  /** Führt einen Befehl aus, etwa nach einem Tastenkürzel. */
  fuehreAus(befehl: string) {
    const f = this.flaeche;
    if (befehl === "ansicht.vollbild") return void this.schalteVollbild();
    if (befehl === "ansicht.kompakt") return this.schalteKompakt();
    if (befehl === "ansicht.kleiner") return this.stufeGroesse(-1);
    if (befehl === "ansicht.groesser") return this.stufeGroesse(1);
    if (befehl === "ansicht.normalgross") return this.stufeGroesse(0);
    if (befehl === "bearbeiten.zurueck") return void this.zurueck();
    if (befehl === "bearbeiten.wieder") return void this.wiederhole();
    if (befehl === "bearbeiten.sichern") return void this.sichere();
    if (befehl === "app.sperren") return void this.sperre();
    if (befehl === "debug.oeffnen") return void this.oeffneDebug();
    if (befehl === "meldungen.ruhe") return void (this.rolle === "admin" && !this.gesperrt && this.setzeNichtStoeren(!this.nichtStoeren));
    if (befehl.startsWith("platz.laden:")) return void this.ladePlatz(Number(befehl.slice("platz.laden:".length)));
    if (befehl === "wiki.suche") return void (this.schnellsuche = true);
    if (befehl === "seite.suchen") {
      this.seitensuche = true;
      this.seitensucheRuf++;
      return;
    }
    if (befehl === "editor.ersetzen") return void this.ersetzenRuf++;
    if (befehl === "ansicht.hauptmenue") return this.ansicht === "menue" ? this.weiter() : this.zumMenue();
    if (befehl.startsWith("seite:")) {
      const seite = befehl.slice("seite:".length);
      if (seite.startsWith("stammbaeume:")) return void this.#zeigeStammbaeume(seite.slice("stammbaeume:".length));
      if (seite.startsWith("historikbaeume:")) return void this.#zeigeHistorikbaeume(seite.slice("historikbaeume:".length));
      return this.ansicht === "menue" ? this.oeffneSeite(seite) : f.zeige(seite);
    }
    // Im Hauptmenü ruhen die Befehle für Tabs und Hälften.
    if (this.ansicht === "menue") return;
    switch (befehl) {
      case "artikel.bearbeiten": {
        const s = leseWikiseite(f.aktiveSeite);
        return void (s?.art === "artikel" && this.darfVerwalten && f.zeige(bearbeitungsseite(s.bereich, s.kennung)));
      }
      case "artikel.neu":
        if (!this.darfVerwalten || !bereichDerSeite(f.aktiveSeite)) return;
        this.seitenleiste = true;
        return void (this.neuWunsch = true);
      case "artikel.favorit": {
        const s = leseWikiseite(f.aktiveSeite);
        return void (s?.art === "artikel" && this.merkeFavorit(s.bereich, s.kennung));
      }
      case "ansicht.lesemodus":
        return void this.lesemodusRuf++;
      case "tab.neu":
        return f.oeffne();
      case "tab.schliessen":
        return f.schliesse();
      case "tab.wiederoeffnen":
        return f.oeffneGeschlossenen();
      case "tab.anheften":
        return f.hefte();
      case "tab.naechster":
        return f.weiter(1);
      case "tab.voriger":
        return f.weiter(-1);
      case "tab.zurueck":
        return void f.blaettere(-1);
      case "tab.vor":
        return void f.blaettere(1);
      case "tab.neuladen":
        return void this.ladeNeu();
      case "tab.nachlinks":
        return f.ruecke(-1);
      case "tab.nachrechts":
        return f.ruecke(1);
      case "fenster.andocken":
        return void this.dockeAn();
      case "tab.hinueber":
        return f.hinueber();
      case "tab.loesen":
        return void this.loese();
      case "ansicht.teilen":
        return f.schalteTeilung();
      case "ansicht.wechseln":
        return f.wechsle();
      case "ansicht.seitenleiste":
        return void this.schalteSeitenleiste();
    }
  }
}

const SCHLUESSEL = Symbol("zustand");

export function setzeZustand(zustand: Zustand): Zustand {
  return setContext(SCHLUESSEL, zustand);
}

export function holeZustand(): Zustand {
  return getContext<Zustand>(SCHLUESSEL);
}

/** Womit der Einrichtungsassistent beginnt (Schritt 15). */
export interface Einrichtungsstart {
  art: "erst" | "neu" | "fortsetzen" | "nachtrag" | "gruppe" | "vorschau";
  /** Für „vorschau“: welcher Assistent. Sonst gilt die Rolle der App. */
  rolle?: Rolle;
  /** Für „gruppe“: welche Gruppe. */
  gruppe?: string;
  /** Für „vorschau“: die Anpassung, wie sie gerade in den Einstellungen steht (noch ungespeichert). */
  anpassung?: Einrichtungsanpassung;
}
