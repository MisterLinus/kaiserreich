// Aussehen der Werkzeuge einer Kampagne (0.6.12): Urkunde, Lederrolle, Klänge. Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  ladeKampagnendatei: vi.fn(() => Promise.resolve(null)),
}));

import Werkzeugansicht from "../src/ansichten/kampagne/Werkzeugansicht.svelte";
import { klaenge } from "../src/lib/klaenge.svelte";
import type { Werkzeug } from "../src/lib/kern";

const urkunde: Werkzeug = {
  id: "gartenbrief",
  art: "siegel",
  aussehen: "urkunde",
  kopf: "Die Gärtner vom Hochbeet",
  name: "Gartenbrief",
  text: "Tinka gehört seit dem Honigfest zum Beet.",
  stand: "nach dem Honigfest",
  sicht: "alle",
  gruppen: [{ id: "Erste Ernte", wert: "Zwei Proben am Beet." }],
  zeilen: [
    { id: "s1", gruppe: "Erste Ernte", name: "Gießen", text: "Die Probe am Brunnen", status: "bestanden", felder: [{ id: "Zeichen", wert: "tropfen" }, { id: "Prüfer", wert: "Meister Kohl" }, { id: "Datum", wert: "im Mai" }] },
    { id: "s2", gruppe: "Erste Ernte", name: "Jäten", status: "offen", felder: [{ id: "Zeichen", wert: "kraut" }] },
    { id: "s3", gruppe: "Zweite Ernte", name: "Veredeln", status: "angemeldet", felder: [{ id: "Angemeldet", wert: "im Juni" }] },
  ],
} as Werkzeug;

const rolle: Werkzeug = {
  id: "gartenrolle",
  art: "faecher",
  aussehen: "rolle",
  name: "Gartenrolle",
  sicht: "alle",
  anzahl: 12,
  zeilen: [{ id: "f1", platz: 2, name: "Pflanzholz", text: "Macht Löcher für Setzlinge.", felder: [{ id: "Herkunft", wert: "vom Markt" }] }],
} as Werkzeug;

beforeEach(() => localStorage.clear());

describe("Siegel als Urkunde", () => {
  it("zeigt Kopf, Text, Gruppen mit ihrem Satz und den Stand jedes Siegels", () => {
    render(Werkzeugansicht, { kampagne: "k1", werkzeug: urkunde });
    const blatt = screen.getByRole("article", { name: "Gartenbrief" });
    for (const t of ["Die Gärtner vom Hochbeet", "Tinka gehört seit dem Honigfest zum Beet.", "Erste Ernte", "Zwei Proben am Beet.", "Zweite Ernte", "Gesiegelt von Meister Kohl · im Mai", "Noch nicht angemeldet", "Angemeldet · im Juni", "1 von 3 Siegeln vergeben", "Stand: nach dem Honigfest"]) {
      expect(blatt.textContent).toContain(t);
    }
    expect(blatt.textContent).not.toContain("tropfen");
    expect(blatt.textContent).toContain("III");
    // Ohne Spielleitung gibt es nichts zu klicken.
    expect(blatt.querySelector("button")).toBeNull();
  });

  it("setzt ein Siegel mit einem Klick reihum", async () => {
    const onsetze = vi.fn();
    render(Werkzeugansicht, { kampagne: "k1", werkzeug: urkunde, onsetze });
    await fireEvent.click(screen.getByRole("button", { name: /^Jäten: offen/ }));
    await fireEvent.click(screen.getByRole("button", { name: /^Veredeln: angemeldet/ }));
    await fireEvent.click(screen.getByRole("button", { name: /^Gießen: vergeben/ }));
    expect(onsetze.mock.calls.map(([zeile, stand]) => [zeile.id, stand])).toEqual([["s2", "angemeldet"], ["s3", "bestanden"], ["s1", "offen"]]);
  });
});

describe("Fächer als Lederrolle", () => {
  it("zeigt alle Fächer und zum gewählten eine Karte", async () => {
    render(Werkzeugansicht, { kampagne: "k1", werkzeug: rolle });
    expect(screen.getByText("1 von 12 Fächern belegt")).toBeTruthy();
    expect(screen.getAllByLabelText(/^Fach \d+: leer$/)).toHaveLength(11);
    expect(screen.queryByRole("status")).toBeNull();
    const fach = screen.getByRole("button", { name: "Fach 2: Pflanzholz" });
    await fireEvent.click(fach);
    const karte = screen.getByRole("status");
    expect(karte.textContent).toContain("Pflanzholz");
    expect(karte.textContent).toContain("Macht Löcher für Setzlinge.");
    expect(karte.textContent).toContain("vom Markt");
    await fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByRole("status")).toBeNull();
  });
});

describe("Klänge", () => {
  it("merkt sich Schalter und Lautstärke und bleibt ohne Tonausgabe still", () => {
    klaenge.stelle({ an: false, laut: 140 });
    expect([klaenge.an, klaenge.laut]).toEqual([false, 100]);
    expect(JSON.parse(localStorage.getItem("kaiserreich.werkzeugklang")!)).toEqual({ an: false, laut: 100, teppich: true });
    klaenge.stelle({ an: true, laut: 20 });
    expect(() => klaenge.spiele("siegel")).not.toThrow();
    // Der Klangteppich hat seinen eigenen Schalter (0.6.17).
    klaenge.stelle({ teppich: false });
    expect([klaenge.an, klaenge.teppich]).toEqual([true, false]);
    expect(() => klaenge.legeTeppich()()).not.toThrow();
    klaenge.stelle({ teppich: true });
  });

  it("steht mit Schalter über einem Werkzeug mit eigenem Aussehen", async () => {
    klaenge.stelle({ an: true, laut: 35 });
    render(Werkzeugansicht, { kampagne: "k1", werkzeug: urkunde });
    const schalter = screen.getByRole("switch", { name: /^Klänge/ });
    expect(screen.getByLabelText("Lautstärke")).toBeTruthy();
    await fireEvent.click(schalter);
    expect(klaenge.an).toBe(false);
    expect(screen.queryByLabelText("Lautstärke")).toBeNull();
  });
});
