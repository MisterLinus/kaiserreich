// @vitest-environment node
// Wacht darüber, dass die Versionsnummer überall dieselbe ist.
// Sonst würde die Update-Prüfung später falsche Stände vergleichen.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const lies = (pfad: string) => readFileSync(new URL(`../${pfad}`, import.meta.url), "utf8");

describe("Versionsnummer", () => {
  it("ist in package.json und Cargo.toml gleich", () => {
    const npmVersion = JSON.parse(lies("package.json")).version;
    const cargoVersion = /\[workspace\.package\][^[]*?^version\s*=\s*"([^"]+)"/ms.exec(
      lies("Cargo.toml"),
    )?.[1];
    expect(cargoVersion).toBe(npmVersion);
  });

  it("steht nicht zusätzlich in tauri.conf.json", () => {
    expect(JSON.parse(lies("src-tauri/tauri.conf.json")).version).toBeUndefined();
  });
});
