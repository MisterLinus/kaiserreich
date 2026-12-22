import { afterEach, describe, expect, it, vi } from "vitest";
import { Arbeitsflaeche } from "./arbeitsflaeche.svelte";
import { ungespeichert, type Antwort } from "./ungespeichert.svelte";

const kurz = () => new Promise((r) => setTimeout(r));
const ab: (() => void)[] = [];
afterEach(() => ab.splice(0).forEach((f) => f()));

/** Eine Seite mit offener Änderung im aktiven Tab. */
function schreibseite(f: Arbeitsflaeche, still: boolean, klappt = true) {
  const w = { offen: true };
  const sichere = vi.fn(async () => {
    if (klappt) w.offen = false;
    return klappt;
  });
  ab.push(ungespeichert.melde(f.aktiverTab().nr, { name: () => "Präsentation „Eins“", offen: () => w.offen, sichere, still }));
  return sichere;
}
const antworte = async (a: Antwort) => {
  await vi.waitFor(() => expect(ungespeichert.frage).not.toBeNull());
  ungespeichert.frage!.antworte(a);
  await kurz();
};

describe("Ungespeichertes", () => {
  it("speichert Artikel still, bevor die Seite wechselt", async () => {
    const f = new Arbeitsflaeche("bearbeiten:w:a");
    const sichere = schreibseite(f, true);
    f.zeige("start");
    expect(f.aktiveSeite, "erst speichern").toBe("bearbeiten:w:a");
    await kurz();
    expect(sichere).toHaveBeenCalledTimes(1);
    expect(ungespeichert.frage).toBeNull();
    expect(f.aktiveSeite).toBe("start");
  });

  it("fragt, wenn sich ein Artikel nicht speichern lässt", async () => {
    const f = new Arbeitsflaeche("bearbeiten:w:a");
    schreibseite(f, true, false);
    f.zeige("start");
    await vi.waitFor(() => expect(ungespeichert.frage?.misslungen).toBe(true));
    await antworte("bleiben");
    expect(f.aktiveSeite).toBe("bearbeiten:w:a");
  });

  // Alle Wege, auf denen eine Seite ihren Tab verliert oder neu entsteht.
  const wege: [string, (f: Arbeitsflaeche) => void][] = [
    ["Seitenleiste", (f) => f.zeige("start")],
    ["Zurück", (f) => void f.blaettere(-1)],
    ["Tab schließen", (f) => f.schliesse()],
    ["Tab neu laden", (f) => f.ladeNeu()],
    ["Teilen", (f) => f.teile()],
    ["Hinüber", (f) => f.hinueber()],
  ];
  for (const [name, tu] of wege) {
    it(`fragt bei Folien nach: ${name}`, async () => {
      const f = new Arbeitsflaeche("vorher");
      f.oeffne("praesentation:w:p");
      f.aktiverTab().zurueck = ["davor"];
      const vorher = JSON.stringify(f.bereiche);
      const sichere = schreibseite(f, false);
      tu(f);
      await antworte("bleiben");
      expect(JSON.stringify(f.bereiche), "nichts geschieht").toBe(vorher);
      expect(sichere).not.toHaveBeenCalled();
      tu(f);
      await antworte("speichern");
      expect(sichere).toHaveBeenCalledTimes(1);
      expect(JSON.stringify(f.bereiche)).not.toBe(vorher);
    });
  }

  it("verwirft nur auf Wunsch und fragt danach nicht noch einmal", async () => {
    const f = new Arbeitsflaeche("praesentation:w:p");
    const sichere = schreibseite(f, false);
    f.zeige("start");
    await antworte("verwerfen");
    expect(f.aktiveSeite).toBe("start");
    expect(sichere).not.toHaveBeenCalled();
  });

  it("lässt andere Tabs in Ruhe", () => {
    const f = new Arbeitsflaeche("praesentation:w:p");
    schreibseite(f, false);
    f.oeffne("start");
    f.zeige("einstellungen");
    expect(f.aktiveSeite).toBe("einstellungen");
    expect(ungespeichert.frage).toBeNull();
  });
});
