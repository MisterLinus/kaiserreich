// Erfundene Münzen: Knopf 1, Kork 10, Kachel 100; Perle 3, Muschel 15.
import { describe, expect, it } from "vitest";
import * as G from "./geld";
import type { Bogen, Regeleintrag } from "./kern";

const e = (id: string, gruppe: string, wert: string): Regeleintrag => ({ id, liste: "muenze", name: id, gruppe, formel: [{ faktor: wert }] });
const alle = G.muenzenAus([e("Kachel", "Land", "100"), e("Knopf", "Land", "1"), e("Kork", "Land", "10"), e("Muschel", "See", "15"), e("Perle", "See", "3"), e("Kaputt", "See", "x")]);
const land = G.nurVon(alle, "Land");
const see = G.nurVon(alle, "See");
// Immer dieselben Zufallszahlen.
let saat = 7;
const wurf = (n: number) => (saat = (saat * 16807) % 2147483647) % n;

describe("Geldbeutel (0.6.3)", () => {
  it("liest die Münzen aus den Regeln, die kleinste zuerst", () => {
    expect(land.map((m) => m.wert)).toEqual([1, 10, 100]);
    expect(G.waehrungen(alle)).toEqual(["Land", "See"]);
    expect(see).toHaveLength(2);
    expect(G.geldsatz(213, land)).toBe("2 Kachel, 1 Kork, 3 Knopf");
  });

  it("bezahlt passend und wechselt erst, wenn es nicht anders geht", () => {
    expect(G.gibAus({ Kachel: 1, Kork: 3 }, 20, land)).toEqual({ Kachel: 1, Kork: 1 });
    expect(G.gibAus({ Kachel: 1, Kork: 1 }, 15, land)).toEqual({ Kachel: 0, Kork: 9, Knopf: 5 });
    expect(G.gibAus({ Kork: 1 }, 11, land), "mehr als da ist").toBeNull();
    expect(G.gibAus({ Perle: 50 }, 1, land), "fremdes Geld zählt nicht").toBeNull();
  });

  it("tauscht nur, was aufgeht, und lässt den Rest liegen", () => {
    const t = G.tauscheUm({ Knopf: 8 }, 8, land, see)!;
    expect(t).toMatchObject({ beutel: { Knopf: 2, Perle: 2 }, kostet: 6, gebuehr: 0 });
    expect(G.tauscheUm({ Kachel: 1 }, 100, land, see, 10)).toMatchObject({ wert: 90, kostet: 100, gebuehr: 10 });
    expect(G.tauscheUm({ Knopf: 2 }, 2, land, see), "zu wenig für die kleinste").toBeNull();
    expect(G.tauscheUm({ Kachel: 1 }, 100, land, see, 100)).toBeNull();
  });

  it("verliert und erfindet in 5000 Zügen nichts", () => {
    let b: G.Beutel = { Kachel: 40, Kork: 5, Knopf: 3, Perle: 9, Muschel: 7 };
    let soll = G.summe(b, alle);
    for (let i = 0; i < 5000; i++) {
      const [von, nach] = wurf(2) ? [land, see] : [see, land];
      const betrag = wurf(260);
      if (wurf(3) === 0) {
        b = G.dazu(b, { [von[wurf(von.length)].id]: wurf(4) });
        soll = G.summe(b, alle);
      } else if (wurf(2)) {
        const neu = G.gibAus(b, betrag, von);
        const geht = betrag <= G.summe(b, von) && betrag % von[0].wert === 0;
        expect(!!neu).toBe(geht);
        if (neu) [b, soll] = [neu, soll - betrag];
      } else {
        const t = G.tauscheUm(b, betrag, von, nach, wurf(1200) / 100);
        if (t) [b, soll] = [t.beutel, soll - t.gebuehr];
        if (t) expect(t.kostet).toBeLessThanOrEqual(betrag + von[0].wert - 1);
      }
      expect(G.summe(b, alle)).toBe(soll);
      expect(Object.values(b).every((n) => Number.isInteger(n) && n >= 0)).toBe(true);
    }
  });

  it("steht am Bogen und rührt dort nichts anderes an", () => {
    const b = { formatversion: 1, id: "x", name: "R", vorraete: [{ id: "leben", aktuell: 4 }, { id: "geld:Kork", aktuell: 2, spaeter: 1 }] } as Bogen;
    const n = G.setzeFreiesGeld(G.setzeBeutel(b, { Kork: 5, Knopf: 0, Perle: 1 }), "a", "Alte Taler", 12);
    expect(n.vorraete).toEqual([{ id: "leben", aktuell: 4 }, { id: "geld:Kork", aktuell: 5, spaeter: 1 }, { id: "geld:Perle", aktuell: 1 }, { id: "geldfrei:a", name: "Alte Taler", aktuell: 12 }]);
    expect(G.beutelVon(n)).toEqual({ Kork: 5, Perle: 1 });
    expect(G.freiesGeld(G.setzeFreiesGeld(n, "geldfrei:a", "", null))).toEqual([]);
  });
});
