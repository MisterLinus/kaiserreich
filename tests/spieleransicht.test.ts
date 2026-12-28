// Abnahme Phase 3, Schritt 9: Der Knopf mit dem Namen der Spielleitung in der
// Fensterleiste und das Band „Spieleransicht“.
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeRegelwerk: vi.fn(async () => ({ eintraege: [] })),
  ladeKonten: vi.fn(async () => ({
    konten: [{ kennung: "konto00001", name: "bena", anzeigename: "Bena", gruppen: [], email: false, status: "aktiv", zweifaktor: false, rueckhol_codes: 0, angelegt: 0, letzte_anmeldung: null, startkennwort_bis: null, geloescht: null }],
    gruppen: [{ kennung: "gruppe0001", name: "Runde Dienstag" }],
    spielleitung: { name: "linus", anzeigename: "Linus", eigener_name: true, kennung: "konto00009", gruppen: [] },
  })),
}));

import { ladeRegelwerk, type Regelstand, type Schutz } from "../src/lib/kern";
import Namensknopf from "../src/rahmen/Namensknopf.svelte";
import Spieleransicht from "../src/rahmen/Spieleransicht.svelte";
import { Zustand } from "../src/lib/zustand.svelte";
import MitKomponente from "./hilfen/MitKomponente.svelte";

const schutz: Schutz = {
  eingerichtet: true,
  zweifaktor: false,
  verschluesselung: false,
  umstellung: false,
  notfallcodes: 10,
  gesperrt: false,
  problem: null,
  spielerkonten: true,
  spielleitung: { name: "linus", anzeigename: "Linus", eigener_name: true, kennung: "konto00009" },
};

function zustand(s: Schutz) {
  const z = new Zustand();
  z.schutz = s;
  z.zeigeAls = vi.fn(async () => {});
  return z;
}

beforeEach(() => vi.clearAllMocks());

describe("Knopf mit dem Namen der Spielleitung", () => {
  it("schaltet die Spielleitung aus und zeigt das Wiki als Spieler oder Gruppe", async () => {
    const z = zustand(schutz);
    render(MitKomponente, { zustand: z, komponente: Namensknopf });
    await fireEvent.click(screen.getByRole("button", { name: /^Linus/ }));
    expect(screen.getByRole("button", { name: /^Linus/ }).textContent).toContain("Linus");
    await fireEvent.click(screen.getByRole("menuitem", { name: /Spielleitung ausschalten/ }));
    expect(z.zeigeAls).toHaveBeenLastCalledWith({ art: "ich" });

    await fireEvent.click(screen.getByRole("button", { name: /^Linus/ }));
    await fireEvent.click(await screen.findByRole("menuitem", { name: "Bena" }));
    expect(z.zeigeAls).toHaveBeenLastCalledWith({ art: "konto", kennung: "konto00001" });
    await fireEvent.click(screen.getByRole("button", { name: /^Linus/ }));
    await fireEvent.click(await screen.findByRole("menuitem", { name: "Gruppe Runde Dienstag" }));
    expect(z.zeigeAls).toHaveBeenLastCalledWith({ art: "gruppe", kennung: "gruppe0001" });
    await fireEvent.click(screen.getByRole("button", { name: /^Linus/ }));
    expect(screen.queryByRole("menuitem", { name: /Linus/ }), "das eigene Konto steht nicht in „Ansehen als …“").toBeNull();
  });

  it("fehlt für einen echten Spieler", () => {
    render(MitKomponente, { zustand: zustand({ ...schutz, spielleitung: null, spieler: { konto: "konto00001", name: "bena", anzeigename: "Bena" } }), komponente: Namensknopf });
    expect(screen.queryByRole("button", { name: /Linus|Bena|Spielleitung/ })).toBeNull();
  });
});

describe("Band „Spieleransicht“", () => {
  it("steht oben, solange die Spielleitung als jemand anderes schaut, und führt mit einem Klick zurück", async () => {
    const z = zustand({ ...schutz, ansicht: { art: "konto", kennung: "konto00001", name: "Bena" } });
    render(MitKomponente, { zustand: z, komponente: Spieleransicht });
    const band = screen.getByTestId("spieleransicht");
    expect(band.textContent).toContain("Spieleransicht");
    expect(band.textContent).toContain("Bena");
    expect(band.textContent, "das alte „Du siehst als …“ ist weg").not.toContain("Du siehst als");
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zur Spielleitung" }));
    expect(z.zeigeAls).toHaveBeenCalledWith(null);
  });

  it("fehlt ohne Spieleransicht", () => {
    render(MitKomponente, { zustand: zustand(schutz), komponente: Spieleransicht });
    expect(screen.queryByTestId("spieleransicht")).toBeNull();
  });

  it("nennt die ausgeschaltete Spielleitung beim Namen", async () => {
    render(MitKomponente, { zustand: zustand({ ...schutz, ansicht: { art: "ich", kennung: "konto00009", name: "Linus" } }), komponente: Spieleransicht });
    await waitFor(() => expect(screen.getByTestId("spieleransicht").textContent).toContain("Linus, Spielleitung ausgeschaltet"));
  });
});

describe("„Ansehen als …“ für die ganze App (0.6.13)", () => {
  const mit = (eintraege: unknown[]) => vi.mocked(ladeRegelwerk).mockResolvedValue({ eintraege } as unknown as Regelstand);
  it("zeigt „Pen & Paper“, sobald dieser Spieler Regeln hat, und nie die Rechte der Spielleitung", async () => {
    const z = zustand({ ...schutz, ansicht: { art: "konto", kennung: "konto00001", name: "Bena" } });
    mit([]);
    await z.pruefeRegeln();
    expect(z.darfPenPaper).toBe(false);
    mit([{ id: "igel" }]);
    await z.pruefeRegeln();
    expect(z.darfPenPaper).toBe(true);
    expect([z.darfRegeln, z.darfVerwalten, z.darfDebug]).toEqual([false, false, false]);
    z.schutz = { ...z.schutz!, gesperrt: true };
    expect(z.darfPenPaper, "gesperrt bleibt zu").toBe(false);
  });
});
