import { fireEvent, render } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

vi.mock("../../lib/kern", async (original) => ({ ...(await original<typeof import("../../lib/kern")>()), dateiUrl: (p: string) => `bild:${p}` }));
vi.mock("../../lib/kifigur", async (original) => ({
  ...(await original<typeof import("../../lib/kifigur")>()),
  mimik: (_: unknown, __: unknown, fehlt: string[]) => (fehlt.length ? null : "tinka.webp"),
}));

import type { Kiprofilanzeige } from "../../lib/kern";
import Profilkopf from "./Profilkopf.svelte";

const tinka = { profil: { figur: { farbe: "#336699", emblem: "feder" } } } as unknown as Kiprofilanzeige;

it("zeigt den Kopf der Figur, sonst ihr Emblem, sonst das Zeichen der KI", async () => {
  const { container, unmount } = render(Profilkopf, { von: tinka });
  expect(container.querySelector("img")!.getAttribute("src")).toBe("bild:tinka.webp");
  await fireEvent.error(container.querySelector("img")!);
  expect(container.querySelector("img"), "fehlt das Bild, kommt das Emblem").toBeNull();
  expect(container.querySelector(".kopf")!.childElementCount).toBe(1);
  unmount();
  const ohne = render(Profilkopf, { von: undefined }).container;
  expect(ohne.querySelector("img")).toBeNull();
  expect(ohne.querySelector(".kopf")!.childElementCount).toBe(1);
});
