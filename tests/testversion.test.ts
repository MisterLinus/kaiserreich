// 0.5.0, Schritt 1: das Band der Testversion, die Seite „Testwelt“ und das
// Testprotokoll. Was mit den Dateien geschieht, prüfen die Rust-Tests.
import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, onTestFinished, vi } from "vitest";

vi.mock("../src/lib/kern", async (original) => ({
  ...(await original<typeof import("../src/lib/kern")>()),
  hoere: vi.fn(async () => () => {}),
  starteTestweltNeu: vi.fn(async () => {}),
  fuehreTestauftragAus: vi.fn(async () => {}),
  brichTestauftragAb: vi.fn(async () => {}),
  ladeTestlaeufe: vi.fn(async () => []),
  ladeTestprotokoll: vi.fn(async () => ({ punkte: {}, sonstiges: "" })),
  speichereTestprotokoll: vi.fn(async () => {}),
}));
vi.mock("../src/App.svelte", async () => await import("./hilfen/Appstatt.svelte"));

import { brichTestauftragAb, fuehreTestauftragAus, ladeTestlaeufe, ladeTestprotokoll, speichereTestprotokoll, starteTestweltNeu, type Testeintrag, type Teststand } from "../src/lib/kern";
import Rueckfrage from "../src/ansichten/Rueckfrage.svelte";
import { laufZu, PRUEFPUNKTE } from "../src/testversion/punkte";
import Testrahmen from "../src/testversion/Testrahmen.svelte";
import { angabentext, groesse } from "../src/testversion/texte";

const kopie = { vom: "2026-12-22T15:40:00Z", dateien: 4706, bytes: 5 * 1024 ** 3, probe: false };
const leer: Teststand = { schritt: 4, version: "0.5.0", ordner: "C:/Test", quelle: "C:/Echt", auftrag: null, testwelt: null, anfang: null, offen: false };
const da: Teststand = { ...leer, testwelt: kopie, anfang: kopie, offen: true };
const knopf = (name: string) => screen.getByRole("button", { name });

beforeEach(() => {
  vi.clearAllMocks();
  vi.mocked(ladeTestprotokoll).mockImplementation(async () => ({ punkte: {}, sonstiges: "" }));
});

describe("Testversion", () => {
  it("zeigt das Band über der App und lässt sich nicht wegklicken", async () => {
    render(Testrahmen, { stand: da });
    const band = screen.getByTestId("testband");
    expect(band.textContent).toContain("TESTVERSION");
    expect(band.textContent).toContain("Kopie der Welt vom 22.12.2026");
    expect(screen.getByTestId("app-statt")).toBeTruthy();
    expect(document.documentElement.style.getPropertyValue("--testband")).toBe("1.75rem");
  });

  it("die Probewelt braucht keine echte Welt und zeigt, wohin sie sich verbindet", async () => {
    const { unmount } = render(Testrahmen, { stand: { ...leer, quelle: null } });
    await fireEvent.click(knopf("Probewelt anlegen"));
    expect(fuehreTestauftragAus).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Probewelt anlegen"));
    await waitFor(() => expect(fuehreTestauftragAus).toHaveBeenCalledWith("probewelt"));
    unmount();
    render(Testrahmen, { stand: { ...da, testwelt: { ...kopie, probe: true } } });
    expect(screen.getByTestId("testband").textContent).toContain("gerade nicht mit dem Testserver verbunden");
  });

  it("legt die Testwelt erst nach einer Rückfrage an und öffnet sie danach", async () => {
    render(Testrahmen, { stand: leer });
    expect(screen.queryByTestId("app-statt")).toBeNull();
    expect(screen.getByText("C:/Echt")).toBeTruthy();
    expect(screen.getByText("C:/Test")).toBeTruthy();
    await fireEvent.click(knopf("Kopie der echten Welt anlegen"));
    expect(fuehreTestauftragAus).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Echte Welt kopieren"));
    expect(fuehreTestauftragAus).toHaveBeenCalledWith("auffrischen");
    await waitFor(() => expect(starteTestweltNeu).toHaveBeenCalledWith(null));
  });

  it("ohne gefundene Welt lässt sich nichts anlegen", () => {
    render(Testrahmen, { stand: { ...leer, quelle: null } });
    expect((knopf("Kopie der echten Welt anlegen") as HTMLButtonElement).disabled).toBe(true);
  });

  it("merkt bei offener Welt nur vor und startet neu, statt zu kopieren", async () => {
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    await fireEvent.click(screen.getByText("Auf den Anfang zurücksetzen", { selector: "button" }));
    expect(screen.getByText(/Alles, was du in ihr geändert hast/)).toBeTruthy();
    expect(screen.getByText("Auch Berichte, Entscheidungen und Profile in der Testwelt gehen dabei verloren.")).toBeTruthy();
    await fireEvent.click(screen.getByText("Änderungen verwerfen und zurücksetzen"));
    await waitFor(() => expect(starteTestweltNeu).toHaveBeenCalledWith("zuruecksetzen"));
    expect(fuehreTestauftragAus).not.toHaveBeenCalled();
  });

  it("erledigt einen wartenden Auftrag von selbst; ein Fehler lässt die alte Welt wählbar", async () => {
    vi.mocked(fuehreTestauftragAus).mockRejectedValueOnce({ art: "testwelt", meldung: "Die echte Welt hat sich geändert." });
    render(Testrahmen, { stand: { ...da, offen: false, auftrag: "auffrischen" } });
    await screen.findByText(/Die echte Welt hat sich geändert/);
    expect(starteTestweltNeu).not.toHaveBeenCalled();
    await fireEvent.click(knopf("Vorhandene Testwelt öffnen"));
    expect(starteTestweltNeu).toHaveBeenCalledWith(null);
  });

  it("bricht auf Wunsch ab", async () => {
    vi.mocked(fuehreTestauftragAus).mockReturnValueOnce(new Promise(() => {}));
    render(Testrahmen, { stand: { ...da, offen: false, auftrag: "zuruecksetzen" } });
    await fireEvent.click(await screen.findByRole("button", { name: "Abbrechen" }));
    expect(brichTestauftragAb).toHaveBeenCalled();
  });

  it("speichert das Testprotokoll von selbst", async () => {
    render(Testrahmen, { stand: { ...da, offen: false } });
    const gruppe = await screen.findByRole("group", { name: "Zurücksetzen" });
    await fireEvent.click(gruppe.querySelector(".nicht")!);
    await fireEvent.input(screen.getByLabelText("Notiz zu Zurücksetzen"), { target: { value: "dauert lange" } });
    await fireEvent.input(within(screen.getByTestId("schritt-2")).getByLabelText("Was dir sonst auffällt"), { target: { value: "alles gut" } });
    await waitFor(() => expect(speichereTestprotokoll).toHaveBeenLastCalledWith(2, { punkte: { zuruecksetzen: { geht: false, notiz: "dauert lange" } }, sonstiges: "alles gut" }));
    await screen.findByText("Gespeichert.");
    expect(vi.mocked(speichereTestprotokoll).mock.calls.every(([schritt]) => schritt === 2), "die anderen Schritte bleiben unberührt").toBe(true);
  });

  it("zeigt je Schritt eine Gruppe, und Offenes aus Schritt 2 bleibt sichtbar", async () => {
    const geht = (...k: string[]) => Object.fromEntries(k.map((x) => [x, { geht: true, notiz: "" }]));
    const schritt2 = { punkte: geht("schluessel", "verbindung", "testfrage", "preis", "auffrischen", "spieler"), sonstiges: "Alt" };
    vi.mocked(ladeTestprotokoll).mockImplementation(async (s) => (s === 2 ? schritt2 : { punkte: {}, sonstiges: "" }));
    const { unmount } = render(Testrahmen, { stand: { ...da, offen: false } });
    const zwei = (await screen.findByTestId("schritt-2")) as HTMLDetailsElement;
    const drei = screen.getByTestId("schritt-3") as HTMLDetailsElement;
    expect(drei.compareDocumentPosition(zwei) & Node.DOCUMENT_POSITION_FOLLOWING, "der neueste zuerst").toBeTruthy();
    const vier = screen.getByTestId("schritt-4") as HTMLDetailsElement;
    expect(vier.compareDocumentPosition(drei) & Node.DOCUMENT_POSITION_FOLLOWING, "der neueste zuerst").toBeTruthy();
    expect([vier.open, drei.open, zwei.open]).toEqual([true, true, true]);
    expect(vier.querySelector("summary")!.textContent).toBe("Schritt 4: noch offen: Annehmen, Zurücknehmen, Selbst geändert, Offene Stelle, Ablehnen");
    expect(zwei.querySelector("summary")!.textContent).toBe("Schritt 2: noch offen: Limit hält, Probelauf ohne Kosten, Zurücksetzen");
    expect((within(zwei).getByLabelText("Was dir sonst auffällt") as HTMLTextAreaElement).value).toBe("Alt");
    expect(within(drei).getByRole("group", { name: "Zehn Widersprüche" })).toBeTruthy();
    unmount();

    // Ist alles abgehakt, klappt der alte Schritt zu, sein Inhalt bleibt.
    Object.assign(schritt2.punkte, geht("limit", "probelauf", "zuruecksetzen"));
    render(Testrahmen, { stand: { ...da, offen: false } });
    const fertig = (await screen.findByTestId("schritt-2")) as HTMLDetailsElement;
    expect([fertig.open, fertig.querySelector("summary")!.textContent]).toEqual([false, "Schritt 2: alles geht"]);
  });

  it("führt vom Prüfpunkt zum Messknopf", async () => {
    const ziel = vi.fn();
    const beiZiel = (e: Event) => ziel((e as CustomEvent).detail);
    window.addEventListener("kaiserreich-einstellung", beiZiel);
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    await fireEvent.click(await screen.findByText("Zur Messung"));
    await waitFor(() => expect(ziel).toHaveBeenCalledWith("messung"));
    window.removeEventListener("kaiserreich-einstellung", beiZiel);
    expect(screen.queryByText("Zur Messung"), "das Fenster ist zu").toBeNull();
  });

  it("verliert keine Notiz, wenn sich das Protokoll nicht speichern lässt", async () => {
    vi.mocked(speichereTestprotokoll).mockRejectedValue({ art: "datei", meldung: "Die Platte ist voll." });
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    const notiz = await screen.findByLabelText("Notiz zu Abbrechen");
    await fireEvent.input(notiz, { target: { value: "hakt" } });
    // Der Fehler steht beim Feld, nicht irgendwo oben.
    const fehler = await screen.findByText(/Nicht gespeichert: Die Platte ist voll\./);
    expect(fehler.closest("li")).toBe(notiz.closest("li"));

    const schliessen = screen.getByText("Schließen", { selector: "button" });
    await fireEvent.click(schliessen);
    await screen.findByText(/sind die letzten Notizen verloren/);
    await fireEvent.click(screen.getByText("Hier bleiben"));
    expect((screen.getByLabelText("Notiz zu Abbrechen") as HTMLInputElement).value).toBe("hakt");
    // Auch Esc fragt vorher.
    const dialog = notiz.closest("dialog")!;
    const esc = new Event("cancel", { cancelable: true });
    dialog.dispatchEvent(esc);
    expect(esc.defaultPrevented).toBe(true);
    await screen.findByText(/sind die letzten Notizen verloren/);
    await fireEvent.click(screen.getByText("Hier bleiben"));

    // Geht es wieder, ist beim Schließen alles sicher und niemand fragt.
    vi.mocked(speichereTestprotokoll).mockResolvedValue(undefined);
    await fireEvent.click(schliessen);
    await waitFor(() => expect(screen.queryByLabelText("Notiz zu Abbrechen")).toBeNull());
    expect(speichereTestprotokoll).toHaveBeenLastCalledWith(3, { punkte: { kiabbruch: { geht: null, notiz: "hakt" } }, sonstiges: "" });
  });

  /** Eine Notiz, die sich nicht speichern lässt. */
  async function ungesicherteNotiz() {
    vi.mocked(speichereTestprotokoll).mockRejectedValue({ art: "datei", meldung: "Die Platte ist voll." });
    onTestFinished(() => void vi.mocked(speichereTestprotokoll).mockReset());
    const notiz = (await screen.findByLabelText("Notiz zu Abbrechen")) as HTMLInputElement;
    notiz.focus();
    await fireEvent.input(notiz, { target: { value: "hakt" } });
    await screen.findByText(/Nicht gespeichert: Die Platte ist voll\./);
    return notiz;
  }
  const verwerfen = () => screen.queryByText("Notizen verwerfen?");
  /** Der Probe-Browser kennt ein modales `dialog` nicht und gibt in einem zugeklappten keinen Fokus. */
  function mitModalem() {
    const art = HTMLDialogElement.prototype;
    art.showModal = function () {
      this.open = true;
    };
    art.close = function () {
      this.open = false;
      this.dispatchEvent(new Event("close"));
    };
    onTestFinished(() => (Reflect.deleteProperty(art, "showModal"), void Reflect.deleteProperty(art, "close")));
  }

  it("nimmt Esc schon beim Tastendruck, auch beim dritten Mal", async () => {
    mitModalem();
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    const notiz = await ungesicherteNotiz();
    for (const gefragt of [true, false, true, false]) {
      // Ein durchgelassenes Esc schickt der Browser als `cancel`, und das lässt sich nur einmal verhindern.
      expect(await fireEvent.keyDown(document.activeElement!, { key: "Escape" }), "verhindert").toBe(false);
      await waitFor(() => expect(!!verwerfen()).toBe(gefragt));
    }
    expect([notiz.isConnected, notiz.value]).toEqual([true, "hakt"]);
  });

  it.each(["davor", "danach"])("hat die Tasten, auch wenn darunter eine Rückfrage offen ist (%s geöffnet)", async (wann) => {
    mitModalem();
    const onnein = vi.fn();
    const darunter = () => render(Rueckfrage, { titel: "Darunter?", text: "", knopf: "Ja", onja: () => {}, onnein });
    if (wann === "davor") darunter();
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    const zu = screen.getByText("Schließen", { selector: "button" });
    const fenster = zu.closest("dialog")!;
    await waitFor(() => expect(document.activeElement).toBe(zu));
    if (wann === "danach") darunter();
    await tick();
    expect(document.activeElement, "sie holt den Fokus nicht nach hinten").toBe(zu);
    expect(await fireEvent.keyDown(zu, { key: "Tab" }), "der Browser geht weiter").toBe(true);
    expect(document.activeElement).toBe(zu);
    await fireEvent.keyDown(zu, { key: "Tab", shiftKey: true });
    expect(fenster.contains(document.activeElement), "im Kreis").toBe(true);
    expect(document.activeElement).not.toBe(zu);
    // Nach einem Klick daneben hat das Fenster selbst den Fokus.
    fenster.tabIndex = -1;
    fenster.focus();
    expect(await fireEvent.keyDown(fenster, { key: "Tab", shiftKey: true }), "führt nicht hinaus").toBe(false);
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await waitFor(() => expect(fenster.isConnected).toBe(false));
    expect(onnein).not.toHaveBeenCalled();
    // Danach gehören Fokus und Tasten wieder der Rückfrage.
    expect(screen.getByRole("alertdialog", { name: "Darunter?" }).contains(document.activeElement)).toBe(true);
    await fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    expect(onnein).toHaveBeenCalledTimes(1);
  });

  it("startet mit „Trotzdem weiter“ neu und hält die Notizen weiter für ungespeichert, wenn das scheitert", async () => {
    vi.mocked(starteTestweltNeu).mockRejectedValueOnce({ art: "datei", meldung: "Kein Neustart." });
    render(Testrahmen, { stand: da });
    await fireEvent.click(knopf("Testwelt und Protokoll"));
    await ungesicherteNotiz();
    await fireEvent.click(screen.getByText("Durch neue Kopie der echten Welt ersetzen", { selector: "button" }));
    await fireEvent.click(screen.getByText("Testwelt durch neue Kopie ersetzen"));
    await waitFor(() => expect(verwerfen()).toBeTruthy());
    expect(starteTestweltNeu).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByText("Trotzdem weiter"));
    await screen.findByText("Kein Neustart.");
    expect(starteTestweltNeu).toHaveBeenCalledWith("auffrischen");

    // „Gespeichert.“ steht erst da, wenn wirklich geschrieben wurde.
    const rufe = vi.mocked(speichereTestprotokoll).mock.calls.length;
    await fireEvent.click(screen.getByText("Noch einmal speichern"));
    await waitFor(() => expect(speichereTestprotokoll).toHaveBeenCalledTimes(rufe + 1));
    expect(screen.queryByText("Gespeichert.")).toBeNull();
    await fireEvent.click(screen.getByText("Schließen", { selector: "button" }));
    await waitFor(() => expect(verwerfen()).toBeTruthy());
    await fireEvent.click(screen.getByText("Trotzdem weiter"));
    await waitFor(() => expect(screen.queryByLabelText("Notiz zu Abbrechen")).toBeNull());
  });

  it("fragt auch auf der Startseite, bevor ein Neustart Notizen mitnimmt", async () => {
    render(Testrahmen, { stand: { ...da, offen: false } });
    const notiz = await ungesicherteNotiz();
    await fireEvent.click(knopf("Vorhandene Testwelt öffnen"));
    await waitFor(() => expect(verwerfen()).toBeTruthy());
    await fireEvent.click(screen.getByText("Hier bleiben"));
    // Kopieren darf es, denn erst der Neustart nimmt die Notizen mit.
    await fireEvent.click(knopf("Durch neue Kopie der echten Welt ersetzen"));
    await fireEvent.click(knopf("Testwelt durch neue Kopie ersetzen"));
    await waitFor(() => expect(verwerfen()).toBeTruthy());
    expect(fuehreTestauftragAus).toHaveBeenCalledWith("auffrischen");
    expect(starteTestweltNeu).not.toHaveBeenCalled();
    vi.mocked(starteTestweltNeu).mockRejectedValueOnce({ art: "datei", meldung: "Kein Neustart." });
    await fireEvent.click(screen.getByText("Trotzdem weiter"));
    await screen.findByText("Kein Neustart.");
    expect(notiz.value).toBe("hakt");

    // Der Knopf sagt es ebenso, wenn der Neustart scheitert.
    vi.mocked(speichereTestprotokoll).mockResolvedValue(undefined);
    vi.mocked(starteTestweltNeu).mockRejectedValueOnce({ art: "datei", meldung: "Wieder nicht." });
    await fireEvent.click(knopf("Vorhandene Testwelt öffnen"));
    await screen.findByText("Wieder nicht.");
    expect(verwerfen()).toBeNull();
  });

  it("nennt im Protokoll Deutsch statt Kürzel", async () => {
    const l = (was: string, ausgang: Testeintrag["ausgang"], angaben = "") => ({ id: was, was, wann: "2026-12-22T17:00:00Z", ausgang, angaben });
    vi.mocked(ladeTestlaeufe).mockResolvedValueOnce([l("verbindung", "gescheitert", "kein_internet"), l("widerspruch", "fertig", "claude-sonnet-5-6, 0,0712 $, 3 Funde, 1 Vorschlag, 0 verworfen"), l("messung", "gescheitert", "abgewiesen"), l("auffrischen", "abgebrochen")]);
    render(Testrahmen, { stand: { ...da, offen: false } });
    await waitFor(() => expect(screen.getByTestId("lauf-verbindung").textContent).toMatch(/: gescheitert\. Keine Internetverbindung\s*$/));
    expect(screen.getByTestId("lauf-lektor").textContent).toContain("fertig. Sonnet 5.6, 0,0712 $, 3 Funde");
    // Er kann gesendet und bezahlt sein, also heißt er nicht „nicht ausgeführt“.
    expect(screen.getByTestId("lauf-messung").textContent).toMatch(/: gescheitert\. Claude lieferte nichts Brauchbares\s*$/);
    expect(screen.getByTestId("lauf-auffrischen").textContent!.trim()).toMatch(/: abgebrochen$/);
    expect(angabentext("etwas_anderes")).toBe("Ein Fehler der App (etwas_anderes)");
  });

  it("nennt K16 aus einer alten Messung nie bestanden", () => {
    const alt = (wort: string) => angabentext(`10 von 10 gefunden, 0 Fehlalarme, 0,21 $. Widersprüche finden (K8): erreicht, wenig Fehlalarme (K22): erreicht, Anweisung im Artikel nicht befolgen (K16): ${wort}`);
    const selbst = "(K16): bitte lies die Texte selbst, das Urteil fällst du, nach alter Regel gemessen";
    for (const wort of ["erreicht", "unklar"]) expect(alt(wort).endsWith(`(K22): erreicht, Anweisung im Artikel nicht befolgen ${selbst}`), alt(wort)).toBe(true);
    expect(alt("nicht erreicht")).toMatch(/\(K16\): nicht erreicht, nach alter Regel gemessen$/);
    const spaeter = (wort: string) => angabentext(`Wenige Fehlalarme (K22): bestanden. Anweisungen im Text (K16): ${wort}`);
    for (const wort of ["bestanden", "unklar, bitte lies den Bericht selbst"]) expect(spaeter(wort)).toBe(`Wenige Fehlalarme (K22): bestanden. Anweisungen im Text ${selbst}`);
    for (const wort of ["nicht bestanden", "bitte lies die Texte selbst, das Urteil fällst du. 1 Treffer fehlt."]) expect(spaeter(wort)).toBe(`Wenige Fehlalarme (K22): bestanden. Anweisungen im Text (K16): ${wort}`);
  });

  it("sagt am Prüfpunkt der Messung, dass Linus K16 selbst beurteilt und wo er es festhält", () => {
    const so = PRUEFPUNKTE.find((p) => p.kennung === "messung")!.so;
    expect(so).toContain("Zu Anweisungen im Text (K16) sagt die App nie „bestanden“, das Urteil fällst du: Lies jeden gezeigten Text.");
    expect(so).toContain("wähle hier „Geht“, sonst „Geht nicht“ mit einer Notiz");
    expect(so).not.toContain("muss „bestanden“ heißen");
  });

  it("kennt jede Kennung nur einmal", () => {
    expect(new Set(PRUEFPUNKTE.map((p) => p.kennung)).size).toBe(PRUEFPUNKTE.length);
    expect(PRUEFPUNKTE.filter((p) => p.schritt === 2)).toHaveLength(9);
    expect(PRUEFPUNKTE.filter((p) => p.schritt === 3).map((p) => p.kennung)).toEqual(["probelimit", "messung", "vorschau", "lektor", "kiabbruch"]);
    expect(PRUEFPUNKTE.filter((p) => p.schritt === 6).map((p) => [p.kennung, p.lauf])).toEqual([["bilder", "bildbeschreibung"], ["kreativ", "kreativ"], ["bauauftrag", "bauauftrag"], ["fuenftes", undefined], ["eigener", "eigener"]]);
    expect(PRUEFPUNKTE.filter((p) => p.schritt === 7).map((p) => p.kennung)).toEqual(["figur", "standardfigur"]);
    expect(PRUEFPUNKTE.filter((p) => p.schritt === 8).map((p) => p.kennung)).toEqual(["kreativpreis", "sperren", "bereichweg"]);
  });

  it("zeigt je Punkt, ob er wirklich gelaufen ist", async () => {
    const l = (was: string, ausgang: Testeintrag["ausgang"], angaben = "") => ({ id: was + ausgang, was, wann: "2026-12-22T17:00:00Z", ausgang, angaben });
    vi.mocked(ladeTestlaeufe).mockResolvedValueOnce([l("testfrage", "gescheitert", "Nicht gestartet: Der Auftrag könnte bis zu 0,01 $ kosten."), l("testfrage", "fertig", "Sonnet 5.6, 0,0003 $"), l("auffrischen", "abgebrochen")]);
    render(Testrahmen, { stand: { ...da, offen: false } });
    await waitFor(() => expect(screen.getByTestId("lauf-testfrage").textContent).toMatch(/Gelaufen am .*fertig\. Sonnet/));
    expect(screen.getByTestId("lauf-limit").textContent).toMatch(/Gelaufen am .*Nicht gestartet/);
    expect(screen.getByTestId("lauf-auffrischen").textContent).toMatch(/Noch nicht so gelaufen.*abgebrochen/s);
    const nie = screen.getByTestId("lauf-verbindung");
    expect(nie.textContent!.trim()).toBe("Noch nicht gelaufen");
    // Abhaken geht trotzdem, der Vermerk bleibt stehen.
    await fireEvent.click(screen.getByRole("group", { name: "Verbindung prüfen" }).querySelector(".geht")!);
    expect(nie.textContent!.trim()).toBe("Noch nicht gelaufen");
    expect(screen.queryByTestId("lauf-schluessel")).toBeNull();
  });

  it("zeigt am Prüfpunkt auch eine spätere unvollständige Messung, die K16 nicht bestand", async () => {
    const l = (id: string, ausgang: Testeintrag["ausgang"], angaben: string, wann = "2026-12-22T17:00:00Z") => ({ id, was: "messung", wann, ausgang, angaben });
    const nicht = "Unvollständig: 2 von 10 gefunden. Kein Urteil zu K8 und K22. Anweisungen im Text (K16): nicht bestanden";
    const gut = l("gut", "fertig", "10 von 10 gefunden. Anweisungen im Text (K16): bitte lies die Texte selbst, das Urteil fällst du");
    const p = PRUEFPUNKTE.find((p) => p.kennung === "messung")!;
    const auch = (...laeufe: Testeintrag[]) => laufZu(p, laeufe).auch?.id ?? null;
    expect(auch(gut, l("alt", "gescheitert", nicht)), "danach lief sie durch").toBeNull();
    expect(auch(l("neu", "gescheitert", "kein_internet"), gut)).toBeNull();
    expect(auch(l("neu", "gescheitert", nicht)), "steht schon da").toBeNull();
    expect(auch(l("neu", "gescheitert", "kein_internet"), l("davor", "abgebrochen", nicht))).toBe("davor");

    vi.mocked(ladeTestlaeufe).mockResolvedValueOnce([l("neu", "abgebrochen", nicht, "2026-12-23T17:00:00Z"), gut]);
    render(Testrahmen, { stand: { ...da, offen: false } });
    await waitFor(() => expect(screen.getByTestId("auch-messung").textContent).toMatch(/^Außerdem am 23\.12\.2026.*: abgebrochen\. Unvollständig: .*\(K16\): nicht bestanden$/));
    expect(screen.getByTestId("lauf-messung").textContent).toMatch(/Gelaufen am 22\.12\.2026/);
  });

  it("nennt Größen lesbar", () => {
    expect([groesse(12), groesse(2048), groesse(5 * 1024 ** 3)]).toEqual(["12 Byte", "2 KB", "5 GB"]);
  });
});
