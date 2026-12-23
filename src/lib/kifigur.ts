// Was die Figur eines KI-Profils sagt (0.5.0, Schritt 7). Die Sätze stehen nur
// in der App neben den sachlichen Angaben. Nichts davon geht an die KI.
import type { Kiaktenansicht, Kibescheid, Kiereignis, Kifigur, Kiprofil, Kipunkt } from "./kern";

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
}
const abgelehnt = (b: Kibescheid) => b !== "offen" && b !== "zurueckgestellt";

/** Was in diesem Stand zu einem Punkt entschieden ist, und wo der Satz dazu
    steht. Null, wenn er noch oder wieder offen ist. */
export function reaktion({ akte: { bericht }, lagen }: Kiaktenansicht, { was, nr }: Pick<Kipunkt, "was" | "nr">): Reaktion | null {
  const nein = (b?: Kibescheid) => (b && abgelehnt(b) ? "abgelehnt" : null);
  const mit = (ereignis: Reaktion["ereignis"] | null, wo: Pick<Reaktion, "was" | "nr">) => ereignis && { ereignis, ...wo };
  if (was === "fund") return mit(nein(bericht?.funde.find((f) => f.nr === nr)?.bescheid), { was, nr });
  if (was === "bild") {
    const bescheid = bericht?.bilder.find((b) => b.nr === nr)?.bescheid;
    // Bei Bildern heißt angenommen „entschieden“.
    return mit(bescheid === "entschieden" ? "angenommen" : nein(bescheid), { was, nr });
  }
  const v = bericht?.vorschlaege.find((x) => x.nr === nr);
  const fund = bericht?.funde.find((f) => f.nr === v?.fund);
  const angenommen = lagen.find((l) => l.nr === nr)?.lage === "angenommen";
  return mit(angenommen ? "angenommen" : nein(v?.bescheid), fund ? { was: "fund", nr: fund.nr } : { was: "lose", nr });
}
