// Eigene Formeln am Bogen (0.6.11): Für einen Wert, eine Waffe oder den
// Höchstwert eines Zählers gilt dann die eigene Rechnung statt der der Regeln.
// Gerechnet und geprüft wird im Kern.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenformel, Rechnung, Regeleintrag, Regelglied } from "./kern";
import { nameVon, type Nachschlagen } from "./regelwerk";

const ZAEHLER = "zaehler:";
export const zaehlerziel = (seite: string, zeile: string) => `${ZAEHLER}${seite}/${zeile}`;

export interface Formelziel {
  id: string;
  name: string;
  gruppe: string;
}

/** Wofür sich eine eigene Formel anlegen lässt. */
export function formelziele(b: Bogen, r: Rechnung, finde: Nachschlagen): Formelziel[] {
  const werte = r.werte.filter((w) => finde(w.id)?.liste === "wert").map((w) => ({ id: w.id, name: w.name, gruppe: w.gruppe === "kampfwert" ? "Kampfwerte" : "Weitere Werte" }));
  const waffen = (b.gegenstaende ?? []).filter((g) => g.art === "waffe").map((g) => ({ id: `waffe:${g.id}`, name: `Attacke: ${g.name || nameVon(g.vorlage, finde)}`, gruppe: "Waffen" }));
  const zaehler = (b.seiten ?? []).filter((s) => s.art === "zaehler" && !s.verdeckt).flatMap((s) => (s.zeilen ?? []).map((z) => ({ id: zaehlerziel(s.id, z.id), name: `Höchstwert: ${z.name || "Zähler"}${s.titel ? ` (${s.titel})` : ""}`, gruppe: "Zähler" })));
  return [...werte, ...waffen, ...zaehler];
}

/** Der Name eines Ziels, auch wenn es das Ziel nicht mehr gibt. */
export function zielname(ziel: string | undefined, b: Bogen, r: Rechnung | null | undefined, finde: Nachschlagen): string {
  const da = r && formelziele(b, r, finde).find((z) => z.id === ziel);
  return da ? da.name : ziel?.startsWith(ZAEHLER) || ziel?.startsWith("waffe:") ? "etwas, das es nicht mehr gibt" : nameVon(ziel, finde);
}

/** Woraus eine Formel bestehen kann: Level, Grundwerte, berechnete Werte, Punkte einer Probe. */
export const formelquellen = (eintraege: Regeleintrag[]) => [
  { wert: "level", anzeige: "Level" },
  ...eintraege.filter((x) => x.liste === "grundwert" || (x.liste === "wert" && x.id !== "waffenangriff")).map((x) => ({ wert: x.id, anzeige: x.name })),
  ...eintraege.filter((x) => x.liste === "probe").map((x) => ({ wert: `probe:${x.id}`, anzeige: `Punkte in ${x.name}` })),
];

const sauber = (glieder: Regelglied[]) => glieder.filter((g) => g.faktor !== undefined && g.faktor !== null && String(g.faktor).trim() !== "").map((g) => (g.von ? { von: g.von, faktor: g.faktor } : { faktor: g.faktor }));

/** Legt eine Formel an oder ändert sie. Für ein Ziel gibt es nur eine. */
export function setzeFormel(b: Bogen, f: { id?: string; ziel: string; grund: string; glieder: Regelglied[] }, von: string): Bogen {
  const alt = (b.formeln ?? []).find((x) => x.id === f.id);
  const neu: Bogenformel = { ...alt, id: alt?.id ?? neueZeile(), ziel: f.ziel, grund: f.grund.trim(), glieder: sauber(f.glieder), ...(alt?.von || !von ? {} : { von }) };
  return { ...b, formeln: [...(b.formeln ?? []).filter((x) => x.id !== neu.id && x.ziel !== f.ziel), neu] };
}
export const nimmFormel = (b: Bogen, id: string): Bogen => ({ ...b, formeln: (b.formeln ?? []).filter((x) => x.id !== id) });
export const schalteFormel = (b: Bogen, id: string, ruht: boolean): Bogen => ({ ...b, formeln: (b.formeln ?? []).map((x) => (x.id === id ? (ruht ? { ...x, ruht: true } : (({ ruht: _, genullt: __, ...rest }) => rest)(x)) : x)) });

/** Der Höchstwert eines Zählers nach seiner Formel, oder `null`, wenn er keine hat. */
export const hoechstwertNachFormel = (r: Rechnung | null | undefined, seite: string, zeile: string) => r?.eigene?.find((w) => w.id === zaehlerziel(seite, zeile))?.zahl ?? null;
