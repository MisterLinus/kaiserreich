import { describe, expect, it } from "vitest";
import { bereiteVor, einfuegetext, ersteFundstellen, glaette, htmlZuMarkdown, istMarkdown, lohntAufbau, lohntUmwandeln, ordneAbsaetze, wandleKankaUm } from "./einfuegen";

describe("Einfügen", () => {
  it("wandelt Kanka-Verweise um", () => {
    expect(wandleKankaUm("Die [race:6976428|Dunkelelfenarmee] und [location:4534877].", (k) => (k === "kanka4534877" ? "Wilder Kontinent" : null))).toBe(
      "Die [Dunkelelfenarmee](artikel:kanka6976428) und [Wilder Kontinent](artikel:kanka4534877).",
    );
    expect(wandleKankaUm("[character:1]")).toBe("[character](artikel:kanka1)");
  });

  it("lohnt sich nur bei Absätzen oder Kanka-Verweisen", () => {
    expect(lohntUmwandeln("ein Satz")).toBe(false);
    expect(lohntUmwandeln("eins\n\nzwei")).toBe(true);
    expect(lohntUmwandeln("mit [race:1|X]")).toBe(true);
  });

  it("glättet Zeilenenden", () => {
    expect(glaette("a  \r\n\r\n\r\n\r\nb\r\n")).toBe("a\n\nb");
  });

  it("nimmt je Artikel nur die erste eindeutige Stelle", () => {
    const v = (absatz: number, start: number, ...ziele: string[]) => ({ absatz, start, ende: start + 1, text: "x", ziele: ziele.map((kennung) => ({ kennung })) });
    const gewaehlt = ersteFundstellen([v(2, 5, "a"), v(1, 9, "a"), v(1, 2, "b", "c"), v(3, 0, "d"), v(0, 0, "e"), v(3, 4, "f")], new Set([1, 2, 3]), ["f"]);
    expect(gewaehlt.map((x) => [x.absatz, x.start])).toEqual([
      [1, 9],
      [3, 0],
    ]);
  });
});

describe("Einfügen mit Aufbau (Schritt 12d+)", () => {
  // Aufbau wie „Moosbart.md“: Einleitung, Trennlinien, „###“-Überschriften, Zitate in *…*.
  const moosbart = [
    "Moosbart ist ein Titan, der als Golem geboren wurde.",
    "",
    "---",
    "",
    "### Herkunft",
    "",
    "Kreggal wuchs in einem kleinen Golemdorf auf.",
    "",
    "Um 1185 brach ein Krieg aus.",
    "",
    "---",
    "",
    "### Zitate",
    "",
    "*„Moosbart ist der letzte Beweis.“* — Leandro di Lorenzo, 1212",
    "",
    "*„Er hat nie gefragt, woher ich komme.“* — Rina Algavia, 1244",
  ].join("\n");
  const absaetze = (t: string) => ordneAbsaetze(t).split("\n\n");

  it("lässt eine Markdown-Datei, wie sie ist", () => {
    expect(ordneAbsaetze(moosbart)).toBe(moosbart);
    expect(ordneAbsaetze(moosbart.replace(/\n/g, "\r\n"))).toBe(moosbart);
    expect(absaetze(moosbart)).toHaveLength(9);
    expect(einfuegetext(moosbart, "<div><span>### Herkunft</span></div>"), "der reine Text gilt, wenn er schon Markdown ist").toBe(moosbart);
  });

  it("trennt Überschriften und Trennlinien auch ohne Leerzeilen ab", () => {
    expect(absaetze("### Herkunft\nKreggal wuchs auf.\n---\nUm 1185 …")).toEqual(["### Herkunft", "Kreggal wuchs auf.", "---", "Um 1185 …"]);
  });

  it("ohne jede Leerzeile wird jede Zeile ein Absatz, Listen bleiben beisammen", () => {
    expect(absaetze("Erster Absatz.\nZweiter Absatz.\n- eins\n- zwei\nDritter.")).toEqual(["Erster Absatz.", "Zweiter Absatz.", "- eins\n- zwei", "Dritter."]);
    expect(absaetze("Zeile eins\nZeile zwei\n\nNeuer Absatz"), "mit Leerzeilen bleiben einfache Umbrüche im Absatz, kurze Zeilen getrennt (0.5.8)").toEqual(["Zeile eins\\\nZeile zwei", "Neuer Absatz"]);
  });

  it("wandelt die formatierte Fassung aus der Chat-Ansicht um", () => {
    const html =
      "<meta charset='utf-8'><p>Moosbart ist ein <strong>Titan</strong>.</p><hr><h3>Herkunft</h3><p>Kreggal wuchs <em>im Ostgebirge</em> auf.</p>" +
      "<ul><li>Schmied</li><li>Heiler<ul><li>Wanderer</li></ul></li></ul><h1>Ganz oben</h1><blockquote><p>Ein Zitat</p></blockquote>" +
      "<p><em>„Er hört zu.“</em> — Patreus, 1240</p><p>Mehr unter <a href='https://example.org'>Quelle</a>.</p>";
    const text = "Moosbart ist ein Titan.\nHerkunft\nKreggal wuchs im Ostgebirge auf.";
    expect(einfuegetext(text, html).split("\n\n")).toEqual([
      "Moosbart ist ein **Titan**.",
      "---",
      "### Herkunft",
      "Kreggal wuchs *im Ostgebirge* auf.",
      "- Schmied\n- Heiler\n  - Wanderer",
      "## Ganz oben",
      "> Ein Zitat",
      "*„Er hört zu.“* — Patreus, 1240",
      "Mehr unter [Quelle](https://example.org).",
    ]);
  });

  it("nimmt formatierte Fassungen ohne Aufbau nicht", () => {
    expect(htmlZuMarkdown("<span>nur ein Wort</span>")).toBeNull();
    expect(einfuegetext("nur ein Wort", "<span>nur ein Wort</span>")).toBe("nur ein Wort");
    expect(einfuegetext("Hafen", null)).toBe("Hafen");
  });

  it("behält Überschriften und Trennlinien, auch wenn eine Überschrift mit „1.“ beginnt (0.6.12)", () => {
    // So kommt ein Text aus einer Vorschau an: der reine Text ohne Rauten und Linien, daneben die formatierte Fassung.
    const rein = "Der Garten liegt am Bach.\n\nAnlage\n\nDrei Beete, ein Zaun.\n\n1. Beet: Kohl\n\nKohl wächst langsam.\n\n2. und 3. Beet\n\nBohnen und Lauch.";
    const html = "<p>Der Garten liegt am Bach.</p><hr><h3>Anlage</h3><p>Drei Beete, ein Zaun.</p><hr><h3>1. Beet: Kohl</h3><p>Kohl wächst langsam.</p><hr><h3>2. und 3. Beet</h3><p>Bohnen und Lauch.</p>";
    expect(bereiteVor(einfuegetext(rein, html)).split("\n\n")).toEqual([
      "Der Garten liegt am Bach.", "---", "### Anlage", "Drei Beete, ein Zaun.", "---", "### 1. Beet: Kohl", "Kohl wächst langsam.", "---", "### 2. und 3. Beet", "Bohnen und Lauch.",
    ]);
    // Echtes Markdown gilt weiter, auch neben einer formatierten Fassung.
    const md = "### 1. Beet: Kohl\n\nKohl wächst langsam.\n\n---\n\n1. gießen\n2. hacken";
    expect(einfuegetext(md, "<h1>anders</h1>")).toBe(md);
    // Eine echte Liste ohne Überschriften bleibt, wie sie kopiert wurde.
    expect(einfuegetext("1. gießen\n2. hacken", "<ol><li>gießen</li><li>hacken</li></ol>")).toBe("1. gießen\n2. hacken");
    // Ohne formatierte Fassung bleibt nur der reine Text.
    expect(einfuegetext(rein, null)).toBe(rein);
  });

  it("lohnt den Aufbau bei mehreren Zeilen", () => {
    expect(lohntAufbau("ein Satz")).toBe(false);
    expect(lohntAufbau("eins\nzwei")).toBe(true);
    expect(istMarkdown("### Titel\nText")).toBe(true);
    expect(istMarkdown("Text\nmehr Text")).toBe(false);
  });

  it("macht aus Kanka-Verweisen Wiki-Links", () => {
    expect(bereiteVor("Die [race:1|Elfen]\nkamen.")).toBe("Die [Elfen](artikel:kanka1)\n\nkamen.");
  });
});
