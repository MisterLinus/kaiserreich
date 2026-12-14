import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("./lib/kern", async (original) => ({
  ...(await original<typeof import("./lib/kern")>()),
  ladeAppInfo: vi.fn(),
  ladeDatenort: vi.fn(),
  ladeArbeitsbereiche: vi.fn(),
  legeArbeitsbereichAn: vi.fn(),
  ladeAussehen: vi.fn(),
  hintergrundUrl: vi.fn(() => null),
}));

import App from "./App.svelte";
import {
  ladeAppInfo,
  ladeArbeitsbereiche,
  ladeAussehen,
  ladeDatenort,
  legeArbeitsbereichAn,
  type Arbeitsbereich,
  type Aussehen,
} from "./lib/kern";

const welt: Arbeitsbereich = { id: "abcdefgh12345", name: "World of Empire", art: "welt", ordner: "World of Empire", problem: null };
const standard: Aussehen = { design: "system", hintergrund_staerke: 35, schrift: "standard", schriftgrad: 100, sparmodus: false };

beforeEach(() => {
  vi.resetAllMocks();
  document.documentElement.removeAttribute("data-design");
  vi.mocked(ladeAppInfo).mockResolvedValue({ name: "Kaiserreich", version: "9.9.9", formatversion: 1 });
  vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "E:\\Kaiserreich-Daten", art: "stick" });
  vi.mocked(ladeArbeitsbereiche).mockResolvedValue([]);
  vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: standard, hintergrund_pfad: null, warnung: null });
});

describe("Startseite", () => {
  it("zeigt Version und Arbeitsbereiche, aber keinen Datenordner", async () => {
    render(App);
    expect((await screen.findByTestId("version")).textContent).toBe("Version 9.9.9");
    expect(screen.getByText(/Noch keiner vorhanden/)).toBeTruthy();
    expect(screen.queryByTestId("datenort"), "der Datenordner steht nicht auf der Startseite").toBeNull();
  });

  it("zeigt Datenordner und Aussehen in den Einstellungen und führt zurück", async () => {
    render(App);
    await fireEvent.click(await screen.findByRole("button", { name: "Einstellungen" }));
    expect(screen.getByTestId("datenort").textContent).toBe("E:\\Kaiserreich-Daten");
    expect(screen.getByText(/Stick-Modus/)).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Aussehen" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Arbeitsbereiche" })).toBeNull();

    await fireEvent.click(screen.getByRole("button", { name: "Zurück" }));
    expect(screen.getByRole("heading", { name: "Arbeitsbereiche" })).toBeTruthy();
    expect(screen.queryByTestId("datenort")).toBeNull();
  });

  it("erscheint im gespeicherten Design", async () => {
    vi.mocked(ladeAussehen).mockResolvedValue({ aussehen: { ...standard, design: "hell" }, hintergrund_pfad: null, warnung: null });
    render(App);
    await screen.findByRole("heading", { name: "Arbeitsbereiche" });
    expect(document.documentElement.dataset.design).toBe("hell");
  });

  it("meldet verständlich, wenn der Kern nicht antwortet", async () => {
    vi.mocked(ladeDatenort).mockRejectedValue({ art: "kein_datenort", meldung: "Es ließ sich kein Datenordner bestimmen." });
    render(App);
    const meldung = await screen.findByRole("alert");
    expect(meldung.textContent).toContain("kein Datenordner");
    expect(meldung.textContent).toContain("Fehler:");
  });

  it("listet Arbeitsbereiche und zeigt beschädigte mit Hinweis in Worten", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([
      welt,
      { id: null, name: "Kaputt", art: null, ordner: "Kaputt", problem: "Die Einstellungsdatei ist nicht lesbar." },
    ]);
    render(App);
    expect(await screen.findByText("World of Empire")).toBeTruthy();
    expect(screen.getByText("Welt", { selector: ".marke" })).toBeTruthy();
    expect(screen.getByText(/Einstellungsdatei ist nicht lesbar/).textContent).toContain("Achtung:");
  });

  it("legt einen Arbeitsbereich an und zeigt ihn danach", async () => {
    vi.mocked(legeArbeitsbereichAn).mockResolvedValue(welt);
    render(App);
    const knopf = (await screen.findByRole("button", { name: "Arbeitsbereich anlegen" })) as HTMLButtonElement;
    expect(knopf.disabled).toBe(true);

    await fireEvent.input(screen.getByLabelText("Name"), { target: { value: "World of Empire" } });
    await fireEvent.change(screen.getByLabelText("Art"), { target: { value: "kampagne" } });
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([welt]);
    await fireEvent.click(knopf);

    expect(legeArbeitsbereichAn).toHaveBeenCalledWith("World of Empire", "kampagne");
    expect(await screen.findByText("Ordner „World of Empire“")).toBeTruthy();
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("");
  });

  it("zeigt die Meldung des Kerns, wenn der Name vergeben ist", async () => {
    vi.mocked(legeArbeitsbereichAn).mockRejectedValue({
      art: "name_vergeben",
      meldung: "Es gibt bereits einen Arbeitsbereich mit dem Namen „Novel“.",
    });
    render(App);
    await fireEvent.input(await screen.findByLabelText("Name"), { target: { value: "Novel" } });
    await fireEvent.click(screen.getByRole("button", { name: "Arbeitsbereich anlegen" }));
    expect((await screen.findByRole("alert")).textContent).toContain("bereits einen Arbeitsbereich");
    expect((screen.getByLabelText("Name") as HTMLInputElement).value).toBe("Novel");
  });
});
