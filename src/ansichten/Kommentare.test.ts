import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeKommentare: vi.fn(),
  schreibeKommentar: vi.fn(),
  loescheKommentar: vi.fn(),
  entscheideKommentar: vi.fn(),
}));
const z = { rolle: "spieler", schutz: { spieler: { konto: "k" } } as unknown, melde: vi.fn() };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Kommentare from "./Kommentare.svelte";
import { ungespeichert } from "../lib/ungespeichert.svelte";
import { entscheideKommentar, ladeKommentare, loescheKommentar, schreibeKommentar, type Artikelkommentar } from "../lib/kern";

const k = (id: string, weiteres: Partial<Artikelkommentar> = {}): Artikelkommentar => ({
  id,
  name: "Bena",
  text: `Text ${id}`,
  zeit: 1797854000,
  fassung: 1,
  eigen: false,
  stand: "freigegeben",
  sichtbar: null,
  ...weiteres,
});
const ort = { bereich: "welt00001", kennung: "hafen0001" };
const alsSpieler = () => Object.assign(z, { rolle: "spieler", schutz: { spieler: { konto: "k" } } });
const alsSpielleitung = () => Object.assign(z, { rolle: "admin", schutz: { spieler: null } });

beforeEach(() => {
  vi.clearAllMocks();
  alsSpieler();
  vi.mocked(ladeKommentare).mockResolvedValue([]);
});

describe("Kommentare unter einem Artikel (0.5.3)", () => {
  it("schickt einen Kommentar ab und zeigt ihn als noch nicht freigegeben", async () => {
    vi.mocked(schreibeKommentar).mockResolvedValue([k("a", { eigen: true, stand: "wartet", text: "Hallo" })]);
    render(Kommentare, ort);
    await fireEvent.click(await screen.findByRole("button", { name: /Kommentar schreiben/ }));
    const ab = screen.getByRole("button", { name: "Abschicken" }) as HTMLButtonElement;
    expect(ab.disabled).toBe(true);
    await fireEvent.input(screen.getByRole("textbox", { name: "Mein Kommentar" }), { target: { value: "Hallo" } });
    await fireEvent.click(ab);
    expect(schreibeKommentar).toHaveBeenCalledWith("welt00001", "hafen0001", null, "Hallo");
    expect(await screen.findByText("Noch nicht freigegeben")).toBeTruthy();
    expect(screen.queryByRole("textbox")).toBeNull();
  });

  it("behält den Text, wenn das Abschicken scheitert", async () => {
    vi.mocked(schreibeKommentar).mockRejectedValue(new Error("geht nicht"));
    render(Kommentare, ort);
    await fireEvent.click(await screen.findByRole("button", { name: /Kommentar schreiben/ }));
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: "Hallo" } });
    await fireEvent.click(screen.getByRole("button", { name: "Abschicken" }));
    await waitFor(() => expect(screen.getByText(/geht nicht/)).toBeTruthy());
    expect((screen.getByRole("textbox") as HTMLTextAreaElement).value).toBe("Hallo");
  });

  it("fragt, bevor ein angefangener Kommentar verloren geht, und schickt ihn nicht still ab", async () => {
    vi.mocked(ladeKommentare).mockResolvedValue([k("b", { eigen: true })]);
    vi.mocked(schreibeKommentar).mockResolvedValue([k("b", { eigen: true }), k("c", { eigen: true, text: "Halb" })]);
    const { unmount } = render(Kommentare, ort);
    await fireEvent.click(await screen.findByRole("button", { name: /Kommentar schreiben/ }));
    expect(ungespeichert.offen()).toHaveLength(0);
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: "Halb" } });
    // Ein zweites Schreibfeld würde den Text ersetzen.
    expect((screen.getByRole("button", { name: "Ändern" }) as HTMLButtonElement).disabled).toBe(true);
    const frei = ungespeichert.pruefe();
    await waitFor(() => expect(ungespeichert.frage).not.toBeNull());
    expect(schreibeKommentar).not.toHaveBeenCalled();
    ungespeichert.frage!.antworte("speichern");
    expect(await frei).toBe(true);
    expect(schreibeKommentar).toHaveBeenCalledWith("welt00001", "hafen0001", null, "Halb");
    unmount();
    expect(ungespeichert.offen()).toHaveLength(0);
  });

  it("lässt nur Eigenes ändern und löschen, Löschen erst nach Rückfrage", async () => {
    vi.mocked(ladeKommentare).mockResolvedValue([k("a"), k("b", { eigen: true })]);
    vi.mocked(loescheKommentar).mockResolvedValue([k("a")]);
    render(Kommentare, ort);
    const reihen = await screen.findAllByRole("listitem");
    expect(within(reihen[0]).queryAllByRole("button")).toHaveLength(0);
    await fireEvent.click(within(reihen[1]).getByRole("button", { name: "Löschen" }));
    expect(loescheKommentar).not.toHaveBeenCalled();
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Löschen" }));
    expect(loescheKommentar).toHaveBeenCalledWith("welt00001", "hafen0001", "b");
    await waitFor(() => expect(screen.getAllByRole("listitem")).toHaveLength(1));
  });

  it("lässt die Spielleitung gleich hier freigeben, aber nicht schreiben", async () => {
    alsSpielleitung();
    vi.mocked(ladeKommentare).mockResolvedValue([k("a", { stand: "wartet", fassung: 3 })]);
    render(Kommentare, ort);
    expect(await screen.findByText("Wartet auf deine Freigabe")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Kommentar schreiben/ })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Freigeben" }));
    expect(entscheideKommentar).toHaveBeenCalledWith("welt00001", "a", 3, "freigeben");
  });

  it("zeigt ohne Kommentare und ohne Spielerkonto nichts, und nie HTML", async () => {
    alsSpielleitung();
    const { unmount } = render(Kommentare, ort);
    await waitFor(() => expect(ladeKommentare).toHaveBeenCalled());
    expect(screen.queryByTestId("kommentare")).toBeNull();
    unmount();
    vi.mocked(ladeKommentare).mockResolvedValue([k("a", { text: "<img src=x onerror=alert(1)>" })]);
    render(Kommentare, ort);
    await screen.findByTestId("kommentare");
    expect(document.querySelector("img")).toBeNull();
  });
});
