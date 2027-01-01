import { mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Auswahl from "./Auswahl.svelte";

const moeglichkeiten = [{ wert: "", anzeige: "Auswählen …" }, { wert: "a", anzeige: "Anna" }];
let app: Record<string, unknown> | undefined;
afterEach(() => app && unmount(app));

async function waehle(props: { wert: string }, onchange?: () => void) {
  document.body.innerHTML = "";
  app = mount(Auswahl, { target: document.body, props: { beschriftung: "Wer", moeglichkeiten, onchange, get wert() { return props.wert; }, set wert(x) { props.wert = x; } } as never });
  const feld = document.querySelector("select")!;
  feld.value = "a";
  feld.dispatchEvent(new Event("change", { bubbles: true }));
  await tick();
  await Promise.resolve();
  return feld;
}

describe("Auswahl", () => {
  it("zeigt wieder die leere Zeile, wenn die Wahl nur etwas anstößt (0.6.27)", async () => {
    const gesehen = vi.fn();
    const feld = await waehle({ get wert() { return ""; }, set wert(x) { gesehen(x); } });
    expect(gesehen).toHaveBeenCalledWith("a");
    expect(feld.value).toBe("");
  });
  it("behält eine gewöhnliche Wahl und meldet sie weiter", async () => {
    const gemeldet = vi.fn();
    const feld = await waehle({ wert: "" }, gemeldet);
    expect([feld.value, gemeldet.mock.calls.length]).toEqual(["a", 1]);
  });
});
