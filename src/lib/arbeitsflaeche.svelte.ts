// Die Arbeitsfläche eines Fensters: ein oder zwei Bereiche nebeneinander,
// jeder mit eigenen Tabs. Hier steht nur das Modell; gezeichnet wird es in
// App.svelte und den Bausteinen unter src/rahmen.
import type { Sitzung } from "./kern";
import { ungespeichert } from "./ungespeichert.svelte";

export interface Tab {
  /** Laufende Nummer, eindeutig innerhalb des Fensters. */
  nr: number;
  /** Name der Seite, etwa "start" oder "bereich:abc…". */
  seite: string;
  /** Zählt hoch, wenn der Tab neu geladen wird. */
  stand: number;
  /** Die Seiten, die der Tab vorher zeigte, die jüngste zuletzt. */
  zurueck: string[];
  /** Die Seiten, von denen man zurückgegangen ist, die nächste zuletzt. */
  vor: string[];
}

/** So viele Seiten merkt sich ein Tab zum Zurückgehen. */
const VERLAUF_MAX = 50;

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
    return { nr: this.#naechste++, seite, stand: 0, zurueck: [], vor: [] };
  }

  #neuerBereich(seite: string): Bereich {
    const tab = this.#neuerTab(seite);
    return { tabs: [tab], aktiv: tab.nr };
  }

  /** Ist in einem dieser Tabs etwas ungespeichert, wird erst gespeichert oder
      gefragt und danach `tu` ausgeführt. Liefert dann wahr. */
  #erst(tabs: Tab[], tu: () => void): boolean {
    const nummern = tabs.map((t) => t.nr);
    if (ungespeichert.offen(nummern).length === 0) return false;
    void ungespeichert.pruefe(nummern).then((frei) => frei && tu());
    return true;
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
      const tab = this.aktiverTab(bereich);
      if (this.#erst([tab], () => this.zeige(seite, bereich))) return;
      tab.zurueck = [...tab.zurueck, tab.seite].slice(-VERLAUF_MAX);
      tab.vor = [];
      tab.seite = seite;
    }
  }

  /** Geht im aktiven Tab eine Seite zurück (-1) oder wieder vor (1).
      Liefert, ob es dorthin etwas gab. */
  blaettere(richtung: -1 | 1, bereich: number = this.fokus): boolean {
    const tab = this.aktiverTab(bereich);
    const von = richtung < 0 ? tab.zurueck : tab.vor;
    if (von.length === 0) return false;
    if (this.#erst([tab], () => this.blaettere(richtung, bereich))) return true;
    const ziel = von[von.length - 1];
    if (richtung < 0) {
      tab.zurueck = tab.zurueck.slice(0, -1);
      tab.vor = [...tab.vor, tab.seite];
    } else {
      tab.vor = tab.vor.slice(0, -1);
      tab.zurueck = [...tab.zurueck, tab.seite];
    }
    tab.seite = ziel;
    return true;
  }

  /** Öffnet eine Seite in einem neuen Tab. Mit `vorn = false` bleibt der jetzige Tab vorn (Mittelklick). */
  oeffne(seite: string = STARTSEITE, bereich: number = this.fokus, vorn = true) {
    const b = this.bereiche[bereich] ?? this.bereiche[0];
    const tab = this.#neuerTab(seite);
    b.tabs.push(tab);
    if (vorn) b.aktiv = tab.nr;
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

  schliesse(bereich: number = this.fokus, nr: number = this.aktiverTab(bereich).nr) {
    const tab = this.bereiche[bereich]?.tabs.filter((t) => t.nr === nr) ?? [];
    if (this.#erst(tab, () => this.schliesse(bereich, nr))) return;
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
      if (this.#erst([this.aktiverTab(0)], () => this.teile())) return;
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
    if (this.#erst(this.bereiche[1].tabs, () => this.vereine())) return;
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
    if (this.#erst(this.bereiche[bereich].tabs.filter((t) => t.nr === nr), () => this.hinueber(bereich, nr))) return;
    const seite = this.entnimm(bereich, nr);
    if (seite === null) return;
    const tab = this.#neuerTab(seite);
    zielbereich.tabs.push(tab);
    zielbereich.aktiv = tab.nr;
    this.fokus = this.bereiche.indexOf(zielbereich);
  }

  /** Lädt die Seite eines Tabs neu. */
  ladeNeu(bereich: number = this.fokus, nr: number = this.aktiverTab(bereich).nr) {
    const tab = this.bereiche[bereich]?.tabs.find((t) => t.nr === nr);
    if (!tab || this.#erst([tab], () => this.ladeNeu(bereich, nr))) return;
    tab.stand++;
  }

  /** Setzt einen Tab an eine andere Stelle, im selben oder im anderen
      Bereich. `stelle` zählt in der Reihe, wie sie vor dem Verschieben ist. */
  verschiebe(von: number, nr: number, nach: number, stelle: number) {
    const quelle = this.bereiche[von];
    const ziel = this.bereiche[nach];
    const alt = quelle?.tabs.findIndex((t) => t.nr === nr) ?? -1;
    if (!quelle || !ziel || alt < 0) return;
    if (von === nach) {
      const [tab] = quelle.tabs.splice(alt, 1);
      const neu = Math.max(0, Math.min(quelle.tabs.length, stelle > alt ? stelle - 1 : stelle));
      quelle.tabs.splice(neu, 0, tab);
      quelle.aktiv = nr;
      this.fokus = von;
      return;
    }
    if (this.#erst([quelle.tabs[alt]], () => this.verschiebe(von, nr, nach, stelle))) return;
    const { seite, stand, zurueck, vor } = quelle.tabs[alt];
    const tab: Tab = { nr: this.#naechste++, seite, stand, zurueck, vor };
    ziel.tabs.splice(Math.max(0, Math.min(ziel.tabs.length, stelle)), 0, tab);
    ziel.aktiv = tab.nr;
    this.entnimm(von, nr);
    this.fokus = this.bereiche.indexOf(ziel);
  }

  /** Rückt den aktiven Tab eine Stelle nach links (-1) oder rechts (1). */
  ruecke(schritt: 1 | -1) {
    const b = this.bereiche[this.fokus];
    const alt = b.tabs.findIndex((t) => t.nr === b.aktiv);
    const neu = alt + schritt;
    if (neu >= 0 && neu < b.tabs.length) this.verschiebe(this.fokus, b.aktiv, this.fokus, schritt > 0 ? neu + 1 : neu);
  }

  /** Alle offenen Seiten, links vor rechts. */
  get alleSeiten(): string[] {
    return this.bereiche.flatMap((b) => b.tabs.map((t) => t.seite));
  }

  /** Holt eine Seite nach vorn: Ist sie irgendwo offen, wird dorthin
      gewechselt, sonst entsteht ein neuer Tab. */
  bringe(seite: string) {
    for (const [index, b] of this.bereiche.entries()) {
      const offen = b.tabs.find((t) => t.seite === seite);
      if (offen) return this.waehle(index, offen.nr);
    }
    this.oeffne(seite);
  }

  /** Was gerade offen ist, zum Merken für das nächste Mal. */
  abbild(): Sitzung {
    return {
      formatversion: 1,
      bereiche: this.bereiche.map((b) => ({
        tabs: b.tabs.map((t) => t.seite),
        aktiv: Math.max(0, b.tabs.findIndex((t) => t.nr === b.aktiv)),
      })),
      fokus: this.fokus,
      anteil: this.anteil,
    };
  }

  /** Stellt eine gemerkte Sitzung wieder her. */
  static aus(sitzung: Sitzung): Arbeitsflaeche {
    const f = new Arbeitsflaeche();
    const bereiche = sitzung.bereiche.filter((b) => b.tabs.length > 0).slice(0, 2);
    if (bereiche.length === 0) return f;
    f.bereiche = bereiche.map((b) => {
      const tabs = b.tabs.map((seite) => f.#neuerTab(seite));
      return { tabs, aktiv: (tabs[b.aktiv] ?? tabs[0]).nr };
    });
    f.fokus = Math.min(Math.max(0, sitzung.fokus), bereiche.length - 1);
    f.setzeAnteil(sitzung.anteil);
    return f;
  }

  /** Setzt den Fokus in den anderen Bereich. */
  wechsle() {
    if (this.geteilt) this.fokus = this.fokus === 0 ? 1 : 0;
  }

  setzeAnteil(prozent: number) {
    if (Number.isFinite(prozent)) this.anteil = Math.round(Math.min(ANTEIL_MAX, Math.max(ANTEIL_MIN, prozent)));
  }
}
