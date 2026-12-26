// Begleiter (0.6.7): ein kleiner eigener Bogen am Bogen. Die Vorlage sagt nur,
// welche Angaben man anfangs sieht. Jede lässt sich ein- und ausblenden.
import { neueZeile } from "./bogen";
import { PUNKTE } from "./faehigkeit";
import type { Begleiter, Bogen } from "./kern";
import { liesZahl, wertVonBruch } from "./regelwerk";

export const WERTE = ["Leben", "Fähigkeitspunkte", "Bewegung", "Initiative", "Proben", "Angriff", "Verteidigung", "Rüstung"] as const;
export const TEILE = ["Schutz und Schwächen", "Fähigkeiten", "Wirkung auf dich", "Leveltabelle"] as const;
export const VORLAGEN = [
  { id: "naturgeist", name: "Naturgeist", satz: "Leben, Fähigkeitspunkte und Fähigkeiten, die davon zehren", zeigt: ["Leben", "Fähigkeitspunkte", "Bewegung", "Initiative", "Proben", "Schutz und Schwächen", "Fähigkeiten", "Wirkung auf dich"] },
  { id: "tier", name: "Tier oder Monster", satz: "Leben, Angriff, Verteidigung und eigene Aktionen", zeigt: ["Leben", "Bewegung", "Initiative", "Angriff", "Verteidigung", "Rüstung", "Schutz und Schwächen", "Fähigkeiten", "Wirkung auf dich"] },
  { id: "einfach", name: "Einfach", satz: "nur Name, Bild und Beschreibung", zeigt: ["Wirkung auf dich"] },
];
export const neuerBegleiter = (vorlage: string): Begleiter => ({ id: neueZeile(), vorlage, name: "", zeigt: [...(VORLAGEN.find((v) => v.id === vorlage)?.zeigt ?? [])], werte: {} });

export const zeigt = (x: Begleiter, was: string) => !!x.zeigt?.includes(was);
/** Der Wert auf seinem Level: aus der Tabelle, wenn dort einer steht, sonst der eingetragene. */
export function wertVon(x: Begleiter, was: string): string {
  const passend = zeigt(x, "Leveltabelle") ? (x.tabelle ?? []).filter((t) => t.felder?.[was]?.trim() && Number(t.name) <= (x.level ?? 0)).sort((a, b) => Number(b.name) - Number(a.name))[0] : undefined;
  return passend?.felder?.[was]?.trim() ?? x.werte?.[was]?.trim() ?? "";
}
/** Ein Vorrat mit Höchstwert, oder nichts, wenn dort keine ganze Zahl steht. */
export function vorratVon(x: Begleiter, was: "Leben" | "Fähigkeitspunkte"): { aktuell: number; hoechstens: number } | null {
  const z = liesZahl(wertVon(x, was));
  if (!zeigt(x, was) || z === null) return null;
  const hoechstens = Math.round(wertVonBruch(z));
  const da = was === "Leben" ? x.leben : x.punkte;
  return { hoechstens, aktuell: da === undefined || da === null ? hoechstens : Math.round(wertVonBruch(da)) };
}
/** Seine Fähigkeitspunkte so, dass eine Fähigkeit davon zehren kann. */
export function standVon(x: Begleiter) {
  const v = vorratVon(x, "Fähigkeitspunkte");
  return v ? [{ id: PUNKTE + x.id, name: "Fähigkeitspunkte", ...v, schlaf: 0 }] : [];
}

export const setzeBegleiter = (b: Bogen, x: Begleiter): Bogen => ({ ...b, begleiter: b.begleiter?.some((y) => y.id === x.id) ? b.begleiter.map((y) => (y.id === x.id ? x : y)) : [...(b.begleiter ?? []), x] });
export const aendereBegleiter = (b: Bogen, id: string, neu: Partial<Begleiter>): Bogen => ({ ...b, begleiter: (b.begleiter ?? []).map((x) => (x.id === id ? { ...x, ...neu } : x)) });
export function nimmBegleiter(b: Bogen, id: string): Bogen {
  const weg = new Set(b.begleiter?.find((x) => x.id === id)?.faehigkeiten?.map((f) => f.id));
  return { ...b, begleiter: (b.begleiter ?? []).filter((x) => x.id !== id), verbraucht: (b.verbraucht ?? []).filter((v) => !weg.has(v.id.slice(0, v.id.lastIndexOf("@")))) };
}
