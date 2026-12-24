import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  dateiUrl: (pfad: string) => `http://medien.localhost/${pfad}`,
}));

import Hintergrundfilm from "./Hintergrundfilm.svelte";
import type { Menuehintergrund } from "../lib/kern";

// Jeder Test nimmt eigene Dateinamen: Was einmal scheiterte, bleibt bis zum Neustart gemerkt.
const film = (n: string, dazu: Partial<Menuehintergrund> = {}): Menuehintergrund => ({
  pfad: `${n}.mp4`,
  art: "video",
  an: true,
  markierung: "",
  standbild: `${n}.png`,
  vierk: `${n}-4k.mp4`,
  ...dazu,
});
const zeigt = (c: HTMLElement) => c.querySelector("video, img")?.getAttribute("src")?.split("/").pop();

beforeEach(() => {
  vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
  vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
});
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("Hintergrundvideo in Fassungen", () => {
  it("fällt von 4K auf 1080p und dann auf das Standbild zurück", async () => {
    const { container } = render(Hintergrundfilm, { film: film("a"), fassung: "4k" });
    expect(zeigt(container)).toBe("a-4k.mp4");
    await fireEvent.error(container.querySelector("video")!);
    expect(zeigt(container)).toBe("a.mp4");
    await fireEvent.error(container.querySelector("video")!);
    expect(zeigt(container)).toBe("a.png");
    expect(container.querySelector("video")).toBeNull();
  });

  it("nimmt 1080p ohne Angabe und wenn es kein 4K gibt", () => {
    expect(zeigt(render(Hintergrundfilm, { film: film("b") }).container)).toBe("b.mp4");
    expect(zeigt(render(Hintergrundfilm, { film: film("c", { vierk: null }), fassung: "4k" }).container)).toBe("c.mp4");
  });

  it("lädt bei „Standbild“ kein Video", () => {
    const { container } = render(Hintergrundfilm, { film: film("d"), fassung: "standbild" });
    expect(container.querySelector("video")).toBeNull();
    expect(zeigt(container)).toBe("d.png");
  });

  it("wartet nicht ewig auf ein Video, das nie beginnt", async () => {
    vi.useFakeTimers();
    const { container } = render(Hintergrundfilm, { film: film("e"), fassung: "1080p" });
    await vi.advanceTimersByTimeAsync(21_000);
    expect(zeigt(container)).toBe("e.png");
  });

  it("gibt das Video beim Verlassen frei, ohne es für gescheitert zu halten", async () => {
    const { container, unmount } = render(Hintergrundfilm, { film: film("f") });
    const video = container.querySelector("video")!;
    unmount();
    expect(video.hasAttribute("src")).toBe(false);
    await fireEvent.error(video);
    expect(zeigt(render(Hintergrundfilm, { film: film("f") }).container)).toBe("f.mp4");
  });
});
