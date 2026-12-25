// 0.5.9: „Blickwinkel“ am Artikel. Was hinausgeht, prüfen die Rust-Tests.
// Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  dateiUrl: vi.fn((p: string) => p),
  ladeKiprofile: vi.fn(),
  ladeKiblickwinkel: vi.fn(),
  ladeKiblickwinkelvorschau: vi.fn(),
  holeKiblickwinkel: vi.fn(),
  brichKiauftragAb: vi.fn(),
}));

import { auftragAus, ROLLEN } from "../src/ansichten/ki/blickwinkel";
import Blickwinkel from "../src/ansichten/ki/Blickwinkel.svelte";
import * as kern from "../src/lib/kern";
import type { Kiblickwinkel, Kiblickwinkelvorschau, Kiprofilanzeige, Kistimme } from "../src/lib/kern";
import { LAGEN, LAGENLISTE, mimik } from "../src/lib/kifigur";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const B = "bereich1";
const A = "muehle0001";
const PROFILE = Object.keys(ROLLEN);
const mit = (kennung: string, titel: string, grund = "verweis", geheim = false) => ({ kennung, titel, grund, geheim, fassung: "f" }) as kern.Kimitgeschickt;
const vorschau = (mehr: Partial<Kiblickwinkelvorschau> = {}): Kiblickwinkelvorschau => ({
  modell: "claude-sonnet-5-6", artikel: [mit(A, "Mühle", "geprueft"), mit("hof1", "Hof 1")], angebot: [mit("hof1", "Hof 1"), mit("hof2", "Hof 2")], ausgelassen: [], mit_geheimem: 0, entscheidungen: 0,
  mit_bild: true, profile: PROFILE, hoechstens: 420_000_000, abdruck: "abc", hindernis: null, ...mehr,
});
const stimme = (profil: string, mehr: Partial<Kistimme> = {}): Kistimme => ({
  profil, stand: "fertig", meldung: null, urteil: "traegt", saetze: ["Eins.", "Zwei.", "Drei.", "Vier."], belege: [{ artikel: A, titel: "Mühle", absatz: null, zitat: "Die Mühle steht", was: "Steht nur da.", geheim: false }], verworfen: 0, kosten: 30_000_000, ...mehr,
});
const runde = (mehr: Partial<Kiblickwinkel> = {}): Kiblickwinkel => ({
  id: "runde1", wann: "2026-12-25T08:00:00Z", modell: "claude-sonnet-5-6", gelesen: [mit(A, "Mühle", "geprueft")], ausgelassen: [], mit_bild: false, stimmen: PROFILE.map((p) => stimme(p)), geaendert: false, laeuft: false, ...mehr,
});
const tinka = {
  profil: { format: 1, id: "wiki-lektor", name: "Wiki-Lektor", beschreibung: "", funktionen: ["eigener"], modell: "claude-sonnet-5-6", verwandte: 5, figur: { name: "Tinka", portraet: null, hintergrund: null, farbe: null, emblem: "feder", persoenlichkeit: "", sprachstil: "", begruessungen: [], reaktionen: {}, sprueche: { bedenken: ["Da klemmt ein Rad!"] }, ausfuehrlichkeit: "ausfuehrlich", tonfall: "sachlich" } },
  standard: true, geaendert: false, portraet_pfad: "grund.png", hintergrund_pfad: null, mimik_pfade: { bedenken: "bedenken.png" },
} as unknown as Kiprofilanzeige;

let nachricht: (n: { inhalt: unknown }) => void = () => {};
beforeEach(() => {
  vi.clearAllMocks();
  localStorage.clear();
  vi.mocked(kern.hoere).mockImplementation((async (_: string, f: typeof nachricht) => ((nachricht = f), () => {})) as never);
  vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile: [tinka], unlesbar: [] });
  vi.mocked(kern.ladeKiblickwinkelvorschau).mockResolvedValue(vorschau());
});

const zu = vi.fn();
const auftrag = vi.fn();
function oeffne(runden: Kiblickwinkel[]) {
  vi.mocked(kern.ladeKiblickwinkel).mockResolvedValue(runden);
  render(MitKomponente, { zustand: new Zustand(), komponente: Blickwinkel as never, eigenschaften: { bereich: B, kennung: A, titel: "Mühle", onschliessen: zu, onauftrag: auftrag } });
}
const knopf = (name: string | RegExp) => screen.findByRole<HTMLButtonElement>("button", { name });
const text = (e: HTMLElement) => (e.textContent ?? "").replace(/\s+/g, " ");

it("zeigt vor dem Senden Artikel, Titelbild, Geheimes und Preis und sendet erst auf Klick (G3)", async () => {
  vi.mocked(kern.ladeKiblickwinkelvorschau).mockResolvedValue(vorschau({ mit_geheimem: 1 }));
  oeffne([]);
  const los = await knopf("Einholen");
  await waitFor(() => expect(los.disabled).toBe(false));
  const dialog = screen.getByRole("dialog");
  expect(text(dialog)).toContain("Gelesen werden 2 Artikel und das Titelbild");
  expect(text(dialog)).toContain("Höchstens 0,42 $");
  expect(text(dialog)).toContain("lesen Geheimes mit");
  expect(kern.holeKiblickwinkel).not.toHaveBeenCalled();
  expect(screen.getByRole<HTMLInputElement>("checkbox", { name: /Hof 1/ }).checked).toBe(true);
  await fireEvent.click(screen.getByRole("checkbox", { name: /Hof 2/ }));
  expect(kern.ladeKiblickwinkelvorschau).toHaveBeenLastCalledWith({ bereich: B, artikel: A, dazu: ["hof1", "hof2"] });
  await waitFor(() => expect(los.disabled).toBe(false));
  vi.mocked(kern.holeKiblickwinkel).mockResolvedValue("runde1");
  vi.mocked(kern.ladeKiblickwinkel).mockResolvedValue([runde({ laeuft: true, stimmen: PROFILE.map((p, i) => stimme(p, i ? { stand: "offen", urteil: null, saetze: [], belege: [] } : {})) })]);
  await fireEvent.click(los);
  expect(kern.holeKiblickwinkel).toHaveBeenCalledWith({ bereich: B, artikel: A, dazu: ["hof1", "hof2"] }, "abc");
  expect(await screen.findByText("Liest gerade …")).toBeTruthy();
  expect(screen.getAllByText("Kommt noch dran.")).toHaveLength(2);
});

it("wählt nie mehr als fünf verbundene und sperrt bei einem Hindernis", async () => {
  const fuenf = [1, 2, 3, 4, 5].map((n) => mit(`hof${n}`, `Hof ${n}`));
  vi.mocked(kern.ladeKiblickwinkelvorschau).mockResolvedValue(vorschau({ artikel: [mit(A, "Mühle", "geprueft"), ...fuenf], angebot: [...fuenf, mit("hof6", "Hof 6")], hindernis: "Das Limit reicht nicht." }));
  oeffne([]);
  expect((await screen.findByRole<HTMLInputElement>("checkbox", { name: /Hof 6/ })).disabled).toBe(true);
  expect(screen.getByText("Das Limit reicht nicht.")).toBeTruthy();
  expect((await knopf("Einholen")).disabled).toBe(true);
});

it("ändert sich seit der Vorschau etwas, steht die neue da und nichts läuft", async () => {
  oeffne([]);
  const los = await knopf("Einholen");
  await waitFor(() => expect(los.disabled).toBe(false));
  vi.mocked(kern.holeKiblickwinkel).mockRejectedValue("Seit der Vorschau hat sich etwas geändert.");
  await fireEvent.click(los);
  expect(await screen.findByText(/Seit der Vorschau/)).toBeTruthy();
  expect(kern.ladeKiblickwinkelvorschau).toHaveBeenCalledTimes(2);
});

it("zeigt vier Karten mit Urteil, Bild und Fundstellen, und den Ausruf nur bei Bedenken", async () => {
  oeffne([runde({ geaendert: true, stimmen: [stimme(PROFILE[0], { urteil: "bedenken" }), stimme(PROFILE[1]), stimme(PROFILE[2], { urteil: "kleinigkeiten", belege: [], verworfen: 2 }), stimme(PROFILE[3])] })]);
  const karte = await screen.findByRole("article", { name: "Tinka, Stimmigkeit" });
  expect(text(karte)).toContain("Bedenken");
  expect(text(karte)).toContain("Da klemmt ein Rad!");
  expect(karte.querySelector("img")?.getAttribute("src")).toBe("bedenken.png");
  expect(text(karte)).toContain("Eins. Zwei. Drei. Vier.");
  expect(within(karte).getByText("1 Fundstelle")).toBeTruthy();
  expect(screen.getAllByRole("article")).toHaveLength(4);
  expect(screen.getAllByText("Da klemmt ein Rad!")).toHaveLength(1);
  expect(text(screen.getByRole("article", { name: /Bild und Anschaulichkeit$/ }))).toContain("Ohne Beleg");
  expect(screen.getByText(/hat sich seitdem geändert/)).toBeTruthy();
  expect(kern.ladeKiblickwinkelvorschau).not.toHaveBeenCalled();
});

it("macht aus einer Antwort einen ausgefüllten Auftrag, startet ihn aber nicht", async () => {
  oeffne([runde({ stimmen: PROFILE.map((p) => stimme(p, { urteil: p === "bildarchivar" ? "bedenken" : "traegt" })) })]);
  await fireEvent.click(await knopf(/^Auftrag aus der Antwort/));
  const w = auftrag.mock.calls[0][0];
  expect(w).toMatchObject({ artikel: A, art: "eigener", profil: "bildarchivar" });
  expect(w.text).toContain("Steht nur da. Stelle in „Mühle“: „Die Mühle steht“");
  expect(auftragAus(stimme("bildarchivar", { belege: [] }), A).text).toContain("Eins. Zwei.");
  expect(auftragAus(stimme("wiki-lektor", { belege: [{ artikel: A, titel: "Mühle", absatz: null, zitat: "bei [Dorn](artikel:x1)", was: "", geheim: false }] }), A).text).not.toContain("artikel:x1");
});

it("holt nur die fehlende Antwort nach (G13)", async () => {
  oeffne([runde({ stimmen: PROFILE.map((p, i) => stimme(p, i === 1 ? { stand: "gescheitert", meldung: "Claude hat abgelehnt.", urteil: null, saetze: [], belege: [] } : {})) })]);
  expect(await screen.findByText("Claude hat abgelehnt.")).toBeTruthy();
  vi.mocked(kern.ladeKiblickwinkelvorschau).mockResolvedValue(vorschau({ angebot: [], profile: [PROFILE[1]] }));
  await fireEvent.click(await knopf("Fehlende Antwort nachholen …"));
  await waitFor(() => expect(kern.ladeKiblickwinkelvorschau).toHaveBeenCalledWith({ bereich: B, artikel: A, zu: "runde1" }));
  expect(screen.queryByRole("checkbox")).toBeNull();
});

it("fragt vor dem Abbrechen nach und lädt nach jeder Nachricht neu", async () => {
  oeffne([runde({ laeuft: true, stimmen: PROFILE.map((p) => stimme(p, { stand: "offen", urteil: null, saetze: [], belege: [] })) })]);
  await fireEvent.click(await knopf("Abbrechen"));
  expect(kern.brichKiauftragAb).not.toHaveBeenCalled();
  await fireEvent.click(await knopf("Trotzdem abbrechen"));
  expect(kern.brichKiauftragAb).toHaveBeenCalledWith("runde1");
  vi.mocked(kern.ladeKiblickwinkel).mockResolvedValue([runde()]);
  nachricht({ inhalt: { id: "runde1", bereich: B, art: null, stufe: "fertig" } });
  expect(await knopf("Neu einholen …")).toBeTruthy();
});

it("ohne eigenes Bild zu „Bedenken“ zeigt die Figur ein vorhandenes (G2)", () => {
  expect(LAGENLISTE).toContain("bedenken");
  expect(LAGEN.bedenken.besonders).toBe(true);
  expect(mimik({ portraet_pfad: "grund", mimik_pfade: { widerspruch: "w" } }, "bedenken")).toBe("w");
  expect(mimik({ portraet_pfad: "grund", mimik_pfade: {} }, "bedenken")).toBe("grund");
});
