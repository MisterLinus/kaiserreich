import { describe, expect, it } from "vitest";
import { plaetze, seitenbaustein, stelle, zeigeKachel } from "./bogenbausteine";
import { erfasse, lies, mitPlatz, PLAETZE, wendeAn } from "./bogenplaetze";
import type { Bogen } from "./kern";

const rosa = (): Bogen => ({
  formatversion: 1, id: "a", name: "Rosa",
  seiten: [
    { id: "z1", art: "zaehler", titel: "Saatgut", zeilen: [{ id: "r1", name: "Bohnen", aktuell: 3, hoechstens: 9 }] },
    { id: "l1", art: "liste", titel: "Rezepte", spalten: ["Name", "Zutat"], zeilen: [{ id: "r2", name: "Sud", felder: { Zutat: "Minze" } }] },
    { id: "p1", art: "pfad", titel: "Weg der Hecke", stufen: [{ id: "s1", titel: "Setzling", text: "Gießen lernen", geschafft: true }] },
    { id: "w1", art: "artikel", titel: "Alte Mühle", ziel: "welt/muehle01" },
    { id: "n1", art: "notiz", titel: "Einkauf", text: "Geheimes vom Markt" },
    { id: "g1", art: "zaehler", titel: "Nur Leitung", verdeckt: true },
  ],
});
// Kacheln stehen von selbst da, ein Wikiartikel und eine Notiz erst angepinnt.
const aufgestellt = () => ["z1", "l1", "p1", "w1", "n1"].reduce((b, id, i) => stelle(b, seitenbaustein(id), i % 2 ? "rechts" : "links"), stelle(zeigeKachel(zeigeKachel(rosa(), seitenbaustein("w1")), seitenbaustein("n1")), "kampfwerte", "rechts"));

describe("Speicherplätze der Anordnung (0.6.11)", () => {
  it("merkt sich Plätze und Aufbau, aber keinen Inhalt", () => {
    const i = erfasse(aufgestellt());
    const text = JSON.stringify(i);
    expect(i.kacheln.map((k) => k.titel)).toEqual(expect.arrayContaining(["Saatgut", "Rezepte", "Weg der Hecke", "Alte Mühle", "Einkauf"]));
    expect(i.kacheln.find((k) => k.titel === "Saatgut")!.zeilen).toEqual([{ name: "Bohnen", hoechstens: 9 }]);
    expect(i.kacheln.find((k) => k.titel === "Alte Mühle")).toEqual({ art: "artikel", titel: "Alte Mühle", ziel: "welt/muehle01" });
    for (const fremd of ["Minze", "Geheimes vom Markt", "geschafft", "Nur Leitung", "aktuell", "\"z1\"", "seite:"]) expect(text, fremd).not.toContain(fremd);
    expect(i.bausteine.find((z) => z.id === "kampfwerte")).toMatchObject({ ort: "rechts" });
  });

  it("legt beim anderen Charakter an, was fehlt, und löscht dort nichts", () => {
    const platz = mitPlatz([], "  Garten  ", aufgestellt())[0];
    expect(platz.name).toBe("Garten");
    const ziel: Bogen = { formatversion: 1, id: "b", name: "Borke", seiten: [{ id: "x9", art: "zaehler", titel: "Saatgut", zeilen: [{ id: "q", name: "Erbsen", aktuell: 7 }] }, { id: "e1", art: "liste", titel: "Eigenes", zeilen: [{ id: "q2", name: "bleibt" }] }] };
    const { bogen, neu } = wendeAn(ziel, lies(platz)!);
    expect(neu.sort()).toEqual(["Alte Mühle", "Einkauf", "Rezepte", "Weg der Hecke"]);
    // Die vorhandene Kachel mit demselben Namen bleibt mit ihrem Stand, die fremde bleibt auch.
    expect(bogen.seiten!.find((s) => s.id === "x9")!.zeilen).toEqual([{ id: "q", name: "Erbsen", aktuell: 7 }]);
    expect(bogen.seiten!.find((s) => s.id === "e1")!.zeilen).toHaveLength(1);
    const von = (titel: string) => bogen.seiten!.find((s) => s.titel === titel)!;
    expect(von("Rezepte")).toMatchObject({ spalten: ["Name", "Zutat"], zeilen: [] });
    expect(von("Weg der Hecke").stufen).toMatchObject([{ titel: "Setzling", text: "Gießen lernen" }]);
    expect(von("Weg der Hecke").stufen![0].geschafft).toBeUndefined();
    expect(von("Einkauf").text).toBeUndefined();
    expect(von("Alte Mühle").ziel).toBe("welt/muehle01");
    const wo = Object.fromEntries(plaetze(bogen).map((p) => [p.id, p.ort]));
    expect(wo.kampfwerte).toBe("rechts");
    expect(wo[seitenbaustein("x9")]).toBe("links");
    expect(wo[seitenbaustein("e1")], "was der Platz nicht kennt, steht weiter da").toBeTruthy();
    // Zweimal anwenden legt nichts doppelt an.
    expect(wendeAn(bogen, lies(platz)!).neu).toEqual([]);
  });

  it("hat zehn Plätze, überschreibt an der Stelle und weist Unlesbares ab", () => {
    let liste = Array.from({ length: 12 }, (_, i) => i).reduce((l, i) => mitPlatz(l, `Platz ${i}`, rosa()), [] as { name: string; inhalt: string }[]);
    expect(liste).toHaveLength(PLAETZE);
    liste = mitPlatz(liste, "Neu", aufgestellt(), 3);
    expect(liste.map((p) => p.name)[3]).toBe("Neu");
    expect(liste).toHaveLength(PLAETZE);
    expect(lies({ name: "x", inhalt: "kein json" })).toBeNull();
    expect(lies({ name: "x", inhalt: "{\"v\":2}" })).toBeNull();
  });
});
