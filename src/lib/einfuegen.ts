// Text, der von außen eingefügt wird (etwa aus einem Chat mit Claude oder
// aus Kanka), wird für den Editor aufbereitet.

/** Kanka-Verweise wie [race:6976428|Dunkelelfenarmee] oder [location:4534877]. */
const KANKA = /\[([a-z_]+):(\d+)(?:\|([^\]\n]*))?\]/g;

/**
 * Wandelt Kanka-Verweise in Verweise auf die eingelesenen Artikel um. Ohne
 * eigenen Text gilt der bekannte Titel, sonst die Kanka-Art.
 */
export function wandleKankaUm(text: string, titel: (kennung: string) => string | null = () => null): string {
  return text.replace(KANKA, (_ganz, art: string, nummer: string, name?: string) => {
    const kennung = `kanka${nummer}`;
    const anzeige = name?.trim() || titel(kennung) || art;
    return `[${anzeige.replace(/[[\]]/g, "")}](artikel:${kennung})`;
  });
}

/** Ob sich das Umwandeln lohnt: mehrere Absätze oder Kanka-Verweise. */
export function lohntUmwandeln(text: string): boolean {
  KANKA.lastIndex = 0;
  return /\n\s*\n/.test(text) || KANKA.test(text);
}

/** Einheitliche Zeilenenden, keine Leerzeichen am Zeilenende, höchstens eine Leerzeile. */
export function glaette(text: string): string {
  return text
    .replace(/\r\n?/g, "\n")
    .replace(/[ \t]+$/gm, "")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}

export interface Fundstelle {
  absatz: number;
  start: number;
  ende: number;
  text: string;
  ziele: { kennung: string }[];
}

/**
 * Wählt aus den Verweis-Vorschlägen die, die gesetzt werden: je Artikel nur
 * die erste Stelle, nur eindeutige, nur in den gewünschten Absätzen und nicht,
 * wenn der Text schon auf den Artikel verweist.
 */
export function ersteFundstellen<T extends Fundstelle>(vorschlaege: T[], absaetze: Set<number>, schonVerlinkt: string[]): T[] {
  const gesehen = new Set(schonVerlinkt);
  const sortiert = [...vorschlaege].sort((a, b) => a.absatz - b.absatz || a.start - b.start);
  const nimm: T[] = [];
  for (const v of sortiert) {
    if (v.ziele.length !== 1) continue;
    const k = v.ziele[0].kennung;
    if (gesehen.has(k)) continue;
    gesehen.add(k);
    if (absaetze.has(v.absatz)) nimm.push(v);
  }
  return nimm;
}
