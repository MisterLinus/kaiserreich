// Die Profilseite (0.6.27) mit erfundenen Figuren: was wo steht, was andere
// nicht sehen und dass beim Einrichten kein Platz verloren geht.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as kern from "../lib/kern";
import type { Besonderer, Profilsicht, Spielersicht } from "../lib/kern";
import { bogenliste } from "../lib/bogenliste.svelte";
import { LEITUNG, spielerwelt } from "../lib/spielerwelt.svelte";
import Profilseite from "./Profilseite.svelte";

vi.mock("../lib/kern", async (echt) => ({
  ...(await echt<typeof import("../lib/kern")>()),
  ladeWelt: vi.fn(),
  ladeWeltbild: vi.fn(async () => "data:image/png;base64,AA=="),
  ladeArtikelansicht: vi.fn(async () => ({ titel: "Die Halle", bild: null })),
  setzeProfil: vi.fn(async () => {}),
  ladeVerborgen: vi.fn(async () => []),
  ladeBoegen: vi.fn(async () => []),
  sucheImWiki: vi.fn(async () => ({ treffer: [], gesamt: 0 })),
  ladeBogenreise: vi.fn(async () => null),
  hoere: vi.fn(async () => () => {}),
}));
const zeige = vi.hoisted(() => vi.fn());
vi.mock("../lib/zustand.svelte", async (echt) => ({ ...(await echt<object>()), holeZustand: () => ({ flaeche: { zeige }, bereiche: [{ id: "welt", art: "welt" }], melde: vi.fn() }) }));

const person = (bogen: string, name: string) => ({ person: { bogen, name, bild: "", volk: "Mensch", klasse: "Magier", level: 3 }, artikel: "", ruhestand: false }) as unknown as Spielersicht["lebende"][number];
const figur = (bogen: string, name: string, art: string, titel = "") => ({ ...person(bogen, name), art, titel }) as unknown as Besonderer;
const profil = (mehr: Partial<Profilsicht> = {}): Profilsicht => ({ bild: "", hintergrund: "", zitat: "", aktuell: null, angepinnt: [], notiz: "", besondere: [], bloecke: [], ...mehr });
const spieler = (mehr: Partial<Spielersicht> = {}): Spielersicht => ({ konto: "k1", name: "Bena", mein: false, graeber: [], lebende: [], profil: profil(), bilderliste: [], ...mehr });
const mit = (s: Spielersicht) => vi.mocked(kern.ladeWelt).mockResolvedValue(s.konto === LEITUNG ? { spieler: [], leitung: s } : { spieler: [s] });

beforeEach(() => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  spielerwelt.vergiss();
  bogenliste.karten = null;
  vi.clearAllMocks();
});
afterEach(cleanup);

async function waehle(feld: string, was: string) {
  const liste = screen.getByRole<HTMLSelectElement>("combobox", { name: feld });
  await fireEvent.change(liste, { target: { value: within(liste).getByRole<HTMLOptionElement>("option", { name: was }).value } });
}

describe("Profilseite", () => {
  it("lässt leere und ausgeblendete Blöcke ganz weg", async () => {
    mit(spieler({ kampagnen: [], typ: { level: 4, tode: 1 }, profil: profil({ notiz: "Hallo", bloecke: ["-typ"] }) }));
    render(Profilseite, { konto: "k1" });
    expect(await screen.findByRole("region", { name: "Notizblock" })).toBeTruthy();
    expect(screen.getAllByRole("region")).toHaveLength(1);
    expect(screen.queryByRole("tab")).toBeNull();
  });

  it("nennt drei Kampagnen und öffnet alle", async () => {
    const kampagnen = ["Eins", "Zwei", "Drei", "Vier"].map((name, i) => ({ id: name, name, laeuft: i === 0, von: 0, bis: 0, charaktere: [`Figur ${name}`] }));
    mit(spieler({ kampagnen }));
    render(Profilseite, { konto: "k1" });
    await screen.findByText("Drei");
    expect(screen.queryByText("Vier")).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Alle 4" }));
    expect(within(screen.getByRole("dialog")).getByText("Vier")).toBeTruthy();
    expect(within(screen.getByRole("dialog")).getByText(/Figur Eins/)).toBeTruthy();
  });

  it("zeigt den Friedhof anderen nur, wenn der Block nicht ausgeblendet ist", async () => {
    mit(spieler({ profil: profil({ bloecke: ["-charaktere"] }) }));
    const { unmount } = render(Profilseite, { konto: "k1" });
    await screen.findByRole("heading", { name: /Bena/ });
    expect(screen.queryByRole("button", { name: "Friedhof" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Profil einrichten" })).toBeNull();
    unmount();
    mit(spieler());
    render(Profilseite, { konto: "k1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Friedhof" }));
    expect(zeige).toHaveBeenCalledWith("friedhof:k1");
  });

  it("verliert beim Einrichten keinen anderen Platz", async () => {
    mit(spieler({ mein: true, lebende: [person("a", "Alva"), person("b", "Bruno")], profil: profil({ besondere: [figur("a", "Alva", "liebling"), figur("b", "Bruno", "eigen", "Ruhepol")] }) }));
    render(Profilseite, { konto: "k1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Profil einrichten" }));
    await waehle("Platz 1", "Leer");
    await waitFor(() => expect(kern.setzeProfil).toHaveBeenCalledTimes(1));
    const werte = (i: number) => Object.fromEntries(vi.mocked(kern.setzeProfil).mock.calls[i][0].map((a) => [a.id, a.wert]));
    expect(werte(0)).toMatchObject({ besonders1: "", besonderer1: "", besonders2: "eigen", besonderer2: "b", besondername2: "Ruhepol" });
    await waehle("Platz 1", "Erster Tod");
    expect(kern.setzeProfil).toHaveBeenCalledTimes(1);
  });

  it("warnt die Spielleitung vor einer Figur, die nicht alle kennen", async () => {
    mit(spieler({ konto: LEITUNG, name: "Erzähler", mein: true }));
    vi.mocked(kern.ladeBoegen).mockResolvedValue([{ id: "x", name: "Graue Gestalt", art: "charakter", besitzer: LEITUNG, artikel: "welt/x", problem: null }] as never);
    vi.mocked(kern.ladeVerborgen).mockResolvedValue(["Bena"]);
    render(Profilseite, { konto: LEITUNG });
    await fireEvent.click(await screen.findByRole("button", { name: "Profil einrichten" }));
    expect(screen.queryByRole("button", { name: "Friedhof" })).toBeNull();
    expect(screen.queryByText("Siegel")).toBeNull();
    await waehle("Platz 1", "Lieblingscharakter");
    await fireEvent.input(screen.getByRole("combobox", { name: "Charakter für Platz 1" }), { target: { value: "grau" } });
    await fireEvent.click(await screen.findByRole("option", { name: /Graue Gestalt/ }));
    expect(await screen.findByText(/Bena sieht den Artikel dazu nicht/)).toBeTruthy();
    expect(kern.setzeProfil).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Trotzdem zeigen" }));
    await waitFor(() => expect(kern.setzeProfil).toHaveBeenCalledTimes(1));
  });

  it("nimmt einen Klick an, während ein Textfeld noch speichert", async () => {
    mit(spieler({ mein: true, auswahl: [{ id: "rot", art: "rahmen", name: "rot", bild: "rot.jpg", set: "Standard", oeffnung: { x: 500, y: 500, weite: 700 } }] }));
    let weiter = () => {};
    vi.mocked(kern.setzeProfil).mockImplementationOnce(() => new Promise<void>((r) => (weiter = () => r())));
    render(Profilseite, { konto: "k1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Profil einrichten" }));
    const feld = screen.getByRole("textbox", { name: "Zitat von ihm" });
    await fireEvent.focus(feld);
    await fireEvent.input(feld, { target: { value: "Hallo" } });
    await fireEvent.blur(feld);
    await waitFor(() => expect(kern.setzeProfil).toHaveBeenCalledWith([{ id: "zitat", wert: "Hallo" }]));
    const rahmen = screen.getByRole("button", { name: "Rahmen: rot" });
    expect(rahmen.closest("fieldset")?.disabled).toBe(false);
    await fireEvent.click(rahmen);
    expect(kern.setzeProfil).toHaveBeenCalledTimes(1);
    weiter();
    await waitFor(() => expect(kern.setzeProfil).toHaveBeenLastCalledWith([{ id: "rahmen", wert: "rot" }]));
  });

  it("bietet Rahmen nach Sets an und sonst gar nicht", async () => {
    const rahmen = (id: string, set: string) => ({ id, art: "rahmen", name: id, bild: `${id}.jpg`, set, oeffnung: { x: 500, y: 500, weite: 700 } });
    mit(spieler({ mein: true, auswahl: [rahmen("rot", "Standard"), rahmen("krone", "Fest")] }));
    render(Profilseite, { konto: "k1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Profil einrichten" }));
    expect(screen.getByRole("heading", { name: "Standard" })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Rahmen: krone" }));
    await waitFor(() => expect(kern.setzeProfil).toHaveBeenCalledWith([{ id: "rahmen", wert: "krone" }]));
    cleanup();
    mit(spieler({ mein: true }));
    spielerwelt.vergiss();
    render(Profilseite, { konto: "k1" });
    await fireEvent.click(await screen.findByRole("button", { name: "Profil einrichten" }));
    expect(screen.queryByText("Rahmen")).toBeNull();
  });
});
