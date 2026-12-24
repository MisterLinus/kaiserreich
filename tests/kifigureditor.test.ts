// 0.5.0, Schritt 7: Die Figur eines Profils bearbeiten. Dass nichts davon an
// Claude oder zu den Spielern geht, prüfen die Rust-Tests. Alles ist erfunden.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(),
  dateiUrl: vi.fn(),
  ladeKistand: vi.fn(),
  ladeKiprofile: vi.fn(),
  speichereKiprofil: vi.fn(),
  entferneKiprofil: vi.fn(),
  ladeKivorlagen: vi.fn(),
  waehleKifigurbild: vi.fn(),
  entferneKifigurbild: vi.fn(),
  waehleKifigurdatei: vi.fn(),
  liesKifigurEin: vi.fn(),
  ladeKiakte: vi.fn(),
  ladeKiuebersicht: vi.fn(),
}));

import * as kern from "../src/lib/kern";
import type { Kifigur, Kiprofilanzeige } from "../src/lib/kern";
import { ungespeichert } from "../src/lib/ungespeichert.svelte";
import { artikelseite, kiseite } from "../src/lib/wiki.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import Seite from "../src/seiten/Seite.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const B = "bereich1";
const NEUTRAL: Kifigur = {
  name: "", portraet: null, hintergrund: null, farbe: null, emblem: "feder", persoenlichkeit: "", sprachstil: "", begruessungen: ["Was soll ich prüfen?"], reaktionen: {}, ausfuehrlichkeit: "normal", tonfall: "sachlich",
};
const lektor = (figur: Partial<Kifigur> = {}, mehr: Partial<Kiprofilanzeige> = {}): Kiprofilanzeige => ({
  profil: { format: 1, id: "wiki-lektor", name: "Wiki-Lektor", beschreibung: "", funktionen: ["widerspruch", "eigener"], modell: "claude-sonnet-5-6", verwandte: 15, figur: { ...NEUTRAL, ...figur } },
  standard: true, geaendert: false, portraet_pfad: null, hintergrund_pfad: null, ...mehr,
});
const mitBild = (name = "bild00000001.png") => lektor({ portraet: name }, { geaendert: true, portraet_pfad: `C:/ki/${name}` });

const knopf = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const feld = (name: string | RegExp) => screen.getByRole<HTMLInputElement>("textbox", { name });
const schreibe = (name: string | RegExp, value: string) => fireEvent.input(feld(name), { target: { value } });
const waehle = (name: string, value: string) => fireEvent.change(screen.getByRole("combobox", { name }), { target: { value } });
const farbe = () => screen.getByLabelText<HTMLInputElement>("Farbe");
const vorschau = () => screen.getByTestId("figurvorschau");
const liefere = (...profile: Kiprofilanzeige[]) => vi.mocked(kern.ladeKiprofile).mockResolvedValue({ profile, unlesbar: [] });
const zuletzt = () => vi.mocked(kern.speichereKiprofil).mock.lastCall![0];

async function zeigeSeite(unter?: string) {
  const z = new Zustand();
  z.rolle = "admin" as Zustand["rolle"];
  z.ansicht = "arbeit";
  z.info = { ki: true } as Zustand["info"];
  const seite = kiseite(B, unter);
  z.flaeche.zeige(seite);
  // In einem echten Tab, damit die Seite merkt, wann er vorn ist.
  const tab = z.flaeche.aktiverTab().nr;
  return { z, tab, ...render(MitKomponente, { zustand: z, komponente: Seite, eigenschaften: { seite, tab } }) };
}
async function zeige() {
  const r = await zeigeSeite("profil-wiki-lektor");
  await screen.findByRole("heading", { name: "Figur" });
  return r;
}

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(kern.dateiUrl).mockImplementation((pfad) => `bild:${pfad}`);
  vi.mocked(kern.hoere).mockResolvedValue((() => {}) as never);
  vi.mocked(kern.ladeKistand).mockResolvedValue({ modelle: [{ id: "claude-sonnet-5-6", name: "Sonnet 5.6" }] } as unknown as kern.Kistand);
  vi.mocked(kern.ladeKivorlagen).mockResolvedValue({ vorlagen: [], unlesbar: [] });
  // Wie im Kern: Was gespeichert ist, liefert die nächste Liste.
  vi.mocked(kern.speichereKiprofil).mockImplementation(async (profil) => {
    const neu = { ...lektor(), geaendert: true, profil };
    liefere(neu);
    return neu;
  });
  liefere(lektor());
});

describe("Figur bearbeiten", () => {
  it("sagt, was Claude davon bekommt, und zeigt ohne eigenen Namen den des Profils", async () => {
    await zeige();
    screen.getByText("Die Figur ändert nur, wie die App mit dir spricht. In einen Auftrag geht nichts davon, und keine Prüfung hängt daran. Schreibt Claude die Reaktionen, bekommt Claude nach dem fertigen Bericht Name, Beschreibung und Beispiele der Figur.");
    within(vorschau()).getByText("Wiki-Lektor");
    within(vorschau()).getByText("Was soll ich prüfen?");
    expect(vorschau().querySelector("[data-emblem=feder]")).not.toBeNull();
    expect(knopf("Figur speichern").disabled).toBe(true);
    expect(ungespeichert.offen()).toEqual([]);
  });

  it("speichert Name, Emblem, Farbe, Tonfall und Sätze und lässt den Rest, wie er ist", async () => {
    const fremd = lektor({ portraet: "bild00000001.png", stimme: "tief" } as Partial<Kifigur>, { portraet_pfad: "C:/ki/bild00000001.png" });
    liefere(fremd);
    const { z } = await zeige();
    await schreibe("Name der Figur", "  Frau Tinte ");
    await fireEvent.click(screen.getByRole("radio", { name: "Buch" }));
    await fireEvent.input(farbe(), { target: { value: "#aa3355" } });
    await waehle("Tonfall", "herzlich");
    await waehle("Wie viel sie sagt", "ausfuehrlich");
    await schreibe(/^Begrüßungen/, "Guten Tag!\n\n  Womit fangen wir an? \n");
    await schreibe("Bericht fertig", " {anzahl} Funde zu {artikel}. ");
    await schreibe("Nichts gefunden", "   ");
    await schreibe("Persönlichkeit", "Streng.");
    within(vorschau()).getByText("Frau Tinte");
    within(vorschau()).getByText("Guten Tag!");
    expect(vorschau().style.getPropertyValue("--profilfarbe")).toBe("#aa3355");
    expect(ungespeichert.offen().map((w) => w.name())).toEqual(["das Profil „Wiki-Lektor“"]);
    await fireEvent.click(knopf("Figur speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalledOnce());
    expect(zuletzt()).toEqual({
      ...fremd.profil,
      figur: {
        ...fremd.profil.figur, name: "Frau Tinte", emblem: "buch", farbe: "#aa3355", tonfall: "herzlich", ausfuehrlichkeit: "ausfuehrlich",
        begruessungen: ["Guten Tag!", "Womit fangen wir an?"], reaktionen: {}, sprueche: { fertig: ["{anzahl} Funde zu {artikel}."] }, persoenlichkeit: "Streng.",
      },
    });
    await waitFor(() => expect(z.notiz).toBe("Die Figur ist gespeichert."));
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole("heading", { name: "Figur" })));
    expect(ungespeichert.offen()).toEqual([]);
    expect(feld("Name der Figur").value).toBe("Frau Tinte");
    // Zurück zur Farbe der App.
    await fireEvent.click(knopf("Farbe der App nehmen"));
    await fireEvent.click(knopf("Figur speichern"));
    await waitFor(() => expect(zuletzt().figur.farbe).toBeNull());
  });

  it("behält Eingetipptes nach einem Fehler und verwirft es erst auf Knopfdruck", async () => {
    vi.mocked(kern.speichereKiprofil).mockRejectedValue("Die Platte ist voll.");
    await zeige();
    await schreibe("Name der Figur", "Frau Tinte");
    await fireEvent.click(knopf("Figur speichern"));
    await within(screen.getByRole("form", { name: "Figur bearbeiten" })).findByText(/Die Platte ist voll\./);
    expect(feld("Name der Figur").value).toBe("Frau Tinte");
    await fireEvent.click(knopf("Änderungen an der Figur verwerfen"));
    // Erst nach einer Rückfrage: Es können lange Texte sein.
    const dialog = () => within(screen.getByRole("alertdialog", { name: "Änderungen an der Figur verwerfen?" }));
    await fireEvent.click(dialog().getByRole("button", { name: "Abbrechen" }));
    expect(feld("Name der Figur").value).toBe("Frau Tinte");
    await fireEvent.click(knopf("Änderungen an der Figur verwerfen"));
    expect(feld("Name der Figur").value).toBe("Frau Tinte");
    await fireEvent.click(dialog().getByRole("button", { name: "Verwerfen" }));
    expect(screen.queryByRole("alertdialog")).toBeNull();
    expect(feld("Name der Figur").value).toBe("");
    expect(ungespeichert.offen()).toEqual([]);
    await schreibe(/^Begrüßungen/, Array(21).fill("Hallo").join("\n"));
    await fireEvent.click(knopf("Figur speichern"));
    await screen.findByText(/Mehr als 20 Sprüche gehen nicht\./);
    expect(kern.speichereKiprofil).toHaveBeenCalledOnce();
  });

  it("kennzeichnet das Farbfeld, solange die Farbe der App gilt, und rückt aufgeklappte Felder auseinander", async () => {
    await zeige();
    expect(farbe().classList.contains("app")).toBe(true);
    await fireEvent.input(farbe(), { target: { value: "#aa3355" } });
    expect(farbe().classList.contains("app")).toBe(false);
    screen.getByText(/im hellen und im dunklen Design zu sehen/);
    // Der Abstand steht am Kasten darin, am aufgeklappten „details“ wirkt er nicht.
    for (const name of ["Bericht fertig", "Persönlichkeit"]) expect(feld(name).closest("details > .innen"), name).not.toBeNull();
  });

  it("zeigt bei „Knapp“ keinen Satz", async () => {
    await zeige();
    await waehle("Wie viel sie sagt", "knapp");
    expect(within(vorschau()).queryByText("Was soll ich prüfen?")).toBeNull();
  });

  it("begrüßt in der Vorschau so wie in der Übersicht, ohne Zeilen mit Platzhalter", async () => {
    await zeige();
    await schreibe(/^Begrüßungen/, "Was ist mit {artikel}?\nWomit fangen wir an?");
    within(vorschau()).getByText("Womit fangen wir an?");
    expect(within(vorschau()).queryByText(/Was ist mit/)).toBeNull();
  });

  it("stellt Text der Figur nie als HTML dar", async () => {
    liefere(lektor({ name: "<img src=x>", begruessungen: ["<b>Hallo</b>"] }));
    await zeige();
    within(vorschau()).getByText("<b>Hallo</b>");
    expect(vorschau().querySelector("img, b")).toBeNull();
  });
});

describe("Bilder der Figur", () => {
  it("wählt und entfernt ein Porträt, und Angefangenes bleibt stehen", async () => {
    vi.mocked(kern.waehleKifigurbild).mockResolvedValueOnce(null).mockImplementation(async () => (liefere(mitBild()), mitBild()));
    await zeige();
    await schreibe("Name der Figur", "Frau Tinte");
    await schreibe("Name", "Mein Lektor");
    await fireEvent.click(knopf("Grundbild wählen …"));
    await waitFor(() => expect(knopf("Grundbild wählen …").disabled, "abgebrochen").toBe(false));
    expect(vorschau().querySelector("img")).toBeNull();
    await fireEvent.click(knopf("Grundbild wählen …"));
    await waitFor(() => expect(vorschau().querySelector("img")?.getAttribute("src")).toBe("bild:C:/ki/bild00000001.png"));
    expect(kern.waehleKifigurbild).toHaveBeenLastCalledWith("wiki-lektor", "portraet");
    expect([feld("Name der Figur").value, feld("Name").value]).toEqual(["Frau Tinte", "Mein Lektor"]);
    // Die Figur speichern schreibt nur sie, mit dem neuen Bild.
    await fireEvent.click(knopf("Figur speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalled());
    expect([zuletzt().name, zuletzt().figur.name, zuletzt().figur.portraet]).toEqual(["Wiki-Lektor", "Frau Tinte", "bild00000001.png"]);
    expect(feld("Name").value).toBe("Mein Lektor");
  });

  it("entfernt eines und setzt den Fokus auf „wählen“", async () => {
    liefere(mitBild());
    vi.mocked(kern.entferneKifigurbild).mockResolvedValue(lektor({}, { geaendert: true }));
    await zeige();
    await fireEvent.click(knopf("Grundbild entfernen"));
    await waitFor(() => expect(vorschau().querySelector("img")).toBeNull());
    expect(kern.entferneKifigurbild).toHaveBeenCalledExactlyOnceWith("wiki-lektor", "portraet");
    expect(screen.queryByRole("button", { name: "Grundbild entfernen" })).toBeNull();
    await waitFor(() => expect(document.activeElement).toBe(knopf("Grundbild wählen …")));
  });

  it("zeigt das Emblem und einen Hinweis, wenn sich ein Bild nicht laden lässt", async () => {
    const beide = { portraet: "bild00000001.png", hintergrund: "bild00000002.png" };
    liefere(lektor(beide, { portraet_pfad: "C:/ki/bild00000001.png", hintergrund_pfad: "C:/ki/bild00000002.png" }));
    const erste = await zeige();
    screen.getByText("Das Emblem steht nur da, wenn es kein Bild gibt.");
    expect(screen.queryByText(/lässt sich nicht zeigen/)).toBeNull();
    for (const b of [...vorschau().querySelectorAll("img")]) await fireEvent.error(b);
    expect(vorschau().querySelector("img")).toBeNull();
    expect(vorschau().querySelector("[data-emblem=feder]")).not.toBeNull();
    screen.getByText(/Das Grundbild lässt sich nicht zeigen\./);
    screen.getByText(/Der Hintergrund lässt sich nicht zeigen\./);
    expect(screen.queryByText(/Das Emblem steht nur da/)).toBeNull();
    erste.unmount();
    // Fehlt die Datei, liefert der Kern keinen Pfad. Entfernen geht trotzdem.
    liefere(lektor({ portraet: "bild00000001.png" }));
    await zeige();
    screen.getByText(/Das Grundbild lässt sich nicht zeigen\./);
    knopf("Grundbild entfernen");
    expect(screen.queryByRole("button", { name: "Hintergrund entfernen" })).toBeNull();
  });

  it("nennt einen Fehler bei den Bildern", async () => {
    vi.mocked(kern.waehleKifigurbild).mockRejectedValue("Dieses Bild kann die App nicht öffnen.");
    await zeige();
    await fireEvent.click(knopf("Hintergrund wählen …"));
    await within(screen.getByRole("region", { name: "Figur" })).findByText(/Dieses Bild kann die App nicht öffnen\./);
    expect(kern.waehleKifigurbild).toHaveBeenCalledWith("wiki-lektor", "hintergrund");
  });
});

describe("Zwei Fenster mit demselben Profil", () => {
  const nebenan = () => {
    const neu = lektor({ farbe: "#112233", reaktionen: { fertig: "Von nebenan." } }, { geaendert: true });
    Object.assign(neu.profil, { modell: "claude-haiku-5-5", verwandte: 3 });
    liefere(neu);
  };
  const gespeichert = () => {
    const { name, modell, verwandte, figur: f } = zuletzt();
    return [name, modell, verwandte, f.name, f.farbe, Object.keys(f.reaktionen).length ? f.reaktionen : f.sprueche];
  };

  it("„Figur speichern“ schreibt nur, was hier geändert ist", async () => {
    await zeige();
    await schreibe("Name der Figur", "Frau Tinte");
    await schreibe("Nichts gefunden", "Nichts dabei.");
    nebenan();
    await fireEvent.click(knopf("Figur speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalledOnce());
    expect(gespeichert()).toEqual(["Wiki-Lektor", "claude-haiku-5-5", 3, "Frau Tinte", "#112233", { fertig: ["Von nebenan."], nichts_gefunden: ["Nichts dabei."] }]);
    await waitFor(() => expect(farbe().value).toBe("#112233"));
  });

  it("„Speichern“ der Einstellungen auch", async () => {
    await zeige();
    await schreibe("Name", "Mein Lektor");
    nebenan();
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalledOnce());
    expect(gespeichert()).toEqual(["Mein Lektor", "claude-haiku-5-5", 3, "", "#112233", { fertig: "Von nebenan." }]);
  });

  it("zeigt nach dem Zurückkommen das Fremde neben dem Angefangenen", async () => {
    const { z, tab } = await zeige();
    await schreibe("Name der Figur", "Frau Tinte");
    await schreibe("Name", "Mein Lektor");
    z.flaeche.oeffne(artikelseite(B, "muehle0001"));
    await tick();
    nebenan();
    z.flaeche.waehle(0, tab);
    await waitFor(() => expect(farbe().value).toBe("#112233"));
    expect([feld("Name der Figur").value, feld("Name").value, feld("Bericht fertig").value]).toEqual(["Frau Tinte", "Mein Lektor", "Von nebenan."]);
    await fireEvent.click(knopf("Figur speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalledOnce());
    expect(gespeichert()).toEqual(["Wiki-Lektor", "claude-haiku-5-5", 3, "Frau Tinte", "#112233", { fertig: ["Von nebenan."] }]);
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(gespeichert().slice(0, 4)).toEqual(["Mein Lektor", "claude-haiku-5-5", 3, "Frau Tinte"]));
  });

  it("legt ein nebenan gelöschtes nicht still wieder an", async () => {
    await zeige();
    await schreibe("Name der Figur", "Frau Tinte");
    liefere();
    await fireEvent.click(knopf("Figur speichern"));
    await screen.findByText(/Dieses Profil gibt es nicht \(mehr\)\./);
    expect(kern.speichereKiprofil).not.toHaveBeenCalled();
    expect(feld("Name der Figur").value).toBe("Frau Tinte");
  });
});

describe("Figur und Einstellungen nebeneinander", () => {
  it("bringt „Auf Standard zurücksetzen“ die neutrale Figur zurück, auch bei Angefangenem", async () => {
    liefere({ ...mitBild(), profil: { ...mitBild().profil, figur: { ...NEUTRAL, name: "Frau Tinte", portraet: "bild00000001.png" } } });
    vi.mocked(kern.entferneKiprofil).mockResolvedValue({ profile: [lektor()], unlesbar: [] });
    await zeige();
    await schreibe("Name der Figur", "Halb fertig");
    await fireEvent.click(knopf("Auf Standard zurücksetzen"));
    within(screen.getByRole("alertdialog")).getByText(/samt Figur .* Die Bilder der Figur löscht die App mit\./);
    await fireEvent.click(knopf("Zurücksetzen"));
    await waitFor(() => expect(feld("Name der Figur").value).toBe(""));
    expect(vorschau().querySelector("img")).toBeNull();
    expect(ungespeichert.offen()).toEqual([]);
  });

  it("sichert vor dem Schließen beides", async () => {
    await zeige();
    await schreibe("Name", "Mein Lektor");
    await schreibe("Name der Figur", "Frau Tinte");
    const [w] = ungespeichert.offen();
    expect(await w.sichere()).toBe(true);
    expect([zuletzt().name, zuletzt().figur.name]).toEqual(["Mein Lektor", "Frau Tinte"]);
    expect(ungespeichert.offen()).toEqual([]);
  });

  it("nimmt beim Speichern der Einstellungen die Figur, die inzwischen ein anderes Fenster speicherte", async () => {
    const { z, tab } = await zeige();
    await schreibe("Name", "Mein Lektor");
    z.flaeche.oeffne(artikelseite(B, "muehle0001"));
    await tick();
    liefere(lektor({ name: "Von nebenan" }, { geaendert: true }));
    z.flaeche.waehle(0, tab);
    await waitFor(() => expect(feld("Name der Figur").value).toBe("Von nebenan"));
    expect(feld("Name").value).toBe("Mein Lektor");
    await fireEvent.click(knopf("Speichern"));
    await waitFor(() => expect(kern.speichereKiprofil).toHaveBeenCalled());
    expect([zuletzt().name, zuletzt().figur.name]).toEqual(["Mein Lektor", "Von nebenan"]);
  });
});

it("reicht vom Bearbeiten bis in Übersicht und Bericht, und „Auf Standard zurücksetzen“ nimmt es dort wieder weg", async () => {
  // Der Kern, kurz nachgestellt: Was gespeichert ist, liefert die nächste Liste.
  let stand = lektor();
  vi.mocked(kern.ladeKiprofile).mockImplementation(async () => ({ profile: [stand], unlesbar: [] }));
  vi.mocked(kern.speichereKiprofil).mockImplementation(async (profil) => (stand = { ...stand, geaendert: true, profil }));
  vi.mocked(kern.entferneKiprofil).mockImplementation(async () => ({ profile: [(stand = lektor())], unlesbar: [] }));
  vi.mocked(kern.waehleKifigurbild).mockImplementation(async () => {
    const [portraet, hintergrund] = ["bild00000001.png", null];
    return (stand = { ...stand, geaendert: true, portraet_pfad: `C:/ki/${portraet}`, profil: { ...stand.profil, figur: { ...stand.profil.figur, portraet, hintergrund } } });
  });
  vi.mocked(kern.ladeKiuebersicht).mockResolvedValue({ profile: [], modelle: [], verbraucht: 0, reserviert: 0, frei: 1, offen: 0, berichte: { anzahl: 0, bytes: 0, unlesbar: 0 } });
  vi.mocked(kern.ladeKiakte).mockResolvedValue({
    akte: {
      id: "akte00001", wunsch: { bereich: B, art: "widerspruch", profil: "wiki-lektor", artikel: "muehle0001" }, profil_name: "Wiki-Lektor", anbieter: "Claude", modell: "claude-sonnet-5-6", blick: "alles",
      begonnen: "2026-12-23T08:00:00Z", beendet: "2026-12-23T08:01:00Z", stand: "fertig", meldung: null, fehler: null, hoechstens: 200_000_000, kosten: 100_000_000, uebertragen: "gesendet",
      artikel: [{ kennung: "muehle0001", titel: "Mühle", grund: "geprueft", geheim: false, fassung: "a" }], ausgelassen: [], entscheidungen: [],
      bericht: { modell: "claude-sonnet-5-6", zusammenfassung: "", funde: [], vorschlaege: [], bilder: [], bauauftrag: null, verworfen: { stellen: 0, funde: 0, vorschlaege: 0 } },
    },
    unterbrochen: false, lagen: [],
  });

  let seite = await zeige();
  await fireEvent.click(knopf("Grundbild wählen …"));
  await waitFor(() => expect(vorschau().querySelector("img")).not.toBeNull());
  await schreibe("Name der Figur", "Frau Tinte");
  await fireEvent.input(farbe(), { target: { value: "#aa3355" } });
  await schreibe(/^Begrüßungen/, "Womit fangen wir an?");
  await schreibe("Nichts gefunden", "In „{artikel}“ fiel mir nichts auf.");
  await fireEvent.click(knopf("Figur speichern"));
  await waitFor(() => expect(stand.profil.figur.name).toBe("Frau Tinte"));
  seite.unmount();

  const zeile = async () => (await screen.findByRole("link", { name: "Wiki-Lektor" })).closest("li")!;
  seite = await zeigeSeite();
  expect((await zeile()).textContent).toMatch(/Frau Tinte:\s*„Womit fangen wir an\?“/);
  expect((await zeile()).querySelector("img")?.getAttribute("src")).toBe("bild:C:/ki/bild00000001.png");
  seite.unmount();
  seite = await zeigeSeite("bericht-akte00001");
  await screen.findByText("In „Mühle“ fiel mir nichts auf.");
  expect(seite.container.querySelector<HTMLElement>(".figur")!.style.getPropertyValue("--profilfarbe")).toBe("#aa3355");
  screen.getByText("Claude hat nichts gefunden. Das heißt nicht, dass alles stimmt.");
  seite.unmount();

  seite = await zeige();
  await fireEvent.click(knopf("Auf Standard zurücksetzen"));
  await fireEvent.click(knopf("Zurücksetzen"));
  await waitFor(() => expect(feld("Name der Figur").value).toBe(""));
  seite.unmount();
  seite = await zeigeSeite("bericht-akte00001");
  await screen.findByText("Diesmal habe ich nichts für dich.");
  expect(seite.container.querySelector(".figur [data-emblem=feder]")).not.toBeNull();
  expect(seite.container.querySelector(".figur img")).toBeNull();
});

describe("Figur aus Datei (0.5.6)", () => {
  const datei: Awaited<ReturnType<typeof kern.waehleKifigurdatei>> = { pfad: "C:/t/tinka.zip", pruefwert: "aa", profil: "bildarchivar", name: "Tinka", persoenlichkeit: "", grundbild: true, hintergrund: false, mimiken: ["fertig"], sprueche: { fertig: 3, angenommen: 2 } };

  it("zeigt erst, was darin ist, und schreibt nur auf Knopfdruck", async () => {
    vi.mocked(kern.waehleKifigurdatei).mockResolvedValue(datei);
    vi.mocked(kern.liesKifigurEin).mockResolvedValue({ anzeige: lektor({ name: "Tinka" }, { geaendert: true }), dazu: null });
    const { z } = await zeige();
    await fireEvent.click(knopf("Figur aus Datei …"));
    const kasten = within(await screen.findByRole("group", { name: "Tinka einlesen?" }));
    kasten.getByText("5 Sprüche zu 2 Lagen");
    kasten.getByText(/für ein anderes Profil gedacht/);
    expect(kasten.getByText(/Ohne eigenes Bild:/).textContent).not.toContain("Bericht fertig");
    expect(kern.liesKifigurEin).not.toHaveBeenCalled();
    await fireEvent.click(kasten.getByRole("button", { name: "Ganze Figur ersetzen" }));
    expect(kern.liesKifigurEin).toHaveBeenCalledExactlyOnceWith("wiki-lektor", datei, false);
    await waitFor(() => expect(z.notiz).toBe("Tinka ist eingelesen."));
    await waitFor(() => expect(feld("Name der Figur").value).toBe("Tinka"));
    expect(screen.queryByRole("group", { name: "Tinka einlesen?" })).toBeNull();
  });

  it("nimmt nur Sprüche dazu, ohne Angefangenes zu verwerfen, und zeigt einen Grund", async () => {
    vi.mocked(kern.waehleKifigurdatei).mockResolvedValue(datei);
    vi.mocked(kern.liesKifigurEin).mockRejectedValueOnce("Die Datei hat sich seit der Vorschau geändert.").mockResolvedValue({ anzeige: lektor(), dazu: 4 });
    const { z } = await zeige();
    await schreibe("Name der Figur", "Frau Tinte");
    await fireEvent.click(knopf("Figur aus Datei …"));
    await fireEvent.click(await screen.findByRole("button", { name: "Nur neue Sprüche dazunehmen" }));
    await screen.findByText(/seit der Vorschau geändert/);
    await fireEvent.click(knopf("Nur neue Sprüche dazunehmen"));
    await waitFor(() => expect(z.notiz).toBe("4 neue Sprüche sind dazugekommen."));
    expect(feld("Name der Figur").value).toBe("Frau Tinte");
  });
});
