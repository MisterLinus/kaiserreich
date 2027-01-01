// Überträgt die gespeicherten Einstellungen zum Aussehen auf die Seite.
// Gesetzt werden nur die Stellschrauben aus design.css; alles andere leitet
// das Designsystem selbst daraus ab.
import type { Aussehen } from "../lib/kern";

/** Unter diesem Namen meldet die App eine hochgeladene Schrift an. */
export const EIGENE_SCHRIFT = "Kaiserreich Eigene Schrift";

export type Bewegung = "normal" | "ruhig" | "aus";

/** Wie viel sich bewegt. Den Sparmodus gibt es seit 0.5.6 nur noch in alten
    Einstellungen: Er heißt jetzt „Aus“. */
export const bewegungVon = (a: Aussehen | null | undefined): Bewegung => (a?.sparmodus ? "aus" : (a?.gestaltung?.bewegung ?? "normal"));

/** Die Stufen der Schriftgröße in Prozent. */
export const GROESSEN = [50, 62, 75, 87, 100, 112, 125, 150, 175, 200];
/** Die nächste Stufe darunter oder darüber; am Rand bleibt es dabei. */
export const naechsteGroesse = (jetzt: number, richtung: -1 | 1) => (richtung < 0 ? ([...GROESSEN].reverse().find((g) => g < jetzt) ?? jetzt) : (GROESSEN.find((g) => g > jetzt) ?? jetzt));
/** Wie groß die kompakte Ansicht ist (0.6.11). Ohne eigene Angabe 75 %. */
export const kompaktgrad = (a: { [weitere: string]: unknown }) => (typeof a.kompakt_grad === "number" && GROESSEN.includes(a.kompakt_grad) ? a.kompakt_grad : 75);

/** Tiefenwald (0.6.23) steht als eigene Angabe neben „dunkel“. So startet auch
    eine ältere App damit und zeigt „Dunkel“; einen neuen Wert bei `design`
    könnte sie nicht lesen. */
export const TIEFENWALD = "tiefenwald";
export type Designwahl = Aussehen["design"] | typeof TIEFENWALD;
export const designwahl = (a: Pick<Aussehen, "design" | "farbwelt">): Designwahl => (a.design === "dunkel" && a.farbwelt === TIEFENWALD ? TIEFENWALD : a.design);
export const mitDesign = (wahl: Designwahl): Pick<Aussehen, "design" | "farbwelt"> => (wahl === TIEFENWALD ? { design: "dunkel", farbwelt: TIEFENWALD } : { design: wahl, farbwelt: undefined });

let probe: Designwahl | null = null;
/** Ein Design nur zur Probe (0.6.27): Es liegt über dem gespeicherten, was auch
    immer sonst gerade gespeichert wird, und gilt nur in diesem Fenster. */
export const probiereDesign = (wahl: Designwahl | null) => void (probe = wahl);

export function wendeAussehenAn(
  aussehen: Aussehen,
  hintergrundUrl: string | null,
  wurzel: HTMLElement = document.documentElement,
  schriftUrl: string | null = null,
) {
  if (probe && wurzel === document.documentElement) aussehen = { ...aussehen, ...mitDesign(probe) };
  if (aussehen.design === "system") {
    delete wurzel.dataset.design;
  } else {
    wurzel.dataset.design = aussehen.design;
  }

  if (aussehen.schrift === "standard") {
    delete wurzel.dataset.schrift;
  } else {
    wurzel.dataset.schrift = aussehen.schrift;
  }

  // Ohne Texturen (0.5.3) gibt es auch keine gemalte Leiste, kein Holz und kein Buch.
  const flach = aussehen.gestaltung?.texturen_aus === true;
  if (flach || aussehen.seitenleiste === "gezeichnet") {
    wurzel.dataset.seitenleiste = "gezeichnet";
  } else {
    delete wurzel.dataset.seitenleiste;
  }

  // Das Gestaltungsmenü (0.4.5): Gesetzt wird nur, was von der Vorgabe abweicht.
  const g = aussehen.gestaltung ?? {};
  const schalte = (name: string, wert: string | null) => {
    if (wert === null) delete wurzel.dataset[name];
    else wurzel.dataset[name] = wert;
  };
  const prozent = (wert: number | undefined) => (wert === undefined || wert === 100 ? null : String(wert / 100));
  schalte("schriftfarbe", g.schriftfarbe ? "" : null);
  setze(wurzel, "--schriftfarbe", g.schriftfarbe ?? null);
  schalte("kontrast", g.kontrast ? "stark" : null);
  setze(wurzel, "--textbreite", g.textbreite ? `${g.textbreite}rem` : null);
  setze(wurzel, "--zeilenfaktor", prozent(g.zeilenabstand));
  setze(wurzel, "--erklaerfaktor", prozent(g.erklaertexte));
  setze(wurzel, "--baummuster-staerke", prozent(g.baummuster));
  const ohne = [g.titelschrift_aus && "titelschrift", (flach || g.holz_aus) && "holz", (flach || g.buch_aus) && "buch", flach && "texturen"].filter(Boolean).join(" ");
  schalte("ohne", ohne || null);
  const bewegung = bewegungVon(aussehen);
  schalte("bewegung", bewegung !== "normal" ? bewegung : null);

  // Eine eigene Schrift kommt vor die gewählte; fehlen ihr Zeichen, springt
  // die gewählte ein.
  meldeSchriftAn(wurzel, schriftUrl);
  setze(wurzel, "--schrift-eigen", schriftUrl ? `"${EIGENE_SCHRIFT}", ` : null);

  // Der Tiefenwald bringt seine Farben mit. Die Fensterfarbe bleibt gemerkt.
  const wald = designwahl(aussehen) === TIEFENWALD;
  schalte("farbwelt", wald ? TIEFENWALD : null);
  const fensterfarbe = wald ? null : aussehen.fensterfarbe;
  setze(wurzel, "--fensterfarbe", fensterfarbe ?? null);
  schalte("fensterfarbe", fensterfarbe ? "" : null);
  setze(wurzel, "--schriftgrad", String(Math.min(200, Math.max(50, aussehen.schriftgrad)) / 100));
  setze(wurzel, "--hintergrundbild", hintergrundUrl ? `url("${hintergrundUrl.replace(/["\\\n]/g, encodeURIComponent)}")` : null);
  setze(wurzel, "--hintergrund-staerke", String(Math.min(100, Math.max(0, aussehen.hintergrund_staerke)) / 100));
}

/** Hängt eine @font-face-Regel für die eigene Schrift an das Dokument. */
function meldeSchriftAn(wurzel: HTMLElement, url: string | null) {
  const dokument = wurzel.ownerDocument;
  const id = "eigene-schrift";
  let regel = dokument.getElementById(id);
  if (!url) {
    regel?.remove();
    return;
  }
  if (!regel) {
    regel = dokument.createElement("style");
    regel.id = id;
    dokument.head.append(regel);
  }
  const quelle = url.replace(/["\\\n]/g, encodeURIComponent);
  regel.textContent = `@font-face { font-family: "${EIGENE_SCHRIFT}"; src: url("${quelle}"); font-display: swap; }`;
}

function setze(wurzel: HTMLElement, name: string, wert: string | null) {
  if (wert === null) {
    wurzel.style.removeProperty(name);
  } else {
    wurzel.style.setProperty(name, wert);
  }
}
