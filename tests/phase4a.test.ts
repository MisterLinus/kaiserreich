// Phase 4, Schritt A (0.4.2): Die Filterleiste bei Spielern.
import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import Filterleiste from "../src/ansichten/Filterleiste.svelte";
import { zeichenFuer } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const filter = {
  felder: [{ kennung: "volk", name: "Volk", werte: [{ wert: "elfen0001", text: "Elfen", anzahl: 2 }] }],
  staende: [{ wert: "Altstand", text: "Altstand", anzahl: 2 }],
  mit_bild: 1, ohne_bild: 1, mit_datum: 0, ohne_datum: 2,
};
function zeige(rolle: Zustand["rolle"]) {
  const zustand = new Zustand();
  zustand.rolle = rolle;
  render(MitKomponente, { zustand, komponente: Filterleiste as never, eigenschaften: { bereich: "b1", kategorie: "lebewesen", unter: null, filter, merkmale: { felder: { volk: "elfen0001" } }, onwahl: () => {} } });
}

describe("Filterleiste", () => {
  it("zeigt Spielern weder den Stand noch „Als Suche merken“", async () => {
    localStorage.removeItem("kaiserreich.filterleiste");
    zeige("spieler");
    expect(screen.queryByLabelText("Volk"), "zuerst eingeklappt").toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Filter · 1 gewählt" }));
    expect((screen.getByLabelText("Volk") as HTMLSelectElement).value).toBe("elfen0001");
    expect(screen.getByRole("button", { name: "Filter zurücksetzen" })).toBeTruthy();
    expect(screen.queryByLabelText("Stand")).toBeNull();
    expect(screen.queryByRole("button", { name: "Als Suche merken" })).toBeNull();
  });
});

it("nimmt für den Status dieselben Zeichen wie der Kern", () => {
  const f = (kennung: string, zeichen?: Record<string, string>) => ({ kennung, name: "Status", art: "auswahl" as const, zeichen });
  expect(["Aufgelöst", "zerstört", "ausgelöscht", "verschollen", "Vergangenheit", "tot"].map((w) => zeichenFuer(f("status"), w))).toEqual(["aufgeloest", "zerstoert", "ausgeloescht", "verschollen", "vergangenheit", null]);
  expect(zeichenFuer(f("art"), "zerstört"), "nur im Feld Status").toBeNull();
  expect(zeichenFuer(f("status", { Zerstört: "keins" }), "zerstört")).toBeNull();
});
