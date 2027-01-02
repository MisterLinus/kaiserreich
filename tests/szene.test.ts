// Die Startseite als Szene (0.6.17): Zugänge auf dem Bild und in der Liste.
import { cleanup, fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import Startansicht from "../src/ansichten/kampagne/Startansicht.svelte";
import Szene from "../src/ansichten/kampagne/Szene.svelte";
import { kampagnen } from "../src/lib/kampagnen.svelte";
import type { Werkzeug } from "../src/lib/kern";
import { werkzeugstand } from "../src/lib/werkzeug";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});
const brief = { id: "brief", art: "siegel", name: "Gärtnerbrief", zeilen: [{ id: "a", name: "Pfropfen", status: "bestanden" }, { id: "b", name: "Gießen", status: "offen" }] } as Werkzeug;
const start = {
  an: true,
  bild: "szene.jpg",
  zeilen: "Am Teich",
  tore: [
    { id: "t1", art: "bogen", titel: "Zu Alvas Bogen" },
    { id: "t2", art: "sitzungen" },
    { id: "t3", art: "werkzeug", ziel: "brief", x: 600, y: 640 },
  ],
};
const eigenschaften = (mehr = {}) => ({ id: "k1", name: "Im Garten", start, aussehen: {}, maechte: [], auftraege: [], werkzeuge: [brief], ...mehr });

describe("Startseite als Szene", () => {
  it("legt Zugänge auf das Bild oder in die Liste und öffnet jeden", async () => {
    vi.spyOn(kampagnen, "hole").mockImplementation(() => {});
    vi.spyOn(kampagnen, "datei").mockImplementation((_, n) => (n ? `/${n}` : null));
    const ongehe = vi.fn();
    render(Startansicht, eigenschaften({ ongehe }));
    expect(screen.getByRole("heading", { name: "Im Garten" })).toBeTruthy();
    const ort = screen.getByRole("button", { name: /Gärtnerbrief.*1 Siegel vergeben/ });
    expect(ort.classList.contains("ort")).toBe(true);
    expect(ort.style.getPropertyValue("--x")).toBe("60%");
    await fireEvent.click(screen.getByRole("button", { name: "Zu Alvas Bogen" }));
    await fireEvent.click(screen.getByRole("button", { name: "Was bisher geschah" }));
    expect(ongehe.mock.calls).toEqual([["bogen"], ["sitzungen"]]);
    await fireEvent.click(ort);
    expect(await screen.findByText("Pfropfen")).toBeTruthy();
    await fireEvent.click(screen.getByRole("button", { name: "Zurück zur Startseite" }));
    expect(screen.getByRole("heading", { name: "Im Garten" })).toBeTruthy();
  });

  it("zeigt ohne Bild die gewohnten Kacheln", () => {
    render(Startansicht, eigenschaften({ start: { ...start, bild: "" } }));
    expect(screen.queryByRole("heading", { name: "Im Garten" })).toBeNull();
    expect(screen.getByRole("button", { name: /Gärtnerbrief/ }).classList.contains("tor")).toBe(true);
  });

  it("nennt beim Bearbeiten den Ort des Klicks in Tausendsteln", async () => {
    const onort = vi.fn();
    const { container } = render(Szene, { bild: "/b.jpg", name: "Garten", zugaenge: [], onoeffne: () => {}, onort });
    const flaeche = container.querySelector<HTMLElement>(".bild")!;
    flaeche.getBoundingClientRect = () => ({ left: 100, top: 50, width: 800, height: 400 }) as DOMRect;
    await fireEvent.click(flaeche, { clientX: 500, clientY: 150 });
    expect(onort).toHaveBeenCalledWith(500, 250);
  });

  it("fasst den Stand eines Werkzeugs in einem Satz", () => {
    expect(werkzeugstand({ id: "r", art: "faecher", anzahl: 8, zeilen: [{ id: "a", platz: 2 }, { id: "b" }] } as Werkzeug)).toBe("1 von 8 Fächern belegt");
    expect(werkzeugstand({ id: "s", art: "sternkarte", zeilen: [] } as unknown as Werkzeug)).toBe("Noch kein Stern entfacht");
  });
});

describe("Frühere Mitspieler (0.6.28)", () => {
  it("verspricht ihnen keinen Platz mehr", () => {
    const tore = [{ id: "t1", art: "auftrag" }];
    const { unmount } = render(Startansicht, eigenschaften({ start: { ...start, bild: "", tore }, frueher: true }));
    expect(document.body.textContent).toContain("lag hier kein Blatt für dich");
    expect(document.body.textContent).not.toContain("sobald du einen Platz hast");
    unmount();
    render(Startansicht, eigenschaften({ start: { ...start, bild: "", tore } }));
    expect(document.body.textContent).toContain("sobald du einen Platz hast");
  });
});
