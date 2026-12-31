// Beute verteilen (0.6.23). Hier entsteht die Verteilung, angekommen ist sie
// erst durch den Kern: Er sorgt dafür, dass jede genau einmal zählt.
import { neueZeile } from "./bogen";
import type { Beuteanteil, Beuteverteilung, Bogen, Bogengegenstand, Kampagne } from "./kern";
import type { Beutel } from "./geld";
import { nameVon, zahl, type Nachschlagen } from "./regelwerk";

/** Was gerade im Fenster liegt. Es bleibt, bis es verteilt oder verworfen ist, auch wenn das Fenster zugeht. */
export interface Entwurf {
  /** Gegenstände und die Attacke eigener Waffen, in derselben Form wie am Bogen. */
  bogen: Bogen;
  /** Je Gegenstand, wer ihn bekommt. */
  wer: Record<string, string>;
  /** Was insgesamt zu verteilen ist, Stück je Münze. */
  geld: Beutel;
  /** Was davon jeder bekommt. */
  je: Record<string, Beutel>;
  von: string;
}
export const leer = (von = ""): Entwurf => ({ bogen: { gegenstaende: [], abweichungen: [] } as unknown as Bogen, wer: {}, geld: {}, je: {}, von });
export const istLeer = (e: Entwurf) => !e.bogen.gegenstaende?.length && !Object.values(e.geld).some(Boolean);

/** Teilt jede Münzsorte gleichmäßig. Was nicht aufgeht, bleibt übrig und wird von Hand vergeben. */
export function teileGleich(geld: Beutel, leute: string[]): Record<string, Beutel> {
  if (!leute.length) return {};
  const je = Object.fromEntries(Object.entries(geld).map(([m, n]) => [m, Math.floor(n / leute.length)]));
  return Object.fromEntries(leute.map((l) => [l, { ...je }]));
}
/** Je Münze, was noch niemand hat. Unter null: Es ist mehr vergeben, als da ist. */
export function uebrig(e: Entwurf, leute: string[]): Beutel {
  const arten = new Set([...Object.keys(e.geld), ...leute.flatMap((l) => Object.keys(e.je[l] ?? {}))]);
  return Object.fromEntries([...arten].map((m) => [m, (e.geld[m] ?? 0) - leute.reduce((s, l) => s + (e.je[l]?.[m] ?? 0), 0)]).filter(([, n]) => n));
}
/** Macht aus „3 × Trank“ drei einzelne, damit jeder einen bekommen kann. */
export function vereinzele(e: Entwurf, id: string): Entwurf {
  const g = e.bogen.gegenstaende?.find((x) => x.id === id);
  const n = Number(g?.anzahl ?? 1);
  if (!g || !Number.isInteger(n) || n < 2 || n > 50) return e;
  const kennungen = [id, ...Array.from({ length: n - 1 }, neueZeile)];
  const eigene = (e.bogen.abweichungen ?? []).filter((a) => a.ziel === `waffe:${id}`);
  return {
    ...e,
    bogen: {
      ...e.bogen,
      gegenstaende: e.bogen.gegenstaende!.flatMap((x) => (x === g ? kennungen.map((k) => ({ ...g, id: k, anzahl: 1 })) : [x])),
      abweichungen: [...(e.bogen.abweichungen ?? []), ...kennungen.slice(1).flatMap((k) => eigene.map((a) => ({ ...a, id: neueZeile(), ziel: `waffe:${k}` })))],
    },
    wer: { ...e.wer, ...(e.wer[id] ? Object.fromEntries(kennungen.map((k) => [k, e.wer[id]])) : {}) },
  };
}

/** Wer was bekommt. Wer leer ausgeht, steht nicht darin. */
export function anteile(e: Entwurf, leute: string[]): Beuteanteil[] {
  return leute.flatMap((bogen) => {
    const dinge = (e.bogen.gegenstaende ?? []).filter((g) => e.wer[g.id] === bogen).map((g) => ({ ...g, angelegt: false }));
    const abweichungen = (e.bogen.abweichungen ?? []).filter((a) => dinge.some((g) => a.ziel === `waffe:${g.id}`));
    const geld = Object.fromEntries(Object.entries(e.je[bogen] ?? {}).filter(([, n]) => n > 0));
    return dinge.length || Object.keys(geld).length ? [{ id: bogen, bogen, dinge, abweichungen, geld }] : [];
  });
}
/** Was noch fehlt, bevor verteilt werden kann. `null`, wenn alles stimmt. */
export function fehlt(e: Entwurf, leute: string[], muenze: (id: string) => string): string | null {
  if (istLeer(e)) return "Trag erst ein, was es zu verteilen gibt.";
  const ohne = (e.bogen.gegenstaende ?? []).filter((g) => !leute.includes(e.wer[g.id]));
  if (ohne.length) return ohne.length === 1 ? `„${ohne[0].name}“ hat noch niemand.` : `${ohne.length} Gegenstände hat noch niemand.`;
  const rest = Object.entries(uebrig(e, leute));
  const liste = (r: typeof rest) => r.map(([m, n]) => `${Math.abs(n).toLocaleString("de-DE")} ${muenze(m)}`).join(", ");
  const zuviel = rest.filter(([, n]) => n < 0);
  if (zuviel.length) return `Es ist mehr vergeben, als da ist: ${liste(zuviel)}.`;
  return rest.length ? `Noch zu vergeben: ${liste(rest)}.` : null;
}
export const dingsatz = (g: Bogengegenstand, finde: Nachschlagen) => `${g.anzahl !== undefined && zahl(g.anzahl) !== "1" ? `${zahl(g.anzahl)} × ` : ""}${g.name || nameVon(g.vorlage, finde)}`;
/** Alles, was in einem Anteil steckt, in einer Zeile. */
export const anteilsatz = (a: Pick<Beuteanteil, "dinge" | "geld">, finde: Nachschlagen) =>
  [...(a.dinge ?? []).map((g) => dingsatz(g, finde)), ...geldteile(a.geld, finde)].join(", ") || "nichts";
export const geldteile = (geld: Beutel | undefined, finde: Nachschlagen) => Object.entries(geld ?? {}).filter(([, n]) => n).map(([m, n]) => `${n.toLocaleString("de-DE")} ${nameVon(m, finde)}`);

/** Wer etwas bekommen kann: die Charaktere auf den Plätzen dieser Kampagne. */
export const empfaenger = (k: Kampagne, namen: (id: string) => string | undefined) =>
  (k.plaetze ?? []).flatMap((p) => (p.bogen ? [{ id: p.bogen, name: namen(p.bogen) || "Ohne Namen" }] : []));

class Beutefenster {
  /** Je Kampagne, was noch nicht verteilt ist. Nur im Speicher. */
  entwuerfe = $state.raw<Record<string, Entwurf>>({});
  /** Die Rückfrage vor dem Zurücknehmen. */
  frage = $state.raw<{ saetze: string[]; antwort: (ja: boolean) => void } | null>(null);
  setze(kampagne: string, e: Entwurf | null) {
    const { [kampagne]: _, ...rest } = this.entwuerfe;
    this.entwuerfe = e ? { ...rest, [kampagne]: e } : rest;
  }
  frageVorher(saetze: string[]): Promise<boolean> {
    this.frage?.antwort(false);
    if (!saetze.length) return Promise.resolve(true);
    return new Promise((fertig) => {
      this.frage = { saetze, antwort: (ja) => ((this.frage = null), fertig(ja)) };
    });
  }
  vergiss() {
    this.frage?.antwort(false);
    this.entwuerfe = {};
  }
}
export const beutefenster = new Beutefenster();

export const neueVerteilung = (e: Entwurf, leute: string[], quest: string): Beuteverteilung => ({ id: neueZeile(), am: Date.now(), quest, von: e.von.trim(), anteile: anteile(e, leute) });
