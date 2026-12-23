import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  nimmBildschirmfotoAuf: vi.fn(),
  fuegeFeedbackbildEin: vi.fn(),
  entferneFeedbackbild: vi.fn(() => Promise.resolve()),
  verwirfFeedbackentwurf: vi.fn(() => Promise.resolve()),
  sendeFeedback: vi.fn(),
  ladeFeedbackausgang: vi.fn(),
}));
const melde = vi.fn();
const wer = vi.hoisted(() => ({ konto: "anna" }));
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => ({ melde, schutz: { spieler: { konto: wer.konto } } }) }));

import FeedbackFenster from "./FeedbackFenster.svelte";
import { ladeFeedbackausgang, nimmBildschirmfotoAuf, sendeFeedback, verwirfFeedbackentwurf } from "../lib/kern";

let nr = 0;
beforeEach(() => {
  vi.clearAllMocks();
  nr = 0;
  vi.mocked(ladeFeedbackausgang).mockResolvedValue({ gesendet: false, wartend: 0, problem: null });
  vi.mocked(nimmBildschirmfotoAuf).mockImplementation(async () => ({ id: `b${++nr}`, vorschau: "data:image/jpeg;base64,AA==" }));
  vi.mocked(sendeFeedback).mockResolvedValue({ gesendet: true, wartend: 0, problem: null });
});

function oeffne() {
  const onschliessen = vi.fn();
  render(FeedbackFenster, { seite: "Hafen von Brückenzoll", version: "0.3.1", onschliessen });
  return onschliessen;
}

describe("Feedback an die Spielleitung (Schritt 12g)", () => {
  it("schickt Art, Text, Seite und Bilder; der Fehlerbericht ist ab Werk aus", async () => {
    const onschliessen = oeffne();
    expect(screen.getByText(/Version 0\.3\.1, Seite „Hafen von Brückenzoll“/)).toBeTruthy();
    const senden = screen.getByRole("button", { name: "Senden" }) as HTMLButtonElement;
    expect(senden.disabled).toBe(true);
    expect((screen.getByRole("checkbox") as HTMLInputElement).checked).toBe(false);

    await fireEvent.click(screen.getByLabelText("Wunsch"));
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: "Bitte eine Karte" } });
    await fireEvent.click(screen.getByRole("button", { name: "Bildschirmfoto der App" }));
    await waitFor(() => expect(screen.getAllByRole("img")).toHaveLength(1));
    await fireEvent.click(screen.getByRole("button", { name: "Bildschirmfoto der App" }));
    await waitFor(() => expect(screen.getAllByRole("img")).toHaveLength(2));
    await fireEvent.click(screen.getByRole("button", { name: "Senden" }));

    await waitFor(() => expect(sendeFeedback).toHaveBeenCalledWith("wunsch", "Bitte eine Karte", "Hafen von Brückenzoll", false, ["b1", "b2"]));
    expect(melde).toHaveBeenCalledWith(expect.stringContaining("angekommen"));
    expect(onschliessen).toHaveBeenCalled();
  });

  it("versteckt sich für das Bildschirmfoto und nimmt höchstens fünf Bilder", async () => {
    let fertig: () => void = () => {};
    vi.mocked(nimmBildschirmfotoAuf).mockImplementationOnce(
      () => new Promise((r) => (fertig = () => r({ id: "b0", vorschau: "data:image/jpeg;base64,AA==" }))),
    );
    oeffne();
    await fireEvent.click(screen.getByRole("button", { name: "Bildschirmfoto der App" }));
    await waitFor(() => expect(nimmBildschirmfotoAuf).toHaveBeenCalled());
    expect(screen.getByTestId("feedbackfenster").classList.contains("versteckt")).toBe(true);
    fertig();
    await waitFor(() => expect(screen.getByTestId("feedbackfenster").classList.contains("versteckt")).toBe(false));

    for (let i = 0; i < 4; i++) {
      await fireEvent.click(screen.getByRole("button", { name: "Bildschirmfoto der App" }));
      await waitFor(() => expect(screen.getAllByRole("img")).toHaveLength(i + 2));
    }
    expect((screen.getByRole("button", { name: "Bildschirmfoto der App" }) as HTMLButtonElement).disabled).toBe(true);
    expect((screen.getByRole("button", { name: "Bild anhängen" }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("sagt, wenn es ohne Netz wartet, und verwirft beim Abbrechen den Entwurf", async () => {
    vi.mocked(sendeFeedback).mockResolvedValue({ gesendet: false, wartend: 1, problem: "Server weg" });
    vi.mocked(ladeFeedbackausgang).mockResolvedValue({ gesendet: false, wartend: 2, problem: null });
    const onschliessen = oeffne();
    expect(await screen.findByText(/2 frühere Feedbacks warten/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("checkbox"));
    await fireEvent.input(screen.getByRole("textbox"), { target: { value: "Absturz beim Laden" } });
    await fireEvent.click(screen.getByRole("button", { name: "Senden" }));
    await waitFor(() => expect(sendeFeedback).toHaveBeenCalledWith("fehler", "Absturz beim Laden", "Hafen von Brückenzoll", true, []));
    expect(melde).toHaveBeenCalledWith(expect.stringContaining("sobald der Server erreichbar ist"));
    expect(onschliessen).toHaveBeenCalled();

    const zu = oeffne();
    await fireEvent.click(screen.getAllByRole("button", { name: "Abbrechen" }).at(-1)!);
    expect(verwirfFeedbackentwurf).toHaveBeenCalled();
    expect(zu).toHaveBeenCalled();
  });

  it("hebt den Text auf, wenn die Anmeldung mittendrin endet, nur für dasselbe Konto (0.4.9)", async () => {
    const feld = () => screen.getByRole("textbox") as HTMLTextAreaElement;
    const auf = () => render(FeedbackFenster, { seite: "Hafen", version: "0.4.9", onschliessen: vi.fn() });
    let f = auf();
    await fireEvent.click(screen.getByLabelText("Wunsch"));
    await fireEvent.input(feld(), { target: { value: "Halb fertig" } });
    f.unmount();

    wer.konto = "bert";
    f = auf();
    expect(feld().value, "ein anderes Konto sieht nichts davon").toBe("");
    f.unmount();

    wer.konto = "anna";
    f = auf();
    expect(feld().value).toBe("Halb fertig");
    expect((screen.getByLabelText("Wunsch") as HTMLInputElement).checked).toBe(true);
    expect(screen.getByText(/angefangener Text ist noch da/)).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Senden" }));
    await waitFor(() => expect(sendeFeedback).toHaveBeenCalled());
    f.unmount();

    f = auf();
    expect(feld().value, "Gesendetes kommt nicht wieder").toBe("");
    await fireEvent.input(feld(), { target: { value: "Doch nicht" } });
    await fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Verwerfen" }));
    f.unmount();
    auf();
    expect(feld().value, "Verworfenes auch nicht").toBe("");
  });
});
