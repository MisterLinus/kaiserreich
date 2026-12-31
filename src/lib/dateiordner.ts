// Ordner im Reiter „Dateien“ einer Kampagne (0.6.23). Was hier steht, rechnet
// `kern/src/dateiordner.rs` für die Spieler genauso.
import { neueZeile } from "./bogen";
import type { Ablagedatei, Dateiordner, Kampagne, Nennung } from "./kern";

/** So tief dürfen Ordner ineinander liegen. */
export const EBENEN = 3;

/** Der Ordner und alle darüber, von innen nach außen. */
export function weg(alle: Dateiordner[], im: string | undefined): Dateiordner[] {
  const aus: Dateiordner[] = [];
  for (let o = alle.find((x) => im && x.id === im); o && !aus.includes(o); o = alle.find((x) => o!.im && x.id === o!.im)) aus.push(o);
  return aus;
}
export const pfad = (alle: Dateiordner[], im: string | undefined) => weg(alle, im).reverse().map((o) => o.name || "Ohne Namen").join(" / ");
const nachName = (a: Dateiordner, b: Dateiordner) => (a.name ?? "").localeCompare(b.name ?? "", "de", { numeric: true });
export const darin = (alle: Dateiordner[], im: string) => alle.filter((o) => (o.im ?? "") === im).sort(nachName);
/** Der Ordner selbst und alles, was unter ihm liegt. */
export const samt = (alle: Dateiordner[], id: string) => alle.filter((o) => weg(alle, o.id).some((w) => w.id === id));
const hoehe = (alle: Dateiordner[], id: string) => Math.max(...samt(alle, id).map((o) => weg(alle, o.id).length)) - weg(alle, id).length + 1;

/** Alle Ordner als eingerückte Liste. Mit `fuer` nur die, in die dieser Ordner noch passt. */
export function ziele(alle: Dateiordner[], fuer?: string): { id: string; name: string; tiefe: number }[] {
  const tabu = new Set(fuer ? samt(alle, fuer).map((o) => o.id) : []);
  const braucht = fuer ? hoehe(alle, fuer) : 0;
  const aus: { id: string; name: string; tiefe: number }[] = [];
  const geh = (im: string, tiefe: number) =>
    darin(alle, im).forEach((o) => {
      if (!tabu.has(o.id) && tiefe + 1 + braucht <= EBENEN) aus.push({ id: o.id, name: o.name || "Ohne Namen", tiefe });
      geh(o.id, tiefe + 1);
    });
  geh("", 0);
  return aus;
}

/** Für wen etwas frei ist: `null` für niemanden, eine leere Liste für alle, die dabei sind. */
export type Fuer = Nennung[] | null;
export function vomOrdner(alle: Dateiordner[], im: string | undefined): Fuer {
  const frei = weg(alle, im).filter((o) => o.frei).map((o) => o.fuer ?? []);
  if (!frei.length) return null;
  return frei.some((f) => !f.length) ? [] : frei.flat().filter((n, i, l) => l.findIndex((x) => x.id === n.id) === i);
}
export function sichtbarFuer(alle: Dateiordner[], d: Ablagedatei): Fuer {
  if (d.zurueck) return null;
  const ordner = vomOrdner(alle, d.im);
  if (!d.frei) return ordner;
  const eigen = d.fuer ?? [];
  return !eigen.length || ordner?.length === 0 ? [] : [...eigen, ...(ordner ?? []).filter((n) => !eigen.some((x) => x.id === n.id))];
}

/** Der eine Schalter an der Datei. In einem freigegebenen Ordner heißt „aus“: zurückgehalten, und das geht immer vor. */
export function schalteDatei(alle: Dateiordner[], d: Ablagedatei, an: boolean): Partial<Ablagedatei> {
  const durchOrdner = vomOrdner(alle, d.im) !== null;
  return an ? { zurueck: false, frei: durchOrdner ? !!d.frei : true } : { zurueck: durchOrdner || !!d.zurueck, frei: false };
}

export function legeOrdnerAn(k: Kampagne, name: string, im = ""): { k: Kampagne; id: string } {
  const id = neueZeile();
  return { k: { ...k, dateiordner: [...(k.dateiordner ?? []), { id, name, im }] }, id };
}
export const aendereOrdner = (k: Kampagne, id: string, neu: Partial<Dateiordner>): Kampagne => ({ ...k, dateiordner: (k.dateiordner ?? []).map((o) => (o.id === id ? { ...o, ...neu } : o)) });
/** Legt einen Ordner in einen anderen. Wohin er nicht passt, bleibt alles, wie es ist. */
export function verschiebeOrdner(k: Kampagne, id: string, im: string): Kampagne {
  if (im && !ziele(k.dateiordner ?? [], id).some((z) => z.id === im)) return k;
  return aendereOrdner(k, id, { im });
}
export const verschiebeDatei = (k: Kampagne, id: string, im: string): Kampagne => ({ ...k, ablage: (k.ablage ?? []).map((d) => (d.id === id ? { ...d, im } : d)) });
/** Löst den Ordner auf. Was darin lag, rutscht eine Ebene höher. */
export function loeseOrdnerAuf(k: Kampagne, id: string): Kampagne {
  const oben = k.dateiordner?.find((o) => o.id === id)?.im ?? "";
  const hoch = <T extends { im?: string }>(x: T): T => (x.im === id ? { ...x, im: oben } : x);
  return { ...k, dateiordner: (k.dateiordner ?? []).filter((o) => o.id !== id).map(hoch), ablage: (k.ablage ?? []).map(hoch) };
}
