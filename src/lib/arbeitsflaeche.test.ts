import { describe, expect, it } from "vitest";
import { Arbeitsflaeche } from "./arbeitsflaeche.svelte";

const seiten = (f: Arbeitsflaeche) => f.bereiche.map((b) => b.tabs.map((t) => t.seite));

describe("Arbeitsfläche", () => {
  it("beginnt mit einem Tab und zeigt Seiten im aktiven Tab", () => {
    const f = new Arbeitsflaeche();
    expect(seiten(f)).toEqual([["start"]]);
    f.zeige("einstellungen");
    expect(seiten(f)).toEqual([["einstellungen"]]);
  });

  it("springt zu einem offenen Tab, statt die Seite doppelt zu öffnen", () => {
    const f = new Arbeitsflaeche();
    f.oeffne("einstellungen");
    f.zeige("start");
    expect(seiten(f)).toEqual([["start", "einstellungen"]]);
    expect(f.aktiveSeite).toBe("start");
  });

  it("wechselt reihum durch die Tabs", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.oeffne("c");
    f.weiter(1);
    expect(f.aktiveSeite).toBe("a");
    f.weiter(-1);
    expect(f.aktiveSeite).toBe("c");
  });

  it("bleibt nie leer und wählt nach dem Schließen den Nachbarn", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.oeffne("c");
    f.waehle(0, f.bereiche[0].tabs[1].nr);
    f.schliesse();
    expect(f.aktiveSeite).toBe("c");
    f.schliesse();
    f.schliesse();
    expect(seiten(f)).toEqual([["start"]]);
  });

  it("teilt, schiebt Tabs hinüber und führt ohne Verlust zusammen", () => {
    const f = new Arbeitsflaeche("a");
    f.teile();
    expect(seiten(f), "ein einzelner Tab steht danach auf beiden Seiten").toEqual([["a"], ["a"]]);
    expect(f.fokus).toBe(1);
    f.oeffne("b");
    f.hinueber();
    expect(seiten(f)).toEqual([["a", "b"], ["a"]]);
    expect(f.fokus).toBe(0);
    expect(f.aktiveSeite).toBe("b");
    f.vereine();
    expect(seiten(f)).toEqual([["a", "b", "a"]]);
    expect(f.aktiveSeite).toBe("b");
  });

  it("nimmt beim Teilen den aktiven Tab mit nach rechts", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.teile();
    expect(seiten(f)).toEqual([["a"], ["b"]]);
  });

  it("hebt die Teilung auf, wenn eine Hälfte leer wird", () => {
    const f = new Arbeitsflaeche("a");
    f.teile();
    f.schliesse(1);
    expect(f.geteilt).toBe(false);
    expect(f.fokus).toBe(0);
    f.teile();
    f.hinueber(0);
    expect(seiten(f)).toEqual([["a", "a"]]);
  });

  it("gibt beim Lösen die Seite zurück", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    expect(f.entnimm()).toBe("b");
    expect(seiten(f)).toEqual([["a"]]);
    expect(f.entnimm(0, 999)).toBeNull();
  });

  it("setzt Tabs an eine andere Stelle derselben Reihe", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.oeffne("c");
    const nr = (seite: string) => f.bereiche[0].tabs.find((t) => t.seite === seite)!.nr;
    f.verschiebe(0, nr("a"), 0, 3);
    expect(seiten(f)).toEqual([["b", "c", "a"]]);
    expect(f.aktiveSeite).toBe("a");
    f.verschiebe(0, nr("a"), 0, 0);
    expect(seiten(f)).toEqual([["a", "b", "c"]]);
    f.verschiebe(0, nr("b"), 0, 1);
    f.verschiebe(0, nr("b"), 0, 2);
    expect(seiten(f), "auf die eigene Stelle fallen ändert nichts").toEqual([["a", "b", "c"]]);
    f.ruecke(1);
    expect(seiten(f)).toEqual([["a", "c", "b"]]);
    f.ruecke(1);
    f.ruecke(-1);
    f.ruecke(-1);
    f.ruecke(-1);
    expect(seiten(f), "am Rand ist Schluss").toEqual([["b", "a", "c"]]);
  });

  it("setzt Tabs gezielt in die andere Hälfte", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.teile();
    f.oeffne("c", 1);
    f.verschiebe(0, f.bereiche[0].tabs[0].nr, 1, 1);
    expect(seiten(f), "die linke Hälfte wurde leer und verschwindet").toEqual([["b", "a", "c"]]);
    expect(f.geteilt).toBe(false);
    expect(f.fokus).toBe(0);
    expect(f.aktiveSeite).toBe("a");
    expect(f.alleSeiten).toEqual(["b", "a", "c"]);
  });

  it("zählt beim Neuladen den Stand des Tabs hoch", () => {
    const f = new Arbeitsflaeche("a");
    f.ladeNeu();
    expect(f.aktiverTab().stand).toBe(1);
  });

  it("merkt sich, was offen ist, und stellt es wieder her", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.teile();
    f.oeffne("c", 1);
    f.waehle(0, f.bereiche[0].tabs[0].nr);
    f.setzeAnteil(35);
    const bild = f.abbild();
    expect(bild).toEqual({
      formatversion: 1,
      bereiche: [{ tabs: ["a"], aktiv: 0 }, { tabs: ["b", "c"], aktiv: 1 }],
      fokus: 0,
      anteil: 35,
    });
    const neu = Arbeitsflaeche.aus(bild);
    expect(neu.abbild()).toEqual(bild);
    neu.oeffne("d");
    expect(new Set(neu.bereiche.flatMap((b) => b.tabs.map((t) => t.nr))).size, "jede Tab-Nummer ist einmalig").toBe(4);

    expect(seiten(Arbeitsflaeche.aus({ formatversion: 1, bereiche: [], fokus: 3, anteil: 50 }))).toEqual([["start"]]);
    expect(Arbeitsflaeche.aus({ formatversion: 1, bereiche: [{ tabs: ["a"], aktiv: 9 }], fokus: 5, anteil: 50 }).aktiveSeite).toBe("a");
  });

  it("holt eine offene Seite nach vorn, statt sie doppelt zu öffnen", () => {
    const f = new Arbeitsflaeche("a");
    f.teile();
    f.zeige("b");
    f.wechsle();
    f.bringe("b");
    expect(f.fokus).toBe(1);
    f.bringe("c");
    expect(seiten(f)).toEqual([["a"], ["b", "c"]]);
  });

  it("merkt sich je Tab, welche Seiten er vorher zeigte", () => {
    const f = new Arbeitsflaeche("a");
    f.zeige("b");
    f.zeige("c");
    expect(f.blaettere(-1)).toBe(true);
    expect(f.aktiveSeite).toBe("b");
    f.blaettere(-1);
    expect(f.aktiveSeite).toBe("a");
    expect(f.blaettere(-1), "weiter zurück geht es nicht").toBe(false);
    f.blaettere(1);
    expect(f.aktiveSeite).toBe("b");
    f.zeige("d");
    expect(f.blaettere(1), "eine neue Seite löscht das Vor").toBe(false);
    f.oeffne("x");
    expect(f.blaettere(-1), "ein neuer Tab beginnt ohne Verlauf").toBe(false);
    f.weiter(-1);
    f.blaettere(-1);
    expect(f.aktiveSeite, "der erste Tab hat seinen eigenen Verlauf").toBe("b");
  });

  it("geht auch innerhalb einer Seite zurück und wieder vor (0.6.19)", () => {
    const f = new Arbeitsflaeche("start");
    f.zeige("kampagne");
    const nr = f.aktiverTab().nr;
    f.geheInnen(nr, "kampagne", "werkzeuge");
    f.geheInnen(nr, "kampagne", "werkzeuge");
    f.geheInnen(nr, "kampagne", "startseite/werkzeug:w1");
    f.geheInnen(nr, "andere", "falsch");
    f.zeige("bogen");
    expect(f.innen(nr), "eine neue Seite beginnt vorn").toBe("");
    const wege: [string, string][] = [["kampagne", "startseite/werkzeug:w1"], ["kampagne", "werkzeuge"], ["kampagne", ""], ["start", ""]];
    for (const w of wege) {
      expect(f.blaettere(-1)).toBe(true);
      expect([f.aktiveSeite, f.innen(nr)]).toEqual(w);
    }
    expect(f.blaettere(-1)).toBe(false);
    f.blaettere(1);
    f.blaettere(1);
    expect([f.aktiveSeite, f.innen(nr)]).toEqual(["kampagne", "werkzeuge"]);
    f.geheInnen(nr, "kampagne", "quests");
    expect(f.blaettere(1), "ein neuer Weg löscht das Vor").toBe(false);
  });

  it("öffnet geschlossene Tabs wieder, mit Verlauf, Stelle und Ort", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.zeige("c");
    f.oeffne("d");
    f.waehle(0, f.bereiche[0].tabs[1].nr);
    f.merkeOben(f.aktiverTab().nr, "c", 700);
    f.merkeTeil(f.aktiverTab().nr, "c", "kategorie", { seite: 3 });
    f.schliesse();
    expect(f.alleSeiten).toEqual(["a", "d"]);
    f.oeffneGeschlossenen();
    expect(f.alleSeiten).toEqual(["a", "c", "d"]);
    expect(f.aktiveSeite).toBe("c");
    expect(f.ort(f.aktiverTab().nr, "c")).toEqual({ oben: 700, teile: { kategorie: { seite: 3 } } });
    expect(f.blaettere(-1)).toBe(true);
    expect(f.aktiveSeite).toBe("b");
    f.oeffneGeschlossenen();
    expect(f.alleSeiten, "mehr war nicht geschlossen").toEqual(["a", "b", "d"]);
  });

  it("holt einen Tab auch zurück, wenn es seine Hälfte nicht mehr gibt", () => {
    const f = new Arbeitsflaeche("a");
    f.daneben("b");
    expect([f.geteilt, f.fokus]).toEqual([true, 1]);
    f.schliesse();
    expect(f.geteilt).toBe(false);
    f.oeffneGeschlossenen();
    expect(f.alleSeiten).toEqual(["a", "b"]);
  });

  it("öffnet daneben und wechselt dort zu einem Tab, der schon offen ist", () => {
    const f = new Arbeitsflaeche("a");
    f.daneben("b");
    f.waehle(0, f.bereiche[0].tabs[0].nr);
    f.daneben("c");
    expect(f.bereiche[1].tabs.map((t) => t.seite)).toEqual(["b", "c"]);
    f.waehle(0, f.bereiche[0].tabs[0].nr);
    f.daneben("b");
    expect([f.fokus, f.aktiveSeite, f.bereiche[1].tabs.length]).toEqual([1, "b", 2]);
  });

  it("hält angeheftete Tabs links und schließt sie nicht", () => {
    const f = new Arbeitsflaeche("a");
    f.oeffne("b");
    f.oeffne("c");
    f.hefte();
    expect(f.alleSeiten).toEqual(["c", "a", "b"]);
    f.schliesse();
    expect(f.alleSeiten, "Strg+W lässt ihn stehen").toEqual(["c", "a", "b"]);
    f.verschiebe(0, f.bereiche[0].tabs[0].nr, 0, 3);
    expect(f.alleSeiten, "auch gezogen bleibt er links").toEqual(["c", "a", "b"]);
    const bild = f.abbild();
    expect(bild.bereiche[0].angeheftet).toBe(1);
    const neu = Arbeitsflaeche.aus(bild);
    expect(neu.abbild()).toEqual(bild);
    f.hinueber(0, f.bereiche[0].tabs[0].nr);
    expect(f.bereiche[1].tabs[0].angeheftet, "auch in der anderen Hälfte").toBe(true);
    f.vereine();
    expect(f.alleSeiten).toEqual(["c", "a", "b"]);
    f.hefte(0, f.bereiche[0].tabs[0].nr);
    expect(f.bereiche[0].tabs.some((t) => t.angeheftet)).toBe(false);
  });

  it("behält den Ort beim Zurückkehren und vergisst ihn beim neuen Öffnen", () => {
    const f = new Arbeitsflaeche("liste");
    const nr = f.aktiverTab().nr;
    f.merkeOben(nr, "liste", 500);
    f.zeige("artikel");
    f.blaettere(-1);
    expect(f.ort(nr, "liste")?.oben).toBe(500);
    f.zeige("artikel");
    f.zeige("liste");
    expect(f.ort(nr, "liste")?.oben, "gleich wieder zurück").toBe(500);
    f.zeige("artikel");
    f.zeige("anderes");
    f.zeige("liste");
    expect(f.ort(nr, "liste"), "von anderswo beginnt sie oben").toBeUndefined();
  });

  it("hält den Teiler in Grenzen", () => {
    const f = new Arbeitsflaeche();
    f.setzeAnteil(3);
    expect(f.anteil).toBe(20);
    f.setzeAnteil(99.4);
    expect(f.anteil).toBe(80);
    f.setzeAnteil(Number.NaN);
    expect(f.anteil).toBe(80);
  });
});
