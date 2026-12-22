// Überträgt die gespeicherten Einstellungen zum Aussehen auf die Seite.
// Gesetzt werden nur die Stellschrauben aus design.css; alles andere leitet
// das Designsystem selbst daraus ab.
import type { Aussehen } from "../lib/kern";

/** Unter diesem Namen meldet die App eine hochgeladene Schrift an. */
export const EIGENE_SCHRIFT = "Kaiserreich Eigene Schrift";

export function wendeAussehenAn(
  aussehen: Aussehen,
  hintergrundUrl: string | null,
  wurzel: HTMLElement = document.documentElement,
  schriftUrl: string | null = null,
) {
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

  if (aussehen.sparmodus) {
    wurzel.dataset.sparmodus = "";
  } else {
    delete wurzel.dataset.sparmodus;
  }

  if (aussehen.seitenleiste === "gezeichnet") {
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
  const ohne = [g.titelschrift_aus && "titelschrift", g.holz_aus && "holz", g.buch_aus && "buch"].filter(Boolean).join(" ");
  schalte("ohne", ohne || null);
  schalte("bewegung", g.bewegung && g.bewegung !== "normal" ? g.bewegung : null);

  // Eine eigene Schrift kommt vor die gewählte; fehlen ihr Zeichen, springt
  // die gewählte ein.
  meldeSchriftAn(wurzel, schriftUrl);
  setze(wurzel, "--schrift-eigen", schriftUrl ? `"${EIGENE_SCHRIFT}", ` : null);

  setze(wurzel, "--fensterfarbe", aussehen.fensterfarbe ?? null);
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
