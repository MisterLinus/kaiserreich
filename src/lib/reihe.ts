// Arbeiten, die dasselbe Stück lesen und wieder speichern, laufen
// nacheinander: Jede beginnt mit dem Ergebnis der vorigen. So geht bei zwei
// schnellen Klicks nichts verloren.
import { anmelderunde } from "./anmelderunde";

const reihen = new Map<string, Promise<unknown>>();

/** Führt `arbeit` aus, sobald alles davor mit demselben Schlüssel fertig ist. */
export function nacheinander<T>(schluessel: string, arbeit: () => Promise<T>): Promise<T> {
  // Eine neue Anmeldung wartet nicht auf die Arbeiten der vorigen.
  const k = `${anmelderunde()}:${schluessel}`;
  const davor = reihen.get(k) ?? Promise.resolve();
  const diese = davor.catch(() => {}).then(arbeit);
  reihen.set(k, diese);
  diese.finally(() => reihen.get(k) === diese && reihen.delete(k)).catch(() => {});
  return diese;
}
