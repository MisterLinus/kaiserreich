import { describe, expect, it } from "vitest";
import {
  angebot,
  dauer,
  empfehlung,
  fuer,
  geordnet,
  haken,
  KATALOG,
  neueSchritte,
  OHNE_UMGEBUNG,
  schritte,
  vergleiche,
  wendeUmzuegeAn,
  type Eintrag,
  type Katalog,
} from "./katalog";

const kennungen = (l: Eintrag[]) => l.map((e) => e.kennung);

describe("Schrittkatalog ab Werk", () => {
  it("Klein zeigt genau 5, Groß genau 10 Punkte, für beide Assistenten", () => {
    for (const rolle of ["admin", "spieler"] as const) {
      expect(schritte(rolle, {}, "klein"), rolle).toHaveLength(5);
      expect(schritte(rolle, {}, "gross"), rolle).toHaveLength(10);
      expect(schritte(rolle, {}, "voll").length, rolle).toBe(fuer(rolle).length);
    }
  });

  it("bietet nur Stufen an, die mehr zeigen als die davor", () => {
    expect(angebot("admin", {})).toEqual(["klein", "gross", "voll"]);
    expect(angebot("spieler", {})).toEqual(["klein", "gross"]);
  });

  it("jede Kennung gibt es einmal, und jeder Schritt kennt seine Gruppe", () => {
    const alle = KATALOG.eintraege.map((e) => e.kennung);
    expect(new Set(alle).size).toBe(alle.length);
    const gruppen = new Set(KATALOG.gruppen.map((g) => g.id));
    for (const e of KATALOG.eintraege) {
      expect(gruppen.has(e.gruppe), e.kennung).toBe(true);
      expect(e.seit, e.kennung).toMatch(/^\d+\.\d+\.\d+$/);
      expect(e.sekunden, e.kennung).toBeGreaterThan(0);
    }
  });

  it("der Datenordner ist Pflicht und kommt zuerst; im Spieler-Assistenten gibt es ihn nicht", () => {
    expect(schritte("admin", {}, "klein")[0].kennung).toBe("daten.ordner");
    expect(schritte("admin", {}, "voll")[0].kennung).toBe("daten.ordner");
    expect(kennungen(fuer("spieler"))).not.toContain("daten.ordner");
  });

  it("der Spieler-Assistent zeigt keinen einzigen Punkt nur für die Spielleitung", () => {
    const nurAdmin = KATALOG.eintraege.filter((e) => e.stufe.admin && !e.stufe.spieler).map((e) => e.kennung);
    expect(nurAdmin.length).toBeGreaterThan(5);
    for (const stufe of ["klein", "gross", "voll"] as const) {
      for (const k of kennungen(schritte("spieler", {}, stufe))) expect(nurAdmin, `${stufe}: ${k}`).not.toContain(k);
    }
    // Admin-Passwort, Server, Sicherung und Datenordner gehören nicht dazu.
    for (const k of ["daten.ordner", "cloud.verbinden", "sicherung.automatisch", "updates.start", "tasten"]) {
      expect(kennungen(fuer("spieler"))).not.toContain(k);
    }
  });

  it("Vollständig steht nach Gruppen in der Reihenfolge der Einstellungen", () => {
    const gruppen = schritte("admin", {}, "voll").map((e) => KATALOG.gruppen.findIndex((g) => g.id === e.gruppe));
    // Nach dem Pflicht-Schritt steigen die Gruppen nur an.
    const rest = gruppen.slice(1);
    expect(rest).toEqual([...rest].sort((a, b) => a - b));
  });

  it("die geschätzte Dauer: Klein wenige Minuten, Vollständig deutlich mehr", () => {
    expect(dauer(schritte("admin", {}, "klein"))).toBeLessThanOrEqual(3);
    expect(dauer(schritte("admin", {}, "gross"))).toBeLessThanOrEqual(6);
    expect(dauer(schritte("admin", {}, "voll"))).toBeGreaterThan(dauer(schritte("admin", {}, "gross")));
  });
});

describe("Anpassung", () => {
  it("eigene Haken gelten; der Datenordner behält seinen Klein-Haken", () => {
    const a = { klein: ["updates.start"], gross: ["tasten", "updates.start"] };
    const h = haken("admin", a);
    expect(h.klein).toEqual(["daten.ordner", "updates.start"]);
    expect(h.gross, "ein Punkt steht nur in einer Spalte").toEqual(["tasten"]);
    expect(kennungen(schritte("admin", a, "klein"))).toEqual(["daten.ordner", "updates.start"]);
    expect(kennungen(schritte("admin", a, "gross"))).toEqual(["daten.ordner", "updates.start", "tasten"]);
  });

  it("eigene Reihenfolge gilt; ein neuer Schritt steht an der Stelle seines Rangs", () => {
    const k: Katalog = {
      ...KATALOG,
      eintraege: [
        { ...KATALOG.eintraege[0], kennung: "a", rang: 10, pflicht: false, stufe: { admin: "klein" } },
        { ...KATALOG.eintraege[0], kennung: "b", rang: 20, pflicht: false, stufe: { admin: "klein" } },
        { ...KATALOG.eintraege[0], kennung: "neu", rang: 15, pflicht: false, stufe: { admin: "klein" } },
        { ...KATALOG.eintraege[0], kennung: "c", rang: 30, pflicht: false, stufe: { admin: "klein" } },
      ],
    };
    expect(kennungen(geordnet("admin", { reihenfolge: ["c", "a", "b"] }, k))).toEqual(["c", "a", "neu", "b"]);
  });

  it("Umzugseinträge nehmen Haken, Reihenfolge und Empfehlungen mit", () => {
    const k: Katalog = { ...KATALOG, umzuege: { "alt.name": "updates.start" } };
    const a = wendeUmzuegeAn(
      { klein: ["alt.name", "gibt.es.nicht"], reihenfolge: ["alt.name"], empfehlungen: { "alt.name": { wert: false } }, hinweise: { "alt.name": "Hallo" } },
      k,
    );
    expect(a.klein).toEqual(["updates.start"]);
    expect(a.reihenfolge).toEqual(["updates.start"]);
    expect(a.empfehlungen).toEqual({ "updates.start": { wert: false } });
    expect(a.hinweise).toEqual({ "updates.start": "Hallo" });
  });

  it("Empfehlungen: ab Werk, vom Rechner abhängig, angepasst oder abgeschaltet", () => {
    const fenster = KATALOG.eintraege.find((e) => e.kennung === "fenster.modus")!;
    expect(empfehlung(fenster, {})?.wert).toBe("fenster");
    expect(empfehlung(fenster, {}, { ...OHNE_UMGEBUNG, kleinerBildschirm: true })?.wert).toBe("randlos");
    const eigen = { empfehlungen: { "fenster.modus": { wert: "vollbild", text: "Ganz eintauchen." } } };
    expect(empfehlung(fenster, eigen, { ...OHNE_UMGEBUNG, kleinerBildschirm: true })).toMatchObject({ wert: "vollbild", anzeige: "Vollbild", warum: "Ganz eintauchen." });
    expect(empfehlung(fenster, { empfehlungen: { "fenster.modus": { aus: true } } })).toBeNull();
  });

  it("Bedingungen: ohne Server und ohne Arbeitsbereich fallen die passenden Schritte weg", () => {
    const ohne = { server: false, bereich: false, kleinerBildschirm: false, stick: false };
    const voll = kennungen(schritte("admin", {}, "voll", ohne));
    expect(voll).not.toContain("wiki.kalender");
    expect(voll).not.toContain("live.senden");
    expect(voll).toContain("cloud.verbinden");
  });
});

describe("Nachtrag nach Updates", () => {
  const mitNeuem = (seit: string, stufe: "klein" | "gross" | "voll"): Katalog => ({
    ...KATALOG,
    eintraege: [...KATALOG.eintraege, { ...KATALOG.eintraege[4], kennung: "neu.punkt", rang: 55, seit, stufe: { admin: stufe, spieler: stufe }, pflicht: false }],
  });

  it("zeigt nur, was seit dem gesehenen Stand neu ist", () => {
    const k = mitNeuem("1.0.1", "klein");
    expect(kennungen(neueSchritte("admin", {}, { katalog: "1.0.0", stufe: "klein" }, OHNE_UMGEBUNG, k))).toEqual(["neu.punkt"]);
    expect(neueSchritte("admin", {}, { katalog: "1.0.1", stufe: "klein" }, OHNE_UMGEBUNG, k)).toEqual([]);
    expect(neueSchritte("admin", {}, { katalog: "1.0.0", stufe: "klein", gesehen: ["neu.punkt"] }, OHNE_UMGEBUNG, k)).toEqual([]);
  });

  it("filtert nach der zuletzt gewählten Stufe", () => {
    const k = mitNeuem("1.0.1", "voll");
    expect(neueSchritte("admin", {}, { katalog: "1.0.0", stufe: "klein" }, OHNE_UMGEBUNG, k)).toEqual([]);
    expect(kennungen(neueSchritte("admin", {}, { katalog: "1.0.0", stufe: "voll" }, OHNE_UMGEBUNG, k))).toEqual(["neu.punkt"]);
  });

  it("beim ersten Start gibt es keinen Nachtrag", () => {
    expect(neueSchritte("admin", {}, {}, OHNE_UMGEBUNG, mitNeuem("9.9.9", "klein"))).toEqual([]);
  });

  it("vergleicht Versionen nach Zahlen", () => {
    expect(vergleiche("1.0.10", "1.0.9")).toBe(1);
    expect(vergleiche("0.4.0", "0.4")).toBe(0);
    expect(vergleiche("0.3.1", "0.4.0")).toBe(-1);
  });
});
