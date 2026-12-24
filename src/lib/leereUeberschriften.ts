// Überschriften, unter denen Spieler nichts sehen (0.5.6). Dieselbe Regel
// steht im Kern (kern/src/wiki/pruefung.rs); beide prüfen die Fälle aus
// ueberschriftfaelle.json.
import type { Freigabe } from "./kern";

export interface Sichtteil {
  text: string;
  nur_spielleitung: boolean;
  freigabe: Freigabe | null;
  beitrag?: boolean;
}

type Publikum = "alle" | Freigabe;
const NIEMAND: Freigabe = { spieler: [], gruppen: [] };
const publikum = (t: Pick<Sichtteil, "nur_spielleitung" | "freigabe">): Publikum => (t.nur_spielleitung ? (t.freigabe ?? NIEMAND) : "alle");
const leer = (f: Freigabe) => f.spieler.length === 0 && f.gruppen.length === 0;

/** Die Höhe der Überschrift, mit der ein Absatz beginnt; 0, wenn er keine hat. */
function hoehe(text: string): number {
  const m = /^(#{1,6})(?: |$)/.exec(text.split("\n")[0]);
  return m ? m[1].length : 0;
}

/** Sieht jemand aus `oben` nichts von dem, was `unten` sehen darf? */
function fehltJemand(oben: Publikum, unten: Freigabe): boolean {
  if (oben === "alle") return true;
  if (leer(oben)) return false;
  // Ob jemand über eine Gruppe dabei ist, steht hier nicht. Im Zweifel keine Warnung.
  return oben.gruppen.some((g) => !unten.gruppen.includes(g)) || (unten.gruppen.length === 0 && oben.spieler.some((s) => !unten.spieler.includes(s)));
}

/** Je leerer Überschrift ihre Stelle und für wen der Inhalt darunter freigegeben ist. */
export function leereUeberschriften(artikel: Pick<Sichtteil, "nur_spielleitung" | "freigabe">, teile: Sichtteil[]): Map<number, Freigabe | null> {
  const aus = new Map<number, Freigabe | null>();
  const ganzer = publikum(artikel);
  teile.forEach((kopf, i) => {
    const h = hoehe(kopf.text);
    if (!h || kopf.text.split("\n").slice(1).some((z) => z.trim())) return;
    const oben = kopf.nur_spielleitung ? publikum(kopf) : ganzer;
    const spieler = new Set<string>();
    const gruppen = new Set<string>();
    let geheimes = false;
    for (const t of teile.slice(i + 1)) {
      if (!t.text.trim()) continue;
      const tiefe = hoehe(t.text);
      if (t.beitrag || (tiefe && tiefe <= h)) break;
      const p = publikum(t);
      if (p === "alle") return;
      geheimes = true;
      p.spieler.forEach((s) => spieler.add(s));
      p.gruppen.forEach((g) => gruppen.add(g));
    }
    const unten = { spieler: [...spieler], gruppen: [...gruppen] };
    if (geheimes && fehltJemand(oben, unten)) aus.set(i, leer(unten) ? null : unten);
  });
  return aus;
}
