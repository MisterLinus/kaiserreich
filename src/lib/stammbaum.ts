// Rechnet für Stammbäume: Maße der Personen, Wege der Linien und die
// Anordnung nach Generationen. Ohne Oberfläche, damit es sich prüfen lässt.
import type { Baumlinie, Baumperson, Baumverbindung, Stammbaum } from "./kern";

/** Maße einer Person: Rahmen 3:4, darunter Name und Zeichen. (x, y) ist die Mitte oben am Rahmen. */
export const RAHMEN_B = 120;
export const RAHMEN_H = 160;
/** Bis hierher (unter dem Rahmen) reichen Name und Zeichen. */
export const PERSON_H = 236;
/** Abstand zwischen Personen und zwischen Generationen beim Ordnen. */
export const ABSTAND_X = 190;
export const ABSTAND_Y = 330;

export interface Punkt {
  x: number;
  y: number;
}

/** Linienbild je Art. Geheime Linien sind zusätzlich gestrichelt und in der Warnfarbe. */
export function linienstil(l: Pick<Baumverbindung, "art" | "eltern" | "nur_spielleitung">): { breite: number; muster: string | null; doppelt: boolean } {
  const adoptiv = l.art.startsWith("adoptiv");
  const unehelich = l.art.startsWith("unehelich");
  if (l.eltern || l.art.endsWith("kind")) {
    if (adoptiv) return { breite: 2.5, muster: "12 4 2 4", doppelt: false };
    if (unehelich) return { breite: 2.5, muster: "1 6", doppelt: false };
    return { breite: 2.5, muster: l.nur_spielleitung ? "8 5" : null, doppelt: false };
  }
  if (l.art === "ehe") return { breite: 2, muster: l.nur_spielleitung ? "8 5" : null, doppelt: true };
  if (l.art === "geschwister") return { breite: 1.5, muster: l.nur_spielleitung ? "8 5" : null, doppelt: false };
  return { breite: 1.5, muster: l.nur_spielleitung ? "8 5" : "6 3", doppelt: false };
}

/**
 * Der Weg einer Linie als SVG-Pfad. Eltern-Linien gehen vom Elternteil nach
 * unten und knicken zum Kind; alle anderen verbinden die Seiten der Rahmen.
 */
export function linienweg(l: Pick<Baumverbindung, "eltern">, von: Punkt, nach: Punkt): string {
  if (l.eltern) {
    // nach = Elternteil, von = Kind
    const oben = { x: nach.x, y: nach.y + PERSON_H - 20 };
    const unten = { x: von.x, y: von.y };
    if (unten.y > oben.y + 10) {
      const mitte = Math.round((oben.y + unten.y) / 2);
      return `M ${oben.x} ${oben.y} V ${mitte} H ${unten.x} V ${unten.y}`;
    }
    return `M ${nach.x} ${nach.y + RAHMEN_H / 2} L ${von.x} ${von.y + RAHMEN_H / 2}`;
  }
  const [links, rechts] = von.x <= nach.x ? [von, nach] : [nach, von];
  const y1 = links.y + RAHMEN_H / 2;
  const y2 = rechts.y + RAHMEN_H / 2;
  if (rechts.x - links.x > RAHMEN_B) return `M ${links.x + RAHMEN_B / 2} ${y1} L ${rechts.x - RAHMEN_B / 2} ${y2}`;
  return `M ${links.x} ${y1} L ${rechts.x} ${y2}`;
}

/** Die Mitte einer Linie, etwa für ihren Namen. */
export function linienmitte(l: Pick<Baumverbindung, "eltern">, von: Punkt, nach: Punkt): Punkt {
  if (l.eltern) return { x: (von.x + nach.x) / 2, y: (nach.y + PERSON_H - 20 + von.y) / 2 };
  return { x: (von.x + nach.x) / 2, y: (von.y + nach.y) / 2 + RAHMEN_H / 2 };
}

/** Der Bereich, den alle Personen einnehmen. */
export function umriss(personen: Punkt[]): { x: number; y: number; b: number; h: number } {
  if (personen.length === 0) return { x: -RAHMEN_B, y: 0, b: RAHMEN_B * 2, h: PERSON_H };
  const xs = personen.map((p) => p.x);
  const ys = personen.map((p) => p.y);
  const x = Math.min(...xs) - ABSTAND_X / 2;
  const y = Math.min(...ys) - 20;
  return { x, y, b: Math.max(...xs) + ABSTAND_X / 2 - x, h: Math.max(...ys) + PERSON_H + 20 - y };
}

/**
 * Ordnet den Baum nach Generationen: Eltern stehen über ihren Kindern,
 * Eheleute und Geschwister in derselben Reihe nebeneinander, Kinder unter
 * der Mitte ihrer Eltern.
 */
export function ordneNachGenerationen(personen: Baumperson[], linien: Baumverbindung[]): Baumperson[] {
  const ids = personen.map((p) => p.id);
  const da = new Set(ids);
  const eltern = linien.filter((l) => l.eltern && da.has(l.von) && da.has(l.nach));
  const gleich = linien.filter((l) => !l.eltern && (l.art === "ehe" || l.art === "geschwister") && da.has(l.von) && da.has(l.nach));
  const ehe = linien.filter((l) => l.art === "ehe" && da.has(l.von) && da.has(l.nach));

  // Generationen: Kinder eine unter ihren Eltern, Eheleute und Geschwister gleich.
  const gen = new Map(ids.map((id) => [id, 0]));
  for (let runde = 0; runde < ids.length + 1; runde++) {
    let anders = false;
    for (const l of eltern) {
      const soll = gen.get(l.nach)! + 1;
      if (gen.get(l.von)! < soll) {
        gen.set(l.von, soll);
        anders = true;
      }
    }
    for (const l of gleich) {
      const m = Math.max(gen.get(l.von)!, gen.get(l.nach)!);
      if (gen.get(l.von) !== m || gen.get(l.nach) !== m) {
        gen.set(l.von, m);
        gen.set(l.nach, m);
        anders = true;
      }
    }
    if (!anders) break;
  }
  // Wer gar nicht verbunden ist, kommt in eine eigene Reihe ganz unten.
  const verbunden = new Set([...eltern, ...gleich, ...linien.filter((l) => da.has(l.von) && da.has(l.nach))].flatMap((l) => [l.von, l.nach]));
  const tiefste = Math.max(0, ...[...gen.entries()].filter(([id]) => verbunden.has(id)).map(([, g]) => g));
  for (const id of ids) if (!verbunden.has(id)) gen.set(id, tiefste + 1);

  const reihen = new Map<number, string[]>();
  for (const id of ids) reihen.set(gen.get(id)!, [...(reihen.get(gen.get(id)!) ?? []), id]);
  const partner = (id: string) => ehe.flatMap((l) => (l.von === id ? [l.nach] : l.nach === id ? [l.von] : []));
  const elternVon = (id: string) => eltern.filter((l) => l.von === id).map((l) => l.nach);
  const titel = new Map(personen.map((p) => [p.id, p.name ?? p.id]));
  const x = new Map<string, number>();

  for (const g of [...reihen.keys()].sort((a, b) => a - b)) {
    const reihe = reihen.get(g)!;
    const wunsch = new Map<string, number>();
    for (const id of reihe) {
      const e = elternVon(id).filter((p) => x.has(p));
      if (e.length) wunsch.set(id, e.reduce((s, p) => s + x.get(p)!, 0) / e.length);
    }
    const sortiert = reihe.filter((id) => wunsch.has(id)).sort((a, b) => wunsch.get(a)! - wunsch.get(b)! || String(titel.get(a)).localeCompare(String(titel.get(b))));
    // Eheleute ohne Eltern im Baum stellen sich gleich neben ihren Partner.
    const ohne = reihe.filter((id) => !wunsch.has(id));
    const rest: string[] = [];
    for (const id of ohne) {
      const p = partner(id).find((q) => sortiert.includes(q));
      if (p) {
        sortiert.splice(sortiert.indexOf(p) + 1, 0, id);
        wunsch.set(id, wunsch.get(p) ?? 0);
      } else rest.push(id);
    }
    // Der Rest behält seine bisherige Reihenfolge, Eheleute zusammen.
    for (const id of rest) {
      if (sortiert.includes(id)) continue;
      sortiert.push(id);
      for (const p of partner(id)) if (rest.includes(p) && !sortiert.includes(p)) sortiert.push(p);
    }
    let letztes = -Infinity;
    sortiert.forEach((id, i) => {
      const w = wunsch.get(id) ?? (i === 0 ? 0 : letztes + ABSTAND_X);
      const stelle = Math.max(w, letztes + ABSTAND_X);
      x.set(id, stelle);
      letztes = stelle;
    });
  }
  const kleinste = Math.min(0, ...x.values());
  return personen.map((p) => ({ ...p, x: Math.round(x.get(p.id)! - kleinste), y: gen.get(p.id)! * ABSTAND_Y }));
}

const gleich = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);

/** Führt eine Liste nach Schlüssel zusammen: Was seit `von` unverändert ist, wird zu `nach`. */
function fuehreZusammen<T>(aktuell: T[], von: T[], nach: T[], schluessel: (x: T) => string): T[] {
  const alt = new Map(von.map((x) => [schluessel(x), x]));
  const ziel = new Map(nach.map((x) => [schluessel(x), x]));
  const aus: T[] = [];
  const gesehen = new Set<string>();
  for (const x of aktuell) {
    const k = schluessel(x);
    gesehen.add(k);
    if (!gleich(x, alt.get(k))) {
      aus.push(x); // Später von Hand geändert: bleibt.
    } else if (ziel.has(k)) {
      aus.push(ziel.get(k)!);
    } // Sonst fiel es durch den Schritt weg.
  }
  for (const [k, x] of ziel) {
    if (!gesehen.has(k) && !alt.has(k)) aus.push(x); // Durch den Schritt hinzugekommen.
  }
  return aus;
}

/**
 * Nimmt einen Schritt im Stammbaum zurück (oder wiederholt ihn), ohne spätere
 * Arbeit zu überschreiben: Nur was seit dem Schritt unverändert ist (`von`),
 * kehrt zum Stand `nach` zurück. Alles, was danach geändert wurde, bleibt.
 */
export function nimmSchrittZurueck(aktuell: Stammbaum, von: Stammbaum, nach: Stammbaum): Stammbaum {
  const aus: Stammbaum = { ...aktuell };
  for (const feld of ["rahmen", "familie", "wappen_aus"] as const) {
    if (gleich(aktuell[feld], von[feld])) (aus as unknown as Record<string, unknown>)[feld] = nach[feld];
  }
  aus.personen = fuehreZusammen(aktuell.personen ?? [], von.personen ?? [], nach.personen ?? [], (p) => p.id);
  const linie = (l: Baumlinie) => `${l.von}|${l.art}|${l.nach}|${l.name ?? ""}`;
  aus.linien = fuehreZusammen(aktuell.linien ?? [], von.linien ?? [], nach.linien ?? [], linie);
  return aus;
}
