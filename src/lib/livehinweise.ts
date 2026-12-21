// Live-Hinweise beim Spieler (Phase 3, Schritt 12d).
//
// Neue oder sichtbar geänderte Artikel kommen vom Server. Bis der Spieler
// „Neue Inhalte verfügbar“ anklickt, sammelt die App sie nur in dieser
// Leiste. Danach zeigt sie je Artikel einen Hinweis, aber höchstens einen in
// zehn Minuten. Kommen viele auf einmal, wird daraus ein Sammelhinweis.

import type { Neuigkeit } from "./kern";

/** Je Artikel höchstens ein Hinweis in dieser Zeit. */
export const BREMSE_MS = 10 * 60 * 1000;
/** Ab so vielen Artikeln auf einmal gibt es einen Sammelhinweis statt einzelner. */
export const SAMMEL_AB = 4;

/** Ein Hinweis unten rechts. */
export interface Livehinweis {
  nr: number;
  /** Ein Artikel, oder `null` beim Sammelhinweis. */
  artikel: Neuigkeit | null;
  /** Wie viele Artikel der Sammelhinweis zusammenfasst. */
  anzahl: number;
}

const schluessel = (n: Neuigkeit) => `${n.bereich}/${n.kennung}`;

/** Merkt sich je Artikel, wann zuletzt ein Hinweis kam. */
export class Hinweisbremse {
  #zuletzt = new Map<string, number>();

  /** Verteilt neue Artikel auf einzelne Hinweise oder einen Sammelhinweis. */
  verteile(neu: Neuigkeit[], jetzt: number): { einzeln: Neuigkeit[]; sammel: number } {
    const durch: Neuigkeit[] = [];
    const gesehen = new Set<string>();
    for (const n of neu) {
      const k = schluessel(n);
      if (gesehen.has(k)) continue;
      gesehen.add(k);
      const vorher = this.#zuletzt.get(k);
      if (vorher !== undefined && jetzt - vorher < BREMSE_MS) continue;
      this.#zuletzt.set(k, jetzt);
      durch.push(n);
    }
    return durch.length >= SAMMEL_AB ? { einzeln: [], sammel: durch.length } : { einzeln: durch, sammel: 0 };
  }

  /** Was der Spieler gerade gesehen hat, braucht so bald keinen Hinweis. */
  merke(neu: Neuigkeit[], jetzt: number) {
    for (const n of neu) this.#zuletzt.set(schluessel(n), jetzt);
  }

  vergiss() {
    this.#zuletzt.clear();
  }
}

/** Die Artikel für „Neue Inhalte verfügbar“: jeder nur einmal. */
export function sammle(bisher: Neuigkeit[], neu: Neuigkeit[]): Neuigkeit[] {
  const da = new Set(bisher.map(schluessel));
  const aus = [...bisher];
  for (const n of neu) {
    if (da.has(schluessel(n))) continue;
    da.add(schluessel(n));
    aus.push(n);
  }
  return aus;
}

/** „3 Artikel neu oder geändert“ und Ähnliches. */
export function anzahltext(n: number): string {
  return n === 1 ? "1 Artikel neu oder geändert" : `${n} Artikel neu oder geändert`;
}

/** Wie die Anzeigedauer in der Auswahl heißt. */
export function dauertext(sekunden: number): string {
  if (sekunden === 0) return "Bis ich ihn wegklicke";
  return sekunden === 1 ? "1 Sekunde" : `${sekunden} Sekunden`;
}
