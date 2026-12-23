// Schalter für die Kacheln der Statistik-Seite (0.4.9): Was es vorerst nicht
// gibt, bekommt keinen Schalter, denn er bliebe ohne Wirkung.
import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import StatistikKachelnKarte from "../src/ansichten/StatistikKachelnKarte.svelte";
import { KACHELN } from "../src/lib/statistik";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

describe("Kacheln der Statistik-Seite", () => {
  for (const rolle of ["admin", "spieler"] as const) {
    it(`zeigt genau die Schalter, die etwas bewirken (${rolle})`, () => {
      const z = new Zustand();
      z.rolle = rolle;
      render(MitKomponente, { zustand: z, komponente: StatistikKachelnKarte });
      const namen = screen.getAllByRole("switch").map((s) => (s.closest("label")?.textContent ?? "").trim().replace(/ (an|aus)$/, ""));
      expect(namen).toEqual(KACHELN.filter((k) => !k.vorerstAus && (rolle === "admin" || !k.nurSpielleitung)).map((k) => k.name));
    });
  }
});
