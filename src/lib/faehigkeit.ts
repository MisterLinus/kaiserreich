// Zauber, eigene Kampfkünste und Buffs (0.6.3). Ein Zauber kann für alle
// Charaktere in den Regeln liegen, dann steht am Bogen nur seine Kennung.
import type { Bogen, Bogenfaehigkeit, Bogenstufe, Bruch, Kampfaktion, Regeleintrag } from "./kern";
import { neueKennung, wertVonBruch, type Nachschlagen } from "./regelwerk";

export type Faehigkeitsart = "zauber" | "kampfkunst" | "buff" | "eigen" | "waffenlos";
export const ARTWORT: Record<Faehigkeitsart, string> = { zauber: "Zauber", kampfkunst: "Kampfkunst", buff: "Buff", eigen: "Fähigkeit", waffenlos: "Waffenloser Angriff" };
/** Was ein Angriff beim Getroffenen auslöst (0.6.22). */
export const ZUSTAND = "Zustand";
export const ANGABEN = ["Reichweite", "Schaden", "Dauer"] as const;

/** Was am Bogen steht, mit dem aus den Regeln, wo er nichts Eigenes hat. */
export function vollstaendig(f: Bogenfaehigkeit, finde: Nachschlagen): Bogenfaehigkeit {
  const e = f.vorlage ? finde(f.vorlage) : undefined;
  if (!e) return f;
  const oder = <T extends unknown[] | string | undefined>(a: T, b: T) => (a?.length ? a : b);
  return {
    ...f, name: oder(f.name, e.name), text: oder(f.text, e.text), element: oder(f.element, e.element), aktionsarten: oder(f.aktionsarten, e.aktionsarten),
    begrenzungen: oder(f.begrenzungen, e.begrenzungen), kosten: oder(f.kosten, e.kosten), felder: { ...e.felder, ...f.felder },
  };
}

/** Ein anderer Zauber der Liste mit demselben Namen (0.6.19). */
export const gleicherName = (zauber: Regeleintrag[], name: string, vorlage?: string): Regeleintrag | undefined => {
  const klein = (t: string) => t.trim().toLocaleLowerCase("de");
  return klein(name) ? zauber.find((e) => e.liste === "zauber" && e.id !== vorlage && klein(e.name) === klein(name)) : undefined;
};
/** Was ihm für die Zauberliste fehlt. „Kein Element“ genügt dort nicht (0.6.19). */
export const fehltFuerListe = (f: Bogenfaehigkeit, finde: Nachschlagen): string[] => fehltNoch(f, "zauber", !!f.element && !!finde(f.element));

/** Was einem Zauber noch fehlt. Reichweite, Schaden, Dauer und Effekt dürfen leer bleiben. */
export function fehltNoch(f: Bogenfaehigkeit, art: Faehigkeitsart, elementGewaehlt: boolean): string[] {
  const aus: string[] = [];
  if (!f.name?.trim()) aus.push("Name");
  if (art !== "buff" && art !== "eigen" && !f.aktionsarten?.length) aus.push("Aktionsart");
  if (art === "zauber") {
    if (!f.begrenzungen?.length) aus.push("Begrenzung");
    if (!elementGewaehlt) aus.push("Element");
    if (f.kosten?.[0]?.menge === undefined) aus.push("Kosten");
  }
  return aus;
}

const INHALT = ["name", "text", "aktionsarten", "begrenzungen", "kosten", "element", "felder"] as const;
/** Der Zauber als Eintrag der Regeln. */
export function alsRegel(f: Bogenfaehigkeit, finde: Nachschlagen): Regeleintrag {
  const da = f.vorlage ? finde(f.vorlage) : undefined;
  const e: Regeleintrag = { ...(da ?? { id: neueKennung("zauber", (id) => !!finde(id)), liste: "zauber", name: "" }) };
  for (const k of INHALT) Object.assign(e, { [k]: f[k] });
  return { ...e, name: (f.name ?? "").trim() };
}
export const nurVerweis = (f: Bogenfaehigkeit, vorlage: string): Bogenfaehigkeit => ({ id: f.id, art: "zauber", vorlage });
/** Löst einen geteilten Zauber heraus: Ab jetzt gehört er nur diesem Charakter. */
export const nurHier = (f: Bogenfaehigkeit): Bogenfaehigkeit => Object.fromEntries(Object.entries(f).filter(([k]) => k !== "vorlage")) as Bogenfaehigkeit;

export function setzeFaehigkeit(b: Bogen, f: Bogenfaehigkeit): Bogen {
  const alle = b.faehigkeiten ?? [];
  return { ...b, faehigkeiten: alle.some((x) => x.id === f.id) ? alle.map((x) => (x.id === f.id ? f : x)) : [...alle, f] };
}
/** Merkt sich, mit welchem Element ein Zauber zuletzt gewirkt wurde (0.6.7). */
export function setzeGewirkt(b: Bogen, id: string, gewirkt: string): Bogen {
  const setze = <T extends { faehigkeiten?: Bogenfaehigkeit[] }>(x: T): T => (x.faehigkeiten?.some((f) => f.id === id) ? { ...x, faehigkeiten: x.faehigkeiten.map((f) => (f.id === id ? { ...f, gewirkt } : f)) } : x);
  return {
    ...setze(b),
    ...(b.begleiter ? { begleiter: b.begleiter.map(setze) } : {}),
    ...(b.gegenstaende ? { gegenstaende: b.gegenstaende.map(setze) } : {}),
    ...(b.seiten ? { seiten: b.seiten.map((s) => (s.stufen ? { ...s, stufen: s.stufen.map(setze) } : s)) } : {}),
  };
}
export const nimmFaehigkeit = (b: Bogen, id: string): Bogen => ({ ...b, faehigkeiten: (b.faehigkeiten ?? []).filter((f) => f.id !== id), verbraucht: (b.verbraucht ?? []).filter((v) => !v.id.startsWith(`${id}@`)) });

// ---------- Zweite Formen ----------

/** Wie oft er sich heute oder in diesem Kampf noch verwandeln kann (0.6.22). */
export const verwandlungen = (b: Bogen, s: Bogenstufe) =>
  (s.begrenzungen ?? []).filter((g) => g.je && g.je !== "beliebig").map((g) => {
    const id = `${s.id}@${g.je}`;
    return { id, je: g.je!, anzahl: g.anzahl ?? 1, benutzt: Number(b.verbraucht?.find((v) => v.id === id)?.anzahl ?? 0) };
  });
/** Verwandelt oder verwandelt zurück. Es gilt immer nur eine Form, und was sie
    an Leben gibt, geht mit ihr wieder, ohne ihn umzubringen (0.6.22). */
export function verwandle(b: Bogen, seite: string, id: string, leben: number | undefined): Bogen {
  const formen = b.seiten?.find((s) => s.id === seite)?.stufen ?? [];
  const neu = formen.find((s) => s.id === id);
  if (!neu) return b;
  const an = !neu.geschafft;
  let aus: Bogen = { ...b, seiten: b.seiten!.map((s) => (s.id !== seite ? s : { ...s, stufen: formen.map((x) => (x.id === id ? { ...x, geschafft: an } : an && x.geschafft ? { ...x, geschafft: false } : x)) })) };
  if (an) for (const g of verwandlungen(b, neu)) aus = setzeBenutzt(aus, g, g.benutzt + 1);
  const weg = formen.filter((x) => x.geschafft).reduce((n, x) => n + (x.leben_dazu ?? 0), 0);
  const dazu = an ? (neu.leben_dazu ?? 0) : 0;
  if (leben === undefined || (!weg && !dazu)) return aus;
  const danach = weg ? Math.max(Math.min(leben, 1), leben - weg) : leben;
  return setzeVorrat(aus, "leben", danach + dazu);
}

// ---------- Im Kampf ----------

/** Setzt, wie oft etwas eingesetzt ist. Bei null verschwindet die Zeile. */
export function setzeBenutzt(b: Bogen, grenze: Kampfaktion["grenzen"][number], anzahl: number): Bogen {
  const rest = (b.verbraucht ?? []).filter((v) => v.id !== grenze.id);
  const n = Math.max(0, Math.min(anzahl, grenze.anzahl));
  return { ...b, verbraucht: n ? [...rest, { id: grenze.id, faehigkeit: grenze.id.slice(0, grenze.id.lastIndexOf("@")), je: grenze.je, anzahl: n }] : rest };
}
/** So heißen die Fähigkeitspunkte eines Begleiters als Vorrat (0.6.7). */
export const PUNKTE = "begleiter:";
export function setzeVorrat(b: Bogen, id: string, aktuell: number): Bogen {
  if (id.startsWith(PUNKTE)) return { ...b, begleiter: (b.begleiter ?? []).map((x) => (x.id === id.slice(PUNKTE.length) ? { ...x, punkte: aktuell } : x)) };
  const alle = b.vorraete ?? [];
  return { ...b, vorraete: alle.some((v) => v.id === id) ? alle.map((v) => (v.id === id ? { ...v, aktuell } : v)) : [...alle, { id, aktuell }] };
}
type Fuellstand = Pick<Stand, "id" | "aktuell" | "hoechstens">;
/** So viel lässt sich von einem Vorrat in den anderen verschieben (0.6.21). */
export const umfuellbar = (von: Fuellstand, nach: Fuellstand) => Math.max(0, Math.min(von.aktuell, nach.hoechstens - nach.aktuell));
/** Verschiebt einen Betrag. Die Summe bleibt gleich, keiner läuft über oder unter null. */
export function fuelleUm(b: Bogen, von: Fuellstand, nach: Fuellstand, betrag: number): Bogen {
  const n = Math.min(Math.max(0, Math.trunc(betrag)), umfuellbar(von, nach));
  return n ? setzeVorrat(setzeVorrat(b, von.id, von.aktuell - n), nach.id, nach.aktuell + n) : b;
}
type Stand = { id: string; aktuell: number; hoechstens: number; schlaf: number; voll?: number };
/** Womit bezahlt wird: Fehlt ein Vorrat, springt eins zu eins ein, was die
    Regeln bei ihm als `bezug` nennen, etwa Leben für Mana (0.6.4). `offen` ist,
    was auch dann noch fehlt. Schildpunkte zahlen nie mit, und wer von einem
    Vorrat höchstens 0 haben kann, bekommt keinen Ersatz. */
export function bezahlung(a: Pick<Kampfaktion, "kosten">, staende: Stand[], finde: Nachschlagen) {
  const da = new Map(staende.map((s) => [s.id, s.aktuell]));
  const teile: { vorrat: string; name: string; menge: number; ersatz: boolean }[] = [];
  let offen = 0;
  for (const k of a.kosten.filter((x) => x.menge)) {
    const statt = (staende.find((s) => s.id === k.vorrat)?.hoechstens ?? 0) > 0 ? finde(k.vorrat)?.bezug?.[0] : undefined;
    const hat = Math.max(0, da.get(k.vorrat) ?? 0);
    const fehlt = Math.max(0, k.menge - hat);
    if (!fehlt || !statt || !da.has(statt)) {
      teile.push({ vorrat: k.vorrat, name: k.name, menge: k.menge, ersatz: false });
      da.set(k.vorrat, hat - k.menge);
      offen += fehlt;
      continue;
    }
    if (hat) teile.push({ vorrat: k.vorrat, name: k.name, menge: hat, ersatz: false });
    teile.push({ vorrat: statt, name: finde(statt)?.name ?? statt, menge: fehlt, ersatz: true });
    da.set(k.vorrat, 0);
    da.set(statt, (da.get(statt) ?? 0) - fehlt);
    offen += Math.max(0, -(da.get(statt) ?? 0));
  }
  const ersatz = teile.filter((t) => t.ersatz);
  return { teile, offen, ersatz: ersatz.length > 0, /** Der Ersatz fiele auf null oder darunter. */ leer: ersatz.some((t) => (da.get(t.vorrat) ?? 0) <= 0) };
}
/** Zieht die Kosten ab und hakt je Begrenzung einmal ab. */
export function setzeEin(b: Bogen, a: Kampfaktion, staende: Stand[], finde: Nachschlagen = () => undefined): Bogen {
  const weg = new Map<string, number>();
  for (const t of bezahlung(a, staende, finde).teile) weg.set(t.vorrat, (weg.get(t.vorrat) ?? 0) + t.menge);
  let aus = b;
  for (const [id, menge] of weg) {
    const s = staende.find((x) => x.id === id);
    if (s) aus = setzeVorrat(aus, id, Math.max(0, s.aktuell - menge));
  }
  for (const g of a.grenzen) aus = setzeBenutzt(aus, g, g.benutzt + 1);
  return aus;
}
const ohne = (b: Bogen, je: string[]): Bogen => ({ ...b, verbraucht: (b.verbraucht ?? []).filter((v) => !je.includes(v.je ?? v.id.slice(v.id.lastIndexOf("@") + 1))) });
/** Schildpunkte verfallen am Kampfende und beim Schlaf (0.6.4). */
const ohneSchild = (b: Bogen) => (b.vorraete?.some((v) => v.id === "kampf:schild" && v.aktuell) ? setzeVorrat(b, "kampf:schild", 0) : b);
// ---------- Runden und laufende Effekte (0.6.11) ----------
// Beides steht bei den Vorräten, damit es wie jeder Zähler zwischen den
// Geräten reist. Die App zählt nur mit, an den Werten ändert ein Effekt nichts.

export const RUNDE = "kampf:runde";
const EFFEKT = "effekt:";
const stand = (v: { aktuell?: Bruch } | undefined) => (v?.aktuell === undefined || v.aktuell === null ? 0 : Math.round(wertVonBruch(v.aktuell)));
/** In welcher Runde der Kampf ist. 0 heißt: Es wird nicht mitgezählt. */
export const rundeVon = (b: Bogen) => stand(b.vorraete?.find((v) => v.id === RUNDE));
export interface Laufend {
  id: string;
  name: string;
  /** Runden, die er noch wirkt. 0 heißt: abgelaufen. */
  rest: number;
}
export const laufende = (b: Bogen): Laufend[] => (b.vorraete ?? []).filter((v) => v.id.startsWith(EFFEKT)).map((v) => ({ id: v.id, name: v.name ?? "Effekt", rest: stand(v) }));
const mitEffekten = (b: Bogen, um: number): Bogen => ({ ...b, vorraete: (b.vorraete ?? []).map((v) => (v.id.startsWith(EFFEKT) ? { ...v, aktuell: Math.max(0, stand(v) + um) } : v)) });
/** Die nächste Runde: Was „pro Runde“ gilt, ist wieder frei, jeder Effekt hat eine Runde weniger. */
export const naechsteRunde = (b: Bogen): Bogen => setzeVorrat(mitEffekten(ohne(b, ["runde"]), rundeVon(b) ? -1 : 0), RUNDE, rundeVon(b) + 1);
/** Eine Runde zurück, falls man sich verzählt hat. Haken kommen dabei nicht wieder. */
export const vorigeRunde = (b: Bogen): Bogen => (rundeVon(b) > 1 ? setzeVorrat(mitEffekten(b, 1), RUNDE, rundeVon(b) - 1) : b);
export const merkeEffekt = (b: Bogen, name: string, runden: number, id = Array.from(crypto.getRandomValues(new Uint8Array(6)), (x) => (x % 36).toString(36)).join("")): Bogen => ({ ...b, vorraete: [...(b.vorraete ?? []), { id: EFFEKT + id, name: name.trim().slice(0, 80), aktuell: Math.max(0, Math.round(runden)) }] });
export const setzeEffekt = (b: Bogen, id: string, rest: number): Bogen => ({ ...b, vorraete: (b.vorraete ?? []).map((v) => (v.id === id ? { ...v, aktuell: Math.max(0, Math.round(rest)) } : v)) });
export const nimmEffekt = (b: Bogen, id: string): Bogen => ({ ...b, vorraete: (b.vorraete ?? []).filter((v) => v.id !== id) });
/** Nennt der Text genau eine Dauer in Runden, ist sie das. Sonst `null`: Dann rät die App nicht. */
export function rundenAus(a: { text?: string; felder?: Record<string, string> }): number | null {
  const zahlen = new Set([...`${a.felder?.Dauer ?? ""} ${a.text ?? ""}`.matchAll(/(\d+)\s*(?:R\b|Runden?\b)/g)].map((m) => Number(m[1])));
  return zahlen.size === 1 ? [...zahlen][0] : null;
}
/** Aus welchem Vorrat ein Zauber ohne feste Kosten vermutlich zahlt, nach seinem Text. */
export const freierVorrat = (a: { text?: string }, staende: { id: string; name: string; hoechstens: number }[]) =>
  staende.filter((s) => s.hoechstens > 0).find((s) => new RegExp(`Kosten:[^\\n]*${s.name}`, "i").test(a.text ?? ""))?.id ?? staende.find((s) => s.id === "mana" && s.hoechstens > 0)?.id ?? staende.find((s) => s.hoechstens > 0)?.id ?? "";

/** Verwandelt aus jeder Form zurück, genau wie von Hand (0.6.25). */
function ohneForm(b: Bogen, leben: number | undefined): Bogen {
  let aus = b;
  for (const s of b.seiten ?? []) {
    const form = s.art === "form" && s.stufen?.find((x) => x.geschafft);
    if (!form) continue;
    const davor = aus;
    aus = verwandle(aus, s.id, form.id, leben);
    // Bei einer zweiten Form zählt, was die erste vom Leben übrig ließ.
    if (leben !== undefined && aus.vorraete !== davor.vorraete) leben = Number(aus.vorraete?.find((v) => v.id === "leben")?.aktuell ?? leben);
  }
  return aus;
}
/** Alles „pro Kampf“ ist wieder frei, was „pro Tag“ gilt, bleibt. Runde, laufende Effekte und Verwandlungen enden mit dem Kampf (0.6.11, 0.6.25). */
export const beendeKampf = (b: Bogen, leben?: number): Bogen => {
  const aus = setzeVorrat(ohneSchild(ohne(ohneForm(b, leben), ["kampf", "runde", "gegner"])), "kampf:zaehler", 0);
  return { ...aus, vorraete: aus.vorraete!.filter((v) => v.id !== RUNDE && !v.id.startsWith(EFFEKT)) };
};
/** Alles „pro Tag“ ist wieder frei, dazu kommt, was Schlaf zurückbringt. */
export const schlafe = (b: Bogen, staende: Stand[]): Bogen =>
  staende.reduce((x, s) => (s.voll ? setzeVorrat(x, s.id, s.voll) : s.schlaf > 0 && s.aktuell < s.hoechstens ? setzeVorrat(x, s.id, Math.min(s.hoechstens, s.aktuell + s.schlaf)) : x), ohneSchild(ohne(b, ["tag"])));

/** Unter diesem Namen steht am Zauber, was die Regeln beim Element offenlassen, etwa welche Sondermagie (0.6.4). */
export const ELEMENTTEXT = "Elementname";
export function elementwort(f: { element?: string; felder?: Record<string, string> }, finde: Nachschlagen): string {
  if (!f.element) return "";
  const eigen = f.felder?.[ELEMENTTEXT]?.trim();
  return `${finde(f.element)?.name ?? f.element}${eigen ? ` (${eigen})` : ""}`;
}
