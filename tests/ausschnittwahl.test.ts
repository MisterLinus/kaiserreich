// Die Vorschau beim Wählen des Bildausschnitts hat dieselbe Form wie der Steckbrief (0.4.9).
import { fireEvent, render } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";
import Ausschnittwahl from "../src/ansichten/Ausschnittwahl.svelte";

vi.mock("../src/lib/kern", async (echt) => ({ ...(await echt<typeof import("../src/lib/kern")>()), dateiUrl: (p: string) => `medien://${p}` }));

it("zeigt den Rahmen mit dem Bild und gleich in seiner Form", async () => {
  const { container, rerender } = render(Ausschnittwahl, { bild: "a.png", titel: "Anna", mitte: null, onwahl: () => {} });
  const rahmen = () => container.querySelector(".portraet")!.classList;
  const lade = async (b: number, h: number) => {
    const bild = container.querySelector<HTMLImageElement>(".gross img")!;
    Object.defineProperties(bild, { naturalWidth: { value: b, configurable: true }, naturalHeight: { value: h, configurable: true } });
    await fireEvent.load(bild);
  };
  expect(rahmen().contains("wartet")).toBe(true);
  await lade(1000, 1040);
  expect([rahmen().contains("wartet"), rahmen().contains("quadrat")]).toEqual([false, true]);
  await rerender({ bild: "b.png" });
  expect(rahmen().contains("wartet"), "das nächste Bild kann anders sein").toBe(true);
  await lade(1000, 1100);
  expect([rahmen().contains("wartet"), rahmen().contains("quadrat")]).toEqual([false, false]);
  await rerender({ bild: "fehlt.png" });
  await fireEvent.error(container.querySelector(".gross img")!);
  expect([rahmen().contains("wartet"), rahmen().contains("quadrat")]).toEqual([false, false]);
});
