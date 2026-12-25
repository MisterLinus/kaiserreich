// Was die Figur eines KI-Profils sagt (0.5.0, Schritt 7). Die Sätze stehen nur
// in der App neben den sachlichen Angaben. In einen Auftrag geht nichts davon:
// Schreibt Claude die Sätze, ist das eine eigene Anfrage nach dem Bericht.
// Seit 0.5.6 hat jede Lage eigene Bilder und mehrere Sprüche.
import type { Kiaktenansicht, Kibescheid, Kiereignis, Kifigur, Kilage, Kiprofil, Kiprofilanzeige, Kipunkt } from "./kern";

/** Alle Lagen in der Reihenfolge der Anzeige, dieselben wie im Kern (`profile::LAGEN`). */
export const LAGEN: Record<Kilage, { name: string; ereignis: Kiereignis | null; allgemeiner?: Kilage; besonders?: true }> = {
  begruessung: { name: "Begrüßung", ereignis: null },
  gestartet: { name: "Auftrag gestartet", ereignis: "gestartet" },
  fertig: { name: "Bericht fertig", ereignis: "fertig" },
  viele_widersprueche: { name: "Viele Widersprüche", ereignis: "fertig", allgemeiner: "widerspruch" },
  widerspruch: { name: "Widerspruch gefunden", ereignis: "fertig", allgemeiner: "fertig" },
  unklar: { name: "Etwas ist unklar", ereignis: "fertig", allgemeiner: "fertig" },
  hinweis: { name: "Nur Hinweise", ereignis: "fertig", allgemeiner: "fertig" },
  nichts_gefunden: { name: "Nichts gefunden", ereignis: "nichts_gefunden" },
  gescheitert: { name: "Auftrag gescheitert", ereignis: "gescheitert" },
  angenommen: { name: "Vorschlag angenommen", ereignis: "angenommen" },
  abgelehnt: { name: "Vorschlag abgelehnt", ereignis: "abgelehnt" },
  falsch_verstanden: { name: "Falsch verstanden", ereignis: "abgelehnt", allgemeiner: "abgelehnt" },
  aendere_selbst: { name: "Ich ändere es selbst", ereignis: "abgelehnt", allgemeiner: "abgelehnt" },
  eigener_artikel: { name: "Prüft den eigenen Artikel", ereignis: "gestartet", allgemeiner: "gestartet", besonders: true },
  dritte_ablehnung: { name: "Dritte Ablehnung in Folge", ereignis: "abgelehnt", allgemeiner: "abgelehnt", besonders: true },
  nach_mitternacht: { name: "Begrüßung nach Mitternacht", ereignis: null, allgemeiner: "begruessung", besonders: true },
  // Nur beim „Blickwinkel“ (0.5.9): das Gesicht zu einem Urteil, kein Ereignis eines Auftrags.
  bedenken: { name: "Bedenken beim Blickwinkel", ereignis: null, allgemeiner: "widerspruch", besonders: true },
};
export const LAGENLISTE = Object.keys(LAGEN) as Kilage[];
/** Ab so vielen Widersprüchen in einem Bericht sind es viele. */
export const VIELE = 3;

/** Füllt `{anzahl}`, `{artikel}` und `{kosten}`. Was fehlt, ist gerade nicht bekannt. */
export interface Satzwerte {
  anzahl?: number | null;
  artikel?: string | null;
  kosten?: string | null;
}

/** Gelten ohne eigenen Satz. Sie passen zu jeder Art von Auftrag und behaupten
    nie, dass etwas richtig oder vollständig ist. */
export const SAETZE: Record<Kifigur["tonfall"], Record<Kiereignis, string>> = {
  sachlich: {
    gestartet: "Ich kümmere mich darum.",
    fertig: "Ich bin fertig.",
    nichts_gefunden: "Diesmal habe ich nichts für dich.",
    gescheitert: "Das hat nicht geklappt.",
    angenommen: "Das ist übernommen.",
    abgelehnt: "Das ist vermerkt.",
  },
  herzlich: {
    gestartet: "Ich setze mich gleich daran!",
    fertig: "Geschafft! Schau es dir gern in Ruhe an.",
    nichts_gefunden: "Diesmal kam leider nichts dabei heraus.",
    gescheitert: "Schade, das hat leider nicht geklappt.",
    angenommen: "Schön, dass du etwas damit anfangen kannst!",
    abgelehnt: "Alles klar, gut zu wissen!",
  },
  foermlich: {
    gestartet: "Der Auftrag wird bearbeitet.",
    fertig: "Der Bericht liegt zur Durchsicht bereit.",
    nichts_gefunden: "Die Durchsicht blieb ohne Ergebnis.",
    gescheitert: "Der Auftrag ließ sich bedauerlicherweise nicht ausführen.",
    angenommen: "Die Annahme ist vermerkt.",
    abgelehnt: "Die Ablehnung ist vermerkt.",
  },
};

/** „Nichts gefunden“ ist auch eine Fertigmeldung. */
const NORMAL: Kiereignis[] = ["fertig", "nichts_gefunden"];

/** Null, wenn ein Wert fehlt: Ein halber Satz soll nie dastehen. Geschweifte
    Klammern in einem Titel bleiben, wie sie sind. */
function fuelle(text: string | undefined, werte: Satzwerte): string | null {
  let ganz = true;
  const aus = (text ?? "").trim().replace(/\{(anzahl|artikel|kosten)\}/g, (_, name: keyof Satzwerte) => {
    const wert = werte[name] ?? "";
    if (wert === "") ganz = false;
    return String(wert);
  });
  return ganz && aus ? aus : null;
}

/** Was die Figur zu einem Ereignis sagt: der eigene Satz, sonst der des
    Tonfalls. Null, wenn sie dazu schweigt. */
export function satz(profil: Kiprofil, ereignis: Kiereignis, werte: Satzwerte = {}): string | null {
  const f = profil.figur;
  if (f.ausfuehrlichkeit === "knapp" || (f.ausfuehrlichkeit === "normal" && !NORMAL.includes(ereignis))) return null;
  return fuelle(f.reaktionen[ereignis], werte) ?? SAETZE[f.tonfall][ereignis];
}

const schweigt = ({ figur: f }: Kiprofil, lage: Kilage) => {
  const { ereignis } = LAGEN[lage];
  return f.ausfuehrlichkeit === "knapp" || (f.ausfuehrlichkeit === "normal" && ereignis !== null && !NORMAL.includes(ereignis));
};
export const spruecheVon = (f: Kifigur, lage: Kilage) => (lage === "begruessung" ? f.begruessungen : (f.sprueche?.[lage] ?? []));

/** Die Sprüche einer Lage, fertig ausgefüllt. Gibt es keine, die der allgemeineren. */
function auswahl(f: Kifigur, lage: Kilage, werte: Satzwerte): string[] {
  const da = spruecheVon(f, lage).filter((t) => fuelle(t, werte) !== null);
  const { allgemeiner } = LAGEN[lage];
  return da.length || !allgemeiner ? da : auswahl(f, allgemeiner, werte);
}

// ---------- Ohne Wiederholung (F3) ----------
// Gemerkt wird je PC und nur ein Prüfwert, nie der Text: Der Speicher des
// Fensters ist nicht verschlüsselt.
const SPEICHER = "kaiserreich.figursprueche";
const GEMERKTE_STELLEN = 400;
interface Merkzettel {
  /** Je Profil und Lage, was seit der letzten Runde dran war, das Neueste hinten. */
  dran: Record<string, string[]>;
  /** Welcher Spruch an welcher Stelle steht, die ältesten vorn. */
  stellen: [string, string][];
}
let zettel: Merkzettel | null = null;
function merkzettel(): Merkzettel {
  if (zettel) return zettel;
  zettel = { dran: {}, stellen: [] };
  try {
    const da = JSON.parse(localStorage.getItem(SPEICHER) ?? "null");
    if (da && typeof da.dran === "object" && da.dran && Array.isArray(da.stellen)) zettel = da;
  } catch {
    // Dann gilt es nur, bis die App schließt.
  }
  return zettel!;
}
/** Nur für Tests: wie nach einem Neustart. */
export const vergissZettel = () => (zettel = null);
function pruefwert(text: string): string {
  let h = 5381;
  for (let i = 0; i < text.length; i++) h = ((h * 33) ^ text.charCodeAt(i)) >>> 0;
  return h.toString(36);
}

/** Was die Figur in dieser Lage sagt. Kein Spruch kommt wieder, bevor alle
    anderen dran waren. `stelle` nennt, wo er steht, etwa an welchem Bericht:
    Dort bleibt er, auch nach einem Neustart. Null, wenn sie schweigt. */
export function spruch(profil: Kiprofil, lage: Kilage, werte: Satzwerte, stelle: string, wurf: () => number = Math.random): string | null {
  if (schweigt(profil, lage)) return null;
  const alle = auswahl(profil.figur, lage, werte);
  const { ereignis } = LAGEN[lage];
  if (!alle.length) return ereignis && satz(profil, ereignis, werte);
  const m = merkzettel();
  const hier = `${profil.id}/${stelle}/${lage}`;
  const schon = m.stellen.find(([s]) => s === hier)?.[1];
  const da = schon && alle.find((t) => pruefwert(t) === schon);
  if (da) return fuelle(da, werte);

  const wo = `${profil.id}/${lage}`;
  let dran = m.dran[wo] ?? [];
  let frei = alle.filter((t) => !dran.includes(pruefwert(t)));
  if (!frei.length) {
    // Eine neue Runde, aber nicht gleich mit dem letzten.
    dran = dran.slice(-1);
    frei = alle.filter((t) => alle.length === 1 || !dran.includes(pruefwert(t)));
  }
  const neu = frei[Math.min(Math.floor(wurf() * frei.length), frei.length - 1)];
  m.dran[wo] = [...dran, pruefwert(neu)];
  m.stellen = [...m.stellen.filter(([s]) => s !== hier), [hier, pruefwert(neu)] as [string, string]].slice(-GEMERKTE_STELLEN);
  try {
    localStorage.setItem(SPEICHER, JSON.stringify(m));
  } catch {
    // Siehe oben.
  }
  return fuelle(neu, werte);
}

/** Das Profil samt den neuen Sätzen, die Claude für Begrüßung und Start schrieb. */
export function mitVorrat({ profil, vorrat }: Pick<Kiprofilanzeige, "profil" | "vorrat">): Kiprofil {
  if (!vorrat?.begruessungen.length && !vorrat?.gestartet.length) return profil;
  const f = profil.figur;
  return { ...profil, figur: { ...f, begruessungen: [...f.begruessungen, ...vorrat.begruessungen], sprueche: { ...f.sprueche, gestartet: [...(f.sprueche?.gestartet ?? []), ...vorrat.gestartet] } } };
}

/** So lange wartet die Figur am fertigen Bericht auf den Satz von Claude. */
export const WARTEZEIT = 10_000;

/** Was die Figur an dieser Stelle eines Berichts sagt: der Satz von Claude,
    solange dort noch kein fester steht, sonst ein fester. „…“, solange der Satz
    zum Bericht noch kommen kann. Auf eine Antwort zu einem Punkt wartet niemand. */
export function berichtsspruch(profil: Kiprofil, ansicht: Pick<Kiaktenansicht, "akte" | "reaktionen" | "reagiert">, lage: Kilage, wo: "bericht" | Pick<Reaktion, "was" | "nr">, werte: Satzwerte, wartet: boolean): string | null {
  if (schweigt(profil, lage)) return null;
  const stelle = `${ansicht.akte.id}/${wo === "bericht" ? wo : `${wo.was}${wo.nr}`}`;
  const steht = merkzettel().stellen.some(([s]) => s === `${profil.id}/${stelle}/${lage}`);
  const { ereignis } = LAGEN[lage];
  if (!steht && (wo !== "bericht" || (ereignis && NORMAL.includes(ereignis)))) {
    const r = ansicht.reaktionen;
    const neu = wo === "bericht" ? r?.bericht : r?.punkte.find((p) => p.was === wo.was && p.nr === wo.nr)?.saetze[lage];
    if (neu) return neu;
    if (wo === "bericht" && ansicht.reagiert && wartet) return "…";
  }
  return spruch(profil, lage, werte, stelle);
}

/** Zum Durchblättern: der wievielte Spruch, ohne ihn zu verbrauchen. */
export function probespruch(profil: Kiprofil, lage: Kilage, nr: number, bekannt: Satzwerte): string | null {
  if (profil.figur.ausfuehrlichkeit === "knapp") return null;
  const { ereignis } = LAGEN[lage];
  // Beim Begrüßen ist noch kein Artikel im Spiel.
  const werte = ereignis ? bekannt : {};
  const alle = auswahl(profil.figur, lage, werte);
  if (alle.length) return fuelle(alle[nr % alle.length], werte);
  return ereignis && satz({ ...profil, figur: { ...profil.figur, ausfuehrlichkeit: "ausfuehrlich" } }, ereignis, werte);
}

/** Die Begrüßung für jetzt. Zwischen Mitternacht und fünf Uhr gibt es eigene. */
export const grusslage = (jetzt = new Date()): Kilage => (jetzt.getHours() < 5 ? "nach_mitternacht" : "begruessung");

/** Das Bild zu einer Lage: das eigene, bei besonderen Anlässen das der
    allgemeineren, sonst das Grundbild. Was sich nicht laden ließ, zählt nicht. */
export function mimik(a: Pick<Kiprofilanzeige, "mimik_pfade" | "portraet_pfad">, lage: Kilage | null, fehlt: readonly string[] = []): string | null {
  const da = (pfad?: string | null) => (pfad && !fehlt.includes(pfad) ? pfad : null);
  const art = lage && LAGEN[lage];
  return (lage && da(a.mimik_pfade?.[lage])) || (art && art.besonders && art.allgemeiner && da(a.mimik_pfade?.[art.allgemeiner])) || da(a.portraet_pfad);
}

/** Welche Lage der Stand eines Berichts ist, siehe [`berichtsereignis`]. */
export function berichtslage(ansicht: Pick<Kiaktenansicht, "akte" | "unterbrochen" | "anderswo">, leer: boolean, eigener = false): Kilage | null {
  const ereignis = berichtsereignis(ansicht, leer);
  if (ereignis === "gestartet" && eigener) return "eigener_artikel";
  if (ereignis !== "fertig") return ereignis;
  const stufen = ansicht.akte.bericht?.funde.map((f) => f.stufe) ?? [];
  const widersprueche = stufen.filter((s) => s === "widerspruch").length;
  if (widersprueche) return widersprueche >= VIELE ? "viele_widersprueche" : "widerspruch";
  return stufen.includes("unklar") ? "unklar" : stufen.includes("hinweis") ? "hinweis" : "fertig";
}

/** Eine der Begrüßungen, gewählt mit `wurf` von 0 bis unter 1. */
export function begruessung(profil: Kiprofil, wurf = 0): string | null {
  const f = profil.figur;
  if (f.ausfuehrlichkeit === "knapp") return null;
  const alle = f.begruessungen.map((b) => fuelle(b, {})).filter((b) => b !== null);
  return alle[Math.floor(wurf * alle.length)] ?? null;
}

/** Ohne eigenen Namen heißt die Figur wie ihr Profil. */
export const figurname = (profil: Kiprofil) => profil.figur.name.trim() || profil.name;

/** Welches Ereignis der Stand eines Berichts ist. Zu einem abgebrochenen, unterbrochenen oder anderswo laufenden Auftrag gibt es keines. */
export function berichtsereignis({ akte, unterbrochen, anderswo }: Pick<Kiaktenansicht, "akte" | "unterbrochen" | "anderswo">, leer: boolean): Kiereignis | null {
  if (unterbrochen || anderswo) return null;
  if (akte.stand === "begonnen") return "gestartet";
  if (akte.stand === "gescheitert") return "gescheitert";
  if (akte.stand !== "fertig" || !akte.bericht) return null;
  return leer ? "nichts_gefunden" : "fertig";
}

export interface Reaktion {
  ereignis: "angenommen" | "abgelehnt";
  /** Wo der Satz steht: am Fund, am Bild oder an einem Vorschlag ohne Fund. */
  was: "fund" | "bild" | "lose";
  nr: number;
  /** Genauer als das Ereignis (0.5.6). */
  lage: Kilage;
}
const abgelehnt = (b: Kibescheid) => b !== "offen" && b !== "zurueckgestellt";

/** Was in diesem Stand zu einem Punkt entschieden ist, und wo der Satz dazu
    steht. Null, wenn er noch oder wieder offen ist. */
export function reaktion({ akte: { bericht }, lagen }: Kiaktenansicht, { was, nr }: Pick<Kipunkt, "was" | "nr">): Reaktion | null {
  type Art = Pick<Reaktion, "ereignis" | "lage"> | null;
  const ja: Art = { ereignis: "angenommen", lage: "angenommen" };
  const nein = (b?: Kibescheid): Art => (b && abgelehnt(b) ? { ereignis: "abgelehnt", lage: b === "falsch_verstanden" || b === "aendere_selbst" ? b : "abgelehnt" } : null);
  const mit = (art: Art, wo: Pick<Reaktion, "was" | "nr">) => art && { ...art, ...wo };
  if (was === "fund") return mit(nein(bericht?.funde.find((f) => f.nr === nr)?.bescheid), { was, nr });
  if (was === "bild") {
    const bescheid = bericht?.bilder.find((b) => b.nr === nr)?.bescheid;
    // Bei Bildern heißt angenommen „entschieden“.
    return mit(bescheid === "entschieden" ? ja : nein(bescheid), { was, nr });
  }
  const v = bericht?.vorschlaege.find((x) => x.nr === nr);
  const fund = bericht?.funde.find((f) => f.nr === v?.fund);
  const angenommen = lagen.find((l) => l.nr === nr)?.lage === "angenommen";
  return mit(angenommen ? ja : nein(v?.bescheid), fund ? { was: "fund", nr: fund.nr } : { was: "lose", nr });
}
