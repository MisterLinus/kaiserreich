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
  /** Steht links und schließt sich nicht (0.5.3). */
  angeheftet: boolean;
  /** Wo man innerhalb der Seite ist, etwa der Reiter eines Charakterbogens (0.6.19). Leer steht sie, wie sie aufgeht. */
  innen: string;
}

/** Im Verlauf steht eine Seite allein oder mit der Stelle darin. */
const TRENNER = "\n";
const schritt = (t: Tab) => (t.innen ? t.seite + TRENNER + t.innen : t.seite);
/** Die Seite eines Schrittes im Verlauf, ohne die Stelle darin. */
export const seiteAus = (s: string) => s.split(TRENNER)[0];

/** Wo man auf einer Seite war (0.5.3): der Bildlauf und was die Seite selbst
    sich merkt, etwa Filter und Blatt einer Kategorie. */
export interface Ort {
  oben: number;
  teile: Record<string, unknown>;
}

/** Ein geschlossener Tab, zum Wiederöffnen. */
interface Geschlossen {
  tab: Tab;
  bereich: number;
  stelle: number;
  orte: Map<string, Ort> | undefined;
}

/** So viele geschlossene Tabs lassen sich zurückholen. */
const GESCHLOSSEN_MAX = 20;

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
  /** Die geschlossenen Tabs, der jüngste zuletzt. */
  geschlossen = $state.raw<Geschlossen[]>([]);
  #naechste = 1;
  #orte = new Map<number, Map<string, Ort>>();

  constructor(seite: string = STARTSEITE) {
    this.bereiche = [this.#neuerBereich(seite)];
  }

  #neuerTab(seite: string): Tab {
    return { nr: this.#naechste++, seite, stand: 0, zurueck: [], vor: [], angeheftet: false, innen: "" };
  }

  /** Derselbe Tab unter neuer Nummer, mit Verlauf und gemerkten Orten. */
  #abschrift(tab: Tab, orte = this.#orte.get(tab.nr)): Tab {
    const neu = { ...tab, nr: this.#naechste++ };
    if (orte) this.#orte.set(neu.nr, orte);
    return neu;
  }

  /** Angeheftete Tabs stehen immer links. */
  #ordne(b: Bereich) {
    if (b.tabs.some((t, i) => t.angeheftet && i > 0 && !b.tabs[i - 1].angeheftet)) b.tabs = [...b.tabs.filter((t) => t.angeheftet), ...b.tabs.filter((t) => !t.angeheftet)];
  }

  /** Was sich der Tab zu dieser Seite gemerkt hat. */
  ort(nr: number, seite: string): Ort | undefined {
    return this.#orte.get(nr)?.get(seite);
  }

  #ortFuer(nr: number, seite: string): Ort {
    let orte = this.#orte.get(nr);
    if (!orte) this.#orte.set(nr, (orte = new Map()));
    let ort = orte.get(seite);
    if (!ort) orte.set(seite, (ort = { oben: 0, teile: {} }));
    return ort;
  }

  merkeOben(nr: number, seite: string, oben: number) {
    this.#ortFuer(nr, seite).oben = oben;
  }

  merkeTeil(nr: number, seite: string, name: string, wert: unknown) {
    this.#ortFuer(nr, seite).teile[name] = wert;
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
      // Wer dorthin zurückkehrt, woher er eben kam, landet an derselben Stelle.
      if (seiteAus(tab.zurueck[tab.zurueck.length - 1] ?? "") !== seite) this.#orte.get(tab.nr)?.delete(seite);
      tab.zurueck = [...tab.zurueck, schritt(tab)].slice(-VERLAUF_MAX);
      tab.vor = [];
      tab.seite = seite;
      tab.innen = "";
    }
  }

  /** Wo ein Tab innerhalb seiner Seite ist. */
  innen(nr: number): string {
    return this.#tab(nr)?.innen ?? "";
  }

  /** Wechselt innerhalb der Seite, etwa zu einem anderen Reiter. Der Pfeil führt zurück. */
  geheInnen(nr: number, seite: string, innen: string) {
    const tab = this.#tab(nr);
    if (!tab || tab.seite !== seite || tab.innen === innen) return;
    tab.zurueck = [...tab.zurueck, schritt(tab)].slice(-VERLAUF_MAX);
    tab.vor = [];
    tab.innen = innen;
  }

  #tab(nr: number): Tab | undefined {
    return this.bereiche.flatMap((b) => b.tabs).find((t) => t.nr === nr);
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
      tab.vor = [...tab.vor, schritt(tab)];
    } else {
      tab.vor = tab.vor.slice(0, -1);
      tab.zurueck = [...tab.zurueck, schritt(tab)];
    }
    tab.seite = seiteAus(ziel);
    tab.innen = ziel.slice(tab.seite.length + TRENNER.length);
    return true;
  }

  /** Öffnet eine Seite in einem neuen Tab. Mit `vorn = false` bleibt der jetzige Tab vorn (Mittelklick). */
  oeffne(seite: string = STARTSEITE, bereich: number = this.fokus, vorn = true) {
    const b = this.bereiche[bereich] ?? this.bereiche[0];
    const tab = this.#neuerTab(seite);
    b.tabs.push(tab);
    if (vorn) b.aktiv = tab.nr;
  }

  /** Öffnet eine Seite in ihrem eigenen Tab. Ist sie schon irgendwo offen, kommt der nach vorn (0.6.19). */
  imEigenenTab(seite: string) {
    for (const [i, b] of this.bereiche.entries()) {
      const da = b.tabs.find((t) => t.seite === seite);
      if (da) return this.waehle(i, da.nr);
    }
    this.oeffne(seite);
  }

  /** Öffnet eine Seite in der anderen Hälfte. Ungeteilt entsteht sie dafür. */
  daneben(seite: string) {
    if (!this.geteilt) {
      this.bereiche.push(this.#neuerBereich(seite));
      this.fokus = 1;
      return;
    }
    this.fokus = this.fokus === 0 ? 1 : 0;
    const offen = this.bereiche[this.fokus].tabs.find((t) => t.seite === seite);
    if (offen) this.waehle(this.fokus, offen.nr);
    else this.oeffne(seite);
  }

  /** Heftet einen Tab an oder löst ihn wieder. */
  hefte(bereich: number = this.fokus, nr: number = this.aktiverTab(bereich).nr) {
    const b = this.bereiche[bereich];
    const tab = b?.tabs.find((t) => t.nr === nr);
    if (!b || !tab) return;
    const an = !tab.angeheftet;
    tab.angeheftet = an;
    // Beides landet an der Grenze: als letzter der angehefteten, als erster der übrigen.
    const rest = b.tabs.filter((t) => t.nr !== nr);
    const grenze = rest.filter((t) => t.angeheftet).length;
    b.tabs = [...rest.slice(0, grenze), tab, ...rest.slice(grenze)];
  }

  /** Öffnet den zuletzt geschlossenen Tab wieder, samt Verlauf und Stelle. */
  oeffneGeschlossenen() {
    const letzter = this.geschlossen[this.geschlossen.length - 1];
    if (!letzter) return;
    this.geschlossen = this.geschlossen.slice(0, -1);
    const bereich = Math.min(letzter.bereich, this.bereiche.length - 1);
    const b = this.bereiche[bereich];
    const tab = this.#abschrift(letzter.tab, letzter.orte);
    // Gibt es seine Hälfte nicht mehr, kommt er hinten dazu.
    b.tabs.splice(bereich === letzter.bereich ? Math.min(letzter.stelle, b.tabs.length) : b.tabs.length, 0, tab);
    this.#ordne(b);
    b.aktiv = tab.nr;
    this.fokus = bereich;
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
    this.#orte.delete(nr);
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
    const tabs = this.bereiche[bereich]?.tabs ?? [];
    const stelle = tabs.findIndex((t) => t.nr === nr);
    const tab = tabs[stelle];
    // Angeheftete schließen sich nicht aus Versehen.
    if (!tab || tab.angeheftet) return;
    if (this.#erst([tab], () => this.schliesse(bereich, nr))) return;
    // Eine leere Übersicht zurückzuholen, hülfe niemandem.
    if (tab.seite !== STARTSEITE || tab.zurueck.length > 0) {
      this.geschlossen = [...this.geschlossen, { tab: { ...tab }, bereich, stelle, orte: this.#orte.get(nr) }].slice(-GESCHLOSSEN_MAX);
    }
    this.entnimm(bereich, nr);
  }

  /** Die Tabs, die „Andere schließen“ oder „Rechts davon schließen“ träfe. Angeheftete bleiben (0.5.7). */
  schliessbar(bereich: number, nr: number, welche: "andere" | "rechts"): Tab[] {
    const tabs = this.bereiche[bereich]?.tabs ?? [];
    const stelle = tabs.findIndex((t) => t.nr === nr);
    return stelle < 0 ? [] : tabs.filter((t, i) => !t.angeheftet && (welche === "rechts" ? i > stelle : i !== stelle));
  }

  /** Schließt sie. Jeder lässt sich einzeln wieder öffnen; Ungespeichertes fragt einmal vorher. */
  schliesseMehrere(bereich: number, nr: number, welche: "andere" | "rechts") {
    const weg = this.schliessbar(bereich, nr, welche);
    if (weg.length === 0) return;
    if (this.#erst(weg, () => this.schliesseMehrere(bereich, nr, welche))) return;
    this.bereiche[bereich].aktiv = weg.some((t) => t.nr === this.bereiche[bereich].aktiv) ? nr : this.bereiche[bereich].aktiv;
    for (const t of weg) this.schliesse(bereich, t.nr);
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
      const tab = this.#abschrift(this.aktiverTab(0));
      this.entnimm(0);
      this.bereiche.push({ tabs: [tab], aktiv: tab.nr });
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
    this.#ordne(links);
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
    const alt = this.bereiche[bereich].tabs.find((t) => t.nr === nr);
    if (!alt) return;
    const tab = this.#abschrift(alt);
    this.entnimm(bereich, nr);
    zielbereich.tabs.push(tab);
    this.#ordne(zielbereich);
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
      this.#ordne(quelle);
      quelle.aktiv = nr;
      this.fokus = von;
      return;
    }
    if (this.#erst([quelle.tabs[alt]], () => this.verschiebe(von, nr, nach, stelle))) return;
    const tab = this.#abschrift(quelle.tabs[alt]);
    ziel.tabs.splice(Math.max(0, Math.min(ziel.tabs.length, stelle)), 0, tab);
    this.#ordne(ziel);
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
        ...(b.tabs[0]?.angeheftet ? { angeheftet: b.tabs.filter((t) => t.angeheftet).length } : {}),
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
      const tabs = b.tabs.map((seite, i) => ({ ...f.#neuerTab(seite), angeheftet: i < (b.angeheftet ?? 0) }));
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
