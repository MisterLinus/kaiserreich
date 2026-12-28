// Der Zähler am Bogen, wenn die Änderung von der anderen Seite kommt (0.6.10).
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, expect, it, vi } from "vitest";
import Vorrat from "../src/ansichten/bogen/Vorrat.svelte";

afterEach(cleanup);
const feld = () => screen.getByLabelText("Leben, Stand") as HTMLInputElement;
const kasten = () => screen.getByRole("group", { name: "Leben" });

it("nimmt niemandem die Zahl weg, der gerade tippt", async () => {
  const onsetze = vi.fn();
  const { rerender } = render(Vorrat, { name: "Leben", aktuell: 20, onsetze });
  await fireEvent.focus(feld());
  feld().value = "-5";
  await rerender({ aktuell: 18 });
  expect(feld().value).toBe("-5");
  await fireEvent.change(feld());
  expect(onsetze).toHaveBeenCalledWith(13);
  await fireEvent.blur(feld());
  await rerender({ aktuell: 13 });
  expect(feld().value).toBe("13");
});

it("leuchtet nur bei fremden Änderungen auf", async () => {
  const { rerender } = render(Vorrat, { name: "Leben", aktuell: 20, onsetze: vi.fn() });
  expect(kasten().classList.contains("frisch")).toBe(false);
  await fireEvent.click(screen.getByLabelText("Leben: eins weniger"));
  await rerender({ aktuell: 19 });
  expect(kasten().classList.contains("frisch")).toBe(false);
  cleanup();
  const zweiter = render(Vorrat, { name: "Leben", aktuell: 20, onsetze: vi.fn() });
  await zweiter.rerender({ aktuell: 12 });
  expect(kasten().classList.contains("frisch")).toBe(true);
  expect(feld().value).toBe("12");
});
