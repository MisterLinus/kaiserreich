// Die Seite „Spieltermine“ (0.6.27) mit erfundenen Spielern: anlegen,
// wiederholen, ein Abend fällt aus, und was ein Spieler davon sieht.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as kern from "../lib/kern";
import type { Spielerwelt, Spieltermin } from "../lib/kern";
import { kampagnen } from "../lib/kampagnen.svelte";
import { spielerwelt } from "../lib/spielerwelt.svelte";
import Spieltermine from "./Spieltermine.svelte";

vi.mock("../lib/kern", async (echt) => ({
  ...(await echt<typeof import("../lib/kern")>()),
  ladeWelt: vi.fn(),
  ladeAkten: vi.fn(),
  speichereAkten: vi.fn(async (_alt: unknown, neu: unknown) => neu),
  ladeKampagnen: vi.fn(async () => ({ kampagnen: [], sichten: [] })),
  hoere: vi.fn(async () => () => {}),
}));
const z = vi.hoisted(() => ({ darfRegeln: true, flaeche: { zeige: vi.fn() }, melde: vi.fn() }));
vi.mock("../lib/zustand.svelte", async (echt) => ({ ...(await echt<object>()), holeZustand: () => z }));

// Donnerstag, der 7. Januar 2027, mittags.
const HEUTE = new Date("2027-01-07T11:00:00Z");
const termin = (mehr: Partial<Spieltermin>): Spieltermin => ({ id: "t1", datum: "2027-01-07", zeit: "19:00", fuer: [{ id: "k1" }], ...mehr });
const akten = (mehr: Partial<Spielerwelt>) => vi.mocked(kern.ladeAkten).mockResolvedValue(mehr as Spielerwelt);
const gespeichert = () => vi.mocked(kern.speichereAkten).mock.calls.at(-1)![1];
const liste = () => screen.findByRole("list", { name: "Kommende Spieltermine" });
const tagfeld = (wort: RegExp) => within(screen.getByRole("region", { name: "Monatsübersicht" })).getByRole("button", { name: wort });

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(HEUTE);
  vi.clearAllMocks();
  spielerwelt.vergiss();
  kampagnen.stand = null;
  z.darfRegeln = true;
  vi.mocked(kern.ladeWelt).mockResolvedValue({ spieler: [{ konto: "k1", name: "Bena" }, { konto: "k2", name: "Odo" }] } as never);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("Spieltermine bei der Spielleitung", () => {
  it("legt am angeklickten Tag einen Termin an, den zuerst niemand sieht", async () => {
    akten({ termine: [] });
    render(Spieltermine);
    await screen.findByText("Es steht kein Spieltermin an.");
    await fireEvent.click(tagfeld(/15\. Januar 2027/));
    await fireEvent.click(screen.getByRole("button", { name: "Spieltermin an diesem Tag" }));
    await waitFor(() => expect(gespeichert().termine).toMatchObject([{ datum: "2027-01-15", zeit: "19:00", fuer: [] }]));
    expect((await screen.findAllByText("Noch ohne Spieler, nur du siehst ihn")).length).toBeGreaterThan(0);
  });

  it("macht aus einem Termin eine Serie und zeigt sie beim Blättern", async () => {
    akten({ termine: [termin({})] });
    render(Spieltermine);
    await fireEvent.click(within(await liste()).getByRole("button", { name: "Ändern" }));
    await fireEvent.change(screen.getByRole("combobox", { name: "Wiederholen" }), { target: { value: "1" } });
    await waitFor(() => expect(gespeichert().serien).toMatchObject([{ beginn: "2027-01-07", takt: 1, zeit: "19:00" }]));
    expect(gespeichert().termine).toEqual([]);
    expect(tagfeld(/28\. Januar 2027: /)).toBeTruthy();
    expect(tagfeld(/27\. Januar 2027, kein Spieltermin/)).toBeTruthy();
  });

  it("sagt einen einzelnen Abend ab, ohne die Serie anzufassen", async () => {
    akten({ termine: [], serien: [{ id: "s1", beginn: "2027-01-07", takt: 2, zeit: "19:00", fuer: [{ id: "k1" }], abende: [] }] });
    render(Spieltermine);
    await liste();
    await fireEvent.click(tagfeld(/21\. Januar 2027: /));
    const tag = screen.getByRole("region", { name: "Der gewählte Tag" });
    await fireEvent.click(within(tag).getByRole("button", { name: "Ändern" }));
    await fireEvent.click(within(tag).getByRole("button", { name: "Dieser Abend fällt aus" }));
    await waitFor(() => expect(gespeichert().serien).toMatchObject([{ id: "s1", beginn: "2027-01-07", takt: 2, abende: [{ id: "2027-01-21", aus: true }] }]));
    expect(await within(tag).findByText("Fällt aus")).toBeTruthy();
  });

  it("löscht erst nach der Rückfrage", async () => {
    akten({ termine: [termin({})] });
    render(Spieltermine);
    await fireEvent.click(within(await liste()).getByRole("button", { name: "Ändern" }));
    await fireEvent.click(screen.getByRole("button", { name: "Termin löschen …" }));
    expect(kern.speichereAkten).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole("button", { name: "Löschen" }));
    await waitFor(() => expect(gespeichert().termine).toEqual([]));
  });

  it("sagt es, wenn das Speichern scheitert, und behält den alten Stand", async () => {
    akten({ termine: [termin({ text: "Erster Abend" })] });
    vi.mocked(kern.speichereAkten).mockRejectedValueOnce("Die Platte ist voll.");
    render(Spieltermine);
    await liste();
    await fireEvent.click(screen.getByRole("button", { name: "Neuer Spieltermin" }));
    expect(await screen.findByText(/Die Platte ist voll\./)).toBeTruthy();
    expect(within(await liste()).getAllByRole("listitem")).toHaveLength(1);
  });
});

describe("Spieltermine beim Spieler", () => {
  it("zeigt seine Abende und was ausfällt, aber nichts zum Ändern", async () => {
    z.darfRegeln = false;
    vi.mocked(kern.ladeWelt).mockResolvedValue({ spieler: [{ konto: "k1", name: "Bena" }], termine: [termin({ text: "Erster Abend" })], ausgefallen: [termin({ id: "t2", datum: "2027-01-14" })] } as never);
    render(Spieltermine);
    expect(within(await liste()).getByText("Erster Abend")).toBeTruthy();
    await fireEvent.click(tagfeld(/14\. Januar 2027: /));
    expect(within(screen.getByRole("region", { name: "Der gewählte Tag" })).getByText("Fällt aus")).toBeTruthy();
    for (const name of ["Ändern", "Neuer Spieltermin", "Spieltermin an diesem Tag"]) expect(screen.queryByRole("button", { name })).toBeNull();
    expect(kern.ladeAkten).not.toHaveBeenCalled();
  });
});
