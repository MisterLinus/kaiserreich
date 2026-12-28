import { describe, expect, it } from "vitest";
import type { Kampagne, Werkzeug } from "./kern";
import { aendereZeile, feldwert, registerAlsText, registerAusText, setzeFeld, versuchszahl, felderAlsText, felderAusText, mitGruppensatz, spaltenAlsText, spaltenAusText, freiesFach, gefiltert, gruppenVon, legeWerkzeug, legeZeile, neuesWerkzeug, nimmWerkzeug, nimmZeile, wuchs } from "./werkzeug";

const leer: Kampagne = { formatversion: 1, id: "k1", name: "Honigfest", stand: "laeuft" };

describe("Werkzeuge einer Kampagne (0.6.12)", () => {
  it("legt Werkzeuge und Zeilen an, ändert sie und nimmt sie weg, ohne die alte Fassung anzufassen", () => {
    const w = { ...neuesWerkzeug("faecher"), id: "w1", name: "Gartengürtel", anzahl: 3 };
    let k = legeWerkzeug(leer, w);
    expect(leer.werkzeuge).toBeUndefined();
    k = legeZeile(k, "w1", { id: "z1", platz: 1, name: "Gießkanne" });
    k = legeZeile(k, "w1", { id: "z2", platz: 2, name: "Harke" });
    expect(freiesFach(k.werkzeuge![0])).toBe(3);
    k = aendereZeile(k, "w1", "z2", { platz: 3 });
    expect(freiesFach(k.werkzeuge![0])).toBe(2);
    k = nimmZeile(k, "w1", "z1");
    expect(k.werkzeuge![0].zeilen!.map((z) => z.name)).toEqual(["Harke"]);
    expect(nimmWerkzeug(k, "w1").werkzeuge).toEqual([]);
  });

  it("liest freie Angaben aus Zeilen „Name: Wert“ und schreibt sie wieder so", () => {
    const felder = felderAusText("Herkunft: Vom Markt\nAnlass: Erntefest: der zweite Tag\n\nHerkunft: doppelt\nOhne Wert");
    expect(felder).toEqual([{ id: "Herkunft", wert: "Vom Markt" }, { id: "Anlass", wert: "Erntefest: der zweite Tag" }, { id: "Herkunft 2", wert: "doppelt" }, { id: "Ohne Wert", wert: "" }]);
    expect(felderAlsText({ id: "z", felder })).toBe("Herkunft: Vom Markt\nAnlass: Erntefest: der zweite Tag\nHerkunft 2: doppelt\nOhne Wert: ");
  });

  it("lässt Verdecktes beim Bearbeiten verdeckt (0.6.15)", () => {
    const felder = [{ id: "Preis", wert: "3" }, { id: "Gift", wert: "ja", verdeckt: true }];
    const text = felderAlsText({ id: "z", felder });
    expect(text).toBe("Preis: 3\nGift (nur für mich): ja");
    expect(felderAusText(text.replace("Preis: 3", "Preis: 4"))).toEqual([{ id: "Preis", wert: "4" }, felder[1]]);
    const w: Werkzeug = { id: "b", spalten: [{ id: "Preis" }, { id: "Gift", verdeckt: true }], gruppen: [{ id: "Lehre", wert: "alt", verdeckt: true }], register: [{ id: "Fälle", verdeckt: true, felder: [{ id: "Ausgang", art: "auswahl", wahl: [{ id: "gut" }, { id: "verflucht", verdeckt: true }], verdeckt: true }, { id: "Notiz", art: "lang", verdeckt: true }] }] };
    expect(spaltenAusText(spaltenAlsText(w))).toEqual(w.spalten);
    expect(registerAusText(registerAlsText(w))).toEqual(w.register);
    expect(mitGruppensatz(w, "Lehre", "neu")).toEqual([{ id: "Lehre", wert: "neu", verdeckt: true }]);
    expect(felderAusText("Ort: a\nOrt: b\nOrt 2: c\nOrt: d").map((f) => f.id)).toEqual(["Ort", "Ort 3", "Ort 2", "Ort 4"]);
  });

  it("sucht in einer Nachschlagetabelle in Namen, Text und Angaben und filtert nach Gruppe", () => {
    const w: Werkzeug = { id: "t", art: "tabelle", zeilen: [
      { id: "a", name: "Minze", gruppe: "Kraut", felder: [{ id: "Wirkung", wert: "kühlt" }] },
      { id: "b", name: "Salbei", gruppe: "Kraut", text: "gegen Husten" },
      { id: "c", name: "Honig", gruppe: "Vorrat" },
    ] };
    expect(gruppenVon(w)).toEqual(["Kraut", "Vorrat"]);
    expect(gefiltert(w, "kühl", "").map((z) => z.id)).toEqual(["a"]);
    expect(gefiltert(w, "HUSTEN", "Kraut").map((z) => z.id)).toEqual(["b"]);
    expect(gefiltert(w, "", "Vorrat").map((z) => z.id)).toEqual(["c"]);
    expect(gefiltert(w, "husten", "Vorrat")).toEqual([]);
  });

  it("liest die Register eines Buchs aus Zeilen und schreibt sie wieder so", () => {
    const text = "Beete: Lage, Notiz (lang), Zustand [gut|mager|leer]\nHandgriffe: Beschreibung (lang), Übung (versuche)\nBeete: doppelt";
    const register = registerAusText(text);
    expect(register.map((r) => r.id)).toEqual(["Beete", "Handgriffe", "Beete 2"]);
    expect(register[0].felder).toEqual([{ id: "Lage" }, { id: "Notiz", art: "lang" }, { id: "Zustand", art: "auswahl", wahl: [{ id: "gut" }, { id: "mager" }, { id: "leer" }] }]);
    expect(registerAlsText({ id: "b", register })).toBe("Beete: Lage, Notiz (lang), Zustand [gut|mager|leer]\nHandgriffe: Beschreibung (lang), Übung (versuche)\nBeete 2: doppelt");
  });

  it("zählt Versuche und setzt Felder eines Eintrags", () => {
    const e = setzeFeld(setzeFeld({ id: "e", buch: "k/b", versuche: [{ id: "1", gut: true }, { id: "2", gut: false }, { id: "3", gut: true }] }, "Lage", "am Zaun"), "Lage", "am Bach");
    expect(versuchszahl(e)).toEqual({ gut: 2, schlecht: 1 });
    expect(feldwert(e, "Lage")).toBe("am Bach");
    expect(e.felder).toHaveLength(1);
  });
});

import { entfache, himmelFuer, karteFuerSpieler, kartenhoehe, neuEntfacht, nimmStern, sternlinien, sternschluessel, sternsicht, verbindeSterne } from "./werkzeug";
describe("Sternkarte (0.6.12)", () => {
  // a ist entfacht, b setzt a voraus, c setzt b voraus, d setzt c voraus, e ist nur für die Spielleitung.
  const karte = () =>
    ({
      id: "k",
      werkzeuge: [
        {
          id: "himmel",
          art: "sternkarte",
          bilder: [{ id: "h", art: "himmel", bild: "h.webp" }, { id: "sb", art: "sternbild", gruppe: "Ast b", bild: "b.webp" }, { id: "sc", art: "sternbild", gruppe: "Ast c", bild: "c.webp" }],
          zeilen: [
            { id: "a", name: "Erster", gruppe: "Ast a", status: "erfuellt", entfacht: 7, spaeter: "Weisheit a", x: 100, y: 100 },
            { id: "b", name: "Zweiter", gruppe: "Ast b", text: "Bedingung b", spaeter: "Weisheit b", mit: ["a"] },
            { id: "c", name: "Dritter", gruppe: "Ast c", text: "Bedingung c", spaeter: "Weisheit c", mit: ["b", "e"], x: 3, y: 4 },
            { id: "d", name: "Vierter", mit: ["c"] },
            { id: "e", name: "Fünfter", verdeckt: true },
          ],
        },
      ],
    }) as never as import("./kern").Kampagne;
  const himmel = (k: import("./kern").Kampagne) => k.werkzeuge![0];

  it("kennt lesbare Sterne, Schemen und Unsichtbares", () => {
    expect([...sternsicht(himmel(karte()))]).toEqual([["a", "lesbar"], ["b", "lesbar"], ["c", "schemen"], ["d", "fehlt"], ["e", "fehlt"]]);
  });
  it("schickt Spielern lesbare Sterne, stumme Schemen und sonst nichts", () => {
    const w = karteFuerSpieler(himmel(karte()));
    expect(w.zeilen!.map((z) => z.id)).toEqual(["a", "b", "c"]);
    expect(w.zeilen![2]).toEqual({ id: "c", x: 3, y: 4, status: "schemen", mit: ["b"] });
    expect(w.zeilen!.map((z) => z.spaeter)).toEqual(["Weisheit a", "", undefined]);
    expect(w.bilder!.map((b) => b.id)).toEqual(["h", "sb"]);
    const alles = JSON.stringify(w);
    for (const wort of ["Dritter", "Bedingung c", "Weisheit c", "Ast c", "Vierter", "Fünfter", "c.webp"]) expect(alles).not.toContain(wort);
    expect(sternlinien(w).map((l) => `${l.von.id}${l.zu.id}`)).toEqual(["ab", "bc"]);
  });
  it("führt jede Linie von der Voraussetzung zum Stern und löst sie wieder", () => {
    expect(sternlinien(himmel(karte())).map((l) => `${l.von.id}${l.zu.id}`)).toEqual(["ab", "bc", "ec", "cd"]);
    const geloest = verbindeSterne(karte(), "himmel", "a", "b");
    expect(sternlinien(himmel(geloest)).map((l) => `${l.von.id}${l.zu.id}`)).toEqual(["bc", "ec", "cd"]);
    const neu = verbindeSterne(geloest, "himmel", "d", "a");
    expect(himmel(neu).zeilen!.find((z) => z.id === "d")!.mit).toEqual(["c", "a"]);
    expect(verbindeSterne(karte(), "himmel", "a", "a")).toEqual(karte());
  });
  it("nimmt mit einem Stern auch seine Linien weg", () => {
    const w = himmel(nimmStern(karte(), "himmel", "c"));
    expect(w.zeilen!.map((z) => z.id)).toEqual(["a", "b", "d", "e"]);
    expect(w.zeilen!.flatMap((z) => z.mit ?? [])).not.toContain("c");
  });
  it("merkt, wann ein Stern entfacht wurde, und nimmt es zurück", () => {
    expect(entfache(true, 42)).toEqual({ status: "erfuellt", entfacht: 42 });
    expect(entfache(false, 42)).toEqual({ status: "", entfacht: 0 });
  });
  it("lässt jeden entfachten Stern genau einmal aufleuchten, und wieder nach erneutem Entfachen", () => {
    const w = himmel(karte());
    expect(neuEntfacht(w, new Set()).map((z) => z.id)).toEqual(["a"]);
    expect(neuEntfacht(w, new Set([sternschluessel(w.zeilen![0])]))).toEqual([]);
    expect(neuEntfacht({ ...w, zeilen: [{ ...w.zeilen![0], entfacht: 8 }] }, new Set(["a:7"])).map((z) => z.id)).toEqual(["a"]);
  });
  it("blendet mehrere Himmel von unten nach oben ineinander", () => {
    const w = { id: "w", art: "sternkarte", anzahl: 3000, bilder: ["unten", "mitte", "oben"].map((b) => ({ id: b, art: "himmel", bild: b })) } as import("./kern").Werkzeug;
    expect(kartenhoehe(w)).toBe(3000);
    expect(kartenhoehe({ id: "x", art: "sternkarte" })).toBe(1000);
    expect(himmelFuer(w, 2900).map((h) => h.deckt)).toEqual([1, 0, 0]);
    expect(himmelFuer(w, 1500).map((h) => h.deckt)).toEqual([1, 1, 0]);
    expect(himmelFuer(w, 1000).map((h) => h.deckt)).toEqual([1, 1, 0.5]);
    expect(himmelFuer(w, 0).map((h) => h.deckt)).toEqual([1, 1, 1]);
    expect(himmelFuer({ id: "y", art: "sternkarte", bilder: [{ id: "h", art: "himmel", bild: "h" }] }, 5)).toEqual([{ bild: "h", deckt: 1 }]);
  });
});

import { uebernimmWerkzeuge, vergleicheWerkzeuge } from "./werkzeug";
describe("Werkzeuge aus einer Datei (0.6.12)", () => {
  const k = { id: "k", werkzeuge: [{ id: "brief", art: "siegel", name: "Gesellenbrief", zeilen: [{ id: "s1", status: "bestanden" }] }, { id: "regal", art: "faecher", name: "Regal", zeilen: [{ id: "r1" }] }] } as never as import("./kern").Kampagne;
  const neu = [
    { id: "brief", art: "siegel", name: "Gesellenbrief", zeilen: [{ id: "s1", status: "bestanden" }, { id: "s2", status: "offen" }, { id: "s3", status: "bestanden" }] },
    { id: "himmel", art: "sternkarte", name: "Himmel", zeilen: [{ id: "a", status: "erfuellt" }, { id: "b" }] },
  ] as never as import("./kern").Werkzeug[];
  it("nennt je Werkzeug die Anzahl vorher und nachher", () => {
    expect(vergleicheWerkzeuge(k, neu)).toEqual([
      { id: "brief", name: "Gesellenbrief", art: "Siegel", neu: false, vorher: 1, nachher: 3, erreicht: "2 bestanden" },
      { id: "himmel", name: "Himmel", art: "Sternkarte", neu: true, vorher: 0, nachher: 2, erreicht: "1 entfacht" },
    ]);
  });
  it("ersetzt Gleiches, hängt Neues an und lässt alles andere stehen", () => {
    const danach = uebernimmWerkzeuge(k, neu);
    expect(danach.werkzeuge!.map((w) => w.id)).toEqual(["brief", "regal", "himmel"]);
    expect(danach.werkzeuge![0].zeilen).toHaveLength(3);
    expect(danach.werkzeuge![1]).toBe(k.werkzeuge![1]);
  });
});

import { zaehleBucheintraege } from "./werkzeug";
describe("Einträge eines Buchs aus einer Datei (0.6.12)", () => {
  it("zählt je Register und nennt, was in kein Register passt", () => {
    const buch = { id: "b", art: "buch", register: [{ id: "Beete" }, { id: "Fragen" }, { id: "Leer" }] } as import("./kern").Werkzeug;
    const e = [{ id: "1", register: "Beete" }, { id: "2", register: "Beete" }, { id: "3", register: "Fragen" }, { id: "4", register: "Unbekannt" }, { id: "5" }] as import("./kern").Bucheintrag[];
    expect(zaehleBucheintraege(buch, e)).toEqual({ register: [{ id: "Beete", anzahl: 2 }, { id: "Fragen", anzahl: 1 }], fremd: 2 });
  });
});

describe("Verdecktes mit Trennzeichen (0.6.15)", () => {
  it("steht nicht im Text und übersteht das Speichern verdeckt", () => {
    const felder = [{ id: "Gift: stark", wert: "ja", verdeckt: true }, { id: "Notiz", wert: "eins\nzwei", verdeckt: true }, { id: "Farbe", wert: "rot" }];
    const text = felderAlsText({ id: "z", name: "Beere", felder });
    expect(text).toBe("Farbe: rot");
    expect(felderAusText("Farbe: blau", felder)).toEqual([{ id: "Farbe", wert: "blau" }, felder[0], felder[1]]);
    const spalten = [{ id: "Farbe" }, { id: "Gift, stark", verdeckt: true }];
    expect(spaltenAusText(spaltenAlsText({ id: "w", art: "tabelle", name: "", spalten }), spalten)).toEqual(spalten);
    const register = [{ id: "Fälle", felder: [{ id: "Täter (wahr)", verdeckt: true }] }, { id: "Orte", felder: [{ id: "Lage" }] }];
    expect(registerAlsText({ id: "w", art: "buch", name: "", register })).toBe("Orte: Lage");
    expect(registerAusText("Orte: Lage", register)).toEqual([register[1], register[0]]);
  });
  it("hält einen verdeckten Gruppensatz auch leer verdeckt", () => {
    const w = { id: "w", art: "siegel", name: "", gruppen: [{ id: "Ost", wert: "geheim", verdeckt: true }] };
    const leer = { ...w, gruppen: mitGruppensatz(w, "Ost", "") };
    expect(mitGruppensatz(leer, "Ost", "n")).toEqual([{ id: "Ost", wert: "n", verdeckt: true }]);
  });
});

it("lässt ein Sternbild bis zu seinem höchsten entfachten Stern leuchten (0.6.17)", () => {
  const b = { gruppe: "Ranke", y: 500, breite: 200 };
  const karte = (an: number[]) => ({ id: "w", art: "sternkarte", zeilen: [800, 600, 400, 220].map((y, i) => ({ id: `r${i}`, gruppe: "Ranke", y, status: an.includes(i) ? "erfuellt" : "" })) }) as import("./kern").Werkzeug;
  expect(wuchs(karte([]), b, 4), "noch dunkel").toBe(0);
  expect(wuchs(karte([0, 1]), b, 4)).toBe(38);
  expect(wuchs(karte([0, 1]), b, 4, ["r1"]), "wächst erst nach der Fahrt").toBe(13);
  expect(wuchs(karte([0, 1, 2, 3]), b, 4), "ganz bis zur Spitze").toBe(100);
  const hoch = karte([0, 1, 2]);
  hoch.zeilen![2].y = 220;
  expect(wuchs(hoch, b, 4), "darüber fehlt noch einer").toBeLessThan(100);
  const spieler = { ...hoch, zeilen: [...hoch.zeilen!.slice(0, 3), { id: "s", status: "schemen", mit: ["r2"], y: 210 }] };
  expect(wuchs(spieler, b, 4), "auch ein Schemen heißt: Es geht weiter").toBeLessThan(100);
  expect(wuchs({ ...hoch, zeilen: hoch.zeilen!.slice(0, 3) }, b, 4)).toBe(100);
  expect(wuchs(karte([]), b, 4, [], true), "das schlafende Bild reicht bis zum höchsten lesbaren").toBeGreaterThan(80);
  expect(wuchs(karte([2]), b, 0.5), "ein breites Bild leuchtet ganz").toBe(100);
  expect(wuchs(karte([2]), { ...b, gruppe: "" }, 4)).toBe(0);
});
