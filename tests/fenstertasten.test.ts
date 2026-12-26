// Fenster über der Seite (0.4.9): Tab bleibt darin, Esc schließt nur das
// oberste, und was schon eingegeben ist, geht nicht ohne Nachfrage verloren.
// Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick, type Component } from "svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  dateiUrl: (pfad: string) => `medien://${pfad}`,
  ladeWikiuebersicht: vi.fn(async () => ({ kategorien: [], ohne_kategorie: 0, gesamt: 0, staende: [], unlesbar: 0, kalender: [], standardkalender: null })),
  ladeLebendeListe: vi.fn(async () => ({ abfrage: {}, beschreibung: "", spalten: [], zeilen: [], namen: {} })),
  ladeFeedbackausgang: vi.fn(async () => ({ wartend: 0 })),
  verwirfFeedbackentwurf: vi.fn(async () => {}),
  ladePostfach: vi.fn(async () => ({ feedback: [], notizen: [], kommentare: [], boegen: [] })),
  ladeOffeneTausche: vi.fn(async () => [{ id: "t1", verdraengt: 2, ausstehend: 1, fortsetzbar: true }]),
  loeseTausch: vi.fn(async () => []),
  ladeEinrichtung: vi.fn(async () => ({ stand: { offen: null, stufe: null, katalog: 0 }, anpassung: {} })),
  merkeEinrichtung: vi.fn(async () => {}),
  ladeKonten: vi.fn(async () => ({ konten: [], gruppen: [] })),
}));

import Bildansicht from "../src/ansichten/Bildansicht.svelte";
import FeedbackFenster from "../src/ansichten/FeedbackFenster.svelte";
import Listenformular from "../src/ansichten/Listenformular.svelte";
import Rueckfrage from "../src/ansichten/Rueckfrage.svelte";
import StammbaumAnlegen from "../src/ansichten/StammbaumAnlegen.svelte";
import TauschMeldung from "../src/ansichten/TauschMeldung.svelte";
import Freigabewahl from "../src/design/Freigabewahl.svelte";
import { dialogfokus } from "../src/design/dialogfokus";
import { freigabeliste } from "../src/lib/freigaben.svelte";
import { verwirfFeedbackentwurf } from "../src/lib/kern";
import Einrichtung from "../src/rahmen/Einrichtung.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const zeige = (komponente: Component<any>, eigenschaften: Record<string, unknown> = {}, zustand = new Zustand()) => render(MitKomponente, { zustand, komponente, eigenschaften });
const taste = (key: string, mehr: object = {}) => fireEvent.keyDown(document.activeElement ?? document.body, { key, ...mehr });
/** Tab und Umschalt+Tab am Rand und nach einem Klick daneben bleiben im Fenster. */
async function tabBleibt(fenster: HTMLElement) {
  await waitFor(() => expect(fenster.contains(document.activeElement)).toBe(true));
  const alle = [...fenster.querySelectorAll<HTMLElement>("button:not(:disabled), input:not(:disabled), select, textarea")].filter((e) => !e.closest("[hidden]"));
  for (const shiftKey of [false, true]) {
    (document.activeElement as HTMLElement).blur();
    await taste("Tab", { shiftKey });
    expect(fenster.contains(document.activeElement), `Tab von draußen, Umschalt ${shiftKey}`).toBe(true);
  }
  if (alle.length < 2) return;
  for (const [rand, shiftKey] of [[alle.at(-1)!, false], [alle[0], true]] as const) {
    rand.focus();
    await taste("Tab", { shiftKey });
    expect(document.activeElement, `vom Rand weiter, Umschalt ${shiftKey}`).not.toBe(rand);
    expect(fenster.contains(document.activeElement)).toBe(true);
  }
}
const frage = () => screen.queryByRole("alertdialog", { name: "Eingaben verwerfen?" });

beforeEach(() => {
  document.body.innerHTML = "";
  vi.clearAllMocks();
});

describe("Fenster mit Eingaben", () => {
  const faelle: { name: string; komponente: Component<any>; eigenschaften: Record<string, unknown>; zu: string; fenster: string; feld: string; wert: string }[] = [
    { name: "Neue Liste", komponente: Listenformular, eigenschaften: { bereich: "welt", titel: "Neue Liste", name: "" }, zu: "onabbrechen", fenster: "Neue Liste", feld: "Name der Liste", wert: "Zwerge" },
    { name: "Neuer Stammbaum", komponente: StammbaumAnlegen, eigenschaften: { bereich: "welt", vorschlag: "Stammbaum Anna" }, zu: "onabbrechen", fenster: "Neuer Stammbaum", feld: "Titel", wert: "Haus Anna" },
    { name: "Feedback", komponente: FeedbackFenster, eigenschaften: { seite: "Start", version: "0" }, zu: "onschliessen", fenster: "Feedback an die Spielleitung", feld: "Was ist dir aufgefallen?", wert: "Es klemmt." },
  ];
  for (const f of faelle) {
    it(`${f.name}: Tab bleibt darin, Esc schließt, und Getipptes geht nur nach Nachfrage verloren`, async () => {
      const zu = vi.fn();
      zeige(f.komponente, { ...f.eigenschaften, [f.zu]: zu, onfertig: vi.fn() });
      const fenster = screen.getByRole("dialog", { name: f.fenster });
      const feld = within(fenster).getByLabelText(f.feld) as HTMLInputElement;
      await waitFor(() => expect(fenster.contains(document.activeElement)).toBe(true));
      await tabBleibt(fenster);
      // Unberührt schließt Esc gleich, auch nach einem Klick daneben.
      (document.activeElement as HTMLElement).blur();
      await taste("Escape");
      expect(zu).toHaveBeenCalledTimes(1);

      await fireEvent.input(feld, { target: { value: f.wert } });
      await taste("Escape");
      expect(zu, "erst fragen").toHaveBeenCalledTimes(1);
      await tabBleibt(frage()!);
      // Esc schließt nur die Frage, das Getippte bleibt.
      await taste("Escape");
      expect(frage()).toBeNull();
      expect(zu).toHaveBeenCalledTimes(1);
      expect(feld.value).toBe(f.wert);
      await waitFor(() => expect(fenster.contains(document.activeElement)).toBe(true));

      await fireEvent.click(within(fenster).getByRole("button", { name: "Abbrechen" }));
      await fireEvent.click(within(frage()!).getByRole("button", { name: "Weiter bearbeiten" }));
      expect(zu).toHaveBeenCalledTimes(1);
      await taste("Escape");
      await fireEvent.click(within(frage()!).getByRole("button", { name: "Verwerfen" }));
      expect(zu).toHaveBeenCalledTimes(2);
    });
  }

  it("Feedback räumt seinen Entwurf erst weg, wenn es wirklich schließt", async () => {
    zeige(FeedbackFenster, { seite: "Start", version: "0", onschliessen: vi.fn() });
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: "Text" } });
    await taste("Escape");
    expect(verwirfFeedbackentwurf).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Verwerfen" }));
    expect(verwirfFeedbackentwurf).toHaveBeenCalledTimes(1);
  });
});

describe("Übrige Fenster", () => {
  it("großes Bild: Tab bleibt darin, Esc schließt", async () => {
    const onschliessen = vi.fn();
    zeige(Bildansicht, { bereich: "welt", pfad: "a.png", titel: "Anna", onschliessen });
    await tabBleibt(screen.getByRole("dialog", { name: "Bild: Anna" }));
    await taste("Escape");
    expect(onschliessen).toHaveBeenCalledTimes(1);
  });

  it("unvollständiger Tausch: Hier muss gewählt werden, erst das Ergebnis schließt mit Esc", async () => {
    render(TauschMeldung);
    const fenster = await screen.findByTestId("tausch-meldung");
    await tabBleibt(fenster);
    await taste("Escape");
    expect(screen.getByTestId("tausch-meldung")).toBeTruthy();
    await fireEvent.click(within(fenster).getByRole("button", { name: "Zu Ende führen" }));
    await tabBleibt(await screen.findByRole("dialog", { name: "Tausch erledigt" }));
    await taste("Escape");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("Einrichtung: Esc fragt erst, und beim Aufnehmen einer Taste ruht sie", async () => {
    const z = new Zustand();
    z.einrichtung = true;
    zeige(Einrichtung, {}, z);
    const fenster = await screen.findByRole("dialog");
    await within(fenster).findByRole("button", { name: "Schließen" });
    await tabBleibt(fenster);
    z.nimmtTasteAuf = true;
    await tick();
    await taste("Escape");
    expect(screen.queryByText("Einrichtung abbrechen?")).toBeNull();
    z.nimmtTasteAuf = false;
    await tick();
    await taste("Escape");
    expect(screen.getByText("Einrichtung abbrechen?")).toBeTruthy();
    expect(z.einrichtung).toBe(true);
    await taste("Escape");
    expect(screen.queryByText("Einrichtung abbrechen?")).toBeNull();
  });

  it("von zwei Fenstern übereinander nimmt nur das oberste die Tasten", async () => {
    const unten = vi.fn();
    const oben = vi.fn();
    zeige(Rueckfrage, { titel: "Unten", text: "u", knopf: "Ja", onja: vi.fn(), onnein: unten });
    const zweites = zeige(Rueckfrage, { titel: "Oben", text: "o", knopf: "Ja", onja: vi.fn(), onnein: oben });
    await tabBleibt(screen.getByRole("alertdialog", { name: "Oben" }));
    await taste("Escape");
    expect([oben.mock.calls.length, unten.mock.calls.length]).toEqual([1, 0]);
    zweites.unmount();
    await tabBleibt(screen.getByRole("alertdialog", { name: "Unten" }));
    await taste("Escape");
    expect(unten).toHaveBeenCalledTimes(1);
  });

  it("eine aufgeklappte Freigabeliste schließt sich vor dem Fenster darum", async () => {
    freigabeliste.geladen = true;
    freigabeliste.spieler = [{ art: "spieler", kennung: "s1", name: "Bena" }];
    const zu = vi.fn();
    const fenster = document.body.appendChild(document.createElement("div"));
    const aktion = dialogfokus(fenster, zu);
    render(MitKomponente, { target: fenster, props: { zustand: new Zustand(), komponente: Freigabewahl, eigenschaften: { geheim: true } } });
    const griff = screen.getByRole("button", { name: /Freigeben/ });
    await fireEvent.click(griff);
    screen.getByRole("checkbox", { name: "Bena" }).focus();
    await taste("Escape");
    expect(screen.queryByRole("group")).toBeNull();
    expect(zu).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(griff);
    await taste("Escape");
    expect(zu).toHaveBeenCalledTimes(1);
    aktion.destroy();
  });

  it("jedes Fenster, das die Seite sperrt, nutzt dialogfokus", () => {
    const quellen = import.meta.glob("../src/**/*.svelte", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
    const ohne = Object.entries(quellen)
      .filter(([, text]) => /aria-modal=|<dialog\b/.test(text.replace(/<script[\s\S]*?<\/script>/g, "")) && !text.includes("use:dialogfokus"))
      .map(([datei]) => datei);
    expect(ohne).toEqual([]);
  });
});
