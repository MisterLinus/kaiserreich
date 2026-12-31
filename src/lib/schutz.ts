// Resistenzen, Immunitäten und Schwächen am Bogen (0.6.21): was die Regeln
// geben, und was jemand selbst eingetragen hat, ohne etwas doppelt zu zeigen.
import { neueZeile, SCHUTZ } from "./bogen";
import type { Bogen, Bogenschutz, Rechenschutz, Schutzwahl } from "./kern";

/** „Gift“, „Giftresistenz“ und „gegen Gift“ meinen dasselbe. */
const kern = (name = "") => {
  const t = name.toLocaleLowerCase("de").replace(/\([^)]*\)/g, " ").replace(/\b(elementresistenz|resistenz|resistent|immunität|immun|schwäche|gegen|bei|vor)\b/g, " ").replace(/[^\p{L}\d]+/gu, " ").trim();
  const ohne = t.replace(/(resistenz(en)?|immunität(en)?|schwäche(n)?|schaden)$/, "").trim() || t;
  // „Fluch“ und „Flüche“: Mehrzahl und Umlaut zählen nicht.
  return (ohne.length > 4 ? ohne.replace(/(en|e|n)$/, "") : ohne).normalize("NFD").replace(/\p{M}/gu, "");
};

export interface Schutzzeile {
  schluessel: string;
  name: string;
  text: string;
  /** Woher die Regeln ihn geben. Leer: selbst eingetragen. */
  quellen: string[];
  /** Was dazu von Hand am Bogen steht. */
  hand?: Bogenschutz;
}

/** Je Art eine Liste. Ein gleicher Eintrag von Hand steht nur einmal da und bleibt am Bogen. */
export function schutzgruppen(hand: Bogenschutz[], regeln: Rechenschutz[]) {
  return SCHUTZ.map((s) => {
    // Was jemand sich aus den Regeln ausgesucht hat, kommt schon von dort (0.6.23).
    const uebrig = hand.filter((h) => h.art === s.wert && !h.aus);
    const zeilen: Schutzzeile[] = regeln.filter((r) => r.art === s.wert).map((r) => {
      const i = uebrig.findIndex((h) => kern(h.name) === kern(r.name));
      const da = i < 0 ? undefined : uebrig.splice(i, 1)[0];
      return { schluessel: `regel:${r.name}:${r.text}`, name: r.name, text: r.text, quellen: r.quellen, ...(da ? { hand: da } : {}) };
    });
    return { ...s, zeilen: [...zeilen, ...uebrig.map((h) => ({ schluessel: h.id, name: h.name ?? "", text: h.text ?? "", quellen: [], hand: h }))] };
  }).filter((g) => g.zeilen.length);
}

/** Sucht sich eines aus dem aus, was die Regeln lassen (0.6.23). Leer nimmt die Wahl zurück. */
export function waehleSchutz(b: Bogen, w: Schutzwahl, name: string): Bogen {
  const da = b.schutz?.find((s) => s.aus === w.aus);
  const rest = (b.schutz ?? []).filter((s) => s.aus !== w.aus);
  return { ...b, schutz: name ? [...rest, { ...da, id: da?.id ?? neueZeile(), art: w.art, name, aus: w.aus }] : rest };
}
/** „Volk, Level 5“ ohne das Level, für kurze Sätze. */
export const wahlquelle = (w: Schutzwahl) => w.quelle.replace(/, Level \d+$/, "");
