// Überträgt die gespeicherten Einstellungen zum Aussehen auf die Seite.
// Gesetzt werden nur die Stellschrauben aus design.css; alles andere leitet
// das Designsystem selbst daraus ab.
import type { Aussehen } from "../lib/kern";

export function wendeAussehenAn(aussehen: Aussehen, hintergrundUrl: string | null, wurzel: HTMLElement = document.documentElement) {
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

  setze(wurzel, "--fensterfarbe", aussehen.fensterfarbe ?? null);
  setze(wurzel, "--schriftgrad", String(Math.min(200, Math.max(50, aussehen.schriftgrad)) / 100));
  setze(wurzel, "--hintergrundbild", hintergrundUrl ? `url("${hintergrundUrl.replace(/["\\\n]/g, encodeURIComponent)}")` : null);
  setze(wurzel, "--hintergrund-staerke", String(Math.min(100, Math.max(0, aussehen.hintergrund_staerke)) / 100));
}

function setze(wurzel: HTMLElement, name: string, wert: string | null) {
  if (wert === null) {
    wurzel.style.removeProperty(name);
  } else {
    wurzel.style.setProperty(name, wert);
  }
}
