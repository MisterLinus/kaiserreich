// @vitest-environment node
// Jeder Bildplatz des Assistenten hat seine Datei, und jede Gruppe ihren Platz.
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { BILDPLAETZE, bildFuer, fehlendeBilder } from "../src/lib/einrichtung/bildplaetze";
import { KATALOG } from "../src/lib/einrichtung/katalog";

describe("Bilder des Einrichtungsassistenten", () => {
  it("sind alle 19 da", () => {
    expect(BILDPLAETZE).toHaveLength(19);
    expect(fehlendeBilder()).toEqual([]);
    const ohneDatei = BILDPLAETZE.filter((p) => !existsSync(fileURLToPath(new URL(`../public${bildFuer(p.kennung)}`, import.meta.url))));
    expect(ohneDatei).toEqual([]);
  });

  it("decken jede Gruppe ab", () => {
    for (const g of KATALOG.gruppen) expect(bildFuer(`gruppe-${g.id}`), g.id).not.toBeNull();
  });
});
