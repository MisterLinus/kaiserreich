// Welche Ereignisse einer Kampagne in einem Entwurf stecken (0.6.13). Der
// Editor hakt sie ab, sobald „Fertig“ gelingt, auch erst nach Tagen und nach
// einem Neustart. Gemerkt werden nur Kennungen und ein Fingerabdruck der
// Wörter, nie der Text: Der Merker liegt offen beim Fenster.
import { Kampagnenblatt } from "./kampagnen.svelte";
import { ladeKampagnen } from "./kern";
import { setzeEreignis } from "./sitzungen";

export interface Ereignismerker {
  kampagne: string;
  ereignis: string;
  /** Fingerabdrücke der Wörter des Textes. */
  woerter: number[];
}
const ort = (bereich: string, kennung: string) => `kaiserreich.ereignisse.${bereich}.${kennung}`;

/** Ein kleiner Fingerabdruck; aus ihm lässt sich das Wort nicht zurücklesen. */
function abdruck(wort: string): number {
  let h = 5381;
  for (const c of wort) h = ((h * 33) ^ c.codePointAt(0)!) >>> 0;
  return h % 65521;
}
export const woerterVon = (text: string): number[] => [...new Set((text.toLowerCase().match(/\p{L}{3,}/gu) ?? []).map(abdruck))];
/** Steht der Text noch im Artikel? Umformuliert zählt, solange die Hälfte der Wörter da ist. */
export function stehtDrin(m: Ereignismerker, artikeltext: string): boolean {
  if (!m.woerter.length) return false;
  const da = new Set(woerterVon(artikeltext));
  return m.woerter.filter((w) => da.has(w)).length * 2 >= m.woerter.length;
}

export function gemerkt(bereich: string, kennung: string): Ereignismerker[] {
  try {
    const w = JSON.parse(localStorage.getItem(ort(bereich, kennung)) ?? "[]");
    return Array.isArray(w) ? w.filter((x) => x?.kampagne && x?.ereignis && Array.isArray(x?.woerter)) : [];
  } catch {
    return [];
  }
}
function schreibe(bereich: string, kennung: string, alle: Ereignismerker[]) {
  try {
    if (alle.length) localStorage.setItem(ort(bereich, kennung), JSON.stringify(alle));
    else localStorage.removeItem(ort(bereich, kennung));
  } catch {
    // Ohne Speicher hakt nur der Knopf im Editor ab, wie bisher.
  }
}
export function merkeEreignis(bereich: string, kennung: string, kampagne: string, ereignis: string, text: string) {
  const rest = gemerkt(bereich, kennung).filter((m) => m.kampagne !== kampagne || m.ereignis !== ereignis);
  schreibe(bereich, kennung, [...rest, { kampagne, ereignis, woerter: woerterVon(text) }]);
}
export const vergissEreignisse = (bereich: string, kennung: string) => schreibe(bereich, kennung, []);

/** Hält fest, wo ein Ereignis jetzt steht. Die Kampagne kann inzwischen zu sein. Liefert den Fehler, wenn es nicht ging. */
export async function hakeAb(kampagne: string, ereignis: string, wohin: string): Promise<string | null> {
  const k = (await ladeKampagnen()).kampagnen.find((x) => x.id === kampagne);
  if (!k) return null;
  const blatt = new Kampagnenblatt(kampagne);
  blatt.nimm(k);
  return (await blatt.aendere((x) => setzeEreignis(x, ereignis, { wohin }))) ? null : (blatt.fehler ?? "unbekannt");
}

/** Nach „Fertig“: hakt ab, was wirklich im Artikel steht, und vergisst den Rest. Liefert, wie viele es waren. */
export async function hakeGemerkteAb(bereich: string, kennung: string, artikeltext: string): Promise<number> {
  const alle = gemerkt(bereich, kennung);
  const [fertig, offen]: [number[], Ereignismerker[]] = [[], []];
  for (const m of alle.filter((x) => stehtDrin(x, artikeltext))) {
    // Klappt es nicht, bleibt der Merker und versucht es beim nächsten „Fertig“.
    const f = await hakeAb(m.kampagne, m.ereignis, `${bereich}/${kennung}`).catch(() => "unbekannt");
    if (f === null) fertig.push(1);
    else offen.push(m);
  }
  if (alle.length) schreibe(bereich, kennung, offen);
  return fertig.length;
}
