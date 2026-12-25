// Abnahme Phase 3, Schritt 15: der neue Einrichtungsassistent. Hier geprüft:
// die Anpassung unter Einstellungen › Spieler (je fünf Haken, Pflicht,
// Reihenfolge, Werkszustand), der Spieler-Assistent ohne Admin-Punkte, die
// Vorschau, die nichts ändert, und die Bildplätze. Der Ablauf für die
// Spielleitung steht in App.test.ts, der Katalog in katalog.test.ts, die
// Ablage und die Weitergabe an Spieler in den Rust-Tests.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeEinrichtung: vi.fn(),
  merkeEinrichtung: vi.fn(),
  passeEinrichtungAn: vi.fn(),
  ladeSpielerserver: vi.fn(async () => null),
  ladeDienststand: vi.fn(async () => null),
  speichereAussehen: vi.fn(),
  ladeAussehen: vi.fn(),
  ladeEigenesKonto: vi.fn(async () => ({ name: "bena", anzeigename: "Bena", email: null, zweifaktor: false, rueckhol_codes: 0 })),
}));

import { ladeEinrichtung, merkeEinrichtung, passeEinrichtungAn, speichereAussehen, type Einrichtungsstand, type Schutz } from "../src/lib/kern";
import EinrichtungAnpassenKarte from "../src/ansichten/EinrichtungAnpassenKarte.svelte";
import Bildplatz from "../src/ansichten/Bildplatz.svelte";
import Einrichtung from "../src/rahmen/Einrichtung.svelte";
import { BILDPLAETZE, bildFuer, fehlendeBilder } from "../src/lib/einrichtung/bildplaetze";
import { Zustand, type Einrichtungsstart } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const offen: Schutz = { eingerichtet: true, zweifaktor: false, verschluesselung: true, umstellung: false, notfallcodes: 10, gesperrt: false, problem: null };
const bena: Schutz = { ...offen, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } };
let stand: Einrichtungsstand;

function zustand(schutz: Schutz | null) {
  const z = new Zustand();
  z.schutz = schutz;
  return z;
}

beforeEach(() => {
  vi.clearAllMocks();
  stand = { admin: {}, spieler: {}, nachtrag: "automatisch", stand: { katalog: "0.4.0" } };
  vi.mocked(ladeEinrichtung).mockImplementation(async () => structuredClone(stand));
  vi.mocked(merkeEinrichtung).mockImplementation(async (s) => ({ ...stand, stand: s }));
  vi.mocked(passeEinrichtungAn).mockImplementation(async (admin, spieler, nachtrag) => {
    stand = { ...stand, admin, spieler, nachtrag };
    return structuredClone(stand);
  });
});

const zeile = (titel: string) => within(screen.getByText(titel, { selector: "strong" }).closest("li") as HTMLElement);
const haken = (titel: string, spalte: "Klein" | "Groß") => zeile(titel).getByLabelText(spalte) as HTMLInputElement;

async function zeige(z: Zustand, start: Einrichtungsstart) {
  z.einrichtungStart = start;
  render(MitKomponente, { zustand: z, komponente: Einrichtung });
  await waitFor(() => expect(screen.getByTestId("einrichtung-schritt").textContent).not.toBe("Einen Moment …"));
}

describe("Einrichtungsassistent anpassen", () => {
  it("erlaubt je Spalte höchstens fünf Haken; der Datenordner bleibt in Klein", async () => {
    render(MitKomponente, { zustand: zustand(offen), komponente: EinrichtungAnpassenKarte });
    expect((await screen.findByTestId("zaehler-klein")).textContent).toBe("Klein: 5 von 5");
    expect(screen.getByTestId("zaehler-gross").textContent).toBe("Groß: 5 von 5");
    expect(haken("Datenordner", "Klein").checked).toBe(true);
    expect(haken("Datenordner", "Klein").disabled, "Pflicht").toBe(true);
    expect(haken("Tastenkürzel", "Klein").disabled, "kein sechster Haken").toBe(true);

    await fireEvent.click(haken("Updates", "Klein"));
    expect(screen.getByTestId("zaehler-klein").textContent).toBe("Klein: 4 von 5");
    expect(screen.getByText(/Weniger als 5 Haken/)).toBeTruthy();
    expect(haken("Tastenkürzel", "Klein").disabled).toBe(false);
    await fireEvent.click(haken("Tastenkürzel", "Klein"));
    expect(screen.getByTestId("zaehler-klein").textContent).toBe("Klein: 5 von 5");

    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(passeEinrichtungAn).toHaveBeenCalled());
    const [admin] = vi.mocked(passeEinrichtungAn).mock.calls[0];
    expect(admin.klein).toContain("tasten");
    expect(admin.klein).not.toContain("updates.start");
    expect(admin.katalog, "gemerkt, für „neu“ in der Liste").toBe("0.4.0");
  });

  it("verschiebt Punkte mit Knopf und Pfeiltaste und kehrt zum Werkszustand zurück", async () => {
    render(MitKomponente, { zustand: zustand(offen), komponente: EinrichtungAnpassenKarte });
    await screen.findByTestId("zaehler-klein");
    const titel = () => screen.getAllByRole("listitem").map((li) => li.querySelector("strong")?.textContent);
    expect(titel().slice(0, 2)).toEqual(["Datenordner", "Server und eigene Geräte"]);
    await fireEvent.click(screen.getByRole("button", { name: "Datenordner nach unten" }));
    expect(titel().slice(0, 2)).toEqual(["Server und eigene Geräte", "Datenordner"]);
    await fireEvent.keyDown(screen.getByRole("button", { name: "Datenordner verschieben (Pfeiltasten)" }), { key: "ArrowUp" });
    expect(titel().slice(0, 2)).toEqual(["Datenordner", "Server und eigene Geräte"]);

    // Eine eigene Empfehlung und ein Hinweis.
    await fireEvent.click(zeile("Hinweis bei neuen Fehlern").getByRole("button", { name: "Empfehlung und Hinweis" }));
    await fireEvent.click(screen.getByLabelText("Hier nichts empfehlen"));
    await fireEvent.change(screen.getByLabelText("Eigener Hinweis bei diesem Punkt"), { target: { value: "Bitte anlassen." } });
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(passeEinrichtungAn).toHaveBeenCalledTimes(1));
    expect(vi.mocked(passeEinrichtungAn).mock.calls[0][0]).toEqual(
      expect.objectContaining({ empfehlungen: { "debug.fehlerhinweis": { aus: true } }, hinweise: { "debug.fehlerhinweis": "Bitte anlassen." } }),
    );

    await fireEvent.click(screen.getByRole("button", { name: "Werkszustand" }));
    await fireEvent.click(screen.getByRole("button", { name: "Speichern" }));
    await waitFor(() => expect(passeEinrichtungAn).toHaveBeenCalledTimes(2));
    expect(vi.mocked(passeEinrichtungAn).mock.calls[1][0]).toEqual({ katalog: "0.4.0" });
  });

  it("zeigt für Spieler nur ihre Punkte, ohne Admin-Punkte", async () => {
    render(MitKomponente, { zustand: zustand(offen), komponente: EinrichtungAnpassenKarte });
    await screen.findByTestId("zaehler-klein");
    await fireEvent.click(screen.getByRole("button", { name: "Für Spieler" }));
    const titel = screen.getAllByRole("listitem").map((li) => li.querySelector("strong")?.textContent);
    expect(titel).toContain("Dein Konto absichern");
    for (const nurAdmin of ["Datenordner", "Automatische Sicherung", "Server und eigene Geräte", "Tastenkürzel", "Jahresrückblick"]) {
      expect(titel, nurAdmin).not.toContain(nurAdmin);
    }
  });
});

describe("Spieler-Assistent", () => {
  it("beginnt für Spieler mit der Stufenwahl und zeigt nie Admin-Punkte", async () => {
    // Die Spielleitung hat den Spieler-Assistenten angepasst: Hinweis beim Konto.
    stand.spieler = { hinweise: { "spieler.konto": "Nimm ein langes Passwort." } };
    await zeige(zustand(bena), { art: "neu" });
    expect(screen.getByTestId("einrichtung-schritt").textContent).toBe("Stufe wählen");
    expect(screen.queryByRole("heading", { name: "Wie fängst du an?" })).toBeNull();
    // Ohne Server fehlt die persönliche Cloud: vier Punkte in Klein.
    await fireEvent.click(screen.getByRole("button", { name: /^Klein/ }));
    await waitFor(() => expect(screen.getByTestId("einrichtung-schritt").textContent).toBe("Schritt 1 von 4: Dein Konto absichern"));
    expect(screen.getByText("Nimm ein langes Passwort.")).toBeTruthy();
    const titel: string[] = [];
    for (let i = 0; i < 4; i++) {
      titel.push(screen.getByTestId("einrichtung-schritt").textContent ?? "");
      await fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
    }
    expect(titel.join(" | ")).not.toMatch(/Datenordner|Sicherung|Server und eigene|Updates/);
    expect(screen.getByTestId("einrichtung-schritt").textContent).toBe("Zusammenfassung");
  });

  it("ändert in der Vorschau nichts", async () => {
    const z = zustand(offen);
    await zeige(z, { art: "vorschau", rolle: "admin", anpassung: { willkommen: "Willkommen am Hof!" } });
    expect(screen.getByRole("heading", { name: "Vorschau: Kaiserreich einrichten" })).toBeTruthy();
    expect(screen.getByText("Willkommen am Hof!"), "die ungespeicherte Anpassung gilt").toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Neu einrichten" }));
    await fireEvent.click(screen.getByRole("button", { name: /^Groß/ }));
    for (let i = 0; i < 4; i++) await fireEvent.click(screen.getByRole("button", { name: "Weiter" }));
    expect(screen.queryByRole("button", { name: "Alle Empfehlungen übernehmen" })).toBeNull();
    expect(merkeEinrichtung).not.toHaveBeenCalled();
    expect(speichereAussehen).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Vorschau schließen" }));
    expect(z.einrichtung).toBe(false);
  });
});

describe("Einrichtung als Liste und kleine Kacheln (0.5.8)", () => {
  const ansicht = (name: string) => screen.getByRole("button", { name });
  const beginne = async () => {
    await zeige(zustand(offen), { art: "neu", rolle: "admin" });
    await fireEvent.click(await screen.findByRole("button", { name: /^(Weiter|Neu einrichten)$/ }));
    await fireEvent.click(screen.getByRole("button", { name: /^Klein/ }));
  };

  it("beginnt geführt, zeigt auf Wunsch alle Punkte und merkt sich die Wahl", async () => {
    await beginne();
    expect(ansicht("Schritt für Schritt").getAttribute("aria-pressed")).toBe("true");
    await fireEvent.click(ansicht("Kleine Kacheln"));
    expect(screen.getByTestId("einrichtung-schritt").textContent).toMatch(/^Alle \d+ Punkte/);
    expect(vi.mocked(merkeEinrichtung).mock.calls.at(-1)![0].ansicht).toBe("klein");
    await fireEvent.click(ansicht("Liste"));
    expect(vi.mocked(merkeEinrichtung).mock.calls.at(-1)![0].ansicht).toBe("liste");
    const punkte = document.querySelectorAll<HTMLButtonElement>(".punkt");
    expect(punkte.length).toBeGreaterThan(3);
    await fireEvent.click(punkte[1]);
    expect(punkte[1].getAttribute("aria-expanded")).toBe("true");
    await fireEvent.click(punkte[1]);
    expect(punkte[1].getAttribute("aria-expanded")).toBe("false");
  });

  it("öffnet mit der gemerkten Ansicht, und Ungeöffnetes steht in der Zusammenfassung als übersprungen", async () => {
    stand.stand.ansicht = "liste";
    await beginne();
    expect(ansicht("Liste").getAttribute("aria-pressed")).toBe("true");
    await fireEvent.click(document.querySelectorAll<HTMLButtonElement>(".punkt")[1]);
    await fireEvent.click(ansicht("Weiter"));
    // Der Datenordner ist Pflicht und geht erst einmal auf.
    if (screen.queryByText(/gehört dazu\. Sieh/)) await fireEvent.click(ansicht("Weiter"));
    expect(screen.getByTestId("einrichtung-schritt").textContent).toBe("Zusammenfassung");
    const zeilen = [...document.querySelectorAll(".zusammenfassung li")];
    const uebersprungen = zeilen.filter((z) => z.textContent!.includes("Übersprungen")).length;
    expect(uebersprungen).toBe(zeilen.length - 2);
  });
});

describe("Bildplätze", () => {
  it("sieht ohne Bilder fertig aus und nimmt sie auf, sobald es sie gibt", () => {
    // Seit 0.4.4 sind alle Bilder da (tests/bilder.test.ts); ein neuer Platz darf trotzdem leer sein.
    expect(fehlendeBilder([])).toHaveLength(BILDPLAETZE.length);
    expect(new Set(BILDPLAETZE.map((p) => p.kennung)).size, "jede Kennung einmal").toBe(BILDPLAETZE.length);
    expect(bildFuer("stufe-klein", [])).toBeNull();
    expect(bildFuer("stufe-klein", ["stufe-klein"])).toBe("/einrichtung/stufe-klein.webp");

    const { container, unmount } = render(Bildplatz, { kennung: "stufe-klein", vorhanden: [] });
    expect(container.querySelector("img"), "ohne Bild bleibt der Platz leer").toBeNull();
    unmount();
    const mitLogo = render(Bildplatz, { kennung: "willkommen", rueckfall: "logo", vorhanden: [] });
    expect(mitLogo.container.querySelector("img")?.getAttribute("src")).toBe("/logo.png");
    mitLogo.unmount();
    const mitBild = render(Bildplatz, { kennung: "abschluss", vorhanden: ["abschluss"] });
    expect(mitBild.container.querySelector("img")?.getAttribute("src")).toBe("/einrichtung/abschluss.webp");
  });
});
