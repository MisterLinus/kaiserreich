import { beforeEach, describe, expect, it } from "vitest";
import { merkeWurf, setzeWurf, uebertrage, wurfsaetze } from "./bogen";
import type { Bogen, Regeleintrag } from "./kern";
import { aendereSeite, inhalt, istNeu, legeMappeAn, legeSeiteAn, loeseMappeAuf, merkeGesehen, neueSeite, reihe, uebergib, VORLAGEN } from "./mappen";

const leer: Bogen = { formatversion: 1, id: "B1", name: "Rosa", besitzer: "k1" };
const finde = (id = "") => (id === "leben" ? ({ id, liste: "vorrat", name: "Leben" } as Regeleintrag) : undefined);

beforeEach(() => localStorage.clear());

describe("Ordner am Charakter", () => {
  it("löst einen Ordner auf, ohne etwas zu verlieren, und zeigt alte Texte unverändert", () => {
    let b: Bogen = { ...leer, seiten: [{ id: "hintergrund", art: "frei", titel: "Hintergrund", text: " Kam aus\n\ndem Beet " }, { id: "notizen", art: "frei", titel: "Notizen", text: "" }] };
    expect(inhalt(b, "").map((s) => s.text)).toEqual([" Kam aus\n\ndem Beet "]);
    b = legeMappeAn(b, "Reise", "m1");
    b = legeSeiteAn(b, { ...neueSeite(VORLAGEN[0], "m1", ""), id: "n1" });
    expect(inhalt(b, "m1").map((s) => s.id)).toEqual(["n1"]);
    b = loeseMappeAuf(b, "m1");
    expect(inhalt(b, "").map((s) => s.id)).toEqual(["hintergrund", "n1"]);
    // Auch wenn der Ordner auf einem anderen Gerät verschwand.
    expect(inhalt({ ...b, seiten: [{ id: "n2", art: "notiz", mappe: "weg" }] }, "")).toHaveLength(1);
  });

  it("legt eine Abschrift in den gleichnamigen Ordner und behält das Geheimnis", () => {
    const s = { ...neueSeite(VORLAGEN[4], "m1", "spielleitung"), text: "Komm um Mitternacht" };
    expect(s.geheim).toBe(true);
    const zweimal = uebergib(uebergib(leer, s, "Briefe"), s, "Briefe");
    expect(zweimal.mappen).toHaveLength(1);
    expect(zweimal.seiten!.map((x) => [x.geheim, x.von, x.text, x.mappe === zweimal.mappen![0].id])).toEqual(Array(2).fill([true, "spielleitung", "Komm um Mitternacht", true]));
    expect(new Set(zweimal.seiten!.map((x) => x.id)).size).toBe(2);
  });

  it("nennt neu, was der andere hineinlegte oder änderte, bis man es öffnet", () => {
    const b = (am: number, von: string): Bogen => ({ ...leer, seiten: [{ id: "s1", art: "notiz" }], buch: { "seiten/=s1": { am, von } } });
    const s = { id: "s1", art: "notiz" };
    expect(istNeu(b(5, "spielleitung"), s, false)).toBe(true);
    expect(istNeu(b(5, "spielleitung"), s, true)).toBe(false);
    expect(istNeu(b(5, "k1"), s, true)).toBe(true);
    merkeGesehen(b(5, "k1"), "s1");
    expect(istNeu(b(5, "k1"), s, true)).toBe(false);
    expect(istNeu(b(6, "k1"), s, true)).toBe(true);
    expect(istNeu({ ...b(6, "k1"), besitzer: "spielleitung" }, s, true)).toBe(false);
  });

  it("ordnet um", () => {
    const l = ["a", "b", "c"].map((id) => ({ id }));
    expect(reihe(l, "c", "a").map((x) => x.id).join("")).toBe("cab");
    expect(reihe(l, "a", null).map((x) => x.id).join("")).toBe("bca");
    expect(reihe(l, "x", "a")).toBe(l);
  });

  it("ändert nur die eine Seite", () => {
    const b = { ...leer, seiten: [{ id: "a", text: "1" }, { id: "b", text: "2" }] };
    expect(aendereSeite(b, "b", { text: "3" }).seiten!.map((s) => s.text)).toEqual(["1", "3"]);
  });
});

describe("Wurfprotokoll", () => {
  it("behält jeden Wurf, auch nach dem Zurücknehmen", () => {
    let b = leer;
    for (const n of [2, 5, 8]) b = setzeWurf(merkeWurf(b, "start:leben", 10, n, false), "start:leben", n);
    const vorher = b;
    b = setzeWurf(merkeWurf(b, "start:leben", 10, 10, true), "start:leben", 10);
    expect(b.wurfbuch).toHaveLength(4);
    const zurueck = uebertrage(b, b, vorher);
    expect(zurueck.aufstiege![0].wuerfe![0].ergebnis).toBe(8);
    expect(zurueck.wurfbuch).toHaveLength(4);
    const [s] = wurfsaetze(b, finde);
    expect(s.satz).toBe("Leben: 3 Mal gewürfelt, 1 Mal von Hand eingetragen, zuletzt 10");
    expect(s.wuerfe).toHaveLength(4);
  });
});

describe("Rückgängig in Listen", () => {
  const mit = (...ids: string[]) => ({ seiten: ids.map((id) => ({ id })) }) as unknown as Parameters<typeof uebertrage>[0];
  const ids = (x: ReturnType<typeof mit>) => (x.seiten ?? []).map((s) => s.id).join("");
  it("legt Gelöschtes an seinen alten Platz zurück", () => {
    expect(ids(uebertrage(mit("a", "c"), mit("a", "c"), mit("a", "b", "c")))).toBe("abc");
    expect(ids(uebertrage(mit("b", "c", "x"), mit("b", "c"), mit("a", "b", "c")))).toBe("abcx");
  });
  it("nimmt an der Landkarte nur den einen Schritt zurück", () => {
    const k = (besitzer: string, orte: string[]) => ({ karten: [{ id: "k", offen: true, provinzen: [{ id: "p", besitzer }, { id: "q", besitzer: "alt" }], orte: orte.map((id) => ({ id })) }] }) as unknown as Parameters<typeof uebertrage>[0];
    const jetzt = k("neu", ["hafen", "spaeter"]);
    const x = (uebertrage(jetzt, k("neu", ["hafen"]), k("alt", ["hafen"])) as unknown as { karten: { provinzen: { besitzer: string }[]; orte: { id: string }[]; offen: boolean }[] }).karten[0];
    expect(x.provinzen.map((p) => p.besitzer)).toEqual(["alt", "alt"]);
    expect(x.orte.map((o) => o.id)).toEqual(["hafen", "spaeter"]);
    // Die ganze Karte entfernen und zurückholen.
    const leer = { karten: [] } as unknown as Parameters<typeof uebertrage>[0];
    expect((uebertrage(leer, leer, jetzt) as unknown as { karten: unknown[] }).karten).toEqual((jetzt as unknown as { karten: unknown[] }).karten);
    expect((uebertrage(jetzt, jetzt, leer) as unknown as { karten?: unknown[] }).karten ?? []).toEqual([]);
  });
  it("nimmt eine neue Reihenfolge zurück und lässt Fremdes stehen", () => {
    expect(ids(uebertrage(mit("b", "a", "c"), mit("b", "a", "c"), mit("a", "b", "c")))).toBe("abc");
    expect(ids(uebertrage(mit("b", "x", "a", "c"), mit("b", "a", "c"), mit("a", "b", "c")))).toBe("axbc");
  });
});
