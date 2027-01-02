// Aufgeklappte Auswahllisten in Rabenschwarz (0.6.29).
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { rabenlisten } from "./rabenliste";

const feld = () => document.querySelector("select")!;
const taste = (key: string, mehr = {}) => feld().dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, ...mehr }));

describe("Auswahllisten in Rabenschwarz", () => {
  beforeAll(() => {
    vi.stubGlobal("CSS", { supports: () => true });
    rabenlisten();
  });
  beforeEach(() => {
    vi.useFakeTimers();
    document.body.innerHTML = '<select style="width: 7em"><option>a</option></select>';
    document.documentElement.dataset.farbwelt = "raben";
    vi.spyOn(feld(), "matches").mockReturnValue(false);
  });
  afterEach(() => {
    vi.useRealTimers();
    delete document.documentElement.dataset.farbwelt;
  });

  it("gelten nur, solange die Liste offen ist, und geben dem Feld sein Maß zurück", () => {
    feld().dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(feld().classList.contains("rabenliste")).toBe(true);
    vi.mocked(feld().matches).mockReturnValue(true);
    vi.advanceTimersByTime(5000);
    expect(feld().classList.contains("rabenliste")).toBe(true);
    vi.mocked(feld().matches).mockReturnValue(false);
    vi.advanceTimersByTime(300);
    expect(feld().classList.contains("rabenliste")).toBe(false);
    expect(feld().style.width).toBe("7em");
  });

  it("kommen nicht, wenn eine Taste nur weiterschaltet, das Feld gesperrt ist oder ein anderes Design gilt", () => {
    taste("ArrowDown");
    expect(feld().classList.contains("rabenliste")).toBe(false);
    feld().disabled = true;
    feld().dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(feld().classList.contains("rabenliste")).toBe(false);
    feld().disabled = false;
    document.documentElement.dataset.farbwelt = "valcon";
    taste(" ");
    expect(feld().classList.contains("rabenliste")).toBe(false);
  });

  it("lassen Escape nicht an das Fenster dahinter", () => {
    const dahinter = vi.fn();
    window.addEventListener("keydown", dahinter);
    taste("Escape");
    expect(dahinter).toHaveBeenCalledTimes(1);
    feld().dispatchEvent(new Event("pointerdown", { bubbles: true }));
    taste("Escape");
    expect(dahinter).toHaveBeenCalledTimes(1);
    window.removeEventListener("keydown", dahinter);
  });
});
