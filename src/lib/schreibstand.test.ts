import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ungespeichert } from "./ungespeichert.svelte";
import { liegengeblieben, Schreibstand } from "./schreibstand.svelte";

beforeEach(() => liegengeblieben.vergiss());
afterEach(() => vi.useRealTimers());
const neu = (fertig: (t: string) => unknown, text = "alt") => new Schreibstand(text, () => "Vorbereitung", () => fertig);

describe("Speichern beim Schreiben (0.6.15)", () => {
  it("behält den Text, wenn das Speichern misslingt, und versucht es noch einmal", async () => {
    const fertig = vi.fn().mockResolvedValueOnce(false).mockResolvedValue(true);
    const s = neu(fertig);
    s.wert = "Nachtwache";
    expect(await s.sichere()).toBe(false);
    expect([s.wert, !!s.fehler]).toEqual(["Nachtwache", true]);
    expect(await s.sichere()).toBe(true);
    expect(fertig).toHaveBeenCalledTimes(2);
    expect(fertig).toHaveBeenLastCalledWith("Nachtwache");
    expect(s.fehler).toBeNull();
    await s.sichere();
    expect(fertig).toHaveBeenCalledTimes(2);
  });
  it("lässt sich von einem Stand von außen den ungespeicherten Text nicht nehmen", async () => {
    let brich = (_: Error) => {};
    const s = neu(() => new Promise((_, nein) => (brich = nein)));
    s.wert = "meins";
    const lauf = s.sichere();
    s.nimm("von außen");
    brich(new Error("Platte voll"));
    expect(await lauf).toBe(false);
    expect([s.wert, s.fehler]).toEqual(["meins", "Error: Platte voll"]);
  });
  it("legt den Text bereit, wenn das Feld verschwindet, und zeigt ihn nur am passenden Feld", async () => {
    const s = neu(() => false);
    s.wert = "Nachtwache";
    s.ende();
    await vi.waitFor(() => expect(liegengeblieben.liste).toHaveLength(1));
    expect(liegengeblieben.fuer("", "Protokoll", "alt")).toBeNull();
    expect(liegengeblieben.fuer("", "Vorbereitung", "anderer Text")).toBeNull();
    expect(liegengeblieben.fuer("", "Vorbereitung", "alt")?.text).toBe("Nachtwache");
  });
  it("lässt einen älteren Fehlschlag den neueren Text nicht ersetzen", async () => {
    const offen: ((v: boolean) => void)[] = [];
    const fertig = vi.fn(() => new Promise<boolean>((ja) => offen.push(ja)));
    const s = neu(fertig);
    s.wert = "A";
    const eins = s.sichere();
    s.wert = "B";
    const zwei = s.sichere();
    expect(fertig).toHaveBeenCalledTimes(1); // nacheinander, sonst überholt A am Ende B
    offen[0](false);
    expect(await eins).toBe(false);
    await vi.waitFor(() => expect(fertig).toHaveBeenLastCalledWith("B"));
    offen[1](true);
    expect(await zwei).toBe(true);
    expect([s.wert, s.fehler]).toEqual(["B", null]);
  });
  it("speichert vor dem Sperren und fragt, wenn es nicht geht", async () => {
    const fertig = vi.fn().mockResolvedValueOnce(true).mockResolvedValue(false);
    const s = neu(fertig);
    s.wache(1);
    s.wert = "Nachtwache";
    expect(await ungespeichert.pruefe()).toBe(true);
    expect(fertig).toHaveBeenCalledWith("Nachtwache");
    s.wert = "Frühwache";
    const lauf = ungespeichert.pruefe();
    await vi.waitFor(() => expect(ungespeichert.frage?.namen).toEqual(["Vorbereitung"]));
    ungespeichert.frage!.antworte("verwerfen");
    expect(await lauf).toBe(true);
    const bisher = fertig.mock.calls.length;
    s.ende();
    expect(fertig).toHaveBeenCalledTimes(bisher);
    expect([ungespeichert.offen(), liegengeblieben.liste]).toEqual([[], []]);
  });
  it("wartet beim Tippen und meldet Gespeichertes nicht als offen", async () => {
    vi.useFakeTimers();
    const fertig = vi.fn().mockResolvedValue(undefined);
    const s = neu(fertig);
    s.wert = "a";
    s.tippt();
    await vi.advanceTimersByTimeAsync(1000);
    expect(fertig).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(600);
    expect(fertig).toHaveBeenCalledOnce();
    expect(await s.sichere()).toBe(true);
    s.ende();
    expect(liegengeblieben.liste).toEqual([]);
  });
});
