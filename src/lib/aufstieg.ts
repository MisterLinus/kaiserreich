// Ein Level aufsteigen und genau so wieder zurück (0.6.3). Was dabei
// dazukommt, steht im Aufstieg selbst: verteilte Punkte (`punkte`), neue
// Zeilen (`dazu`) und Ersetztes (`weg`). Was es bringt, rechnet der Kern.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenabweichung, Bogenaufstieg, Bogenfaehigkeit, Bogenwahl, Regeleintrag } from "./kern";

export interface Aufstiegswahl {
  /** Leben oder Mana. */
  zuwachs: string;
  /** Gruppe, für die es die Punkte gibt. */
  gruppe: string;
  punkte: Record<string, number>;
  bonus: string;
  bonuswurf: number | null;
  /** Würfe, die es dabei dazugibt, etwa `wurf:mana` (0.6.21). */
  wuerfe?: { wofuer: string; ergebnis: number }[];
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
  /** Zeilen aus `wahl`, die mit diesem Aufstieg nicht mehr gelten (0.6.11). */
  entfaellt?: string[];
  /** Was dafür aus früheren Leveln herausfällt, als `<Level>:<Wahl>`. */
  genommen?: string[];
}
export const leereWahl = (): Aufstiegswahl => ({ zuwachs: "", gruppe: "", punkte: {}, bonus: "", bonuswurf: null, frei: [], neu: [], tausch: [], eigene: [], zahlen: [] });
export const eigeneZeile = (art: string): Bogenfaehigkeit => ({ id: neueZeile(), art, name: "", text: "" });

/** Höher geht es nicht. */
export const LETZTES_LEVEL = 20;
/** Das letzte Level nach diesen Regeln: Eine Kampagne kann weiter reichen (0.6.12). */
export const letztesLevel = (regeln: Regeleintrag[]) => {
  const zeilen = regeln.filter((e) => e.liste === "stufe").flatMap((e) => [Number(/-(\d+)$/.exec(e.id)?.[1] ?? 0), ...(e.wirkungen ?? []).map((w) => w.ab_level ?? 0)]);
  return Math.max(LETZTES_LEVEL, ...zeilen);
};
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
  const getauscht = w.tausch.filter((t) => t.weg && t.vorlage);
  const weg = (b.wahl ?? []).filter((x) => getauscht.some((t) => t.weg === x.id));
  // Dasselbe ein zweites Mal bekommt eine eigene Kennung (0.6.11).
  const belegt = new Set((b.wahl ?? []).filter((x) => !weg.includes(x)).map((x) => x.id));
  const zeile = (art: string, vorlage: string): Bogenwahl => {
    let id = `${art}-${vorlage}`;
    for (let n = 2; belegt.has(id); n++) id = `${art}-${vorlage}-${n}`;
    belegt.add(id);
    return { id, art, vorlage };
  };
  const neue = [...w.neu, ...getauscht].filter((n) => n.vorlage).map((n) => zeile(n.art, n.vorlage));
  const entfaellt = (w.entfaellt ?? []).filter((id) => (b.wahl ?? []).some((x) => x.id === id && !x.entfallen));
  const genommen = entfaellt.length ? (w.genommen ?? []) : [];
  const eigene = w.eigene.filter((e) => e.name?.trim());
  // Wird dasselbe Level noch einmal bearbeitet, bleibt sein Tag (0.6.26).
  const vorher = (b.aufstiege ?? []).find((x) => x.level === level);
  const a: Bogenaufstieg = {
    id: `stufe-${level}`,
    level,
    ...(vorher ? vorher.am && { am: vorher.am } : { am: Date.now() }),
    gewaehlt: [w.gruppe && `punkte:${w.gruppe}`, w.zuwachs && `zuwachs:${w.zuwachs}`, w.bonus && `bonus:${w.bonus}`, ...w.frei, ...getauscht.map((t) => `${t.art}tausch:${t.vorlage}`)].filter(Boolean) as string[],
  };
  const wuerfe = [...(w.bonus && w.bonuswurf !== null ? [{ wofuer: `bonus:${w.bonus}`, ergebnis: w.bonuswurf }] : []), ...(w.wuerfe ?? [])];
  if (wuerfe.length) a.wuerfe = wuerfe;
  if (punkte.length) a.punkte = punkte;
  const dazu = [...neue, ...eigene, ...w.zahlen].map((x) => x.id);
  if (dazu.length) a.dazu = dazu;
  if (weg.length) a.weg = weg;
  if (entfaellt.length) a.entfaellt = entfaellt;
  if (genommen.length) a.genommen = genommen;
  return {
    ...b,
    proben: rechnePunkte(b.proben ?? [], punkte, 1),
    wahl: [...(b.wahl ?? []).filter((x) => !weg.includes(x) && !neue.some((n) => n.id === x.id)).map((x) => (entfaellt.includes(x.id) ? { ...x, entfallen: true } : x)), ...neue],
    faehigkeiten: [...(b.faehigkeiten ?? []), ...eigene],
    abweichungen: [...(b.abweichungen ?? []), ...w.zahlen],
    aufstiege: [...ohneGenommene((b.aufstiege ?? []).filter((x) => (x.level ?? 0) !== level), genommen), a],
  };
}

const teile = (g: string): [number, string] => [Number(g.slice(0, g.indexOf(":"))), g.slice(g.indexOf(":") + 1)];
/** Nimmt aus früheren Leveln je Angabe eine Wahl heraus. */
function ohneGenommene(aufstiege: Bogenaufstieg[], genommen: string[]): Bogenaufstieg[] {
  let aus = aufstiege;
  for (const [level, was] of genommen.map(teile)) {
    aus = aus.map((x) => {
      const i = (x.level ?? 0) === level ? (x.gewaehlt ?? []).lastIndexOf(was) : -1;
      return i < 0 ? x : { ...x, gewaehlt: x.gewaehlt!.filter((_, j) => j !== i) };
    });
  }
  return aus;
}
/** Legt sie wieder hinein. */
const mitGenommenen = (aufstiege: Bogenaufstieg[], genommen: string[]): Bogenaufstieg[] =>
  genommen.map(teile).reduce((aus, [level, was]) => aus.map((x) => ((x.level ?? 0) === level ? { ...x, gewaehlt: [...(x.gewaehlt ?? []), was] } : x)), aufstiege);

/** Nimmt das höchste Level zurück, mit allem, was es gebracht hat. */
export function steigeAb(b: Bogen): Bogen {
  const level = hoechstesLevel(b);
  const a = (b.aufstiege ?? []).find((x) => (x.level ?? 0) === level);
  if (!level || !a) return b;
  const gekommen = new Set(a.dazu ?? []);
  const wieder = new Set(a.entfaellt ?? []);
  const wahl = (b.wahl ?? []).filter((x) => !gekommen.has(x.id)).map((x) => (wieder.has(x.id) ? (({ entfallen: _, ...rest }) => rest)(x) : x));
  return {
    ...b,
    proben: rechnePunkte(b.proben ?? [], a.punkte ?? [], -1),
    wahl: [...wahl, ...(a.weg ?? []).filter((x) => !wahl.some((y) => y.id === x.id))],
    faehigkeiten: (b.faehigkeiten ?? []).filter((x) => !gekommen.has(x.id)),
    abweichungen: (b.abweichungen ?? []).filter((x) => !gekommen.has(x.id)),
    aufstiege: mitGenommenen((b.aufstiege ?? []).filter((x) => x !== a), a.genommen ?? []),
  };
}
