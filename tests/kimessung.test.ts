// 0.5.0, Schritt 3: Ein bezahlter Messbericht, der sich nicht speichern
// lässt. Dass er so lange wartet, prüfen die Rust-Tests. Alles ist erfunden.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  brichKiauftragAb: vi.fn(),
  messeKi: vi.fn(),
  ladeKimessstand: vi.fn(),
}));

import Messung from "../src/ansichten/ki/Messung.svelte";
import * as kern from "../src/lib/kern";
import type { Kiauftragsnachricht, Kimessergebnis } from "../src/lib/kern";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const D = 1_000_000_000;
const horcher = new Set<(n: kern.Nachricht<unknown>) => void>();
const sage = (n: Partial<Kiauftragsnachricht>) => horcher.forEach((h) => h({ von: "app", inhalt: { id: "messung", bereich: "", art: null, fertig: 5, gesamt: 5, ...n } }));
const bericht = (mehr: Partial<Kimessergebnis> = {}): Kimessergebnis => ({
  format: 5, wann: "2026-12-22T18:00:00Z", modelle: ["claude-sonnet-5-6"], vollstaendig: true, treffer: [1, 2, 3, 4, 5, 6, 7, 8], verfehlt: [9, 10], verfehlt_titel: ["Grube", "Brücke"],
  fehlalarme: [], fehlalarme_mehrfach: 0, unklar: 0, hinweise: 0, verworfen: 0, viele_stellen: [],
  auftraege: [], kosten: D / 4, k8: true, k22: true, k16: "selbst_lesen", aufgegeben: false, ...mehr,
});
const vorschau: kern.Kimessvorschau = { anbieter: "Claude", modell: "claude-sonnet-5-6", auftraege: 5, artikel: 40, mit_geheimem: 4, hoechstens: D / 2, erster_hoechstens: D / 10, einzeln: [], abdruck: "mess" };
const WARTET = /Der Bericht ist bezahlt und wartet im Speicher\./;
const WEG = "Der Bericht ließ sich nicht speichern. Er ist weg, sobald du die Seite verlässt oder neu misst.";

const knopf = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });
let fertig: (b: Kimessergebnis) => void;
/** Öffnet die Seite, auf Wunsch mit einer Messung, die gleich losgeht. */
async function seite(misst = true) {
  const z = new Zustand();
  z.rolle = "admin";
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  const { unmount } = render(MitKomponente, { zustand: z, komponente: Messung, eigenschaften: { schluessel: true } });
  if (misst) {
    await screen.findByTestId("messung-vorschau");
    await fireEvent.click(knopf("Messung starten"));
  }
  return { z, unmount };
}

beforeEach(() => {
  vi.clearAllMocks();
  horcher.clear();
  vi.mocked(kern.hoere).mockImplementation((async (_: string, wenn: (n: kern.Nachricht<unknown>) => void) => {
    horcher.add(wenn);
    return () => horcher.delete(wenn);
  }) as unknown as typeof kern.hoere);
  vi.mocked(kern.brichKiauftragAb).mockResolvedValue(undefined);
  vi.mocked(kern.messeKi).mockReturnValue(new Promise((r) => (fertig = r)));
  vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 3 * D, vorschau, berichte: [] });
});

describe("Ein Messbericht, der sich nicht speichern lässt", () => {
  it("sagt es, wartet und lässt sich erst nach einer Rückfrage aufgeben", async () => {
    await seite();
    sage({ stufe: "unterwegs", fertig: 4 });
    await screen.findByText(/4 von 5/);
    expect(screen.queryByText(WARTET)).toBeNull();
    // Die offene Frage galt dem Auftrag und passt nicht mehr.
    await fireEvent.click(knopf("Abbrechen"));
    knopf("Trotzdem abbrechen");
    sage({ stufe: "wartet_auf_platte" });
    await screen.findByText(WARTET);
    expect(screen.queryByRole("button", { name: "Trotzdem abbrechen" })).toBeNull();
    expect(knopf("Messung starten").disabled, "gemessen wird nicht mehr").toBe(true);

    await fireEvent.click(knopf("Aufgeben"));
    screen.getByText("Er ist bezahlt und noch nirgends gespeichert. Gibst du ihn auf, ist er weg.");
    await fireEvent.click(knopf("Weiter versuchen"));
    expect(kern.brichKiauftragAb).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Aufgeben"));
    await fireEvent.click(knopf("Aufgeben"));
    expect(kern.brichKiauftragAb).toHaveBeenCalledExactlyOnceWith("messung");
    expect(knopf("Wird aufgegeben …").disabled).toBe(true);

    fertig(bericht({ aufgegeben: true }));
    await screen.findByText(WEG);
    screen.getByText(/^K8 bestanden, K22 bestanden, K16 liest du selbst: 8 von 10 gefunden/);
  });

  it("warnt nicht, wenn es doch noch klappt", async () => {
    await seite();
    sage({ stufe: "wartet_auf_platte" });
    await screen.findByText(WARTET);
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 2 * D, vorschau, berichte: [bericht()] });
    fertig(bericht());
    await screen.findByText(/^K8 bestanden, K22 bestanden, K16 liest du selbst: 8 von 10 gefunden/);
    expect(screen.queryByText(WARTET)).toBeNull();
    expect(screen.queryByText(WEG)).toBeNull();
  });

  it("lässt sich auch nach einem Abbruch der Messung aufgeben", async () => {
    await seite();
    sage({ stufe: "unterwegs", fertig: 2 });
    await screen.findByText(/2 von 5/);
    await fireEvent.click(knopf("Abbrechen"));
    await fireEvent.click(knopf("Trotzdem abbrechen"));
    expect(knopf("Wird abgebrochen …").disabled).toBe(true);
    sage({ stufe: "wartet_auf_platte", fertig: 2 });
    await fireEvent.click(await screen.findByRole("button", { name: "Aufgeben" }));
    await fireEvent.click(knopf("Aufgeben"));
    expect(kern.brichKiauftragAb).toHaveBeenCalledTimes(2);
  });

  it("ist auch auf der wieder geöffneten Seite zu erkennen", async () => {
    vi.mocked(kern.ladeKimessstand).mockResolvedValue({ frei: 3 * D, stufe: "wartet_auf_platte", vorschau: null, berichte: [] });
    await seite(false);
    await screen.findByText(WARTET);
    knopf("Aufgeben");
  });

  it("meldet sich auf einer anderen Seite", async () => {
    const { z, unmount } = await seite();
    unmount();
    sage({ stufe: "wartet_auf_platte" });
    expect([z.notizArt, z.notiz]).toEqual(["fehler", "Der Messbericht lässt sich gerade nicht speichern."]);
    z.notizZiel!.tu();
    expect(z.einstellungenZiel).toBe("messung");
  });

  it.each([
    [{}, [], "Die Messung ist fertig: 8 von 10 gefunden. Der Bericht ließ sich nicht speichern."],
    [{ vollstaendig: false }, ["abgebrochen"], "Die Messung ist abgebrochen. Der Bericht ließ sich nicht speichern."],
    [{ vollstaendig: false, grund: "Claude ist gerade überlastet." }, ["gescheitert"], "Die Messung ist unvollständig. Claude ist gerade überlastet. Der Bericht ließ sich nicht speichern."],
  ] as const)("verspricht dort nichts, was es nicht gibt (%#)", async (mehr, stufen, text) => {
    const { z, unmount } = await seite();
    unmount();
    for (const stufe of stufen) sage({ stufe });
    fertig(bericht({ ...mehr, aufgegeben: true }));
    await waitFor(() => expect([z.notizArt, z.notiz]).toEqual(["fehler", text]));
    expect(z.notizZiel, "auf der Seite steht er nicht").toBeNull();
  });

  it("hält ein Aufgeben nicht für den Abbruch der Messung", async () => {
    const { z, unmount } = await seite();
    sage({ stufe: "wartet_auf_platte", fertig: 2 });
    await fireEvent.click(await screen.findByRole("button", { name: "Aufgeben" }));
    await fireEvent.click(knopf("Aufgeben"));
    unmount();
    fertig(bericht({ vollstaendig: false, grund: "Claude ist gerade überlastet.", aufgegeben: true }));
    await waitFor(() => expect(z.notiz).toBe("Die Messung ist unvollständig. Claude ist gerade überlastet. Der Bericht ließ sich nicht speichern."));
  });
});
