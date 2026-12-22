// Phase 4, Schritt B (0.4.3): doppelte Artikel vergleichen und zusammenführen.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (echt) => ({
  ...(await echt<typeof import("../src/lib/kern")>()),
  ladeDoppel: vi.fn(),
  ladeBilddoppel: vi.fn(),
  raeumeBilddoppel: vi.fn(),
  holeAusPapierkorb: vi.fn(async () => []),
  zusammenfuehrenVorschau: vi.fn(),
  fuehreZusammen: vi.fn(),
  nimmZusammenfuehrenZurueck: vi.fn(async () => {}),
  speichereWikieinstellungen: vi.fn(),
  ladeLeseEcke: vi.fn(async () => ({})),
  ladeWikiuebersicht: vi.fn(async () => null),
  dateiUrl: (p: string) => p,
}));

import MitKomponente from "./hilfen/MitKomponente.svelte";
import { fuehreZusammen, holeAusPapierkorb, ladeBilddoppel, ladeDoppel, nimmZusammenfuehrenZurueck, raeumeBilddoppel, zusammenfuehrenVorschau } from "../src/lib/kern";
import Doppelseite from "../src/seiten/Doppelseite.svelte";
import { Zustand } from "../src/lib/zustand.svelte";

const seite = (kennung: string, titel: string, woerter: number) => ({ kennung, titel, kategorie: "Lebewesen", unter: "NPC", woerter });
const zeile = (schluessel: string, name: string, bleibt: string, weg: string, mehr = {}) => ({ schluessel, name, bleibt, weg, beide: false, fest: false, vorschlag: "bleibt", bild_bleibt: null, bild_weg: null, ...mehr });

beforeEach(() => {
  vi.mocked(ladeDoppel).mockResolvedValue([{ grund: "aehnlicher_name", a: seite("anna00001", "Anna", 10), b: seite("anna00002", "Annah", 90) }]);
  vi.mocked(zusammenfuehrenVorschau).mockResolvedValue({
    bleibt: { ...seite("anna00002", "Annah", 90), bild: null, nur_spielleitung: false, auszug: "Eine Heilerin." },
    weg: { ...seite("anna00001", "Anna", 10), bild: null, nur_spielleitung: true, auszug: "" },
    zeilen: [zeile("feld:status", "Status", "lebendig", "tot"), zeile("feld:volk", "Volk", "Elfen", "Menschen", { beide: true, vorschlag: "beide" }), zeile("zeit", "Zeit", "", "ab 1200", { fest: true })],
    betroffen: 2,
    hindernis: null,
    hinweise: ["„Anna“ ist geheimer."],
  } as never);
  vi.mocked(fuehreZusammen).mockResolvedValue(4);
});

it("vergleicht ein Paar, führt es mit der Wahl zusammen und nimmt es zurück", async () => {
  const z = new Zustand();
  render(MitKomponente, { zustand: z, komponente: Doppelseite, eigenschaften: { bereich: "welt00001" } } as never);
  await fireEvent.click(await screen.findByRole("button", { name: /vergleichen$/ }));
  // Der längere Artikel bleibt als Vorschlag.
  await waitFor(() => expect(zusammenfuehrenVorschau).toHaveBeenCalledWith("welt00001", { bleibt: "anna00002", weg: "anna00001", wahl: {} }));
  const status = within(await screen.findByRole("group", { name: "Status" }));
  expect(screen.getByText("„Anna“ ist geheimer.")).toBeTruthy();
  expect(within(screen.getByRole("group", { name: "Zeit" })).getAllByRole("radio").length, "Geheimes lässt sich nicht übernehmen").toBe(1);
  expect(fuehreZusammen).not.toHaveBeenCalled();
  await fireEvent.click(status.getByRole("radio", { name: "tot" }));
  await fireEvent.click(screen.getByRole("button", { name: "Zusammenführen" }));
  await waitFor(() => expect(fuehreZusammen).toHaveBeenCalledWith("welt00001", { bleibt: "anna00002", weg: "anna00001", wahl: { "feld:status": "weg", "feld:volk": "beide", zeit: "bleibt" } }));
  await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
  await z.verlauf.zurueck();
  expect(nimmZusammenfuehrenZurueck).toHaveBeenCalledWith(4);
});

it("zeigt ein Hindernis statt des Knopfs", async () => {
  const v = await vi.mocked(zusammenfuehrenVorschau)("", {} as never);
  vi.mocked(zusammenfuehrenVorschau).mockResolvedValue({ ...v, hindernis: "Beide sind ein Stammbaum." });
  render(MitKomponente, { zustand: new Zustand(), komponente: Doppelseite, eigenschaften: { bereich: "welt00001" } } as never);
  await fireEvent.click(await screen.findByRole("button", { name: /vergleichen$/ }));
  expect(await screen.findByText("Beide sind ein Stammbaum.")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Zusammenführen" })).toBeNull();
});

it("legt doppelte Bilder erst auf Knopfdruck in den Papierkorb und holt sie zurück", async () => {
  vi.mocked(ladeBilddoppel).mockResolvedValue([{ bild: "a-2.png", bleibt: "a.png", vorschau: "C:/a.png", groesse: 3e6 }, { bild: "b-2.png", bleibt: "b.png", vorschau: "C:/b.png", groesse: 2e6 }]);
  vi.mocked(raeumeBilddoppel).mockResolvedValue(["korb1", 2]);
  const z = new Zustand();
  render(MitKomponente, { zustand: z, komponente: Doppelseite, eigenschaften: { bereich: "welt00001" } } as never);
  await fireEvent.click(await screen.findByRole("button", { name: "Doppelte Bilder suchen" }));
  expect(await screen.findByText("bleibt: a.png")).toBeTruthy();
  expect(screen.getByText(/zusammen 5 MB/)).toBeTruthy();
  expect(raeumeBilddoppel).not.toHaveBeenCalled();
  await fireEvent.click(screen.getByRole("button", { name: "2 doppelte Bilder in den Papierkorb" }));
  await waitFor(() => expect(raeumeBilddoppel).toHaveBeenCalledWith("welt00001", ["a-2.png", "b-2.png"]));
  await waitFor(() => expect(z.verlauf.naechsterZurueck).toBeTruthy());
  await z.verlauf.zurueck();
  expect(holeAusPapierkorb).toHaveBeenCalledWith("korb1");
});
