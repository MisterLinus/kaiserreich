// Das Gespräch mit der Figur einer Kampagne (0.6.22, 0.6.25): welches Gesicht sie macht und
// was sie dazu sagt. Den Rest rechnet der Kern.
import type { Kiaustausch, Kifigurwahl, Kigespraechsfigur } from "./kern";
import { grusslage } from "./kifigur";

/** Ihr Bild zu einer Lage, sonst das Grundbild. */
export const gesichtZu = (f: Pick<Kigespraechsfigur, "bilder">, lage: string) => f.bilder[lage] ?? f.bilder.grundbild ?? null;

/** Die Lage, während sie nachsieht. Im Wiki hat sie ein eigenes Gesicht, wenn es eines gibt. */
export const wartelage = (f: Pick<Kigespraechsfigur, "bilder" | "sprueche">, wiki: boolean) => (wiki && (f.bilder.schaut_ins_wiki || f.sprueche.schaut_ins_wiki?.length) ? "schaut_ins_wiki" : "gestartet");

/** So viele schlechte Urteile hintereinander nimmt sie persönlich. */
const BELEIDIGT = 3;

/** Wie sie ein Urteil aufnimmt. Unbeurteilte Antworten dazwischen zählen nicht. */
export function urteilslage(gespraech: Pick<Kiaustausch, "urteil">[], urteil: string): string {
  if (urteil === "gut") return "angenommen";
  if (urteil === "falsch_verstanden") return "falsch_verstanden";
  const letzte = gespraech.map((a) => a.urteil).filter(Boolean).slice(-BELEIDIGT);
  return letzte.length === BELEIDIGT && letzte.every((u) => u === "schlecht") ? "dritte_ablehnung" : "abgelehnt";
}

/** Womit sie beginnt. Nach Mitternacht nur, wenn sie dafür etwas hat. */
export function anfangslage(f: Pick<Kigespraechsfigur, "bilder" | "sprueche">, jetzt = new Date()): string {
  const l = grusslage(jetzt);
  return f.bilder[l] || f.sprueche[l]?.length ? l : "begruessung";
}

/** Ein Spruch zur Lage, nie zweimal derselbe hintereinander. */
export function spruchZu(f: Pick<Kigespraechsfigur, "sprueche">, lage: string, zuletzt = "", zufall = Math.random): string {
  const alle = f.sprueche[lage] ?? [];
  const da = alle.length > 1 ? alle.filter((s) => s !== zuletzt) : alle;
  return da[Math.floor(zufall() * da.length)] ?? "";
}

/** Was vor dem Löschen einer Figur dasteht. Die betroffenen Kampagnen stehen immer dabei. */
export function loeschfrage(f: Pick<Kifigurwahl, "name" | "kampagnen">): string {
  const ende = "Das lässt sich nicht zurückholen.";
  if (!f.kampagnen.length) return `„${f.name}“ löschen? Die Figur wird in keiner Kampagne verwendet. ${ende}`;
  return `„${f.name}“ löschen? Betroffen: ${f.kampagnen.join(", ")}. Dort verschwinden auch das Kampagnenblatt und alle Gespräche mit dieser Figur. ${ende}`;
}
