// Die Arbeitsfläche eines Fensters: ein oder zwei Bereiche nebeneinander,
// jeder mit eigenen Tabs. Hier steht nur das Modell; gezeichnet wird es in
// App.svelte und den Bausteinen unter src/rahmen.

export interface Tab {
  /** Laufende Nummer, eindeutig innerhalb des Fensters. */
  nr: number;
  /** Name der Seite, etwa "start" oder "bereich:abc…". */
  seite: string;
}

export interface Bereich {
  tabs: Tab[];
  /** Nummer des Tabs, der gerade zu sehen ist. */
  aktiv: number;
}

export const ANTEIL_MIN = 20;
export const ANTEIL_MAX = 80;
const STARTSEITE = "start";

export class Arbeitsflaeche {
  bereiche = $state<Bereich[]>([]);
  /** In welchem Bereich zuletzt gearbeitet wurde (0 oder 1). */
  fokus = $state(0);
  /** Breite des linken Bereichs in Prozent, wenn geteilt ist. */
  anteil = $state(50);
  #naechste = 1;

  constructor(seite: string = STARTSEITE) {
    this.bereiche = [this.#neuerBereich(seite)];
  }

  #neuerTab(seite: string): Tab {
    return { nr: this.#naechste++, seite };
  }

  #neuerBereich(seite: string): Bereich {
    const tab = this.#neuerTab(seite);
    return { tabs: [tab], aktiv: tab.nr };
  }

  get geteilt(): boolean {
    return this.bereiche.length > 1;
  }

  aktiverTab(bereich: number = this.fokus): Tab {
    const b = this.bereiche[bereich] ?? this.bereiche[0];
    return b.tabs.find((t) => t.nr === b.aktiv) ?? b.tabs[0];
  }

  get aktiveSeite(): string {
    return this.aktiverTab().seite;
  }

  /** Zeigt eine Seite im aktiven Tab. Ist sie im Bereich schon offen, wird dorthin gewechselt. */
  zeige(seite: string, bereich: number = this.fokus) {
    const b = this.bereiche[bereich] ?? this.bereiche[0];
    const offen = b.tabs.find((t) => t.seite === seite);
    if (offen) {
      b.aktiv = offen.nr;
    } else {
      this.aktiverTab(bereich).seite = seite;
    }
  }

  /** Öffnet eine Seite in einem neuen Tab. */
  oeffne(seite: string = STARTSEITE, bereich: number = this.fokus) {
    const b = this.bereiche[bereich] ?? this.bereiche[0];
    const tab = this.#neuerTab(seite);
    b.tabs.push(tab);
    b.aktiv = tab.nr;
  }

  waehle(bereich: number, nr: number) {
    const b = this.bereiche[bereich];
    if (b?.tabs.some((t) => t.nr === nr)) {
      b.aktiv = nr;
      this.fokus = bereich;
    }
  }

  /** Nimmt einen Tab heraus und liefert seine Seite. Die Fläche bleibt nie leer. */
  entnimm(bereich: number = this.fokus, nr: number = this.aktiverTab(bereich).nr): string | null {
    const b = this.bereiche[bereich];
    const stelle = b?.tabs.findIndex((t) => t.nr === nr) ?? -1;
    if (!b || stelle < 0) return null;
    const [tab] = b.tabs.splice(stelle, 1);
    if (b.tabs.length === 0) {
      if (this.geteilt) {
        this.bereiche.splice(bereich, 1);
        this.fokus = 0;
      } else {
        const neu = this.#neuerTab(STARTSEITE);
        b.tabs.push(neu);
        b.aktiv = neu.nr;
      }
    } else if (b.aktiv === nr) {
      b.aktiv = b.tabs[Math.min(stelle, b.tabs.length - 1)].nr;
    }
    return tab.seite;
  }

  schliesse(bereich: number = this.fokus, nr?: number) {
    this.entnimm(bereich, nr);
  }

  /** Wechselt zum nächsten (1) oder vorigen (-1) Tab des aktiven Bereichs. */
  weiter(schritt: 1 | -1) {
    const b = this.bereiche[this.fokus];
    const stelle = b.tabs.findIndex((t) => t.nr === b.aktiv);
    b.aktiv = b.tabs[(stelle + schritt + b.tabs.length) % b.tabs.length].nr;
  }

  /** Teilt die Fläche in zwei Bereiche. Der aktive Tab wandert nach rechts;
      gibt es nur einen, zeigt rechts dieselbe Seite noch einmal. */
  teile() {
    if (this.geteilt) return;
    const links = this.bereiche[0];
    if (links.tabs.length > 1) {
      const seite = this.entnimm(0)!;
      this.bereiche.push(this.#neuerBereich(seite));
    } else {
      this.bereiche.push(this.#neuerBereich(links.tabs[0].seite));
    }
    this.fokus = 1;
  }

  /** Führt beide Bereiche wieder zu einem zusammen. Kein Tab geht verloren. */
  vereine() {
    if (!this.geteilt) return;
    const aktiv = this.aktiverTab().nr;
    const [links, rechts] = this.bereiche;
    links.tabs.push(...rechts.tabs);
    links.aktiv = aktiv;
    this.bereiche.splice(1, 1);
    this.fokus = 0;
  }

  schalteTeilung() {
    if (this.geteilt) this.vereine();
    else this.teile();
  }

  /** Schiebt einen Tab in den anderen Bereich. Ungeteilt wird dabei geteilt. */
  hinueber(bereich: number = this.fokus, nr: number = this.aktiverTab(bereich).nr) {
    if (!this.geteilt) {
      this.waehle(0, nr);
      this.teile();
      return;
    }
    const ziel = bereich === 0 ? 1 : 0;
    const zielbereich = this.bereiche[ziel];
    const seite = this.entnimm(bereich, nr);
    if (seite === null) return;
    const tab = this.#neuerTab(seite);
    zielbereich.tabs.push(tab);
    zielbereich.aktiv = tab.nr;
    this.fokus = this.bereiche.indexOf(zielbereich);
  }

  /** Setzt den Fokus in den anderen Bereich. */
  wechsle() {
    if (this.geteilt) this.fokus = this.fokus === 0 ? 1 : 0;
  }

  setzeAnteil(prozent: number) {
    if (Number.isFinite(prozent)) this.anteil = Math.round(Math.min(ANTEIL_MAX, Math.max(ANTEIL_MIN, prozent)));
  }
}
