// Gemeinsamer Stand eines Fensters: was der Kern gemeldet hat und was alle
// Seiten und Leisten davon brauchen. App.svelte legt ihn an; alle anderen
// holen ihn sich mit holeZustand().
import { getContext, setContext } from "svelte";
import { wendeAussehenAn } from "../design/aussehen";
import { Arbeitsflaeche } from "./arbeitsflaeche.svelte";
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
  loeseFenster,
  merkeSeitenleiste,
  setzeFenstermodus,
  speichereTastenkuerzel,
  type AppInfo,
  type Arbeitsbereich,
  type AussehenAntwort,
  type Datenort,
  type Fenstermodus,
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
        for (const seite of n.inhalt) this.flaeche.oeffne(seite);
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
    if (befehl.startsWith("seite:")) return f.zeige(befehl.slice("seite:".length));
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
      case "ansicht.vollbild":
        return void this.schalteVollbild();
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
