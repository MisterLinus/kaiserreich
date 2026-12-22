// Sucht in den Folien einer Präsentation nach Artikelnamen und setzt die
// gewählten Verweise (0.4.3).
import { folientexte, verlinke, type DeckcraftApi, type Textstelle } from "./deckcraft";
import { ladeVorschlaege, type Kurz } from "./kern";

export interface Folienvorschlag {
  folie: number;
  stelle: Textstelle;
  ziele: Kurz[];
  /** Die Kennung des gewählten Ziels. */
  ziel: string;
  an: boolean;
}

/** Eine Stelle in Bytes (UTF-8), wie der Kern sie zählt, als Stelle im Text. */
export function zeichenstelle(text: string, bytes: number): number {
  return new TextDecoder().decode(new TextEncoder().encode(text).slice(0, bytes)).length;
}

const anzahlFolien = async (d: DeckcraftApi) => ((await d.docInspect())?.slides ?? []).length as number;
const aktuelle = async (d: DeckcraftApi) => Number((await d.docInspect())?.selection?.slide ?? 0);

/**
 * Alle Vorschläge, Folie für Folie. Je Folie bekommt ein Artikel höchstens
 * einen Verweis; worauf sie schon verweist, fehlt. `melde` sagt, wie weit
 * die Suche ist, und beendet sie mit `false`.
 */
export async function sucheVorschlaege(d: DeckcraftApi, bereich: string, melde: (fertig: number, gesamt: number) => boolean): Promise<Folienvorschlag[]> {
  const vorher = await aktuelle(d);
  const gesamt = await anzahlFolien(d);
  const aus: Folienvorschlag[] = [];
  try {
    for (let folie = 0; folie < gesamt; folie++) {
      if (!melde(folie + 1, gesamt)) break;
      const { absaetze, verlinkt } = await folientexte(d, folie);
      if (absaetze.length === 0) continue;
      // Der letzte Absatz nennt dem Kern, worauf die Folie schon verweist.
      const texte = [...absaetze.map((a) => a.frei), verlinkt.map((k) => `[x](artikel:${k})`).join(" ")];
      const { vorschlaege } = await ladeVorschlaege(bereich, null, texte);
      for (const v of vorschlaege) {
        const a = absaetze[v.absatz];
        if (!a || v.ziele.length === 0) continue;
        const [von, bis] = [zeichenstelle(a.frei, v.start), zeichenstelle(a.frei, v.ende)];
        aus.push({
          folie,
          stelle: { form: a.form, ...(a.zelle ? { zelle: a.zelle } : {}), von: [a.absatz, von], bis: [a.absatz, bis], text: a.text.slice(von, bis) },
          ziele: v.ziele,
          ziel: v.ziele[0].kennung,
          an: false,
        });
      }
    }
  } finally {
    await d.execute("slide.go", { index: vorher });
  }
  return aus;
}

/** Setzt die Verweise. Was inzwischen anders dasteht, bleibt unberührt. */
export async function setzeVorschlaege(d: DeckcraftApi, liste: Folienvorschlag[]): Promise<{ gesetzt: number; uebersprungen: number }> {
  const vorher = await aktuelle(d);
  let gesetzt = 0;
  try {
    for (const folie of new Set(liste.map((v) => v.folie))) {
      const { absaetze } = await folientexte(d, folie);
      for (const v of liste.filter((x) => x.folie === folie)) {
        const s = v.stelle;
        const a = absaetze.find((x) => x.form === s.form && String(x.zelle ?? "") === String(s.zelle ?? "") && x.absatz === s.von[0]);
        if (a?.frei.slice(s.von[1], s.bis[1]) !== s.text) continue;
        await verlinke(d, s, v.ziel, v.ziele.find((z) => z.kennung === v.ziel)?.titel ?? s.text);
        gesetzt++;
      }
    }
  } finally {
    await d.execute("slide.go", { index: vorher });
  }
  return { gesetzt, uebersprungen: liste.length - gesetzt };
}
