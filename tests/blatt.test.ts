// Zeichnen und Schreiben auf einem Blatt (0.6.17). Alles erfunden.
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";

vi.mock("../src/lib/kern", async (o) => ({ ...(await o<typeof import("../src/lib/kern")>()), ladeBlatt: vi.fn(), speichereBlatt: vi.fn(() => Promise.resolve()) }));
import { ladeBlatt, speichereBlatt } from "../src/lib/kern";
import { abstand, alsText, leseStriche, radiere, weg } from "../src/lib/blatt";
import Blattzeichner from "../src/ansichten/kampagne/Blattzeichner.svelte";

const zeige = async (stand: Partial<Awaited<ReturnType<typeof ladeBlatt>>>) => {
  vi.mocked(ladeBlatt).mockResolvedValue({ bogen: "", notizen: [], von: {}, ...stand });
  const r = render(Blattzeichner, { kampagne: "k1", datei: "d1", src: "x.png", alt: "Gartenplan", zoom: 1 });
  await waitFor(() => expect(ladeBlatt).toHaveBeenCalledWith("k1", "d1"));
  await new Promise((f) => setTimeout(f));
  const flaeche = r.container.querySelector<HTMLElement>(".blatt")!;
  flaeche.getBoundingClientRect = () => ({ left: 0, top: 0, width: 1000, height: 1400 }) as DOMRect;
  const zieh = async (...p: [number, number][]) => {
    const e = (art: string, [clientX, clientY]: [number, number]) => fireEvent(flaeche, Object.assign(new MouseEvent(art, { bubbles: true, cancelable: true, clientX, clientY, button: 0 }), { isPrimary: true, pointerId: 1 }));
    await e("pointerdown", p[0]);
    for (const q of p.slice(1)) await e("pointermove", q);
    await e("pointerup", p[p.length - 1]);
  };
  return { ...r, flaeche, zieh };
};
const letzte = () => vi.mocked(speichereBlatt).mock.lastCall!;
beforeEach(() => vi.clearAllMocks());

describe("Blatt zum Beschreiben", () => {
  it("speichert Striche am eigenen Bogen und nimmt sie zurück", async () => {
    const { container, zieh } = await zeige({ bogen: "b1" });
    await zieh([10, 10], [50, 50]);
    expect(container.querySelectorAll("path")).toHaveLength(0);
    await fireEvent.click(screen.getByRole("button", { name: "Stift" }));
    await fireEvent.click(screen.getByRole("button", { name: "Rot" }));
    await zieh([10, 10], [50, 50], [90, 20]);
    await zieh([200, 200], [300, 300]);
    expect(container.querySelectorAll("path")).toHaveLength(2);
    await waitFor(() => expect(speichereBlatt).toHaveBeenCalled(), { timeout: 2000 });
    const [bogen, blatt, setze, weg_] = letzte();
    expect([bogen, blatt, weg_]).toEqual(["b1", "k1/d1", []]);
    expect(setze).toHaveLength(1);
    expect(setze[0].striche).toBe("rot 18 100,100 500,500 900,200\nrot 18 2000,2000 3000,3000");
    await fireEvent.click(screen.getByRole("button", { name: "Rückgängig" }));
    await fireEvent.click(screen.getByRole("button", { name: "Rückgängig" }));
    expect(container.querySelectorAll("path")).toHaveLength(0);
    await waitFor(() => expect(letzte()[3]).toEqual([setze[0].id]), { timeout: 2000 });
  });
  it("schreibt Text, ändert ihn und radiert ihn weg", async () => {
    const { flaeche } = await zeige({ bogen: "b1" });
    await fireEvent.click(screen.getByRole("button", { name: "Schreiben" }));
    await fireEvent.click(flaeche, { clientX: 300, clientY: 700 });
    const feld = await screen.findByLabelText("Text auf dem Blatt");
    await fireEvent.input(feld, { target: { value: "Hier Minze" } });
    await fireEvent.blur(feld);
    await waitFor(() => expect(letzte()[2][0]).toMatchObject({ text: "Hier Minze", x: 3000, y: 7000, farbe: "schwarz" }), { timeout: 2000 });
    await fireEvent.click(screen.getByRole("button", { name: "Radierer" }));
    await fireEvent.click(screen.getByRole("button", { name: "Hier Minze" }));
    expect(screen.queryByText("Hier Minze")).toBeNull();
    await waitFor(() => expect(letzte()[3]).toHaveLength(1), { timeout: 2000 });
  });
  it("speichert beim Schließen, was noch wartet", async () => {
    const { zieh, unmount } = await zeige({ bogen: "b1" });
    await fireEvent.click(screen.getByRole("button", { name: "Stift" }));
    await zieh([10, 10], [50, 50]);
    expect(speichereBlatt).not.toHaveBeenCalled();
    unmount();
    await waitFor(() => expect(speichereBlatt).toHaveBeenCalledTimes(1), { timeout: 300 });
  });
  it("behält Ungespeichertes nach einem Fehler", async () => {
    vi.mocked(speichereBlatt).mockRejectedValueOnce(new Error("belegt"));
    const { zieh } = await zeige({ bogen: "b1" });
    await fireEvent.click(screen.getByRole("button", { name: "Stift" }));
    await zieh([10, 10], [50, 50]);
    await fireEvent.click(await screen.findByRole("button", { name: "Nochmal speichern" }, { timeout: 2000 }));
    await waitFor(() => expect(speichereBlatt).toHaveBeenCalledTimes(2));
    expect(letzte()[2]).toHaveLength(1);
  });
  it("zeigt der Spielleitung alles, ohne dass sie zeichnen kann", async () => {
    const { container } = await zeige({ notizen: [{ id: "a", striche: "blau 18 1,1 90,90" }, { id: "b", text: "Teich", x: 1, y: 1 }], von: { a: "Alva", b: "Bero" } });
    expect(await screen.findByText("Teich")).toBeTruthy();
    expect(container.querySelectorAll("path")).toHaveLength(1);
    expect(screen.queryByRole("button", { name: "Stift" })).toBeNull();
    expect(screen.getByLabelText("Notizen von")).toBeTruthy();
  });
  it("kommt mit einem Charakter ohne Namen zurecht", async () => {
    const { container } = await zeige({ notizen: [{ id: "a", striche: "blau 18 1,1 90,90" }], von: { a: "" } });
    expect(await screen.findByRole("option", { name: "Ohne Namen" })).toBeTruthy();
    expect(container.querySelectorAll("path")).toHaveLength(1);
  });
  it("liest auch Kaputtes, ohne zu stolpern, und radiert nur Berührtes", () => {
    expect(leseStriche("lila 9999 1,2 x,y 3,4\n\nrot\nrot 18")).toEqual([{ farbe: "schwarz", dicke: 400, punkte: [[1, 2], [3, 4]] }]);
    const s = leseStriche("rot 18 0,0 1000,0\nblau 18 0,5000 1000,5000");
    expect(abstand(s[0], 500, 100)).toBe(100);
    expect(radiere([{ id: "a", striche: alsText(s) }, { id: "b", striche: "rot 18 9000,9000" }], 500, 40)).toEqual([{ id: "a", striche: "blau 18 0,5000 1000,5000" }]);
    expect(weg([[5, 5]])).toBe("M5 5L6 5");
  });
});
