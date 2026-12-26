// Ein Level aufsteigen und genau so wieder zurück (0.6.3). Was dabei
// dazukommt, steht im Aufstieg selbst: verteilte Punkte (`punkte`), neue
// Zeilen (`dazu`) und Ersetztes (`weg`). Was es bringt, rechnet der Kern.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenabweichung, Bogenaufstieg, Bogenfaehigkeit, Bogenwahl } from "./kern";

export interface Aufstiegswahl {
  /** Leben oder Mana. */
  zuwachs: string;
  /** Gruppe, für die es die Punkte gibt. */
  gruppe: string;
  punkte: Record<string, number>;
  bonus: string;
  bonuswurf: number | null;
  /** Freie Wahlen in der Form des Bogens, etwa `vorteil:klettern`. */
  frei: string[];
  /** Neue Skills und Kampfkünste, die Nebenklasse. */
  neu: { art: string; vorlage: string }[];
  /** Eins gegen ein anderes: die Zeile, die geht, und was kommt. */
  tausch: { art: string; weg: string; vorlage: string }[];
  /** Selbst erfundene Kampfkünste und Buffs. */
  eigene: Bogenfaehigkeit[];
  /** Zahlen, die ein Buff mitbringt. */
  zahlen: Bogenabweichung[];
}
export const leereWahl = (): Aufstiegswahl => ({ zuwachs: "", gruppe: "", punkte: {}, bonus: "", bonuswurf: null, frei: [], neu: [], tausch: [], eigene: [], zahlen: [] });
export const eigeneZeile = (art: string): Bogenfaehigkeit => ({ id: neueZeile(), art, name: "", text: "" });

/** Höher geht es nicht. */
export const LETZTES_LEVEL = 20;
export const hoechstesLevel = (b: Bogen) => Math.max(0, ...(b.aufstiege ?? []).map((a) => a.level ?? 0));

function rechnePunkte(zeilen: NonNullable<Bogen["proben"]>, punkte: { id: string; punkte?: number }[], zeichen: 1 | -1) {
  let aus = zeilen;
  for (const p of punkte) {
    const n = (p.punkte ?? 0) * zeichen;
    aus = aus.some((x) => x.id === p.id) ? aus.map((x) => (x.id === p.id ? { ...x, punkte: Math.max(0, (x.punkte ?? 0) + n) } : x)) : n > 0 ? [...aus, { id: p.id, punkte: n }] : aus;
  }
  return aus.filter((x) => x.punkte);
}

/** Der Bogen nach dem Aufstieg. Der alte bleibt, wie er war. */
export function steigeAuf(b: Bogen, level: number, w: Aufstiegswahl): Bogen {
  const punkte = Object.entries(w.punkte).filter(([, n]) => n > 0).map(([id, n]) => ({ id, punkte: n }));
  const zeile = (art: string, vorlage: string): Bogenwahl => ({ id: `${art}-${vorlage}`, art, vorlage });
  const getauscht = w.tausch.filter((t) => t.weg && t.vorlage);
  const neue = [...w.neu, ...getauscht].filter((n) => n.vorlage).map((n) => zeile(n.art, n.vorlage));
  const weg = (b.wahl ?? []).filter((x) => getauscht.some((t) => t.weg === x.id));
  const eigene = w.eigene.filter((e) => e.name?.trim());
  const a: Bogenaufstieg = {
    id: `stufe-${level}`,
    level,
    gewaehlt: [w.gruppe && `punkte:${w.gruppe}`, w.zuwachs && `zuwachs:${w.zuwachs}`, w.bonus && `bonus:${w.bonus}`, ...w.frei, ...getauscht.map((t) => `${t.art}tausch:${t.vorlage}`)].filter(Boolean) as string[],
  };
  if (w.bonus && w.bonuswurf !== null) a.wuerfe = [{ wofuer: `bonus:${w.bonus}`, ergebnis: w.bonuswurf }];
  if (punkte.length) a.punkte = punkte;
  const dazu = [...neue, ...eigene, ...w.zahlen].map((x) => x.id);
  if (dazu.length) a.dazu = dazu;
  if (weg.length) a.weg = weg;
  return {
    ...b,
    proben: rechnePunkte(b.proben ?? [], punkte, 1),
    wahl: [...(b.wahl ?? []).filter((x) => !weg.includes(x) && !neue.some((n) => n.id === x.id)), ...neue],
    faehigkeiten: [...(b.faehigkeiten ?? []), ...eigene],
    abweichungen: [...(b.abweichungen ?? []), ...w.zahlen],
    aufstiege: [...(b.aufstiege ?? []).filter((x) => (x.level ?? 0) !== level), a],
  };
}

/** Nimmt das höchste Level zurück, mit allem, was es gebracht hat. */
export function steigeAb(b: Bogen): Bogen {
  const level = hoechstesLevel(b);
  const a = (b.aufstiege ?? []).find((x) => (x.level ?? 0) === level);
  if (!level || !a) return b;
  const gekommen = new Set(a.dazu ?? []);
  const wahl = (b.wahl ?? []).filter((x) => !gekommen.has(x.id));
  return {
    ...b,
    proben: rechnePunkte(b.proben ?? [], a.punkte ?? [], -1),
    wahl: [...wahl, ...(a.weg ?? []).filter((x) => !wahl.some((y) => y.id === x.id))],
    faehigkeiten: (b.faehigkeiten ?? []).filter((x) => !gekommen.has(x.id)),
    abweichungen: (b.abweichungen ?? []).filter((x) => !gekommen.has(x.id)),
    aufstiege: (b.aufstiege ?? []).filter((x) => x !== a),
  };
}
