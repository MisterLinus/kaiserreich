// Die Ordner der Lese-Ecke (0.5.1): Ordner in Ordnern und die eigene
// Reihenfolge. Alles hier rechnet nur auf der Liste, wie sie gespeichert
// wird; ein Unterordner nennt in „in“ den Namen des Ordners, in dem er liegt.
import type { Baustein, Kurz, LeseEcke, Leseordner } from "./kern";

/** Die Favoriten, wenn sie wie ein Ordner angesprochen werden. Ordner heißen nie so: „:“ steht vor festen Teilen der Lese-Ecke. */
export const FAVORITEN = ":favoriten";

const gleich = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
export const findeOrdner = (alle: Leseordner[], name: string) => alle.find((o) => o.name === name) ?? alle.find((o) => gleich(o.name, name));

/** Die Ordner, die direkt in `name` liegen; ohne Namen die der obersten Ebene. */
export const kinder = (alle: Leseordner[], name: string | null = null) => alle.filter((o) => (o.in ?? null) === name);

/** Der Weg zu einem Ordner, vom obersten bis zu ihm selbst. */
export function weg(alle: Leseordner[], name: string): Leseordner[] {
  const aus: Leseordner[] = [];
  let o = findeOrdner(alle, name);
  while (o && !aus.includes(o)) {
    aus.unshift(o);
    o = o.in ? findeOrdner(alle, o.in) : undefined;
  }
  return aus;
}

export interface Ordnerzeile {
  ordner: Leseordner;
  /** 0 für die oberste Ebene. */
  tiefe: number;
}
/** Alle Ordner so, wie sie untereinanderstehen: jeder gefolgt von seinen Unterordnern. */
export function alsBaum(alle: Leseordner[], name: string | null = null, tiefe = 0): Ordnerzeile[] {
  return kinder(alle, name).flatMap((ordner) => [{ ordner, tiefe }, ...(tiefe < 50 ? alsBaum(alle, ordner.name, tiefe + 1) : [])]);
}

/** Wohin sich ein Ordner legen lässt: überall hin, nur nicht in sich selbst und in keinen seiner Unterordner. */
export function moeglicheZiele(alle: Leseordner[], name: string): Ordnerzeile[] {
  return alsBaum(alle).filter((z) => !weg(alle, z.ordner.name).some((o) => o.name === name));
}

const mitOrdnern = (e: LeseEcke, aendern: (alle: Leseordner[]) => Leseordner[]): LeseEcke => ({ ...e, ordner: aendern(e.ordner ?? []) });

/** Legt einen Ordner an. Gibt es den Namen schon, bleibt alles, wie es ist, und nur die Artikel kommen hinein. */
export function mitNeuemOrdner(e: LeseEcke, name: string, darin: string | null = null, artikel: string[] = [], voruebergehend = false): LeseEcke {
  const da = findeOrdner(e.ordner ?? [], name);
  if (da) return artikel.reduce((x, k) => legeArtikel(x, k, null, da.name), e);
  return mitOrdnern(e, (alle) => [...alle, { name: name.trim(), artikel, ...(voruebergehend ? { voruebergehend } : {}), ...(darin ? { in: darin } : {}) }]);
}

/** Bausteine, die einen Ordner zeigen, folgen ihm (0.5.7). */
function mitBausteinen(e: LeseEcke, aendern: (b: Baustein[]) => Baustein[]): LeseEcke {
  return { ...e, ...(e.baustein ? { baustein: aendern(e.baustein) } : {}), ...(e.startbaustein ? { startbaustein: aendern(e.startbaustein) } : {}) };
}

/** Benennt einen Ordner um; seine Unterordner und Artikel bleiben darin. Ist der neue Name schon vergeben, ändert sich nichts. */
export function benenneOrdnerUm(e: LeseEcke, name: string, neu: string): LeseEcke {
  const alle = e.ordner ?? [];
  const da = findeOrdner(alle, neu);
  if (!neu.trim() || (da && da.name !== name)) return e;
  const um = mitOrdnern(e, (a) => a.map((o) => ({ ...o, name: o.name === name ? neu.trim() : o.name, ...(o.in === name ? { in: neu.trim() } : {}) })));
  return mitBausteinen(um, (b) => b.map((x) => (x.ordner === name ? { ...x, ordner: neu.trim() } : x)));
}

/** Verschiebt einen Ordner in einen anderen oder, mit `null`, auf die oberste Ebene. In sich selbst geht es nicht. */
export function legeOrdner(e: LeseEcke, name: string, darin: string | null): LeseEcke {
  const alle = e.ordner ?? [];
  if (darin !== null && !moeglicheZiele(alle, name).some((z) => z.ordner.name === darin)) return e;
  return mitOrdnern(e, (a) => a.map((o) => (o.name === name ? { ...o, in: darin ?? undefined } : o)));
}

/**
 * Löst einen Ordner auf. Unterordner rücken dorthin, wo er lag. Lag er in
 * einem anderen, kommen auch seine Artikel dorthin; ein Ordner der obersten
 * Ebene gibt sie frei, wie bisher.
 */
export function loeseOrdnerAuf(e: LeseEcke, name: string): LeseEcke {
  const alle = e.ordner ?? [];
  const weg = alle.find((o) => o.name === name);
  if (!weg) return e;
  return mitOrdnern(mitBausteinen(e, (b) => b.filter((x) => x.ordner !== name)), (a) =>
    a
      .filter((o) => o !== weg)
      .map((o) => {
        if (o.name === weg.in) return { ...o, artikel: [...o.artikel, ...weg.artikel.filter((k) => !o.artikel.includes(k))] };
        return o.in === name ? { ...o, in: weg.in } : o;
      }),
  );
}

/** Setzt `x` vor `vor`, ohne `vor` ans Ende. */
function setzeVor(liste: string[], x: string, vor: string | null): string[] {
  if (x === vor) return liste;
  const ohne = liste.filter((k) => k !== x);
  const i = vor === null ? -1 : ohne.indexOf(vor);
  return i < 0 ? [...ohne, x] : [...ohne.slice(0, i), x, ...ohne.slice(i)];
}

/**
 * Legt einen Artikel an eine Stelle: in `nach` (ein Ordner oder die
 * Favoriten), vor den Artikel `vor` oder ans Ende. Von Ordner zu Ordner zieht
 * er um. Favorit zu sein ist ein Merkmal für sich: Es bleibt, wenn der
 * Artikel in einen Ordner kommt, und er bleibt im Ordner, wenn er Favorit wird.
 */
export function legeArtikel(e: LeseEcke, kennung: string, von: string | null, nach: string, vor: string | null = null): LeseEcke {
  if (nach === FAVORITEN) return { ...e, favoriten: setzeVor(e.favoriten ?? [], kennung, vor) };
  // Gibt es den Zielordner nicht mehr, bleibt der Artikel, wo er ist.
  if (!e.ordner?.some((o) => o.name === nach)) return e;
  return mitOrdnern(e, (alle) =>
    alle.map((o) => {
      if (o.name === nach) return { ...o, artikel: setzeVor(o.artikel, kennung, vor) };
      return o.name === von ? { ...o, artikel: o.artikel.filter((k) => k !== kennung) } : o;
    }),
  );
}

/** Nimmt einen Artikel aus einem Ordner oder den Favoriten. */
export function nimmArtikel(e: LeseEcke, kennung: string, aus: string): LeseEcke {
  if (aus === FAVORITEN) return { ...e, favoriten: (e.favoriten ?? []).filter((k) => k !== kennung) };
  return mitOrdnern(e, (alle) => alle.map((o) => (o.name === aus ? { ...o, artikel: o.artikel.filter((k) => k !== kennung) } : o)));
}

/** Der Nachbar, vor den ein Schritt nach vorn (-1) oder hinten (+1) führt; `undefined` am Rand. */
export function schritt(liste: string[], x: string, richtung: -1 | 1): string | null | undefined {
  const i = liste.indexOf(x);
  const ziel = i + richtung;
  if (i < 0 || ziel < 0 || ziel >= liste.length) return undefined;
  return richtung < 0 ? liste[ziel] : (liste[ziel + 1] ?? null);
}

/** Setzt einen Ordner unter seinen Geschwistern vor einen anderen, ohne `vor` ans Ende. */
export function reiheOrdner(e: LeseEcke, name: string, vor: string | null): LeseEcke {
  const alle = e.ordner ?? [];
  const o = alle.find((x) => x.name === name);
  if (!o || name === vor) return e;
  // In der gespeicherten Liste stehen alle Ebenen gemischt; gezählt wird nur unter Geschwistern.
  const geschwister = setzeVor(kinder(alle, o.in ?? null).map((x) => x.name), name, vor);
  const reihe = geschwister.map((n) => alle.find((x) => x.name === n)!);
  return mitOrdnern(e, (a) => a.map((x) => (geschwister.includes(x.name) ? reihe.shift()! : x)));
}

/** Die sichtbaren Artikel eines Ordners in der Reihenfolge, die er zeigt (0.5.7). */
export function geordnet(o: Leseordner, artikel: Record<string, Kurz>): Kurz[] {
  const da = o.artikel.flatMap((k) => (artikel[k] ? [artikel[k]] : []));
  if (o.sortierung === "name") return da.sort((a, b) => a.titel.localeCompare(b.titel, "de"));
  if (o.sortierung === "geaendert") return da.sort((a, b) => b.geaendert.localeCompare(a.geaendert));
  return da;
}

/** Legt mehrere Artikel auf einmal in einen Ordner oder zu den Favoriten; was schon da ist, bleibt an seinem Platz. */
export function legeMehrere(e: LeseEcke, kennungen: string[], nach: string): LeseEcke {
  const da = nach === FAVORITEN ? (e.favoriten ?? []) : (e.ordner?.find((o) => o.name === nach)?.artikel ?? []);
  return kennungen.filter((k, i) => !da.includes(k) && kennungen.indexOf(k) === i).reduce((x, k) => legeArtikel(x, k, null, nach), e);
}

// ---------- Ziehen mit der Maus ----------

const ART = "application/x-kaiserreich-merken";
export type Gezogen = { bereich: string; artikel: string; von: string } | { bereich: string; ordner: string };

export function beginneZiehen(e: DragEvent, was: Gezogen) {
  e.stopPropagation();
  e.dataTransfer?.setData(ART, JSON.stringify(was));
  if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
}
/** Erlaubt das Ablegen. */
export function ueberZiel(e: DragEvent) {
  if (!e.dataTransfer?.types.includes(ART)) return;
  e.preventDefault();
  e.stopPropagation();
}
export function liesGezogenes(e: DragEvent, bereich: string): Gezogen | null {
  const text = e.dataTransfer?.getData(ART);
  if (!text) return null;
  e.preventDefault();
  e.stopPropagation();
  const was = JSON.parse(text) as Gezogen;
  // Zwischen zwei Welten zieht nichts um.
  return was.bereich === bereich ? was : null;
}
