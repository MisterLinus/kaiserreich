// 0.4.1: Schreibt ein Spieler der Spielleitung eine Notiz (nicht „Nur für
// mich“), meldet die App das unten rechts. Was schon gemeldet wurde, merkt
// sich das Gerät; beim allerersten Mal gilt alles Bisherige als gesehen.
import type { Spielercloud } from "./kern";

const GESEHEN = "kaiserreich.spielernotizen.gesehen";

function gesehen(): number | null {
  try {
    const w = localStorage.getItem(GESEHEN);
    return w === null ? null : Number(w) || 0;
  } catch {
    return 0;
  }
}

function merke(zeit: number) {
  try {
    localStorage.setItem(GESEHEN, String(zeit));
  } catch {
    // Ohne Speicher meldet sich dieselbe Notiz nach einem Neustart noch einmal.
  }
}

/** Die Konten mit neuen Notizen seit dem letzten Blick; merkt sich den neuen Stand. */
export function neueNotizen(cloud: Record<string, Spielercloud>): string[] {
  const zeilen = Object.entries(cloud).flatMap(([kennung, c]) =>
    (c.feed ?? []).filter((f) => f.art === "notiz" || f.art === "notiz_geaendert").map((f) => ({ kennung, zeit: f.zeit })),
  );
  if (zeilen.length === 0) return [];
  const neueste = Math.max(...zeilen.map((z) => z.zeit));
  const bis = gesehen();
  merke(Math.max(neueste, bis ?? 0));
  if (bis === null) return [];
  return [...new Set(zeilen.filter((z) => z.zeit > bis).map((z) => z.kennung))];
}

/** Der Satz für den Hinweis. */
export function notizsatz(namen: string[]): string {
  const wer = namen.length === 1 ? namen[0] : namen.length === 2 ? `${namen[0]} und ${namen[1]}` : `${namen.slice(0, -1).join(", ")} und ${namen.at(-1)}`;
  return `${wer} ${namen.length === 1 ? "hat" : "haben"} dir eine Notiz geschrieben. Du findest sie im Artikel unter „Notizen der Spieler“.`;
}
