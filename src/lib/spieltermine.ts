// Spieltermine (0.6.22): wann am Tisch gespielt wird. Mit dem Kalender der
// Spielwelt haben sie nichts zu tun. Tag und Uhrzeit stehen so da, wie sie in
// Deutschland auf der Uhr stehen. Deshalb stimmen sie auch nach dem Wechsel
// zwischen Sommer- und Winterzeit, ohne dass etwas umgerechnet wird.
import type { Spieltermin } from "./kern";

const UHR = new Intl.DateTimeFormat("sv-SE", { timeZone: "Europe/Berlin", dateStyle: "short", timeStyle: "short" });
/** Was die Uhr in Deutschland gerade zeigt, als `JJJJ-MM-TT HH:MM`. */
export const deutscheUhr = (jetzt: Date = new Date()) => UHR.format(jetzt);
const heute = (jetzt?: Date) => deutscheUhr(jetzt).slice(0, 10);

const tagwort = (datum: string, wie: Intl.DateTimeFormatOptions) => {
  const d = new Date(`${datum}T12:00:00Z`);
  return Number.isNaN(d.getTime()) ? datum : new Intl.DateTimeFormat("de-DE", { ...wie, timeZone: "UTC" }).format(d);
};
/** „Montag, 4. Januar 2027, 19:00 Uhr“ */
export const wann = (t: Spieltermin) => [t.datum ? tagwort(t.datum, { weekday: "long", day: "numeric", month: "long", year: "numeric" }) : "Noch ohne Tag", t.zeit && `${t.zeit} Uhr`].filter(Boolean).join(", ");
export const kurzTag = (t: Spieltermin) => tagwort(t.datum ?? "", { day: "numeric", month: "numeric" });

const schluessel = (t: Spieltermin) => `${t.datum || "9999"} ${t.zeit || "99"}`;
/** Der ganze Tag zählt noch als kommend: Auch am laufenden Abend soll er dastehen. */
export function teile(alle: Spieltermin[], jetzt?: Date): { kommend: Spieltermin[]; vorbei: Spieltermin[] } {
  const h = heute(jetzt);
  const nach = [...alle].sort((a, b) => schluessel(a).localeCompare(schluessel(b)));
  return { kommend: nach.filter((t) => !t.datum || t.datum >= h), vorbei: nach.filter((t) => t.datum && t.datum < h).reverse() };
}
export const istHeute = (t: Spieltermin, jetzt?: Date) => t.datum === heute(jetzt);
