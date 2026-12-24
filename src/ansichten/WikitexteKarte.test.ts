import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  ladeTextstand: vi.fn(),
  schalteWikitexteEin: vi.fn(),
  schalteWikitexteAus: vi.fn(),
}));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ schutz: { eingerichtet: true } }) }));

import WikitexteKarte from "./WikitexteKarte.svelte";
import { ladeTextstand, schalteWikitexteAus, schalteWikitexteEin, type Textstand } from "../lib/kern";

const aus: Textstand = { an: false, ordner: "X:\\Wiki-Texte", cloud: false, artikel: null, problem: null, verwaist: [] };
const an: Textstand = { ...aus, an: true, artikel: 1543 };
const knopf = (name: string) => screen.getByRole("button", { name }) as HTMLButtonElement;

beforeEach(() => vi.clearAllMocks());

describe("Wiki-Texte in den Einstellungen (0.5.5)", () => {
  it("sagt vor dem Einschalten, dass auch Geheimes offen liegt, und will das Passwort", async () => {
    vi.mocked(ladeTextstand).mockResolvedValue(aus);
    vi.mocked(schalteWikitexteEin).mockResolvedValue(an);
    render(WikitexteKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Einschalten …" }));
    expect(screen.getByText(/unverschlüsselt auf diesem PC, auch alles Geheime/)).toBeTruthy();
    expect(knopf("Einschalten").disabled).toBe(true);
    await fireEvent.input(screen.getByLabelText("Admin-Passwort zur Bestätigung"), { target: { value: "erfunden" } });
    await fireEvent.click(knopf("Einschalten"));
    expect(schalteWikitexteEin).toHaveBeenCalledWith("erfunden");
    expect(await screen.findByText("Eingeschaltet: 1.543 Artikel.")).toBeTruthy();
  });

  it("entfernt erst nach Rückfrage und nennt eigene Dateien, die bleiben", async () => {
    vi.mocked(ladeTextstand).mockResolvedValue(an);
    vi.mocked(schalteWikitexteAus).mockResolvedValue({ stand: aus, eigene_dateien: true });
    render(WikitexteKarte);
    await fireEvent.click(await screen.findByRole("button", { name: "Ausschalten …" }));
    expect(schalteWikitexteAus).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Ausschalten und entfernen"));
    expect(await screen.findByText(/Eigene Dateien von dir liegen noch in X:\\Wiki-Texte/)).toBeTruthy();
    expect(screen.getByText("Ausgeschaltet.")).toBeTruthy();
  });

  it("warnt vor einem Ort in der Cloud und vor vergessenen Ordnern", async () => {
    vi.mocked(ladeTextstand).mockResolvedValue({ ...aus, cloud: true, verwaist: ["Y:\\Wiki-Texte"] });
    render(WikitexteKarte);
    expect(await screen.findByText(/von selbst ins Internet hochlädt/)).toBeTruthy();
    expect(screen.getByText(/liegen noch Wiki-Texte in Y:\\Wiki-Texte/)).toBeTruthy();
  });
});
