import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render } from "@testing-library/svelte";

vi.mock("../lib/kern", async (original) => ({
  ...(await original<typeof import("../lib/kern")>()),
  dateiUrl: (pfad: string) => `http://medien.localhost/${pfad}`,
}));

import Szenenfilm from "./Szenenfilm.svelte";

/** Ein Web-Audio-Ersatz, der mitzählt, was klingt. */
class Klangprobe {
  static alle: Klangprobe[] = [];
  state = "running";
  currentTime = 1;
  destination = {};
  offen = 0;
  constructor() {
    Klangprobe.alle.push(this);
  }
  private knoten = () => {
    const k: Record<string, unknown> = {};
    for (const n of ["gain", "threshold", "knee", "ratio", "attack", "release"]) k[n] = { value: 0, setTargetAtTime: () => {}, cancelScheduledValues: () => {} };
    k.connect = (ziel: unknown) => ziel;
    return k;
  };
  createGain = this.knoten;
  createDynamicsCompressor = this.knoten;
  createBufferSource = () => ({ ...this.knoten(), start: () => this.offen++, stop: () => this.offen-- });
  decodeAudioData = async () => ({ duration: 100 });
  resume = async () => {};
  close = vi.fn(async () => {});
}

const szene = { format: 1, dauer: 100, spuren: ["musik.ogg", "hafen.ogg"] };
const lang = (n: string, dazu = {}) => ({ ordner: `C:\\${n}`, film: `${n}.mp4`, vierk: `${n}-4k.mp4`, szene, groesse: 5, ...dazu });
const zeigt = (c: HTMLElement) => c.querySelector("video")?.getAttribute("src")?.split("/").pop();
let bildruf: ((jetzt: number, info: { mediaTime: number }) => void) | null;
let laeuft: boolean;

beforeEach(() => {
  Klangprobe.alle = [];
  bildruf = null;
  laeuft = false;
  const p = HTMLVideoElement.prototype as unknown as Record<string, unknown>;
  p.requestVideoFrameCallback = (f: typeof bildruf) => ((bildruf = f), 1);
  p.cancelVideoFrameCallback = () => (bildruf = null);
  vi.spyOn(HTMLMediaElement.prototype, "play").mockImplementation(async () => void (laeuft = true));
  vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(function (this: HTMLMediaElement) {
    laeuft = false;
    this.dispatchEvent(new Event("pause"));
  });
  vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
  vi.spyOn(HTMLMediaElement.prototype, "paused", "get").mockImplementation(() => !laeuft);
  vi.spyOn(HTMLMediaElement.prototype, "readyState", "get").mockReturnValue(4);
  vi.stubGlobal("AudioContext", Klangprobe);
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.stubGlobal("fetch", vi.fn(async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(8) })));
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});
const warte = () => new Promise((r) => setTimeout(r, 20));

describe("lange Fassung mit eigenem Ton", () => {
  it("spielt stumm ab, den Ton daneben, und beendet beides beim Verlassen", async () => {
    const ontonlage = vi.fn();
    const { container, unmount } = render(Szenenfilm, { lang: lang("a"), ton: 0.4, ontonlage });
    expect(container.querySelector("video")!.muted).toBe(true);
    await warte();
    const ctx = Klangprobe.alle[0];
    expect(ctx.offen).toBe(2);
    bildruf!(0, { mediaTime: 0.1 });
    expect(ontonlage).toHaveBeenLastCalledWith(true);

    const video = container.querySelector("video")!;
    unmount();
    expect([ctx.offen, laeuft, bildruf, video.hasAttribute("src")]).toEqual([0, false, null, false]);
    expect(ontonlage).toHaveBeenLastCalledWith(false);
    await new Promise((r) => setTimeout(r, 100));
    expect(ctx.close).toHaveBeenCalled();
  });

  it("lädt ohne Ton keine Klänge und lässt nach dem Verlassen nichts nachkommen", async () => {
    const still = render(Szenenfilm, { lang: lang("b"), ton: 0 });
    await warte();
    expect(fetch).not.toHaveBeenCalled();
    still.unmount();

    const { unmount } = render(Szenenfilm, { lang: lang("c"), ton: 0.4 });
    unmount();
    await warte();
    expect(Klangprobe.alle.every((c) => c.offen === 0)).toBe(true);
  });

  it("hält unter dem Bildschirmschoner an und beginnt nicht neu, wenn das Menü seine Angaben neu lädt", async () => {
    const { container, rerender } = render(Szenenfilm, { lang: lang("d"), ton: 0.4 });
    await warte();
    const video = container.querySelector("video");
    await rerender({ lang: { ...lang("d"), szene: { ...szene } } });
    expect(container.querySelector("video")).toBe(video);
    expect(video!.hasAttribute("src")).toBe(true);
    expect(Klangprobe.alle).toHaveLength(1);
    await rerender({ angehalten: true });
    expect([laeuft, Klangprobe.alle[0].offen]).toEqual([false, 0]);
  });

  it("meldet jede volle Runde", async () => {
    const onrunde = vi.fn();
    render(Szenenfilm, { lang: lang("e"), onrunde });
    for (const t of [50, 99.97, 0.01, 0.04]) bildruf!(0, { mediaTime: t });
    expect(onrunde).toHaveBeenCalledTimes(1);
  });

  it("fällt von 4K auf 1080p zurück und meldet sich ab, wenn beides scheitert", async () => {
    const onscheitern = vi.fn();
    const { container } = render(Szenenfilm, { lang: lang("f"), fassung: "4k", onscheitern });
    expect(zeigt(container)).toBe("f-4k.mp4");
    await fireEvent.error(container.querySelector("video")!);
    expect(zeigt(container)).toBe("f.mp4");
    await fireEvent.error(container.querySelector("video")!);
    expect(container.querySelector("video")).toBeNull();
    expect(onscheitern).toHaveBeenCalled();
  });
});
