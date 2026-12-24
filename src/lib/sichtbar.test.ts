import { afterEach, expect, test, vi } from "vitest";
import { sobaldSichtbar } from "./sichtbar";

afterEach(() => vi.unstubAllGlobals());

test("Ein verdeckter Baum wird erst eingepasst, wenn er zu sehen ist, und nur einmal", () => {
  let melde = () => {};
  const trenne = vi.fn();
  vi.stubGlobal("ResizeObserver", class { constructor(f: () => void) { melde = f; } observe() {} disconnect = trenne; });
  const f = document.createElement("div");
  document.body.append(f);
  let breite = 0;
  f.getBoundingClientRect = () => ({ width: breite }) as DOMRect;
  const tun = vi.fn();
  sobaldSichtbar(f, tun);
  melde();
  expect(tun).not.toHaveBeenCalled();
  breite = 900;
  melde();
  expect(tun).toHaveBeenCalledTimes(1);
  expect(trenne).toHaveBeenCalled();
  sobaldSichtbar(f, tun);
  expect(tun).toHaveBeenCalledTimes(2);
});
