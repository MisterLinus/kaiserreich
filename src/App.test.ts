import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/svelte";

vi.mock("./lib/kern", async (original) => ({
  ...(await original<typeof import("./lib/kern")>()),
  ladeAppInfo: vi.fn(),
  ladeDatenort: vi.fn(),
  ladeArbeitsbereiche: vi.fn(),
  legeArbeitsbereichAn: vi.fn(),
}));

import App from "./App.svelte";
import { ladeAppInfo, ladeArbeitsbereiche, ladeDatenort, legeArbeitsbereichAn, type Arbeitsbereich } from "./lib/kern";

const welt: Arbeitsbereich = { id: "abcdefgh12345", name: "World of Empire", art: "welt", ordner: "World of Empire", problem: null };

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(ladeAppInfo).mockResolvedValue({ name: "Kaiserreich", version: "9.9.9", formatversion: 1 });
  vi.mocked(ladeDatenort).mockResolvedValue({ pfad: "E:\\Kaiserreich-Daten", art: "stick" });
  vi.mocked(ladeArbeitsbereiche).mockResolvedValue([]);
});

describe("Startseite", () => {
  it("zeigt Version, Datenordner und Stick-Modus", async () => {
    render(App);
    expect((await screen.findByTestId("version")).textContent).toBe("Version 9.9.9");
    expect(screen.getByTestId("datenort").textContent).toBe("E:\\Kaiserreich-Daten");
    expect(screen.getByText(/Stick-Modus/)).toBeTruthy();
    expect(screen.getByText(/Noch keiner vorhanden/)).toBeTruthy();
  });

  it("meldet verständlich, wenn der Kern nicht antwortet", async () => {
    vi.mocked(ladeDatenort).mockRejectedValue({ art: "kein_datenort", meldung: "Es ließ sich kein Datenordner bestimmen." });
    render(App);
    expect((await screen.findByRole("alert")).textContent).toContain("kein Datenordner");
  });

  it("listet Arbeitsbereiche und zeigt beschädigte mit Hinweis", async () => {
    vi.mocked(ladeArbeitsbereiche).mockResolvedValue([
      welt,
      { id: null, name: "Kaputt", art: null, ordner: "Kaputt", problem: "Die Einstellungsdatei ist nicht lesbar." },
    ]);
    render(App);
    expect(await screen.findByText("World of Empire")).toBeTruthy();
    expect(screen.getByText("Welt", { selector: ".marke" })).toBeTruthy();
    expect(screen.getByRole("note").textContent).toContain("nicht lesbar");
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
