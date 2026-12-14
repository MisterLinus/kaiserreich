import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/svelte";

vi.mock("./lib/kern", () => ({
  ladeAppInfo: vi.fn(),
}));

import App from "./App.svelte";
import { ladeAppInfo } from "./lib/kern";

describe("Startseite", () => {
  it("zeigt Name und Version aus dem Kern", async () => {
    vi.mocked(ladeAppInfo).mockResolvedValue({ name: "Kaiserreich", version: "9.9.9" });
    render(App);
    expect((await screen.findByTestId("version")).textContent).toBe("Version 9.9.9");
    expect(screen.getByRole("heading").textContent).toBe("Kaiserreich");
  });

  it("meldet verständlich, wenn der Kern nicht antwortet", async () => {
    vi.mocked(ladeAppInfo).mockRejectedValue("kaputt");
    render(App);
    expect((await screen.findByRole("alert")).textContent).toContain("kaputt");
  });
});
