// Werkzeuge einer Kampagne (0.6.12): Fächer mit Gegenständen, Siegel, ein
// Buch, eine Nachschlagetabelle. Jede Funktion liefert eine neue Fassung.
import { neueZeile } from "./bogen";
import type { Kampagne, Werkzeug, Werkzeugzeile } from "./kern";

export const WERKZEUGARTEN = [
  { wert: "faecher", anzeige: "Fächer mit Gegenständen", hilfe: "Eine Rolle, ein Gürtel, ein Regal: nummerierte Fächer, in denen Gegenstände mit Bild stecken." },
  { wert: "siegel", anzeige: "Siegel", hilfe: "Prüfungen oder Stufen: offen, angemeldet, bestanden." },
  { wert: "buch", anzeige: "Buch", hilfe: "Einträge in Registern, zum Nachlesen." },
  { wert: "tabelle", anzeige: "Nachschlagetabelle", hilfe: "Viele gleichartige Einträge mit Spalten, zum Suchen und Filtern." },
  { wert: "sternkarte", anzeige: "Sternkarte", hilfe: "Ein Nachthimmel im Vollbild: Sterne, die du verbindest und nach und nach entfachst." },
];

// ---------- Übernahme aus einer Datei ----------

/** Wie viele Einträge einer Datei in welches Register eines Buchs gingen. Ein Register, das das Buch nicht hat, steht unter `fremd`. */
export function zaehleBucheintraege(w: Werkzeug, eintraege: readonly import("./kern").Bucheintrag[]): { register: { id: string; anzahl: number }[]; fremd: number } {
  const da = new Set((w.register ?? []).map((r) => r.id));
  const register = (w.register ?? []).map((r) => ({ id: r.id, anzahl: eintraege.filter((e) => (e.register ?? "") === r.id).length })).filter((r) => r.anzahl > 0);
  return { register, fremd: eintraege.filter((e) => !da.has(e.register ?? "")).length };
}

/** Was an einem Werkzeug zählt: Einträge, und je nach Art das Erreichte. */
function zaehle(w: Werkzeug | undefined): { eintraege: number; erreicht: number } {
  const z = w?.zeilen ?? [];
  return { eintraege: z.length, erreicht: z.filter((x) => x.status === "erfuellt" || x.status === "bestanden").length };
}
const erreichtwort = (art: string | undefined) => (art === "sternkarte" ? "entfacht" : art === "siegel" ? "bestanden" : "");

export interface Werkzeugvergleich {
  id: string;
  name: string;
  art: string;
  neu: boolean;
  vorher: number;
  nachher: number;
  /** Etwa „2 entfacht“. Leer, wo es nichts zu erreichen gibt. */
  erreicht: string;
}
/** Je Werkzeug der Datei: wie viele Einträge heute da sind und wie viele es danach wären. */
export function vergleicheWerkzeuge(k: Kampagne, neu: readonly Werkzeug[]): Werkzeugvergleich[] {
  return neu.map((w) => {
    const alt = werkzeuge(k).find((x) => x.id === w.id);
    const wort = erreichtwort(w.art);
    return { id: w.id, name: w.name || artname(w.art), art: artname(w.art), neu: !alt, vorher: zaehle(alt).eintraege, nachher: zaehle(w).eintraege, erreicht: wort ? `${zaehle(w).erreicht} ${wort}` : "" };
  });
}
/** Übernimmt die Werkzeuge der Datei: Gleiche Kennung ersetzt, Neues kommt dazu, alles andere bleibt. */
export function uebernimmWerkzeuge(k: Kampagne, neu: readonly Werkzeug[]): Kampagne {
  const nach = new Map(neu.map((w) => [w.id, w]));
  return { ...k, werkzeuge: [...werkzeuge(k).map((w) => nach.get(w.id) ?? w), ...neu.filter((w) => !werkzeuge(k).some((x) => x.id === w.id))] };
}

/** Ein Satz zum Stand eines Werkzeugs, etwa unter seinem Zugang auf der Startseite. */
export function werkzeugstand(w: Werkzeug): string {
  const z = w.zeilen ?? [];
  const n = zaehle(w).erreicht;
  if (w.art === "sternkarte") return n ? `${n === 1 ? "1 Stern" : `${n} Sterne`} entfacht` : "Noch kein Stern entfacht";
  if (w.art === "siegel") return n ? `${n === 1 ? "1 Siegel" : `${n} Siegel`} vergeben` : "Noch kein Siegel";
  if (w.art === "faecher") return `${z.filter((x) => x.platz).length} von ${Math.max(w.anzahl ?? 0, ...z.map((x) => x.platz ?? 0))} Fächern belegt`;
  return "";
}

// ---------- Sternkarte ----------

/** Wie ein Spieler einen Stern sieht. `fehlt`: gar nicht. Dieselbe Regel rechnet der Kern, bevor etwas reist. */
export type Sternsicht = "lesbar" | "schemen" | "fehlt";
export function sternsicht(w: Werkzeug): Map<string, Sternsicht> {
  const nach = new Map((w.zeilen ?? []).map((z) => [z.id, z]));
  const voraus = (z: Werkzeugzeile) => (z.mit ?? []).flatMap((m) => (m !== z.id && nach.has(m) ? [nach.get(m)!] : []));
  const lesbar = (z: Werkzeugzeile) => !z.verdeckt && voraus(z).every((v) => v.status === "erfuellt" && !v.verdeckt);
  return new Map((w.zeilen ?? []).map((z) => [z.id, z.verdeckt ? "fehlt" : lesbar(z) ? "lesbar" : voraus(z).some(lesbar) ? "schemen" : "fehlt"]));
}
export const SICHTNAMEN: Record<Sternsicht, string> = { lesbar: "Spieler lesen ihn", schemen: "Spieler sehen einen stummen Schemen", fehlt: "Spieler sehen ihn nicht" };

/** Die Karte, wie ein Spieler sie bekommt: lesbare Sterne, stumme Schemen, Linien nur zwischen ihnen. */
export function karteFuerSpieler(w: Werkzeug): Werkzeug {
  const sicht = sternsicht(w);
  const da = (id: string) => sicht.get(id) === "lesbar" || sicht.get(id) === "schemen";
  const gruppen = new Set((w.zeilen ?? []).filter((z) => sicht.get(z.id) === "lesbar").map((z) => z.gruppe ?? ""));
  return {
    ...w,
    zeilen: (w.zeilen ?? []).flatMap((z): Werkzeugzeile[] => {
      const mit = (z.mit ?? []).filter(da);
      if (sicht.get(z.id) === "lesbar") return [{ ...z, mit, spaeter: z.status === "erfuellt" ? z.spaeter : "", felder: (z.felder ?? []).filter((f) => !f.verdeckt) }];
      return sicht.get(z.id) === "schemen" ? [{ id: z.id, x: z.x, y: z.y, status: "schemen", mit }] : [];
    }),
    bilder: (w.bilder ?? []).filter((b) => !b.verdeckt && (b.art !== "sternbild" || (!!b.gruppe && gruppen.has(b.gruppe)))),
  };
}

/** Jede Linie einmal, vom vorausgesetzten Stern zu dem, der ihn braucht. */
export function sternlinien(w: Werkzeug): { von: Werkzeugzeile; zu: Werkzeugzeile }[] {
  const nach = new Map((w.zeilen ?? []).map((z) => [z.id, z]));
  const gesehen = new Set<string>();
  const aus: { von: Werkzeugzeile; zu: Werkzeugzeile }[] = [];
  for (const zu of w.zeilen ?? []) {
    for (const m of zu.mit ?? []) {
      const von = nach.get(m);
      const paar = [zu.id, m].sort().join("|");
      if (!von || von.id === zu.id || gesehen.has(paar)) continue;
      gesehen.add(paar);
      aus.push({ von, zu });
    }
  }
  return aus;
}

/** Stern `a` setzt `b` voraus. Gibt es die Linie schon, in welcher Richtung auch immer, wird sie gelöst. */
export function verbindeSterne(k: Kampagne, id: string, a: string, b: string): Kampagne {
  if (a === b) return k;
  const w = werkzeuge(k).find((x) => x.id === id);
  const gibt = !!w && sternlinien(w).some((l) => [l.von.id, l.zu.id].sort().join("|") === [a, b].sort().join("|"));
  return mitZeilen(k, id, (l) =>
    l.map((z) => {
      const ohne = (z.mit ?? []).filter((m) => !(z.id === a && m === b) && !(z.id === b && m === a));
      return z.id === a ? { ...z, mit: gibt ? ohne : [...ohne, b] } : z.id === b ? { ...z, mit: ohne } : z;
    }),
  );
}

/** Nimmt einen Stern weg, samt den Linien, die zu ihm führen. */
export const nimmStern = (k: Kampagne, id: string, stern: string): Kampagne => mitZeilen(k, id, (l) => l.filter((z) => z.id !== stern).map((z) => ((z.mit ?? []).includes(stern) ? { ...z, mit: z.mit!.filter((m) => m !== stern) } : z)));

/** Entfacht einen Stern oder nimmt es zurück. `jetzt` merkt, wann: Daran erkennt die Karte der Spieler, was neu leuchtet. */
export const entfache = (an: boolean, jetzt: number): Partial<Werkzeugzeile> => (an ? { status: "erfuellt", entfacht: jetzt } : { status: "", entfacht: 0 });

/** Entfachte Sterne, die diese Karte noch nicht hat aufleuchten lassen. */
export const sternschluessel = (z: Werkzeugzeile) => `${z.id}:${z.entfacht ?? 0}`;
export const neuEntfacht = (w: Werkzeug, gesehen: ReadonlySet<string>) => (w.zeilen ?? []).filter((z) => z.status === "erfuellt" && !gesehen.has(sternschluessel(z)));

/** Die Arten von Bildern einer Sternkarte, in der Reihenfolge von hinten nach vorn. */
export const BILDARTEN = [
  { wert: "himmel", anzeige: "Himmel", hilfe: "Mehrere liegen übereinander, das erste unten. Beim Fahren gehen sie weich ineinander über." },
  { wert: "nebel", anzeige: "Nebel", hilfe: "Liegt halb durchsichtig über dem Himmel." },
  { wert: "sternbild", anzeige: "Sternbild", hilfe: "Liegt an einem Ort der Karte hinter den Sternen seiner Gruppe und leuchtet von unten bis zum höchsten entfachten Stern. Spieler sehen es erst, wenn sie einen Stern der Gruppe lesen." },
  { wert: "stern", anzeige: "Schlafender Stern", hilfe: "Das Bild eines Sterns, der noch nicht entfacht ist." },
  { wert: "stern_an", anzeige: "Entfachter Stern", hilfe: "Das Bild eines entfachten Sterns." },
  { wert: "berge", anzeige: "Berge", hilfe: "Stehen vorn am unteren Rand der Karte." },
];
/** Wie weit ein Sternbild leuchtet (0.6.17): der Anteil seiner Höhe von unten, 0 bis 100.
 *  Es wächst bis zu seinem höchsten entfachten Stern. Sitzt der nahe der Spitze
 *  und fehlt darüber keiner, oder ist das Bild breiter als hoch, leuchtet es ganz.
 *  `blass` misst stattdessen bis zum höchsten Stern, der lesbar ist: Weiter
 *  zeigt die Karte einem Spieler auch das schlafende Bild nicht. */
export function wuchs(w: Werkzeug, b: { gruppe?: string; y?: number; breite?: number }, verhaeltnis: number, ohne: readonly string[] = [], blass = false): number {
  const alle = (w.zeilen ?? []).filter((z) => !!b.gruppe && z.gruppe === b.gruppe);
  const an = alle.filter((z) => blass || (z.status === "erfuellt" && !ohne.includes(z.id)));
  if (!an.length || !verhaeltnis) return 0;
  if (verhaeltnis < 1) return 100;
  const hoch = (b.breite || 400) * verhaeltnis;
  const unten = (b.y ?? kartenhoehe(w) / 2) + hoch / 2;
  const anteil = ((unten - Math.min(...an.map((z) => z.y ?? 0))) / hoch) * 100;
  // Ein Schemen nennt seine Gruppe nicht. Folgt er auf einen dieser Sterne, geht der Weg noch weiter.
  const weiter = alle.some((z) => z.status !== "erfuellt") || (w.zeilen ?? []).some((z) => z.status === "schemen" && z.mit?.some((m) => alle.some((a) => a.id === m)));
  return anteil >= 75 && !weiter ? 100 : Math.max(0, Math.round(anteil));
}
export const kartenhoehe = (w: Werkzeug) => (w.art === "sternkarte" && (w.anzahl ?? 0) >= 200 ? w.anzahl! : 1000);
/** Die Himmel einer Karte mit ihrer Deckkraft für diesen Blick: Der nächste ist voll da, der übernächste blendet ein. */
export function himmelFuer(w: Werkzeug, y: number): { bild: string; deckt: number }[] {
  const himmel = (w.bilder ?? []).filter((b) => b.art === "himmel" && b.bild);
  const hoehe = kartenhoehe(w);
  if (himmel.length < 2) return himmel.map((b) => ({ bild: b.bild!, deckt: 1 }));
  const band = hoehe / himmel.length;
  // Das erste Bild liegt unten: seine Mitte ist am größten y.
  const ort = Math.min(himmel.length - 1, Math.max(0, (hoehe - y) / band - 0.5));
  return himmel.map((b, i) => ({ bild: b.bild!, deckt: i === 0 ? 1 : Math.min(1, Math.max(0, ort - (i - 1))) }));
}
export const artname = (art: string | undefined) => WERKZEUGARTEN.find((a) => a.wert === art)?.anzeige ?? "Werkzeug";
export const SIEGELSTAENDE = [
  { wert: "offen", anzeige: "Offen" },
  { wert: "angemeldet", anzeige: "Angemeldet" },
  { wert: "bestanden", anzeige: "Bestanden" },
];

export const werkzeuge = (k: Kampagne) => k.werkzeuge ?? [];
export const neuesWerkzeug = (art: string): Werkzeug => ({ id: neueZeile(), art, name: "", ...(art === "faecher" && { anzahl: 10 }) });
export const legeWerkzeug = (k: Kampagne, w: Werkzeug): Kampagne => ({ ...k, werkzeuge: [...werkzeuge(k), w] });
export const aendereWerkzeug = (k: Kampagne, id: string, neu: Partial<Werkzeug>): Kampagne => ({ ...k, werkzeuge: werkzeuge(k).map((w) => (w.id === id ? { ...w, ...neu } : w)) });
export const nimmWerkzeug = (k: Kampagne, id: string): Kampagne => ({ ...k, werkzeuge: werkzeuge(k).filter((w) => w.id !== id) });

const mitZeilen = (k: Kampagne, id: string, wie: (z: Werkzeugzeile[]) => Werkzeugzeile[]): Kampagne => ({ ...k, werkzeuge: werkzeuge(k).map((w) => (w.id === id ? { ...w, zeilen: wie(w.zeilen ?? []) } : w)) });
/** Die nächste freie Fachnummer, sonst 0. */
export const freiesFach = (w: Werkzeug) => Array.from({ length: w.anzahl ?? 0 }, (_, i) => i + 1).find((n) => !(w.zeilen ?? []).some((z) => z.platz === n)) ?? 0;
export const legeZeile = (k: Kampagne, id: string, z: Werkzeugzeile): Kampagne => mitZeilen(k, id, (l) => [...l, z]);
export const aendereZeile = (k: Kampagne, id: string, zeile: string, neu: Partial<Werkzeugzeile>): Kampagne => mitZeilen(k, id, (l) => l.map((z) => (z.id === zeile ? { ...z, ...neu } : z)));
export const nimmZeile = (k: Kampagne, id: string, zeile: string): Kampagne => mitZeilen(k, id, (l) => l.filter((z) => z.id !== zeile));

/** Steht im Text hinter allem, was nur die Spielleitung sieht. */
export const NUR_ICH = "(nur für mich)";
const markiert = (x: { id: string; verdeckt?: boolean }) => (x.verdeckt ? `${x.id} ${NUR_ICH}` : x.id);
function ohneMarke(t: string): { id: string; verdeckt?: true } {
  const id = t.replace(/\(nur für mich\)/gi, "").replace(/\s+/g, " ").trim();
  return id.length < t.trim().length && /\(nur für mich\)/i.test(t) ? { id, verdeckt: true } : { id };
}
/**
 * Verdecktes, dessen Name oder Wert die Schreibweise des Textes sprengt, etwa
 * mit einem Doppelpunkt. Es steht nicht im Text und bleibt beim Speichern, wie
 * es ist: Zerlegt stünde ein Teil davon offen da (0.6.15).
 */
const sperrig = (x: { id: string; wert?: string; verdeckt?: boolean }, trenner: RegExp) => !!x.verdeckt && (trenner.test(x.id) || !!x.wert?.includes("\n"));
const ANGABE = /[:\n]/;
const SPALTE = /[,\n]/;
const FELD = /[,:|\n()[\]]/;
const sperrigesRegister = (r: NonNullable<Werkzeug["register"]>[number]) => sperrig(r, ANGABE) || !!r.felder?.some((f) => sperrig(f, FELD) || f.wahl?.some((w) => sperrig(w, FELD)));
const mitSperrigem = <T extends { id: string }>(neu: T[], alt: T[]) => [...neu.filter((x) => !alt.some((y) => y.id === x.id)), ...alt];

/** Zweimal derselbe Name: Der zweite bekommt eine Nummer, verloren geht keiner (0.6.15). */
function eindeutig<T extends { id: string }>(liste: T[]): T[] {
  const vergeben = new Set(liste.map((x) => x.id));
  const da = new Set<string>();
  return liste.map((x) => {
    if (!da.has(x.id)) return (da.add(x.id), x);
    let n = 2;
    while (vergeben.has(`${x.id} ${n}`)) n++;
    vergeben.add(`${x.id} ${n}`);
    return { ...x, id: `${x.id} ${n}` };
  });
}

/** Freie Angaben als Text, je Zeile „Name: Wert“, und zurück. */
export const felderAlsText = (z: Werkzeugzeile) => (z.felder ?? []).filter((f) => !sperrig(f, ANGABE)).map((f) => `${markiert(f)}: ${f.wert ?? ""}`).join("\n");
export function felderAusText(text: string, alt: Werkzeugzeile["felder"] = []): NonNullable<Werkzeugzeile["felder"]> {
  const neu: NonNullable<Werkzeugzeile["felder"]> = eindeutig(
    text.split("\n").flatMap((zeile) => {
      const i = zeile.indexOf(":");
      const kopf = ohneMarke(i < 0 ? zeile : zeile.slice(0, i));
      return kopf.id ? [{ ...kopf, wert: i < 0 ? "" : zeile.slice(i + 1).trim() }] : [];
    }),
  );
  return mitSperrigem(neu, alt.filter((f) => sperrig(f, ANGABE)));
}
/** Die Spalten einer Tabelle als Text, mit Komma getrennt, und zurück. */
export const spaltenAlsText = (w: Werkzeug) => (w.spalten ?? []).filter((s) => !sperrig(s, SPALTE)).map(markiert).join(", ");
export function spaltenAusText(text: string, alt: Werkzeug["spalten"] = []): NonNullable<Werkzeug["spalten"]> {
  const alle = text.split(",").map(ohneMarke).filter((s) => s.id);
  return mitSperrigem(alle.filter((s, i) => alle.findIndex((x) => x.id === s.id) === i), alt.filter((s) => sperrig(s, SPALTE)));
}
/** Setzt den Satz zu einer Gruppe. Leer nimmt ihn weg. Ein verdeckter bleibt auch leer stehen, sonst wäre der nächste offen. */
export const mitGruppensatz = (w: Werkzeug, gruppe: string, satz: string): NonNullable<Werkzeug["gruppen"]> => [...(w.gruppen ?? []).filter((x) => x.id !== gruppe), ...(satz.trim() || w.gruppen?.some((x) => x.id === gruppe && x.verdeckt) ? [{ ...w.gruppen?.find((x) => x.id === gruppe), id: gruppe, wert: satz }] : [])];

/** Die Zeilen einer Tabelle oder eines Buchs, die zu Suche und Gruppe passen. */
export function gefiltert(w: Werkzeug, suche: string, gruppe: string): Werkzeugzeile[] {
  const s = suche.trim().toLowerCase();
  return (w.zeilen ?? []).filter((z) => (!gruppe || z.gruppe === gruppe) && (!s || [z.name, z.text, z.gruppe, z.spaeter, ...(z.felder ?? []).flatMap((f) => [f.id, f.wert])].some((t) => t?.toLowerCase().includes(s))));
}
export const gruppenVon = (w: Werkzeug) => [...new Set((w.zeilen ?? []).map((z) => z.gruppe ?? "").filter(Boolean))];

// ---------- Buch: Register und Einträge der Spieler ----------

export const FELDARTEN = [
  { wert: "text", anzeige: "Kurzer Text" },
  { wert: "lang", anzeige: "Langer Text" },
  { wert: "auswahl", anzeige: "Auswahl" },
  { wert: "versuche", anzeige: "Versuche (gelungen, misslungen)" },
];
/** Register aus Text: je Zeile „Register: Feld, Feld (lang), Feld [a|b|c], Feld (versuche)“. */
export function registerAusText(text: string, alt: Werkzeug["register"] = []): NonNullable<Werkzeug["register"]> {
  const neu: NonNullable<Werkzeug["register"]> = eindeutig(
    text.split("\n").flatMap((zeile) => {
      const i = zeile.indexOf(":");
      const kopf = ohneMarke(i < 0 ? zeile : zeile.slice(0, i));
      if (!kopf.id) return [];
      const felder = (i < 0 ? [] : zeile.slice(i + 1).split(",")).flatMap((teil) => {
        const wahl = /\[(.*)\]/.exec(teil);
        const art = wahl ? "auswahl" : /\(lang\)/i.test(teil) ? "lang" : /\(versuche\)/i.test(teil) ? "versuche" : "text";
        const feld = ohneMarke(teil.replace(/\[.*\]|\((lang|versuche)\)/gi, ""));
        const werte = (wahl?.[1] ?? "").split("|").map(ohneMarke).filter((w) => w.id);
        return feld.id ? [{ ...feld, ...(art !== "text" && { art }), ...(wahl && { wahl: werte.filter((w, j) => werte.findIndex((x) => x.id === w.id) === j) }) }] : [];
      });
      return [{ ...kopf, felder: eindeutig(felder) }];
    }),
  );
  return mitSperrigem(neu, alt.filter(sperrigesRegister));
}
export const registerAlsText = (w: import("./kern").Werkzeug) =>
  (w.register ?? []).filter((r) => !sperrigesRegister(r)).map((r) => `${markiert(r)}: ${(r.felder ?? []).map((f) => f.id + (f.art === "auswahl" ? ` [${(f.wahl ?? []).map(markiert).join("|")}]` : f.art === "lang" ? " (lang)" : f.art === "versuche" ? " (versuche)" : "") + (f.verdeckt ? ` ${NUR_ICH}` : "")).join(", ")}`).join("\n");

/** Gelungene und misslungene Versuche eines Eintrags. */
export const versuchszahl = (e: import("./kern").Bucheintrag) => ({ gut: (e.versuche ?? []).filter((v) => v.gut).length, schlecht: (e.versuche ?? []).filter((v) => !v.gut).length });
export const feldwert = (e: import("./kern").Bucheintrag, feld: string) => e.felder?.find((f) => f.id === feld)?.wert ?? "";
export const setzeFeld = (e: import("./kern").Bucheintrag, feld: string, wert: string): import("./kern").Bucheintrag => ({ ...e, felder: [...(e.felder ?? []).filter((f) => f.id !== feld), { id: feld, wert }] });
