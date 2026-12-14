import { describe, expect, it } from "vitest";
import { leseNotizen, leseZeile } from "./notizen";

describe("Patch-Notes lesen", () => {
  it("gliedert in Überschriften, Absätze und Listen", () => {
    const text = "## Neu\n- **Wiki**: Artikel anlegen\n- Suche\n\n## Behoben\n\nEin Absatz\nüber zwei Zeilen.\n\n1. Erstens\n2. Zweitens";
    expect(leseNotizen(text)).toEqual([
      { art: "titel", stufe: 2, teile: [{ art: "text", text: "Neu" }] },
      {
        art: "liste",
        geordnet: false,
        punkte: [
          [
            { art: "fett", text: "Wiki" },
            { art: "text", text: ": Artikel anlegen" },
          ],
          [{ art: "text", text: "Suche" }],
        ],
      },
      { art: "titel", stufe: 2, teile: [{ art: "text", text: "Behoben" }] },
      { art: "absatz", teile: [{ art: "text", text: "Ein Absatz über zwei Zeilen." }] },
      { art: "liste", geordnet: true, punkte: [[{ art: "text", text: "Erstens" }], [{ art: "text", text: "Zweitens" }]] },
    ]);
  });

  it("kennt fett, kursiv, Code und Links und lässt Namen mit Unterstrich in Ruhe", () => {
    expect(leseZeile("Das ist *wichtig*, `kaiserreich.toml` und __fett__.")).toEqual([
      { art: "text", text: "Das ist " },
      { art: "kursiv", text: "wichtig" },
      { art: "text", text: ", " },
      { art: "code", text: "kaiserreich.toml" },
      { art: "text", text: " und " },
      { art: "fett", text: "fett" },
      { art: "text", text: "." },
    ]);
    expect(leseZeile("Datei mein_ordner_neu bleibt")).toEqual([{ art: "text", text: "Datei mein_ordner_neu bleibt" }]);
    expect(leseZeile("Siehe [die Anleitung](https://example.org/a).")).toEqual([{ art: "text", text: "Siehe die Anleitung (https://example.org/a)." }]);
  });

  it("macht aus fremdem HTML nur Text und übersteht Windows-Zeilenenden", () => {
    const bloecke = leseNotizen("# Titel\r\n\r\n<script>alert(1)</script>\r\n---\r\n* Punkt\r\n  geht weiter");
    expect(bloecke).toEqual([
      { art: "titel", stufe: 1, teile: [{ art: "text", text: "Titel" }] },
      { art: "absatz", teile: [{ art: "text", text: "<script>alert(1)</script>" }] },
      { art: "liste", geordnet: false, punkte: [[{ art: "text", text: "Punkt geht weiter" }]] },
    ]);
    expect(leseNotizen("")).toEqual([]);
  });
});
