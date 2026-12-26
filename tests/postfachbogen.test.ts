// Hinweise zu den Charakterbögen im Postfach (0.6.4). Alles erfunden.
import { expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
vi.mock("../src/lib/kern", async (original) => ({ ...(await original<typeof import("../src/lib/kern")>()), hoere: vi.fn(() => Promise.resolve(() => {})), ladePostfach: vi.fn(), setzeBogenpost: vi.fn(), bogenpunktPasst: vi.fn() }));
const { z } = vi.hoisted(() => ({ z: { darfPenPaper: true, postNeu: 0, flaeche: { zeige: vi.fn() } } }));
vi.mock("../src/lib/zustand.svelte", () => ({ holeZustand: () => z }));
import * as kern from "../src/lib/kern";
import { bogensatz } from "../src/lib/postfach";
import Postfachseite from "../src/seiten/Postfachseite.svelte";

const punkt = (schluessel: string, text: string, mehr = {}) => ({ schluessel, text, stelle: "probe:harken", bewusst: false, passt: false, ...mehr });
const post = (punkte: ReturnType<typeof punkt>[], status: kern.Feedbackstatus = "neu"): kern.Bogenpost => ({ id: "B1", charakter: "Tinka", konto: "k1", name: "Bena", zeit: 1, status, punkte });

it("sammelt je Charakter alles in einem Eintrag und hakt einzeln ab", async () => {
  let da = post([punkt("a", "3 Punkte zu viel."), punkt("b", "Zu früh gewählt."), punkt("c", "Wuchs +1: Segen.", { bewusst: true })]);
  vi.mocked(kern.ladePostfach).mockImplementation(async () => ({ feedback: [], notizen: [], kommentare: [], boegen: [da] }));
  vi.mocked(kern.setzeBogenpost).mockImplementation(async (_, status) => void (da = { ...da, status }));
  vi.mocked(kern.bogenpunktPasst).mockImplementation(async (_, s, passt) => void (da = { ...da, punkte: da.punkte.map((p) => (p.schluessel === s ? { ...p, passt } : p)) }));
  render(Postfachseite);
  await fireEvent.click(await screen.findByRole("button", { name: /Tinka: 2 Stellen passen nicht zu den Regeln/ }));
  await waitFor(() => expect(kern.setzeBogenpost).toHaveBeenCalledWith("B1", "gelesen"));
  expect(z.postNeu).toBe(0);
  within(screen.getByRole("list", { name: "Bewusst abweichend" })).getByText("Wuchs +1: Segen.");
  await fireEvent.click(screen.getAllByRole("button", { name: "Passt so" })[0]);
  await waitFor(() => within(screen.getByRole("list", { name: "Von dir abgehakt" })).getByText("3 Punkte zu viel."));
  await fireEvent.click(screen.getByRole("button", { name: "Bogen öffnen" }));
  expect(z.flaeche.zeige).toHaveBeenCalledWith("bogen:B1");
  expect(bogensatz(post([punkt("a", "", { passt: true })]))).toBe("Tinka: alles abgehakt");
  expect(bogensatz(post([punkt("a", "", { bewusst: true })]))).toBe("Tinka: nur bewusste Abweichungen");
});
