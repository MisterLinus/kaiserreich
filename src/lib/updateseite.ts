// Was die Seite „Update“ (0.6.0) sich merkt und wie sie urteilt. Der Zettel
// gilt für eine Version und nur auf diesem Gerät.
import type { Sicherungsstand } from "./kern";

export interface Updatelaufzettel {
  version: string;
  /** Das automatische Senden war für dieses Update schon pausiert. */
  pausiert: boolean;
  release: boolean;
  pcs: boolean;
}

const PLATZ = "kaiserreich-updatezettel";
export const leererLauf = (version: string): Updatelaufzettel => ({ version, pausiert: false, release: false, pcs: false });

export function liesLauf(version: string): Updatelaufzettel {
  try {
    const da = JSON.parse(localStorage.getItem(PLATZ) ?? "null");
    if (da?.version === version) return { version, pausiert: da.pausiert === true, release: da.release === true, pcs: da.pcs === true };
  } catch {
    // Ohne Zettel beginnt er leer.
  }
  return leererLauf(version);
}

export function merkeLauf(zettel: Updatelaufzettel) {
  try {
    localStorage.setItem(PLATZ, JSON.stringify(zettel));
  } catch {
    // Dann gelten die Haken nur, solange die Seite offen ist.
  }
}

const TAG = 24 * 60 * 60 * 1000;
/** Höchstens einen Tag her, und nicht aus der Zukunft. */
export const frisch = (ms: number, jetzt: number) => ms > 0 && ms <= jetzt + 60_000 && jetzt - ms < TAG;

/** Wann zuletzt eine brauchbare Sicherung entstand, in Millisekunden. */
export function juengste(stand: Sicherungsstand | null): number {
  const zeiten = (stand?.sicherungen ?? []).filter((s) => !s.problem && !s.fremder_schutz).map((s) => new Date(s.erstellt ?? "").getTime());
  return Math.max(0, ...zeiten.filter((t) => !Number.isNaN(t)));
}
