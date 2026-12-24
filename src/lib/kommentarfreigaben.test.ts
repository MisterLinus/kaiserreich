import { beforeEach, expect, it } from "vitest";
import { freigabesatz, merkeFreigaben, neueFreigaben } from "./kommentarfreigaben";

const f = (id: string, fassung = 1, titel = "Hafen") => ({ bereich: "welt00001", artikel: "hafen0001", titel, id, fassung });
beforeEach(() => localStorage.clear());

it("meldet jede freigegebene Fassung genau einmal", () => {
  expect(neueFreigaben([f("a"), f("b")])).toHaveLength(2);
  merkeFreigaben([f("a"), f("b")]);
  expect(neueFreigaben([f("a"), f("b")])).toEqual([]);
  expect(neueFreigaben([f("a", 2), f("b")]), "eine neue Fassung zählt neu").toEqual([f("a", 2)]);
});

it("verträgt einen kaputten Merkzettel", () => {
  localStorage.setItem("kaiserreich.kommentarfreigaben.gesehen", "{kaputt");
  expect(neueFreigaben([f("a")])).toHaveLength(1);
});

it("nennt den Artikel oder die Zahl", () => {
  expect(freigabesatz([f("a")])).toBe("Dein Kommentar unter „Hafen“ ist freigegeben.");
  expect(freigabesatz([f("a"), f("b")])).toBe("Deine Kommentare unter „Hafen“ sind freigegeben.");
  expect(freigabesatz([f("a"), f("b", 1, "Krone")])).toBe("2 deiner Kommentare sind freigegeben, zuletzt unter „Krone“.");
});
