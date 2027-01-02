import { fireEvent, render, screen } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

vi.mock("../lib/kern", async (echt) => ({
  ...(await echt<object>()),
  ladePatchnotes: async () => [
    { version: "0.6.29", notizen: "## Neu\n- **Knopf**: heute" },
    { version: "0.6.28", notizen: "## Neu\n- gestern" },
  ],
}));
import Patchnotesseite from "./Patchnotesseite.svelte";

it("zeigt die laufende Version ganz und ältere erst nach einem Klick", async () => {
  const { container } = render(Patchnotesseite);
  await screen.findByText("Version 0.6.29");
  expect(container.textContent).toContain("heute");
  const alt = container.querySelector("details")!;
  expect(alt.open).toBe(false);
  expect(container.textContent).not.toContain("gestern");
  alt.open = true;
  await fireEvent(alt, new Event("toggle"));
  expect(alt.textContent).toContain("gestern");
});
