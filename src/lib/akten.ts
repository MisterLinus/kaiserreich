// Akten der Spielleitung (0.6.13): eine eingelesene Liste wird zu Akten.
import type { Akte, Charakterzeile, Spielerwelt } from "./kern";
import { neueZeile } from "./bogen";

export const STAENDE: [string, string][] = [
  ["gefallen", "Gefallen"],
  ["lebt", "Lebt"],
  ["ruhestand", "Im Ruhestand"],
  ["offen", "Ungeklärt"],
];
export interface Zuordnung {
  /** Je Name in der Liste das Konto, `neu` für jemanden ohne Konto oder leer für noch offen. */
  spieler: Record<string, string>;
  zeilen: (Charakterzeile & { nimm: boolean; artikel: string })[];
}
const klein = (s: string) => s.trim().toLowerCase();

/** Schlägt vor, was sicher ist: ein Konto, das genau so heißt, und einen Artikel, wenn es nur einen gibt. Übernommen wird erst auf Knopfdruck. */
export function schlageVor(liste: Charakterzeile[], konten: { id: string; name: string }[], welt: Spielerwelt): Zuordnung {
  const spieler: Record<string, string> = {};
  for (const n of new Set(liste.map((l) => l.spieler))) {
    const k = konten.filter((x) => klein(x.name) === klein(n));
    spieler[n] = k.length === 1 ? k[0].id : (welt.spieler?.find((s) => s.name && klein(s.name) === klein(n))?.id ?? "");
  }
  return { spieler, zeilen: liste.map((l) => ({ ...l, nimm: true, artikel: l.vorschlaege.length === 1 ? l.vorschlaege[0][0] : "" })) };
}

/** Wer noch zugeordnet werden muss, bevor es losgeht. */
export const offeneSpieler = (z: Zuordnung) => [...new Set(z.zeilen.filter((l) => l.nimm && !z.spieler[l.spieler]).map((l) => l.spieler))];

/** Hängt die Zeilen an. Wen es bei diesem Spieler unter diesem Namen schon gibt, den lässt sie aus. */
export function uebernimm(welt: Spielerwelt, z: Zuordnung): { welt: Spielerwelt; neu: number; schonDa: number } {
  const [spieler, akten] = [[...(welt.spieler ?? [])], [...(welt.akten ?? [])]];
  const ids: Record<string, string> = {};
  for (const [name, wahl] of Object.entries(z.spieler)) {
    if (wahl !== "neu") {
      ids[name] = wahl;
      continue;
    }
    const da = spieler.find((s) => s.name && klein(s.name) === klein(name));
    ids[name] = da?.id ?? neueZeile();
    if (!da && z.zeilen.some((l) => l.nimm && l.spieler === name)) spieler.push({ id: ids[name], name });
  }
  let [neu, schonDa] = [0, 0];
  for (const l of z.zeilen.filter((x) => x.nimm && ids[x.spieler])) {
    if (akten.some((a) => a.spieler === ids[l.spieler] && klein(a.name) === klein(l.name))) {
      schonDa++;
      continue;
    }
    const akte: Akte = { id: neueZeile(), spieler: ids[l.spieler], stand: l.stand, name: l.name.trim(), nr: 0 };
    if (l.volk) akte.volk = l.volk;
    if (l.todestag) akte.todestag = l.todestag;
    if (l.artikel) akte.artikel = l.artikel;
    if (l.angabe && !["tot", "gestorben", "gefallen", "lebt"].includes(klein(l.angabe))) akte.notiz = l.angabe;
    akte.kampagnen = l.kampagnen.map((name) => ({ id: neueZeile(), name }));
    akten.push(akte);
    neu++;
  }
  return { welt: { ...welt, spieler, akten }, neu, schonDa };
}
