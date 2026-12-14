// Gemeinsamer Stand eines Fensters: was der Kern gemeldet hat und was alle
// Seiten und Leisten davon brauchen. App.svelte legt ihn an; alle anderen
// holen ihn sich mit holeZustand().
import { getContext, setContext } from "svelte";
import { wendeAussehenAn } from "../design/aussehen";
import { Arbeitsflaeche } from "./arbeitsflaeche.svelte";
import { bereichsseite, START } from "./seiten";
import {
  dockeFensterAn,
  fehlertext,
  hintergrundUrl,
  hoere,
  ladeAppInfo,
  ladeArbeitsbereiche,
  ladeAussehen,
  ladeBedienung,
  ladeDatenort,
  ladeHauptmenue,
  ladeSitzung,
  loeseFenster,
  merkeSeitenleiste,
  setzeFenstermodus,
  speichereHauptmenue,
  speichereSitzung,
  speichereTastenkuerzel,
  type AppInfo,
  type Arbeitsbereich,
  type AussehenAntwort,
  type Datenort,
  type Fenstermodus,
  type MenueAntwort,
  type Menueeinstellung,
  type Sitzung,
  type Tastenkuerzel,
} from "./kern";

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

  fenstername = $state("main");
  hauptfenster = $state(true);
  modus = $state<Fenstermodus>("fenster");
  seitenleiste = $state(true);
  kuerzel = $state<Tastenkuerzel>({});
  /** Wohin ein gezogener Tab gerade fallen würde. */
  tabzug = $state<{ bereich: number; stelle: number } | null>(null);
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
  #vorVollbild: Fenstermodus = "fenster";
  #abmelden: (() => void)[] = [];

  get bereit(): boolean {
    return this.info !== null && this.ort !== null;
  }

  async lade() {
    // Das Aussehen zuerst, damit die App gleich im richtigen Design erscheint.
    ladeAussehen()
      .then((a) => this.uebernimmAussehen(a))
      .catch(() => {});
    try {
      const [info, ort, bereiche, bedienung] = await Promise.all([
        ladeAppInfo(),
        ladeDatenort(),
        ladeArbeitsbereiche(),
        ladeBedienung(),
      ]);
      this.bereiche = bereiche;
      this.fenstername = bedienung.fenstername;
      this.hauptfenster = bedienung.hauptfenster;
      this.modus = bedienung.fenster.modus;
      this.seitenleiste = bedienung.fenster.seitenleiste;
      this.kuerzel = bedienung.tastenkuerzel;
      if (bedienung.seite) this.flaeche = new Arbeitsflaeche(bedienung.seite);
      if (bedienung.hauptfenster) {
        this.sitzung = await ladeSitzung().catch(() => null);
      } else {
        // Gelöste Fenster zeigen gleich ihre Seite, kein Hauptmenü.
        this.ansicht = "arbeit";
        this.begonnen = true;
      }
      this.menue = await ladeHauptmenue().catch(() => null);
      this.info = info;
      this.ort = ort;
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
      }),
      // Ein gelöstes Fenster gibt seine Tabs ans Hauptfenster zurück.
      hoere<string[]>("andocken", (n) => {
        if (!this.hauptfenster) return;
        this.betrete();
        for (const seite of n.inhalt) this.flaeche.oeffne(seite);
      }),
      hoere<MenueAntwort>("hauptmenue", (n) => {
        if (fremd(n.von)) this.menue = n.inhalt;
      }),
      // Das Hauptfenster wurde in „Randlos“ verkleinert und ist nun ein Fenster.
      hoere<Fenstermodus>("fenstermodus", (n) => {
        if (this.hauptfenster) this.modus = n.inhalt;
      }),
    ];
    for (const anmeldung of anmeldungen) {
      Promise.resolve(anmeldung)
        .then((ab) => this.#abmelden.push(ab))
        .catch(() => {});
    }
  }

  beende() {
    for (const ab of this.#abmelden.splice(0)) ab();
  }

  uebernimmAussehen(antwort: AussehenAntwort) {
    wendeAussehenAn(antwort.aussehen, hintergrundUrl(antwort));
    this.aussehen = antwort;
  }

  async ladeBereiche() {
    this.bereiche = await ladeArbeitsbereiche();
  }

  async #versuche(tat: () => Promise<void>) {
    try {
      await tat();
      this.meldung = null;
    } catch (e) {
      this.meldung = fehlertext(e);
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
      if (!seite) return;
      await loeseFenster(seite, ort);
      // Erst entfernen, wenn das neue Fenster wirklich da ist.
      this.flaeche.entnimm(bereich, tab);
    });
  }

  /** Wechselt vom Hauptmenü auf die Arbeitsfläche. Beim ersten Mal kommen
      die Tabs vom letzten Mal zurück. */
  betrete() {
    if (!this.begonnen && this.sitzung) this.flaeche = Arbeitsflaeche.aus(this.sitzung);
    this.begonnen = true;
    this.ansicht = "arbeit";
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

  zumMenue() {
    if (this.hauptfenster) this.ansicht = "menue";
  }

  /** Merkt sich die offenen Tabs für das nächste Mal. */
  sichereSitzung() {
    if (!this.hauptfenster || !this.begonnen) return Promise.resolve();
    return speichereSitzung(this.flaeche.abbild()).catch(() => {});
  }

  async ladeMenue() {
    this.menue = await ladeHauptmenue();
  }

  speichereMenue(einstellung: Menueeinstellung) {
    return this.#versuche(async () => {
      this.menue = await speichereHauptmenue(einstellung);
    });
  }

  /** Gibt alle Tabs dieses gelösten Fensters ans Hauptfenster zurück. */
  dockeAn() {
    if (this.hauptfenster) return Promise.resolve();
    return this.#versuche(() => dockeFensterAn(this.flaeche.alleSeiten));
  }

  /** Lädt den aktiven Tab neu und holt dafür frische Daten vom Kern. */
  ladeNeu() {
    return this.#versuche(async () => {
      this.uebernimmAussehen(await ladeAussehen());
      await this.ladeBereiche();
      this.flaeche.ladeNeu();
    });
  }

  /** Führt einen Befehl aus, etwa nach einem Tastenkürzel. */
  fuehreAus(befehl: string) {
    const f = this.flaeche;
    if (befehl === "ansicht.vollbild") return void this.schalteVollbild();
    if (befehl === "ansicht.hauptmenue") return this.ansicht === "menue" ? this.weiter() : this.zumMenue();
    if (befehl.startsWith("seite:")) {
      const seite = befehl.slice("seite:".length);
      return this.ansicht === "menue" ? this.oeffneSeite(seite) : f.zeige(seite);
    }
    // Im Hauptmenü ruhen die Befehle für Tabs und Hälften.
    if (this.ansicht === "menue") return;
    switch (befehl) {
      case "tab.neu":
        return f.oeffne();
      case "tab.schliessen":
        return f.schliesse();
      case "tab.naechster":
        return f.weiter(1);
      case "tab.voriger":
        return f.weiter(-1);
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
