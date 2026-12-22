import { describe, expect, it } from "vitest";
import { kontrast, LESBAR, lesbarerTon, rgbVonHex } from "./farben";

describe("Lesbarkeit einer Schriftfarbe", () => {
  const hell = ["#f6efdf", "#ede2c8"].map(rgbVonHex);
  const dunkel = ["#17130f", "#241e18"].map(rgbVonHex);
  it("rechnet den Kontrast wie WCAG", () => {
    expect(kontrast(rgbVonHex("#000000"), rgbVonHex("#ffffff"))).toBeCloseTo(21);
    expect(kontrast(rgbVonHex("#777777"), rgbVonHex("#ffffff"))).toBeCloseTo(4.48, 1);
  });
  it("lässt lesbare Farben in Ruhe und nennt sonst einen lesbaren Ton", () => {
    expect(lesbarerTon("#2a2018", hell)).toBeNull();
    expect(lesbarerTon("#f3ece0", dunkel)).toBeNull();
    for (const [farbe, gruende] of [["#f3ece0", hell], ["#2a2018", dunkel], ["#c03030", dunkel], ["#40a060", hell]] as const) {
      const ton = lesbarerTon(farbe, gruende)!;
      for (const g of gruende) expect(kontrast(rgbVonHex(ton), g), `${farbe} wird ${ton}`).toBeGreaterThanOrEqual(LESBAR);
    }
  });
});
