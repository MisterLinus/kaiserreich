import { describe, expect, it } from "vitest";
import { BEFEHLE, belegtVon, belegung, mitTaste, pruefeTaste, seitenbefehl, tasteAus, tasteFuer } from "./tasten";

const druck = (key: string, extra: Partial<KeyboardEvent> = {}) =>
  tasteAus({ key, code: "", ctrlKey: false, altKey: false, shiftKey: false, ...extra });

describe("Tastenkürzel", () => {
  it("benennt Tasten auf Deutsch und in fester Reihenfolge", () => {
    expect(druck("s", { ctrlKey: true, shiftKey: true })).toBe("Strg+Umschalt+S");
    expect(druck("F5")).toBe("F5");
    expect(druck("Tab", { ctrlKey: true })).toBe("Strg+Tab");
    expect(druck("ArrowLeft", { altKey: true })).toBe("Alt+Links");
    expect(druck(",", { ctrlKey: true })).toBe("Strg+,");
    expect(druck("!", { code: "Digit1", ctrlKey: true, shiftKey: true }), "Ziffern bleiben Ziffern").toBe("Strg+Umschalt+1");
    expect(druck("z", { ctrlKey: true }), "es zählt der Buchstabe auf der Taste").toBe("Strg+Z");
  });

  it("übergeht Tastendrücke ohne Taste, etwa aus einer Vorschlagsliste", () => {
    expect(tasteAus({ code: "", ctrlKey: false, altKey: false, shiftKey: false } as unknown as KeyboardEvent)).toBeNull();
    expect(tasteAus({ key: undefined, code: "Digit1", ctrlKey: true, altKey: false, shiftKey: false } as unknown as KeyboardEvent)).toBeNull();
  });

  it("wartet, solange nur Strg, Alt oder Umschalt gedrückt sind", () => {
    expect(druck("Control", { ctrlKey: true })).toBeNull();
    expect(druck("Shift", { shiftKey: true })).toBeNull();
    expect(druck("AltGraph", { ctrlKey: true, altKey: true })).toBeNull();
  });

  it("lässt nur Tasten zu, die beim Schreiben nicht stören", () => {
    expect(pruefeTaste("F2")).toBeNull();
    expect(pruefeTaste("Umschalt+F2")).toBeNull();
    expect(pruefeTaste("Strg+K")).toBeNull();
    expect(pruefeTaste("Alt+1")).toBeNull();
    expect(pruefeTaste("K")).toMatch(/Strg oder Alt/);
    expect(pruefeTaste("Umschalt+K")).toMatch(/Strg oder Alt/);
    expect(pruefeTaste("Strg+Alt+K")).toMatch(/AltGr/);
    expect(pruefeTaste("Alt+F4")).toMatch(/schließt/);
    expect(pruefeTaste("Strg+C")).toMatch(/Schreiben/);
  });

  it("hat ab Werk keine doppelt vergebene und nur erlaubte Tasten", () => {
    const vorgaben = BEFEHLE.map((b) => b.vorgabe).filter(Boolean);
    expect(new Set(vorgaben).size).toBe(vorgaben.length);
    // Rückgängig und Wiederholen tragen die Tasten, die überall dafür üblich
    // sind. In Textfeldern gehören sie weiter dem Schreiben.
    const ueblich = ["Strg+Z", "Strg+Y"];
    for (const taste of vorgaben.filter((t) => !ueblich.includes(t))) expect(pruefeTaste(taste), taste).toBeNull();
    expect(new Set(BEFEHLE.map((b) => b.id)).size).toBe(BEFEHLE.length);
  });

  it("lässt eigene Tasten die Vorgaben ersetzen oder entfernen", () => {
    const neu = BEFEHLE.find((b) => b.id === "tab.neu")!;
    expect(tasteFuer(neu, {})).toBe("Strg+T");
    expect(tasteFuer(neu, { "tab.neu": "F8" })).toBe("F8");
    expect(tasteFuer(neu, { "tab.neu": "" })).toBe("");

    const tabelle = belegung(BEFEHLE, { "tab.neu": "F8", "tab.schliessen": "" });
    expect(tabelle.get("F8")).toBe("tab.neu");
    expect(tabelle.has("Strg+T")).toBe(false);
    expect(tabelle.has("Strg+W")).toBe(false);
    expect(tabelle.get("F11")).toBe("ansicht.vollbild");
  });

  it("lässt eine selbst vergebene Taste gegen eine neue Vorgabe gewinnen", () => {
    // Strg+Umschalt+1 gehört ab Werk dem ersten Speicherplatz (0.5.6).
    const platz = BEFEHLE.find((b) => b.id === "platz.laden:1")!;
    expect(belegung(BEFEHLE, {}).get(platz.vorgabe)).toBe(platz.id);
    expect(belegung(BEFEHLE, { "ansicht.vollbild": platz.vorgabe }).get(platz.vorgabe)).toBe("ansicht.vollbild");
  });

  it("speichert nur Abweichungen von der Vorgabe", () => {
    const neu = BEFEHLE.find((b) => b.id === "tab.neu")!;
    expect(mitTaste({}, neu, "F8")).toEqual({ "tab.neu": "F8" });
    expect(mitTaste({ "tab.neu": "F8", x: "F1" }, neu, "Strg+T")).toEqual({ x: "F1" });
    expect(mitTaste({}, neu, "")).toEqual({ "tab.neu": "" });
  });

  it("gibt jeder Seite einen eigenen Befehl und erkennt belegte Tasten", () => {
    const welt = seitenbefehl("bereich:abc", "World of Empire");
    expect(welt).toMatchObject({ id: "seite:bereich:abc", vorgabe: "", name: "Seite „World of Empire“ öffnen" });
    expect(seitenbefehl("einstellungen", "Einstellungen").vorgabe).toBe("Strg+,");
    const alle = [...BEFEHLE, welt];
    expect(belegtVon("F11", welt.id, alle, {})?.id).toBe("ansicht.vollbild");
    expect(belegtVon("F11", "ansicht.vollbild", alle, {})).toBeNull();
    expect(belegtVon("F2", welt.id, alle, { "tab.neu": "F2" })?.id).toBe("tab.neu");
    expect(belegung(alle, { [welt.id]: "F2" }).get("F2")).toBe(welt.id);
  });
});
