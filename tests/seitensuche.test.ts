// Abnahme Phase 3, Schritt 2: Suche auf der Seite (Strg+F) und Suchen und
// Ersetzen im Editor (Strg+H). Alle Texte sind erfunden.
import { fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Seitensuche from "../src/ansichten/Seitensuche.svelte";
import { begriffe, bleibende, ersetzeAlle, ersetzstellen, fundstellen, sucheAufSeite } from "../src/lib/seitensuche";

const finde = (text: string, eingabe: string) => fundstellen(text, begriffe(eingabe)).map(([a, b]) => text.slice(a, b));

describe("Suchregeln", () => {
  it("findet Wortanfänge ohne Rücksicht auf Groß- und Kleinschreibung", () => {
    expect(finde("Der Rabe, die Raben und ein RABENKOPF.", "rabe")).toEqual(["Rabe", "Rabe", "RABE"]);
    expect(finde("Ein Grabeskopf.", "Rabe"), "mitten im Wort zählt nicht").toEqual([]);
  });

  it("verlangt bei mehreren Wörtern alle, in Anführungszeichen die genaue Wortgruppe", () => {
    expect(finde("Der rote Rabe fliegt.", "rabe rot"), "markiert wird der getippte Wortanfang").toEqual(["rot", "Rabe"]);
    expect(finde("Der Rabe fliegt.", "rabe rot")).toEqual([]);
    expect(finde("Der rote Rabe.", '"roter Rabe"')).toEqual([]);
    expect(finde("Ein roter  Rabe.", "„roter Rabe“")).toEqual(["roter  Rabe"]);
  });
});

/** Ein Artikel mit 12 Mal „Rabe“, zwei davon in einem eingeklappten Beitrag. */
function artikel() {
  const wurzel = document.createElement("div");
  wurzel.className = "seite";
  wurzel.innerHTML = `
    <h1>Die Raben</h1>
    <h2>Herkunft</h2>
    <p>Der Rabe kam aus dem Norden. Ein Rabe allein.</p>
    <p>Hier steht nichts davon.</p>
    <h3>Unterabschnitt</h3>
    <p>Rabenkopf, <strong>Rabe</strong>nfeder und Raben.</p>
    <h2>Anderes</h2>
    <p>Gar nichts.</p>
    <details class="beitrag"><summary><h2>Ein Beitrag</h2></summary><p>Im Beitrag: Rabe und Rabe.</p></details>
    <ul><li>Rabe eins</li><li>Rabe zwei</li><li>Ohne</li></ul>
    <p>Rabe am Ende, Rabe.</p>`;
  document.body.append(wurzel);
  return wurzel;
}

afterEach(() => {
  document.body.innerHTML = "";
});

describe("Suche auf der Seite", () => {
  it("findet alle 12 Stellen, auch im eingeklappten Beitrag und über Auszeichnungen hinweg", () => {
    const w = artikel();
    const t = sucheAufSeite(w, "Rabe");
    expect(t).toHaveLength(12);
    expect(t.map((x) => x.range.toString())).toEqual(Array(12).fill("Rabe"));
    expect(t.some((x) => x.einheit.closest("details")), "auch im Beitrag").toBe(true);
  });

  it("lässt beim Filtern die Überschriften der Abschnitte mit Treffern stehen", () => {
    const w = artikel();
    const bleibt = [...bleibende(w, sucheAufSeite(w, "Rabenkopf"))].map((e) => e.textContent?.trim()).sort();
    expect(bleibt).toEqual(["Die Raben", "Herkunft", "Rabenkopf, Rabenfeder und Raben.", "Unterabschnitt"]);
  });

  it("zählt, springt mit Enter, filtert, klappt auf und stellt mit Esc alles wieder her", async () => {
    const w = artikel();
    const vorher = w.innerHTML;
    const onschliessen = vi.fn();
    render(Seitensuche, { wurzel: () => w, ruf: 1, onschliessen });
    const leiste = within(screen.getByRole("search", { name: "Auf der Seite suchen" }));
    const feld = leiste.getByRole("textbox");
    await fireEvent.input(feld, { target: { value: "Rabe" } });
    await vi.waitFor(() => expect(leiste.getByRole("status").textContent).toBe("1 von 12"));
    for (let i = 2; i <= 12; i++) {
      await fireEvent.keyDown(feld, { key: "Enter" });
      expect(leiste.getByRole("status").textContent).toBe(`${i} von 12`);
    }
    await fireEvent.keyDown(feld, { key: "Enter" });
    expect(leiste.getByRole("status").textContent, "nach dem letzten wieder der erste").toBe("1 von 12");
    await fireEvent.keyDown(feld, { key: "Enter", shiftKey: true });
    expect(leiste.getByRole("status").textContent).toBe("12 von 12");
    expect(w.querySelector("details")!.open, "der Beitrag mit Treffern ist aufgeklappt").toBe(true);

    await fireEvent.click(leiste.getByLabelText("Nur Treffer zeigen"));
    const sichtbar = [...w.querySelectorAll<HTMLElement>("p, li")].filter((e) => e.style.display !== "none").map((e) => e.textContent);
    expect(sichtbar).not.toContain("Hier steht nichts davon.");
    expect(sichtbar).not.toContain("Gar nichts.");
    expect(sichtbar).not.toContain("Ohne");
    expect(sichtbar).toContain("Rabe eins");
    expect(w.querySelector<HTMLElement>("h2")!.style.display, "Überschrift mit Treffern bleibt").not.toBe("none");

    await fireEvent.keyDown(feld, { key: "Escape" });
    expect(onschliessen).toHaveBeenCalled();
    expect(w.querySelector("details")!.open, "wieder eingeklappt").toBe(false);
    expect(w.innerHTML.replace(/ style=""/g, ""), "die Seite sieht aus wie vorher").toBe(vorher);
  });

  it("findet nichts, was nicht auf der Seite steht", () => {
    // Was der Spieler nicht sehen darf, schickt der Kern gar nicht erst.
    const w = artikel();
    expect(sucheAufSeite(w, "Geheimnis")).toEqual([]);
  });
});

describe("Suchen und Ersetzen im Editor", () => {
  it("findet alle Stellen, lässt Verweisziele aus und ersetzt alle", () => {
    const texte = ["Der Rabe und [Rabe](artikel:rabe00001).", "rabe hier, Rabe da."];
    const stellen = ersetzstellen(texte, "rabe");
    expect(stellen).toHaveLength(4);
    expect(ersetzeAlle(texte, stellen, "Krähe")).toEqual(["Der Krähe und [Krähe](artikel:rabe00001).", "Krähe hier, Krähe da."]);
  });
});
