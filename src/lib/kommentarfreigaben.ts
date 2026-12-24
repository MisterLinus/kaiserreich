// Der Spieler erfährt, dass sein Kommentar freigegeben ist (0.5.3). Was er
// schon gesehen hat, merkt sich das Gerät, je Kommentar mit Fassung.
import type { Eigenfreigabe } from "./kern";

const GESEHEN = "kaiserreich.kommentarfreigaben.gesehen";
const HOECHSTENS = 500;
const schluessel = (f: Eigenfreigabe) => `${f.id}:${f.fassung}`;

function gesehen(): string[] {
  try {
    const l = JSON.parse(localStorage.getItem(GESEHEN) ?? "[]");
    return Array.isArray(l) ? l.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}

export const neueFreigaben = (alle: Eigenfreigabe[]) => {
  const schon = new Set(gesehen());
  return alle.filter((f) => !schon.has(schluessel(f)));
};

export function merkeFreigaben(liste: Eigenfreigabe[]) {
  try {
    localStorage.setItem(GESEHEN, JSON.stringify([...new Set([...gesehen(), ...liste.map(schluessel)])].slice(-HOECHSTENS)));
  } catch {
    // Ohne Speicher meldet es sich nach einem Neustart noch einmal.
  }
}

export function freigabesatz(liste: Eigenfreigabe[]): string {
  const titel = [...new Set(liste.map((f) => f.titel))];
  if (titel.length === 1) return `${liste.length === 1 ? "Dein Kommentar" : "Deine Kommentare"} unter „${titel[0]}“ ${liste.length === 1 ? "ist" : "sind"} freigegeben.`;
  return `${liste.length} deiner Kommentare sind freigegeben, zuletzt unter „${titel[titel.length - 1]}“.`;
}
