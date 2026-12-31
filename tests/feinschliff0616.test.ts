// Feinschliff aus 0.6.16. Alles erfunden.
import { readFileSync, readdirSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";

const { z } = vi.hoisted(() => ({ z: { darfRegeln: true, neuWunsch: false, bereiche: [], melde: vi.fn(), verlauf: { merke: vi.fn() }, flaeche: { zeige: vi.fn(), aktiveSeite: "" } } }));
vi.mock("../src/lib/kern", async (o) => ({
  ...(await o<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(() => Promise.resolve(() => {})),
  legeArtikelAn: vi.fn(),
  ladeWikiuebersicht: vi.fn(() => Promise.resolve(null)),
  ladePapierkorb: vi.fn(),
  ladeKonten: vi.fn(),
}));
vi.mock("../src/lib/zustand.svelte", async (o) => ({ ...(await o<typeof import("../src/lib/zustand.svelte")>()), holeZustand: () => z }));

import Ablage from "../src/ansichten/kampagne/Ablage.svelte";
import NeuerEintrag from "../src/ansichten/NeuerEintrag.svelte";
import { ladeKonten, ladePapierkorb, legeArtikelAn } from "../src/lib/kern";
import { ersteStelle, rolleZuStelle } from "../src/lib/seitensuche";
import Papierkorb from "../src/seiten/Papierkorb.svelte";

afterEach(() => vi.clearAllMocks());

/** Alle Aufrufe von `melde` mit ihrem ganzen Inhalt in Klammern. */
function meldungen(quelle: string): string[] {
  const aus: string[] = [];
  for (const m of quelle.matchAll(/(?:\bz|this)\.melde\(/g)) {
    let tiefe = 0;
    let i = m.index + m[0].length;
    const ab = i;
    let in_: string | null = null;
    const stapel: [string, number][] = [];
    for (; i < quelle.length; i++) {
      const c = quelle[i];
      if (in_) {
        if (c === "\\") i++;
        else if (in_ === "`" && quelle.startsWith("${", i)) {
          stapel.push([in_, tiefe]);
          in_ = null;
          tiefe = 0;
          i++;
        } else if (c === in_) in_ = null;
      } else if (`"'\``.includes(c)) in_ = c;
      else if ("([{".includes(c)) tiefe++;
      else if (c === ")" && !tiefe) break;
      else if (c === "}" && !tiefe && stapel.length) [in_, tiefe] = stapel.pop()!;
      else if (")]}".includes(c)) tiefe--;
    }
    aus.push(quelle.slice(ab, i));
  }
  return aus;
}
const FEHLSCHLAG = /fehlertext\(|\$\{f\}|^fehler\b|ließ(?:en)?`?[^.]*sich nicht|lässt sich (?:gerade )?nicht|nicht geklappt|ging (?:\w+ )?nicht|schlug fehl|misslungen|fehlgeschlagen/;

describe("Meldungen", () => {
  it("nennt keinen Fehlschlag „Erledigt“", () => {
    const schlecht: string[] = [];
    for (const d of readdirSync("src", { recursive: true, encoding: "utf8" })) {
      if (!/\.(svelte|ts)$/.test(d) || d.includes(".test.")) continue;
      for (const m of meldungen(readFileSync(`src/${d}`, "utf8"))) if (FEHLSCHLAG.test(m) && !m.includes('"fehler"')) schlecht.push(`${d}: ${m.slice(0, 90)}`);
    }
    expect(schlecht).toEqual([]);
  });
  it("erkennt eine neue Stelle", () => {
    const [m] = meldungen("z.melde(`Das Bild ließ sich nicht speichern: ${fehlertext(f)}`);");
    expect(FEHLSCHLAG.test(m) && !m.includes('"fehler"')).toBe(true);
  });
});

describe("Neuer Artikel auf der Kategorieseite", () => {
  it("füllt Kategorie und Unter-Kategorie aus und legt bei einem Doppelklick nur einen an", async () => {
    let fertig = (_: string) => {};
    vi.mocked(legeArtikelAn).mockReturnValue(new Promise((r) => (fertig = r)));
    render(NeuerEintrag, { bereich: "welt", kategorien: [{ kennung: "lebewesen", name: "Lebewesen", unter: [] }, { kennung: "orte", name: "Orte", unter: [] }] as never, hier: { kategorie: "orte", unter: "Städte", name: "Städte" } });
    await fireEvent.click(screen.getByRole("button", { name: /Neuer Artikel in „Städte“/ }));
    await fireEvent.input(screen.getByLabelText("Titel"), { target: { value: "Aldorf" } });
    const formular = screen.getByRole("form", { name: "Neuen Eintrag anlegen" });
    await Promise.all([fireEvent.submit(formular), fireEvent.submit(formular)]);
    expect(legeArtikelAn).toHaveBeenCalledTimes(1);
    expect(legeArtikelAn).toHaveBeenCalledWith("welt", "Aldorf", "orte", "Städte");
    fertig("k1");
    await waitFor(() => expect(z.flaeche.zeige).toHaveBeenCalledTimes(1));
  });
});

describe("Dateien einer Kampagne", () => {
  const dateien = [{ id: "a", name: "Karte", datei: "a.jpg", frei: true }, { id: "b", name: "Brief", im: "o1", datei: "b.pdf" }];
  it("sucht und filtert, ohne eine Freigabe zu ändern", async () => {
    const aendere = vi.fn();
    render(Ablage, { id: "k", dateien, ordner: [{ id: "o1", name: "Akt 2" }], blatt: { kampagne: { plaetze: [] }, aendere } as never });
    const schalter = screen.getByRole("switch", { name: "Freigegeben: Karte" });
    // Der Schalter steht unmittelbar vor dem Namen.
    expect(schalter.closest("label")!.nextElementSibling!.textContent).toContain("Karte");
    await fireEvent.change(screen.getByLabelText("Zeigen"), { target: { value: "verborgen" } });
    expect(screen.queryByText("Karte")).toBeNull();
    expect(screen.getByText("Brief")).toBeTruthy();
    await fireEvent.change(screen.getByLabelText("Zeigen"), { target: { value: "" } });
    await fireEvent.input(screen.getByLabelText("Suchen"), { target: { value: "akt" } });
    expect(screen.queryByText("Karte")).toBeNull();
    expect(screen.getByText("1 von 2")).toBeTruthy();
    expect(aendere).not.toHaveBeenCalled();
  });
  it("zeigt Spielern weder Filter noch Schalter", () => {
    render(Ablage, { id: "k", dateien: [dateien[0], { ...dateien[1], frei: true }] });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByLabelText("Zeigen")).toBeNull();
  });
});

describe("Papierkorb", () => {
  it("nennt bei jedem Charakter, wem er gehörte", async () => {
    const e = (id: string, name: string, besitzer: string) => ({ id, name, besitzer, art: "charakterbogen", herkunft: "", geloescht: null, bereich: null, problem: null });
    vi.mocked(ladePapierkorb).mockResolvedValue([e("1", "Farn", "k1"), e("2", "Muster", "spielleitung"), e("3", "Alt", "weg")] as never);
    vi.mocked(ladeKonten).mockResolvedValue({ konten: [{ kennung: "k1", name: "mia", anzeigename: "Mia" }] } as never);
    render(Papierkorb);
    expect(await screen.findByText("gehörte Mia")).toBeTruthy();
    const zeilen = screen.getAllByTestId("papierkorb-eintrag");
    expect(within(zeilen[1]).getByText("gehörte dir, der Spielleitung")).toBeTruthy();
    expect(within(zeilen[2]).getByText("gehörte einem gelöschten Konto")).toBeTruthy();
  });
});

describe("Fundstelle", () => {
  it("nimmt bei Wörtern aus verschiedenen Absätzen das erste, das vorkommt", () => {
    document.body.innerHTML = "<div id='w'><p>Ein Turm.</p><p>Der Rabe fliegt.</p></div>";
    const w = document.getElementById("w")!;
    expect(ersteStelle(w, "Rabe")!.range.toString()).toBe("Rabe");
    expect(ersteStelle(w, "Rabe Turm")!.range.toString()).toBe("Rabe");
    expect(ersteStelle(w, "Drache")).toBeNull();
  });
  it("rollt zum Wort und nicht zur Mitte des Absatzes", () => {
    document.body.innerHTML = "<div id='f' style='overflow-y:auto'><p>lang Rabe</p></div>";
    const f = document.getElementById("f")!;
    Object.defineProperties(f, { scrollHeight: { value: 5000 }, clientHeight: { value: 400 } });
    f.scrollBy = vi.fn() as never;
    const t = ersteStelle(f, "Rabe")!;
    t.range.getBoundingClientRect = () => ({ top: 3000, height: 20, width: 40 }) as DOMRect;
    rolleZuStelle(t);
    expect(f.scrollBy).toHaveBeenCalledWith({ top: 2810, behavior: "smooth" });
  });
});
