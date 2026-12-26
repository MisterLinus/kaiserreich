// Die Ordner eines Charakters (0.6.5): Wikiartikel, Notizen, Vorgeschichten
// und Schriftstücke. Alles sind Zeilen am Bogen, so reist es mit ihm.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenseite } from "./kern";

export const SPIELLEITUNG = "spielleitung";
export type Vorlage = { id: string; name: string; art: string; titel: string; felder: string[]; leitung?: boolean };
export const VORLAGEN: Vorlage[] = [
  { id: "notiz", name: "Leere Notiz", art: "notiz", titel: "Neue Notiz", felder: [] },
  { id: "sitzung", name: "Sitzungstagebuch", art: "notiz", titel: "Sitzung", felder: ["Nummer", "Beginn", "Ende"] },
  { id: "person", name: "Person", art: "notiz", titel: "Neue Person", felder: ["Volk"] },
  { id: "vorgeschichte", name: "Vorgeschichte", art: "vorgeschichte", titel: "Vorgeschichte", felder: [] },
  { id: "schriftstueck", name: "Schriftstück", art: "schriftstueck", titel: "Neues Schriftstück", felder: [], leitung: true },
];
const FOLGE = VORLAGEN.flatMap((v) => v.felder);
export const HILFE: Record<string, string> = { Beginn: "Datum in der Welt", Ende: "Datum in der Welt" };
export const ARTNAME: Record<string, string> = { artikel: "Wikiartikel", notiz: "Notiz", vorgeschichte: "Vorgeschichte", schriftstueck: "Schriftstück", frei: "Text" };
export const ARTZEICHEN = { artikel: "verweis", notiz: "stift", vorgeschichte: "buch", schriftstueck: "vergangenheit", frei: "stift" } as const;

/** Die Felder einer Notiz in der Folge ihrer Vorlage, fremde dahinter. */
export const felderVon = (s: Bogenseite) =>
  Object.entries(s.felder ?? {}).sort(([a], [b]) => (FOLGE.indexOf(a) + 1 || 99) - (FOLGE.indexOf(b) + 1 || 99));

export const mappen = (b: Bogen) => b.mappen ?? [];
/** Seiten, die als Kachel am Bogen stehen und nicht im Ordner (0.6.7). */
export const KACHELSEITEN = ["effekte", "form", "pfad", "zaehler", "liste"];
/** Was in keinem Ordner liegt oder in einem, den es nicht mehr gibt, steht unter `""`. */
export const inhalt = (b: Bogen, mappe: string): Bogenseite[] =>
  (b.seiten ?? []).filter((s) => (mappen(b).some((m) => m.id === s.mappe) ? s.mappe : "") === mappe && !KACHELSEITEN.includes(s.art ?? "") && !(s.art === "frei" && !s.text?.trim()));

export function legeMappeAn(b: Bogen, titel: string, id = neueZeile()): Bogen {
  return { ...b, mappen: [...mappen(b), { id, titel }] };
}
export const benenneMappe = (b: Bogen, id: string, titel: string): Bogen => ({ ...b, mappen: mappen(b).map((m) => (m.id === id ? { ...m, titel } : m)) });
/** Nimmt nur den Ordner weg. Sein Inhalt steht danach unter „Ohne Ordner“. */
export const loeseMappeAuf = (b: Bogen, id: string): Bogen => ({ ...b, mappen: mappen(b).filter((m) => m.id !== id), seiten: (b.seiten ?? []).map((s) => (s.mappe === id ? { ...s, mappe: "" } : s)) });

export const legeSeiteAn = (b: Bogen, s: Bogenseite): Bogen => ({ ...b, seiten: [...(b.seiten ?? []), s] });
export const aendereSeite = (b: Bogen, id: string, neu: Partial<Bogenseite>): Bogen => ({ ...b, seiten: (b.seiten ?? []).map((s) => (s.id === id ? { ...s, ...neu } : s)) });
export const nimmSeite = (b: Bogen, id: string): Bogen => ({ ...b, seiten: (b.seiten ?? []).filter((s) => s.id !== id) });

/** Stellt eine Zeile vor eine andere, oder ans Ende. */
export function reihe<T extends { id: string }>(liste: T[], id: string, vor: string | null): T[] {
  const x = liste.find((e) => e.id === id);
  if (!x || vor === id) return liste;
  const rest = liste.filter((e) => e.id !== id);
  const stelle = vor === null ? rest.length : rest.findIndex((e) => e.id === vor);
  return [...rest.slice(0, stelle < 0 ? rest.length : stelle), x, ...rest.slice(stelle < 0 ? rest.length : stelle)];
}

export function neueSeite(v: Vorlage, mappe: string, von: string): Bogenseite {
  return { id: neueZeile(), art: v.art, titel: v.titel, text: "", mappe, ...(v.felder.length ? { felder: Object.fromEntries(v.felder.map((f) => [f, ""])) } : {}), ...(von ? { von } : {}), ...(v.leitung ? { geheim: true } : {}) };
}
export const artikelzeile = (ziel: string, titel: string, mappe: string, von: string): Bogenseite => ({ id: neueZeile(), art: "artikel", titel, ziel, mappe, ...(von ? { von } : {}) });

/** Ein angepinnter Artikel kann der über den Charakter selbst sein. */
export const EIGENER = "Eigener Artikel";
export const eigenerArtikel = (b: Bogen) => (b.seiten ?? []).find((s) => s.art === "artikel" && s.felder?.[EIGENER]);
export const setzeEigenen = (b: Bogen, id: string, an: boolean): Bogen => ({
  ...b,
  seiten: (b.seiten ?? []).map((s) => {
    if (s.id !== id && !s.felder?.[EIGENER]) return s;
    const { [EIGENER]: _, ...felder } = s.felder ?? {};
    return { ...s, felder: s.id === id && an ? { ...felder, [EIGENER]: "ja" } : felder };
  }),
});

/** Gibt einem anderen Charakter dasselbe, in einen Ordner mit demselben Namen. */
export function uebergib(b: Bogen, s: Bogenseite, mappentitel: string): Bogen {
  let neu = b;
  let mappe = "";
  if (mappentitel) {
    mappe = mappen(neu).find((m) => m.titel === mappentitel)?.id ?? neueZeile();
    if (!mappen(neu).some((m) => m.id === mappe)) neu = legeMappeAn(neu, mappentitel, mappe);
  }
  return legeSeiteAn(neu, { ...s, id: neueZeile(), mappe, von: SPIELLEITUNG, verdeckt: undefined });
}

// ---------- Was neu ist ----------

const SPEICHER = "kaiserreich.bogengesehen";
function lies(): Record<string, number> {
  try {
    return JSON.parse(localStorage.getItem(SPEICHER) ?? "{}") ?? {};
  } catch {
    return {};
  }
}
/** Wann die Zeile zuletzt geändert wurde und von wem. */
const vermerk = (b: Bogen, id: string) => (b.buch as Record<string, { am?: number; von?: string }> | undefined)?.[`seiten/=${id}`];
/** Etwas vom anderen, das man hier noch nicht geöffnet hat. */
export function istNeu(b: Bogen, s: Bogenseite, leitung: boolean, gesehen = lies()): boolean {
  if (!b.besitzer || b.besitzer === SPIELLEITUNG) return false;
  const v = vermerk(b, s.id);
  const vonLeitung = (v?.von || s.von) === SPIELLEITUNG;
  return leitung !== vonLeitung && (v?.am ?? 1) > (gesehen[s.id] ?? 0);
}
export function merkeGesehen(b: Bogen, id: string) {
  const alle = lies();
  alle[id] = vermerk(b, id)?.am ?? 1;
  try {
    localStorage.setItem(SPEICHER, JSON.stringify(Object.fromEntries(Object.entries(alle).slice(-3000))));
  } catch {
    // Dann bleibt der Punkt stehen.
  }
}
