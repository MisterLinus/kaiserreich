// Der Geldbeutel (0.6.3). Welche Münzen es gibt und was sie wert sind, steht
// allein in den Regeln (Liste „muenze“: Gruppe ist die Währung, die Formel
// der Wert in der kleinsten Einheit). Gerechnet wird nur mit ganzen Münzen,
// es geht nichts verloren und es kommt nichts dazu.
import type { Bogen, Regeleintrag } from "./kern";
import { liesZahl } from "./regelwerk";

export interface Muenze {
  id: string;
  name: string;
  waehrung: string;
  wert: number;
}
/** Stück je Münze. */
export type Beutel = Record<string, number>;
const VOR = "geld:";
const FREI = "geldfrei:";

/** Von der kleinsten zur größten. */
export function muenzenAus(eintraege: Regeleintrag[]): Muenze[] {
  return eintraege
    .filter((e) => e.liste === "muenze")
    .map((e) => ({ id: e.id, name: e.name, waehrung: e.gruppe ?? "", wert: Number(liesZahl(String(e.formel?.[0]?.faktor ?? "")) ?? 0) }))
    .filter((m) => Number.isInteger(m.wert) && m.wert > 0)
    .sort((a, b) => a.wert - b.wert);
}
export const waehrungen = (m: Muenze[]) => [...new Set(m.map((x) => x.waehrung))];
export const nurVon = (m: Muenze[], waehrung: string) => m.filter((x) => x.waehrung === waehrung);
export const summe = (b: Beutel, m: Muenze[]) => m.reduce((s, x) => s + (b[x.id] ?? 0) * x.wert, 0);

/** Zahlt einen Betrag in möglichst wenigen Münzen aus, dazu der Rest, der nicht aufgeht. */
export function inMuenzen(betrag: number, m: Muenze[]): { beutel: Beutel; rest: number } {
  const beutel: Beutel = {};
  for (const x of [...m].reverse()) {
    const n = Math.floor(betrag / x.wert);
    if (n) beutel[x.id] = n;
    betrag -= n * x.wert;
  }
  return { beutel, rest: betrag };
}
export const geldsatz = (betrag: number, m: Muenze[]) => {
  const { beutel } = inMuenzen(betrag, m);
  const teile = [...m].reverse().filter((x) => beutel[x.id]).map((x) => `${beutel[x.id].toLocaleString("de-DE")} ${x.name}`);
  return teile.join(", ") || `0 ${m[0]?.name ?? ""}`.trim();
};
export function dazu(a: Beutel, b: Beutel): Beutel {
  const aus = { ...a };
  for (const [k, n] of Object.entries(b)) aus[k] = (aus[k] ?? 0) + n;
  return aus;
}

/** Bezahlt aus einer Währung. Passende Münzen gehen zuerst weg, erst dann
    wird eine größere gewechselt. `null`, wenn es nicht reicht. */
export function gibAus(b: Beutel, betrag: number, m: Muenze[]): Beutel | null {
  if (betrag < 0 || summe(b, m) < betrag) return null;
  const aus = { ...b };
  let rest = betrag;
  for (const x of [...m].reverse()) {
    const n = Math.min(aus[x.id] ?? 0, Math.floor(rest / x.wert));
    if (n) aus[x.id] -= n;
    rest -= n * x.wert;
  }
  if (!rest) return aus;
  // Was jetzt noch da ist, ist einzeln mehr wert als der Rest.
  const gross = m.find((x) => (aus[x.id] ?? 0) > 0 && x.wert > rest);
  if (!gross) return null;
  aus[gross.id]--;
  const wechsel = inMuenzen(gross.wert - rest, m);
  return wechsel.rest ? null : dazu(aus, wechsel.beutel);
}

export interface Tausch {
  beutel: Beutel;
  bekommt: Beutel;
  /** Was wirklich weggeht, was es dafür gibt und was die Gebühr kostet, in der kleinsten Einheit. */
  kostet: number;
  wert: number;
  gebuehr: number;
}
/** Tauscht höchstens `betrag` in eine andere Währung. Was dort nicht aufgeht,
    bleibt, wie es war. `gebuehr` in Prozent, bis auf zwei Stellen genau. */
export function tauscheUm(b: Beutel, betrag: number, von: Muenze[], nach: Muenze[], gebuehr = 0): Tausch | null {
  const bleibt = 10000 - Math.round(gebuehr * 100);
  if (!nach.length || !von.length || betrag <= 0 || bleibt <= 0 || bleibt > 10000 || summe(b, von) < betrag) return null;
  const klein = nach[0].wert;
  const wert = Math.floor(Math.floor((betrag * bleibt) / 10000) / klein) * klein;
  if (!wert) return null;
  const schritt = von[0].wert;
  const kostet = Math.ceil(Math.ceil((wert * 10000) / bleibt) / schritt) * schritt;
  const rest = gibAus(b, kostet, von);
  const { beutel: bekommt, rest: offen } = inMuenzen(wert, nach);
  if (!rest || offen) return null;
  return { beutel: dazu(rest, bekommt), bekommt, kostet, wert, gebuehr: kostet - wert };
}

// ---------- Am Bogen ----------

const stueck = (w: unknown) => Math.max(0, Math.trunc(Number(w ?? 0)) || 0);
/** Was die Spielleitung verteilt hat (0.6.23). Es zählt dazu und wird nie umgebucht, so zählt es genau einmal. */
const erbeutet = (b: Bogen, muenze: string) => (b.beute ?? []).reduce((s, x) => s + (x.geld?.[muenze] ?? 0), 0);
export function beutelVon(b: Bogen): Beutel {
  const zeilen = new Map((b.vorraete ?? []).filter((v) => v.id.startsWith(VOR)).map((v) => [v.id.slice(VOR.length), Number(v.aktuell ?? 0) || 0]));
  for (const m of (b.beute ?? []).flatMap((x) => Object.keys(x.geld ?? {}))) if (!zeilen.has(m)) zeilen.set(m, 0);
  return Object.fromEntries([...zeilen].map(([m, n]) => [m, stueck(n + erbeutet(b, m))]));
}
/** Schreibt nur, was sich geändert hat. So geht beim Abgleich nichts anderes verloren. */
export function setzeBeutel(b: Bogen, beutel: Beutel): Bogen {
  const alt = beutelVon(b);
  let zeilen = b.vorraete ?? [];
  for (const [k, n] of Object.entries(beutel)) {
    if ((alt[k] ?? 0) === n) continue;
    const [id, aktuell] = [VOR + k, n - erbeutet(b, k)];
    zeilen = zeilen.some((v) => v.id === id) ? zeilen.map((v) => (v.id === id ? { ...v, aktuell } : v)) : [...zeilen, { id, aktuell }];
  }
  return { ...b, vorraete: zeilen };
}
/** Geld, das die Regeln nicht kennen: ein Name und eine Zahl, ohne Umrechnung. */
export const freiesGeld = (b: Bogen) => (b.vorraete ?? []).filter((v) => v.id.startsWith(FREI)).map((v) => ({ id: v.id, name: String(v.name ?? ""), zahl: stueck(v.aktuell) }));
export function setzeFreiesGeld(b: Bogen, id: string, name: string, zahl: number | null): Bogen {
  const rest = (b.vorraete ?? []).filter((v) => v.id !== id);
  const zeile = { id: id.startsWith(FREI) ? id : FREI + id, name, aktuell: zahl ?? 0 };
  if (zahl === null) return { ...b, vorraete: rest };
  return { ...b, vorraete: (b.vorraete ?? []).some((v) => v.id === id) ? (b.vorraete ?? []).map((v) => (v.id === id ? { ...v, ...zeile } : v)) : [...rest, zeile] };
}
