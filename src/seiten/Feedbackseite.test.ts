import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladeFeedback: vi.fn(),
  holeFeedbackAb: vi.fn(),
  ladeFeedbackbild: vi.fn(),
  setzeFeedbackstatus: vi.fn(),
  loescheFeedback: vi.fn(() => Promise.resolve()),
}));
const z = { feedbackNeu: 0 };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Feedbackseite from "./Feedbackseite.svelte";
import { holeFeedbackAb, ladeFeedback, ladeFeedbackbild, loescheFeedback, setzeFeedbackstatus, type Feedbackeingang } from "../lib/kern";

const eingang = (id: string, weiteres: Partial<Feedbackeingang> = {}): Feedbackeingang => ({
  id,
  konto: "k",
  name: "Bena",
  art: "fehler",
  text: "Der Knopf klemmt\nZweite Zeile",
  version: "0.3.1",
  seite: "Übersicht",
  zeit: 1797854000,
  bericht: "Zeile aus dem Bericht",
  bilder: 2,
  status: "neu",
  ...weiteres,
});

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeFeedback).mockResolvedValue([eingang("a"), eingang("b", { name: "Cora", art: "wunsch", status: "erledigt", bilder: 0, bericht: null })]);
  vi.mocked(ladeFeedbackbild).mockImplementation(async (id, nr) => `blob:${id}-${nr}`);
  vi.mocked(setzeFeedbackstatus).mockImplementation(async (id, status) => eingang(id, { status }));
});

describe("Feedback der Spieler (Schritt 12g)", () => {
  it("zeigt Offenes; Aufklappen heißt gelesen und zeigt Bilder und Bericht", async () => {
    render(Feedbackseite);
    const eintraege = await screen.findAllByTestId("feedback-eintrag");
    expect(eintraege).toHaveLength(1);
    expect(eintraege[0].textContent).toContain("Bena");
    await fireEvent.click(within(eintraege[0]).getByRole("button", { expanded: false }));
    await waitFor(() => expect(setzeFeedbackstatus).toHaveBeenCalledWith("a", "gelesen"));
    await waitFor(() => expect(screen.getAllByRole("img")).toHaveLength(2));
    expect(screen.getByText("Zeile aus dem Bericht")).toBeTruthy();
    expect(z.feedbackNeu).toBe(0);

    await fireEvent.click(screen.getByRole("button", { name: "Bild 1 groß zeigen" }));
    expect(screen.getByRole("dialog", { name: "Bild groß" })).toBeTruthy();
  });

  it("lässt Aufgeklapptes unter „Neu“ stehen, bis man es zuklappt", async () => {
    render(Feedbackseite);
    await screen.findAllByTestId("feedback-eintrag");
    await fireEvent.click(screen.getByRole("button", { name: /Neu \(1\)/ }));
    await fireEvent.click(screen.getByRole("button", { name: /Bena/ }));
    expect(await screen.findByRole("button", { name: /Neu \(0\)/ })).toBeTruthy();
    expect(screen.getByText("Zeile aus dem Bericht")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /Bena/, expanded: true }));
    await waitFor(() => expect(screen.queryAllByTestId("feedback-eintrag")).toHaveLength(0));
  });

  it("erledigt, filtert und löscht erst nach Rückfrage", async () => {
    render(Feedbackseite);
    await screen.findAllByTestId("feedback-eintrag");
    await fireEvent.click(screen.getByRole("button", { name: /Alle \(2\)/ }));
    expect(screen.getAllByTestId("feedback-eintrag")).toHaveLength(2);
    await fireEvent.click(screen.getByRole("button", { name: /Bena/ }));
    await fireEvent.click(await screen.findByRole("button", { name: "Erledigt" }));
    await waitFor(() => expect(setzeFeedbackstatus).toHaveBeenCalledWith("a", "erledigt"));

    await fireEvent.click(screen.getByRole("button", { name: "Löschen" }));
    expect(loescheFeedback).not.toHaveBeenCalled();
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Löschen" }));
    await waitFor(() => expect(loescheFeedback).toHaveBeenCalledWith("a"));
    await waitFor(() => expect(screen.getAllByTestId("feedback-eintrag")).toHaveLength(1));
  });

  it("holt auf Wunsch sofort ab", async () => {
    vi.mocked(ladeFeedback).mockResolvedValue([]);
    vi.mocked(holeFeedbackAb).mockResolvedValue([eingang("c", { name: "Dora" })]);
    render(Feedbackseite);
    expect((await screen.findByTestId("feedback-leer")).textContent).toContain("Noch kein Feedback");
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt abholen" }));
    expect((await screen.findByTestId("feedback-eintrag")).textContent).toContain("Dora");
  });
});
