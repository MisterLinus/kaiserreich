import { describe, expect, it } from "vitest";
import { SCHRITTE_MAX, Verlauf } from "./verlauf.svelte";

function zaehler() {
  const stand = { wert: 0 };
  const schritt = (name: string, um: number) => ({
    name,
    zurueck: async () => void (stand.wert -= um),
    wieder: async () => void (stand.wert += um),
  });
  return { stand, schritt };
}

describe("Rückgängig und Wiederholen", () => {
  it("nimmt Schritte in umgekehrter Reihenfolge zurück und wiederholt sie", async () => {
    const { stand, schritt } = zaehler();
    const v = new Verlauf();
    expect(await v.zurueck()).toBeNull();
    stand.wert = 11;
    v.merke(schritt("eins", 1));
    v.merke(schritt("zehn", 10));
    expect(v.naechsterZurueck?.name).toBe("zehn");

    expect((await v.zurueck())?.name).toBe("zehn");
    expect(stand.wert).toBe(1);
    expect(v.naechsterWieder?.name).toBe("zehn");
    expect((await v.zurueck())?.name).toBe("eins");
    expect(stand.wert).toBe(0);

    expect((await v.wieder())?.name).toBe("eins");
    expect((await v.wieder())?.name).toBe("zehn");
    expect(stand.wert).toBe(11);
    expect(await v.wieder()).toBeNull();
  });

  it("verwirft Zurückgenommenes, sobald etwas Neues geschieht", async () => {
    const { schritt } = zaehler();
    const v = new Verlauf();
    v.merke(schritt("a", 1));
    await v.zurueck();
    v.merke(schritt("b", 1));
    expect(v.naechsterWieder).toBeNull();
    expect(v.getan.map((s) => s.name)).toEqual(["b"]);
  });

  it(`behält höchstens ${SCHRITTE_MAX} Schritte`, () => {
    const { schritt } = zaehler();
    const v = new Verlauf();
    for (let i = 1; i <= 25; i++) v.merke(schritt(`Schritt ${i}`, 1));
    expect(v.getan).toHaveLength(20);
    expect(v.getan[0].name).toBe("Schritt 6");
    expect(v.naechsterZurueck?.name).toBe("Schritt 25");
  });

  it("lässt einen Schritt verfallen, der sich nicht zurücknehmen lässt", async () => {
    const { schritt } = zaehler();
    const v = new Verlauf();
    v.merke(schritt("gut", 1));
    v.merke({ name: "kaputt", zurueck: () => Promise.reject(new Error("geht nicht")), wieder: async () => {} });
    await expect(v.zurueck()).rejects.toThrow("geht nicht");
    expect(v.arbeitet).toBe(false);
    expect(v.naechsterZurueck?.name).toBe("gut");
    expect(v.naechsterWieder).toBeNull();
    v.leere();
    expect(v.naechsterZurueck).toBeNull();
  });
});
