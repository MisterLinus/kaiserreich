import { describe, expect, it } from "vitest";
import type { Bucheintrag, Tagebuchstand } from "./kern";
import { absaetze, ausSitzung, bandVon, baende, datumstext, ERSTER, imBand, ordne, stuecke, suche } from "./tagebuch";
import { feldwert } from "./werkzeug";

const eintrag = (id: string, name: string, f: Record<string, string>): Bucheintrag => ({ id, buch: "k/w", register: "Tagebuch", name, felder: Object.entries(f).map(([id, wert]) => ({ id, wert })) });
const stand = (eintraege: Bucheintrag[], mehr: Partial<Tagebuchstand> = {}): Tagebuchstand => ({ leitung: false, bogen: "b", name: "Mira", figuren: [], eintraege, baende: [], tage: {}, andere: [], sitzungen: [], voll: 1, entwurf: null, ...mehr });

describe("Tagebuch", () => {
  it("nennt gemeinsame Teile eines Zeitraums nur einmal", () => {
    const d = (Datum: string, Bis = "") => datumstext(eintrag("a", "", { Datum, Bis }));
    expect(d("3. Xanuar 1237", "7. Xanuar 1237")).toBe("3. bis 7. Xanuar 1237");
    expect(d("30. Xanuar 1237", "2. Zilust 1237")).toBe("30. Xanuar bis 2. Zilust 1237");
    expect(d("3. Xanuar 1237")).toBe("3. Xanuar 1237");
    expect(d("3. Xanuar 1237", "3. Xanuar 1237")).toBe("3. Xanuar 1237");
    expect(d("")).toBe("");
  });

  it("findet einen Tag mitten in einem Zeitraum und ein Wort in jedem Band", () => {
    const s = stand([eintrag("a", "Am Fluss", { Text: "Die Brücke war alt.", Band: "x" }), eintrag("b", "Im Wald", { Text: "Es regnete.", Band: "y" })], {
      baende: [eintrag("x", "", {}), eintrag("y", "", {})],
      tage: { a: [3, 7], b: [8, 8] },
    });
    expect(suche(s, "", [5, 5]).map((t) => t.eintrag.id)).toEqual(["a"]);
    expect(suche(s, "REGNETE", null).map((t) => t.eintrag.id)).toEqual(["b"]);
    expect(suche(s, "brücke", [8, 8])).toEqual([]);
    expect(suche(s, "  ", null)).toEqual([]);
  });

  it("legt Einträge ohne oder mit fehlendem Band in den ersten", () => {
    const ohne = stand([eintrag("a", "", {})]);
    expect(baende(ohne)[0].id).toBe(ERSTER);
    expect(imBand(ohne, ERSTER)).toHaveLength(1);
    const s = stand([eintrag("a", "", { Band: "weg" }), eintrag("b", "", { Band: "y" })], { baende: [eintrag("x", "", {}), eintrag("y", "", {})] });
    expect(s.eintraege.map((e) => bandVon(s, e))).toEqual(["x", "y"]);
  });

  it("ordnet Titel, Inhalt und Seiten lückenlos", () => {
    const { seiten, lage } = ordne(["a", "b"], (id) => (id === "a" ? 3 : 1), true);
    expect(seiten.map((s) => s.art)).toEqual(["titel", "inhalt", "text", "text", "text", "text"]);
    expect(lage).toEqual([{ id: "a", ab: 2, seiten: 3 }, { id: "b", ab: 5, seiten: 1 }]);
    expect(ordne(["a"], () => 1, true).seiten.at(-1)!.art).toBe("leer");
    expect(ordne(Array.from({ length: 1000 }, (_, i) => `${i}`), () => 1, false).seiten).toHaveLength(1 + 143 + 1000);
  });

  it("verliert beim Zerlegen kein Zeichen", () => {
    const t = "Ein Maß (voll) „Äpfel“, ein MASS.";
    for (const w of ["", "(voll)", "ä", "ein", "nix"]) expect(stuecke(t, w).map((x) => x.text).join("")).toBe(t);
    expect(stuecke(t, "ein").filter((x) => x.an)).toHaveLength(2);
    expect(absaetze("a\n\n b \n")).toEqual(["a", "b"]);
  });

  it("übernimmt eine Sitzung, ohne Geschriebenes zu überschreiben", () => {
    const abend = { id: "s1", nummer: 4, titel: "Die Mühle", welt_von: "3. Xanuar 1237", welt_bis: "4. Xanuar 1237", text: "Viel geschah.", frei: true };
    const neu = ausSitzung(eintrag("", "", {}), abend);
    expect([neu.name, datumstext(neu), feldwert(neu, "Text"), feldwert(neu, "Sitzung")]).toEqual(["Die Mühle", "3. bis 4. Xanuar 1237", "Viel geschah.", "s1"]);
    const alt = ausSitzung(eintrag("a", "Mein Titel", { Datum: "1. Xanuar 1237", Text: "Schon da." }), abend);
    expect([alt.name, datumstext(alt), feldwert(alt, "Text")]).toEqual(["Mein Titel", "1. Xanuar 1237", "Schon da.\n\nViel geschah."]);
  });
});
