// Spieltermine (0.6.22): wann am Tisch gespielt wird. Mit dem Kalender der
// Spielwelt haben sie nichts zu tun. Tag und Uhrzeit stehen so da, wie sie in
// Deutschland auf der Uhr stehen. Deshalb stimmen sie auch nach dem Wechsel
// zwischen Sommer- und Winterzeit, ohne dass etwas umgerechnet wird.
import type { Serienabend, Spielserie, Spieltermin } from "./kern";
import { monatsraster } from "./kalenderansicht";

const UHR = new Intl.DateTimeFormat("sv-SE", { timeZone: "Europe/Berlin", dateStyle: "short", timeStyle: "short" });
/** Was die Uhr in Deutschland gerade zeigt, als `JJJJ-MM-TT HH:MM`. */
export const deutscheUhr = (jetzt: Date = new Date()) => UHR.format(jetzt);
export const heute = (jetzt?: Date) => deutscheUhr(jetzt).slice(0, 10);

const tagwort = (datum: string, wie: Intl.DateTimeFormatOptions) => {
  const d = new Date(`${datum}T12:00:00Z`);
  return Number.isNaN(d.getTime()) ? datum : new Intl.DateTimeFormat("de-DE", { ...wie, timeZone: "UTC" }).format(d);
};
/** „Montag, 4. Januar 2027, 19:00 Uhr“ */
export const wann = (t: Spieltermin) => [t.datum ? tagwort(t.datum, { weekday: "long", day: "numeric", month: "long", year: "numeric" }) : "Noch ohne Tag", t.zeit && `${t.zeit} Uhr`].filter(Boolean).join(", ");
export const kurzTag = (t: Spieltermin) => tagwort(t.datum ?? "", { day: "numeric", month: "numeric" });

const schluessel = (t: Spieltermin) => `${t.datum || "9999"} ${t.zeit || "99"}`;
/** Der ganze Tag zählt noch als kommend: Auch am laufenden Abend soll er dastehen. */
export function teile(alle: Spieltermin[], jetzt?: Date): { kommend: Spieltermin[]; vorbei: Spieltermin[] } {
  const h = heute(jetzt);
  const nach = [...alle].sort((a, b) => schluessel(a).localeCompare(schluessel(b)));
  // Von einer Serie steht nur der nächste Abend da, sonst wären es Dutzende
  // Zeilen. Fällt davor einer aus, bleibt er durchgestrichen stehen (0.6.27).
  const schon = new Set<string>();
  const kommend = nach.filter((t) => {
    if (t.datum && t.datum < h) return false;
    if (!t.serie) return true;
    if (schon.has(t.serie)) return false;
    if (!t.aus) schon.add(t.serie);
    return true;
  });
  return { kommend, vorbei: nach.filter((t) => t.datum && t.datum < h).reverse() };
}
export const istHeute = (t: Spieltermin, jetzt?: Date) => t.datum === heute(jetzt);

// ---------- Serien (0.6.27) ----------
// Dieselbe Rechnung steht im Kern in `spielserie.rs`.

const TAG = 86_400_000;
const zahl = (t: string) => Date.parse(`${t}T00:00:00Z`) / TAG;
/** Ein Tag, um so viele Tage verschoben. */
export const plusTage = (t: string, n: number) => new Date((zahl(t) + n) * TAG).toISOString().slice(0, 10);
const inDerRegel = (s: Spielserie, t: string) => t >= s.beginn && (!s.bis || t <= s.bis) && (zahl(t) - zahl(s.beginn)) % (s.takt * 7) === 0;
const gemeinsam = (x: Spielserie | Serienabend) => ({ zeit: x.zeit ?? "", text: x.text ?? "", kampagne: x.kampagne ?? "", fuer: x.fuer ?? [] });

/** Alle Abende einer Serie zwischen zwei Tagen. Ausgefallene tragen `aus`. */
export function abendeZwischen(s: Spielserie, von: string, bis: string): Spieltermin[] {
  const aus: Spieltermin[] = [];
  const anders = new Map((s.abende ?? []).filter((a) => inDerRegel(s, a.id)).map((a) => [a.id, a]));
  for (const a of anders.values()) {
    const datum = a.eigen ? (a.datum ?? a.id) : a.id;
    if (datum >= von && datum <= bis) aus.push({ id: `${s.id}:${a.id}`, serie: s.id, datum, ...gemeinsam(a.eigen ? a : s), ...(a.aus && { aus: true }) });
  }
  const schritt = s.takt * 7;
  const ende = s.bis && s.bis < bis ? s.bis : bis;
  let t = von > s.beginn ? plusTage(s.beginn, Math.ceil((zahl(von) - zahl(s.beginn)) / schritt) * schritt) : s.beginn;
  for (; t <= ende; t = plusTage(t, schritt)) if (!anders.has(t)) aus.push({ id: `${s.id}:${t}`, serie: s.id, datum: t, ...gemeinsam(s) });
  return aus.sort((a, b) => schluessel(a).localeCompare(schluessel(b)));
}

/** Der Tag nach der Regel, an dem ein Abend wäre. */
export const regeltag = (t: Spieltermin) => t.id.slice(t.id.lastIndexOf(":") + 1);
export type Aenderung = Partial<Pick<Spieltermin, "datum" | "zeit" | "text" | "kampagne" | "fuer">>;

/** Ändert einen Abend. Alle anderen bleiben, wie sie sind. */
export function nurDieser(s: Spielserie, abend: Spieltermin, neu: Aenderung & { aus?: boolean }): Spielserie {
  const id = regeltag(abend);
  const alt = (s.abende ?? []).find((a) => a.id === id);
  const { aus = !!abend.aus, ...rest } = neu;
  let a: Serienabend = { ...alt, id, aus };
  if (Object.keys(rest).length) a = { ...a, eigen: true, datum: abend.datum, zeit: abend.zeit, text: abend.text, kampagne: abend.kampagne, fuer: abend.fuer, ...rest };
  const andere = (s.abende ?? []).filter((x) => x.id !== id);
  // Steht er wieder so da wie nach der Regel, braucht er keinen Eintrag.
  return { ...s, abende: a.aus || a.eigen ? [...andere, a].sort((x, y) => x.id.localeCompare(y.id)) : andere };
}

/** Die Serie nur bis vor diesen Abend, oder nichts, wenn davor keiner war. */
function davor(s: Spielserie, id: string): Spielserie[] {
  return id <= s.beginn ? [] : [{ ...s, bis: plusTage(id, -1), abende: (s.abende ?? []).filter((a) => a.id < id) }];
}
/** Die Serie endet mit dem Abend davor. Alles davor bleibt. */
export const endetVor = (s: Spielserie, abend: Spieltermin): Spielserie[] => davor(s, regeltag(abend));

/**
 * Ändert diesen und alle folgenden Abende: Die alte Serie endet davor, ab hier
 * gilt eine neue. Spätere Ausnahmen ziehen um und behalten, was an ihnen
 * eigens geändert war.
 */
export function abHier(s: Spielserie, abend: Spieltermin, neu: Aenderung & { takt?: number; bis?: string }, kennung: string): Spielserie[] {
  const id = regeltag(abend);
  const { datum, ...rest } = neu;
  const beginn = datum || id;
  const versatz = zahl(beginn) - zahl(id);
  const vorher = davor(s, id);
  const abende = (s.abende ?? [])
    .filter((a) => a.id > id)
    .map((a) => {
      const b: Serienabend = { ...a, id: plusTage(a.id, versatz) };
      if (a.eigen)
        for (const k of ["zeit", "text", "kampagne", "fuer"] as const)
          if (k in rest && JSON.stringify(a[k] ?? "") === JSON.stringify(s[k] ?? "")) Object.assign(b, { [k]: rest[k] });
      return b;
    });
  const nachher: Spielserie = { ...s, ...rest, id: vorher.length ? kennung : s.id, beginn, abende };
  nachher.abende = abende.filter((a) => inDerRegel(nachher, a.id));
  return [...vorher, nachher];
}

/** Aus einem Termin wird eine Serie. */
export const alsSerie = (t: Spieltermin, takt: number, kennung: string): Spielserie => ({ id: kennung, beginn: t.datum!, takt, ...gemeinsam(t as Serienabend), abende: [] });

export const taktwort = (takt: number) => (takt === 2 ? "alle zwei Wochen" : "jede Woche");
/** „jeden Donnerstag“ oder „alle zwei Wochen am Donnerstag“ */
export const rhythmus = (s: Spielserie) => {
  const tag = tagwort(s.beginn, { weekday: "long" });
  return s.takt === 2 ? `alle zwei Wochen am ${tag}` : `jeden ${tag}`;
};

// ---------- Die Monatsübersicht (0.6.27) ----------

export const WOCHENTAGE = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];
/** `JJJJ-MM`, um so viele Monate verschoben. */
export const plusMonate = (monat: string, n: number) => {
  const m = Number(monat.slice(0, 4)) * 12 + Number(monat.slice(5, 7)) - 1 + n;
  return `${String(Math.floor(m / 12)).padStart(4, "0")}-${String((m % 12) + 1).padStart(2, "0")}`;
};
export const tageIm = (monat: string) => new Date(Date.UTC(Number(monat.slice(0, 4)), Number(monat.slice(5, 7)), 0)).getUTCDate();
/** Die Wochen eines Monats ab Montag, als Tage `JJJJ-MM-TT`. Leere Felder sind `null`. */
export const wochen = (monat: string): (string | null)[][] =>
  monatsraster(tageIm(monat), (new Date(`${monat}-01T00:00:00Z`).getUTCDay() + 6) % 7, 7).map((w) => w.map((t) => (t === null ? null : `${monat}-${String(t).padStart(2, "0")}`)));
export const monatswort = (monat: string) => tagwort(`${monat}-01`, { month: "long", year: "numeric" });
export const tagname = (tag: string) => tagwort(tag, { weekday: "long", day: "numeric", month: "long", year: "numeric" });
