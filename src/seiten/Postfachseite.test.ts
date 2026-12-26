import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  ladePostfach: vi.fn(),
  holePostAb: vi.fn(),
  ladeFeedbackbild: vi.fn(),
  setzeFeedbackstatus: vi.fn(),
  loescheFeedback: vi.fn(),
  setzeNotizstatus: vi.fn(),
  entscheideKommentar: vi.fn(),
}));
const z = { postNeu: 0, flaeche: { zeige: vi.fn() } };
vi.mock("../lib/zustand.svelte", () => ({ holeZustand: () => z }));

import Postfachseite from "./Postfachseite.svelte";
import {
  entscheideKommentar,
  holePostAb,
  ladeFeedbackbild,
  ladePostfach,
  loescheFeedback,
  setzeFeedbackstatus,
  setzeNotizstatus,
  type Feedbackeingang,
  type Kommentarpost,
  type Notizpost,
  type Postfach,
} from "../lib/kern";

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

const notiz: Notizpost = {
  konto: "k",
  name: "Dora",
  bereich: "welt00001",
  notiz: { id: "n1", artikel: "hafen0001", text: "Eine Notiz für dich", geaendert: "2026-12-20T10:00:00Z", freigegeben: true } as never,
  status: "neu",
  titel: "Hafen",
};
const kommentar = (weiteres: Partial<Kommentarpost> = {}): Kommentarpost => ({
  id: "c1",
  bereich: "welt00001",
  konto: "k",
  name: "Emil",
  artikel: "hafen0001",
  titel: "Hafen",
  text: "Neue Fassung",
  zeit: 1797855000,
  fassung: 2,
  stand: "wartet",
  gelesen: false,
  freigabe: null,
  konto_weg: false,
  ...weiteres,
});
const post = (feedback: Feedbackeingang[], notizen: Notizpost[] = [], kommentare: Kommentarpost[] = []): Postfach => ({ feedback, notizen, kommentare, boegen: [] });
/** Was der Kern gerade gespeichert hat; die Seite liest es nach jeder Änderung neu. */
let stand: Postfach;

beforeEach(() => {
  vi.clearAllMocks();
  stand = post([eingang("a"), eingang("b", { name: "Cora", art: "wunsch", status: "erledigt", bilder: 0, bericht: null })]);
  vi.mocked(ladePostfach).mockImplementation(async () => structuredClone(stand));
  vi.mocked(ladeFeedbackbild).mockImplementation(async (id, nr) => `blob:${id}-${nr}`);
  vi.mocked(setzeFeedbackstatus).mockImplementation(async (id, status) => {
    const e = stand.feedback.find((x) => x.id === id)!;
    e.status = status;
    return e;
  });
  vi.mocked(loescheFeedback).mockImplementation(async (id) => void (stand.feedback = stand.feedback.filter((x) => x.id !== id)));
  vi.mocked(setzeNotizstatus).mockImplementation(async (_k, _n, _g, status) => void (stand.notizen[0].status = status));
  vi.mocked(entscheideKommentar).mockImplementation(async (_b, _k, _f, schritt) => {
    const k = stand.kommentare[0];
    k.gelesen = true;
    if (schritt === "freigeben") k.stand = "freigegeben";
    if (schritt === "verdecken") k.stand = "verdeckt";
    if (schritt === "loeschen") stand.kommentare = [];
  });
});

describe("Weiter zum nächsten Eintrag (0.5.3)", () => {
  it("klappt nach „Erledigt“ den nächsten offenen auf, danach nichts mehr", async () => {
    stand = post([eingang("a", { bilder: 0, zeit: 3 }), eingang("b", { bilder: 0, zeit: 2, name: "Cora" })]);
    render(Postfachseite);
    const [erster] = await screen.findAllByTestId("feedback-eintrag");
    await fireEvent.click(within(erster).getByRole("button", { expanded: false }));
    await fireEvent.click(await screen.findByRole("button", { name: "Erledigt" }));
    await waitFor(() => expect(setzeFeedbackstatus).toHaveBeenLastCalledWith("b", "gelesen"));
    const offen = await screen.findByRole("button", { expanded: true });
    expect(offen.textContent).toContain("Cora");
    await waitFor(() => expect(document.activeElement).toBe(offen));
    await fireEvent.click(screen.getByRole("button", { name: "Erledigt" }));
    await waitFor(() => expect(stand.feedback.every((x) => x.status === "erledigt")).toBe(true));
    expect(setzeFeedbackstatus).toHaveBeenLastCalledWith("b", "erledigt");
  });

  it("bleibt stehen, wenn es nicht geklappt hat", async () => {
    stand = post([eingang("a", { bilder: 0, zeit: 3 }), eingang("b", { bilder: 0, zeit: 2, name: "Cora" })]);
    render(Postfachseite);
    const [erster] = await screen.findAllByTestId("feedback-eintrag");
    await fireEvent.click(within(erster).getByRole("button", { expanded: false }));
    const knopf = await screen.findByRole("button", { name: "Erledigt" });
    vi.mocked(setzeFeedbackstatus).mockRejectedValueOnce(new Error("Platte voll"));
    await fireEvent.click(knopf);
    await screen.findByText(/Platte voll/);
    expect(screen.getByRole("button", { expanded: true }).textContent).toContain("Bena");
  });
});

describe("Feedback der Spieler (Schritt 12g)", () => {
  it("zeigt Offenes; Aufklappen heißt gelesen und zeigt Bilder und Bericht", async () => {
    render(Postfachseite);
    const eintraege = await screen.findAllByTestId("feedback-eintrag");
    expect(eintraege).toHaveLength(1);
    expect(eintraege[0].textContent).toContain("Bena");
    await fireEvent.click(within(eintraege[0]).getByRole("button", { expanded: false }));
    await waitFor(() => expect(setzeFeedbackstatus).toHaveBeenCalledWith("a", "gelesen"));
    await waitFor(() => expect(screen.getAllByRole("img")).toHaveLength(2));
    expect(screen.getByText("Zeile aus dem Bericht")).toBeTruthy();
    expect(z.postNeu).toBe(0);

    await fireEvent.click(screen.getByRole("button", { name: "Bild 1 groß zeigen" }));
    expect(screen.getByRole("dialog", { name: "Bild groß" })).toBeTruthy();
  });

  it("lässt Aufgeklapptes unter „Neu“ stehen, bis man es zuklappt", async () => {
    render(Postfachseite);
    await screen.findAllByTestId("feedback-eintrag");
    await fireEvent.click(screen.getByRole("button", { name: /Neu \(1\)/ }));
    await fireEvent.click(screen.getByRole("button", { name: /Bena/ }));
    expect(await screen.findByRole("button", { name: /Neu \(0\)/ })).toBeTruthy();
    expect(screen.getByText("Zeile aus dem Bericht")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: /Bena/, expanded: true }));
    await waitFor(() => expect(screen.queryAllByTestId("feedback-eintrag")).toHaveLength(0));
  });

  it("erledigt, filtert und löscht erst nach Rückfrage", async () => {
    render(Postfachseite);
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
    vi.mocked(ladePostfach).mockResolvedValue(post([]));
    vi.mocked(holePostAb).mockResolvedValue(post([eingang("c", { name: "Dora" })]));
    render(Postfachseite);
    expect((await screen.findByTestId("feedback-leer")).textContent).toContain("Noch keine Post");
    await fireEvent.click(screen.getByRole("button", { name: "Jetzt abholen" }));
    expect((await screen.findByTestId("feedback-eintrag")).textContent).toContain("Dora");
  });
});

describe("Postfach mit Notizen und Kommentaren (0.5.3)", () => {
  beforeEach(() => {
    stand = post([eingang("a")], [structuredClone(notiz)], [kommentar({ freigabe: { text: "Alte Fassung", zeit: 1, fassung: 1 } })]);
  });
  const eintrag = (name: RegExp) => screen.findByRole("button", { name, expanded: false });

  it("zählt alles Neue und trennt die Sorten", async () => {
    render(Postfachseite);
    expect(await screen.findAllByTestId("feedback-eintrag")).toHaveLength(3);
    expect(z.postNeu).toBe(3);
    await fireEvent.click(screen.getByRole("button", { name: "Notizen" }));
    expect(screen.getAllByTestId("feedback-eintrag")).toHaveLength(1);
    expect(screen.getByRole("button", { name: /Offen \(1\)/ })).toBeTruthy();
  });

  it("merkt eine Notiz mit ihrer Fassung als gelesen und führt zum Artikel", async () => {
    render(Postfachseite);
    await fireEvent.click(await eintrag(/Dora/));
    await waitFor(() => expect(setzeNotizstatus).toHaveBeenCalledWith("k", "n1", "2026-12-20T10:00:00Z", "gelesen"));
    await waitFor(() => expect(z.postNeu).toBe(2));
    await fireEvent.click(screen.getByRole("button", { name: "Hafen" }));
    expect(z.flaeche.zeige).toHaveBeenCalledWith(expect.stringContaining("hafen0001"));
    expect(screen.queryByRole("button", { name: "Löschen" })).toBeNull();
  });

  it("gibt genau die gezeigte Fassung frei; Lesen allein entscheidet nichts", async () => {
    render(Postfachseite);
    await fireEvent.click(await eintrag(/Emil/));
    await waitFor(() => expect(entscheideKommentar).toHaveBeenCalledWith("welt00001", "c1", 2, "gelesen"));
    expect(screen.getByText("Alte Fassung")).toBeTruthy();
    expect(screen.getByRole("button", { name: /Offen \(3\)/ })).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Freigeben" }));
    await waitFor(() => expect(entscheideKommentar).toHaveBeenLastCalledWith("welt00001", "c1", 2, "freigeben"));
    expect(await screen.findByRole("button", { name: /Erledigt \(1\)/ })).toBeTruthy();
  });

  it("löscht einen Kommentar erst nach Rückfrage und gibt keinen eines gelöschten Kontos frei", async () => {
    stand.kommentare[0].konto_weg = true;
    render(Postfachseite);
    await fireEvent.click(await eintrag(/Emil/));
    expect(await screen.findByText(/Das Konto ist gelöscht/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Freigeben" })).toBeNull();
    await fireEvent.click(screen.getByRole("button", { name: "Löschen" }));
    expect(entscheideKommentar).not.toHaveBeenCalledWith("welt00001", "c1", 2, "loeschen");
    await fireEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: "Löschen" }));
    await waitFor(() => expect(entscheideKommentar).toHaveBeenCalledWith("welt00001", "c1", 2, "loeschen"));
  });

  it("merkt alles Neue als gelesen, ohne etwas freizugeben", async () => {
    render(Postfachseite);
    await fireEvent.click(await screen.findByRole("button", { name: "Alle als gelesen" }));
    await waitFor(() => expect(z.postNeu).toBe(0));
    expect(entscheideKommentar).toHaveBeenCalledTimes(1);
    expect(stand.kommentare[0].stand).toBe("wartet");
    expect(screen.getAllByTestId("feedback-eintrag")).toHaveLength(3);
  });

  it("zeigt den Text eines Spielers nie als HTML", async () => {
    stand.kommentare[0].text = "<img src=x onerror=alert(1)>";
    render(Postfachseite);
    await fireEvent.click(await eintrag(/Emil/));
    expect(document.querySelector("img")).toBeNull();
  });
});
