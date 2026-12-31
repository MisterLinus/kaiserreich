// Regeln als Text: wie ein Eintrag des Regelwerks zu lesen ist (0.6.1). Was
// die Zahlen bedeuten, rechnet der Kern aus (kern/src/rechner.rs).
import type { Bruch, Regeleintrag, Regelentwurf, Regelglied, Regelwirkung } from "./kern";

/** Womit sich nur auf diesen Listen etwas anfangen lässt. */
const MIT = {
  formel: ["wert", "zahl", "waffe", "schild", "muenze"],
  deckel: ["wert", "zahl"],
  tabelle: ["zahl"],
  wirkungen: ["volk", "klasse", "unterklasse", "kombination", "herkunft", "eigenschaft", "skill", "stufe", "waffe", "ruestung", "schild", "kampfkunst", "faehigkeit"],
  aktionen: ["kampfkunst", "kampftechnik", "zauber", "faehigkeit"],
  element: ["zauber", "kampfkunst"],
} as const;
export type Formularteil = keyof typeof MIT | "bezug";

/** Wozu ein Eintrag gehören kann, je Liste. */
export const BEZUG: Record<string, { titel: string; listen: string[]; hoechstens?: number }> = {
  probe: { titel: "Gewürfelt wird auf", listen: ["grundwert"], hoechstens: 3 },
  unterklasse: { titel: "Klasse", listen: ["klasse"], hoechstens: 1 },
  kombination: { titel: "Die zwei Klassen", listen: ["klasse"], hoechstens: 2 },
  kampfkunst: { titel: "Gehört zu", listen: ["volk", "klasse", "unterklasse"] },
  kampftechnik: { titel: "Gehört zu", listen: ["waffe", "schild"] },
  faehigkeit: { titel: "Gehört zu", listen: ["volk", "klasse", "unterklasse", "kombination"] },
  sammelseite: { titel: "Darauf stehen", listen: ["regel"] },
};

export function hatTeil(e: Regeleintrag, teil: Formularteil): boolean {
  if (teil === "bezug") return e.liste in BEZUG || !!e.bezug?.length;
  const da: Record<keyof typeof MIT, boolean> = {
    formel: !!e.formel?.length,
    deckel: e.deckel !== undefined && e.deckel !== null,
    tabelle: !!e.tabelle?.length,
    wirkungen: !!e.wirkungen?.length,
    aktionen: !!(e.aktionsarten?.length || e.begrenzungen?.length || e.kosten?.length),
    element: !!e.element,
  };
  return da[teil] || (MIT[teil] as readonly string[]).includes(e.liste);
}

export const AKTIONSARTEN = [
  { wert: "haupt", anzeige: "Hauptaktion" },
  { wert: "neben", anzeige: "Nebenaktion" },
  { wert: "schnell", anzeige: "Schnelle Aktion" },
  { wert: "reaktiv", anzeige: "Reaktivaktion" },
];
export const BEGRENZT = [
  { wert: "kampf", anzeige: "pro Kampf" },
  { wert: "tag", anzeige: "pro Tag" },
  { wert: "runde", anzeige: "pro Runde" },
  { wert: "gegner", anzeige: "pro Gegner" },
  { wert: "beliebig", anzeige: "beliebig oft" },
];
export const WIRKUNGSARTEN = [
  { wert: "plus", anzeige: "plus oder minus" },
  { wert: "mal", anzeige: "malnehmen mit" },
  { wert: "setzt", anzeige: "setzen auf" },
  { wert: "mindestens", anzeige: "mindestens" },
  { wert: "fest", anzeige: "immer genau" },
  { wert: "formel", anzeige: "eigene Formel" },
  { wert: "statt", anzeige: "Wert austauschen" },
  { wert: "vorteil", anzeige: "Vorteil" },
  { wert: "nachteil", anzeige: "Nachteil" },
  { wert: "hat", anzeige: "Merkmal" },
];
export const WAHLEN: Record<string, string> = {
  vorteil: "Vorteil auf eine Probe nach Wahl",
  grundwert: "Grundwert nach Wahl",
  grundwert_minus: "Abzug bei einem Grundwert nach Wahl",
  kampfwert: "Kampfwert nach Wahl",
  punkte: "Punkte in einer Probengruppe nach Wahl",
  grundwertvorteil: "Vorteil auf einen Grundwert nach Wahl",
  skill: "Skill nach Wahl",
  geuebt: "Geübte Waffe nach Wahl",
  kampfkunst: "Kampfkunst nach Wahl",
  buff: "Eigener Buff",
  element: "Eigenes Element",
  kampfkunsttausch: "Eine Kampfkunst austauschen",
  skilltausch: "Einen Skill austauschen",
};

const anzeige = (liste: { wert: string; anzeige: string }[], wert: string) => liste.find((x) => x.wert === wert)?.anzeige ?? wert;
export const aktionsart = (a: string) => anzeige(AKTIONSARTEN, a);
/** Ob ein Eintrag zu einer der gewählten Aktionsarten gehört. Ohne Auswahl passt alles (0.6.11). */
export const hatAktionsart = (e: { aktionsarten?: string[] }, gewaehlt: string[]) => !gewaehlt.length || gewaehlt.some((a) => e.aktionsarten?.includes(a));
export const begrenzt = (b: { je?: string; anzahl?: number }) => (b.je === "beliebig" ? "beliebig oft" : `${b.anzahl ?? 0}× ${anzeige(BEGRENZT, b.je ?? "")}`);

function zaehler(b: Bruch | undefined): [number, number] {
  if (typeof b === "number") return [b, 1];
  const [o, u] = (b ?? "0").split("/").map(Number);
  return [o, u ?? 1];
}

/** „0,8“, und was sich so nicht genau schreiben lässt, als „1/3“. */
export function zahl(b: Bruch | undefined): string {
  const [o, u] = zaehler(b);
  const wert = o / u;
  const kurz = Math.round(wert * 10000) / 10000;
  if (u !== 1 && Math.abs(kurz * u - o) > 1e-9) return `${o}/${u}`;
  return String(kurz).replace(".", ",").replace("-", "−");
}
/** Als gewöhnliche Zahl, zum Vergleichen und Zählen. */
export function wertVonBruch(b: Bruch | undefined): number {
  const [o, u] = zaehler(b);
  return o / u;
}
const mitVorzeichen = (b: Bruch | undefined) => (zaehler(b)[0] >= 0 ? `+${zahl(b)}` : zahl(b));

/** Liest eine getippte Zahl. `null`, wenn es keine ist. */
export function liesZahl(text: string): Bruch | null {
  const t = text.trim().replace("−", "-").replace(",", ".");
  let [o, u] = [0, 1];
  const bruch = /^(-?\d{1,9})\s*\/\s*(\d{1,9})$/.exec(t);
  const dezimal = /^([+-]?)(\d{1,7})(?:\.(\d{1,4}))?$/.exec(t);
  if (bruch) [o, u] = [Number(bruch[1]), Number(bruch[2])];
  else if (dezimal) {
    const nach = dezimal[3] ?? "";
    u = 10 ** nach.length;
    o = Number(dezimal[2] + nach) * (dezimal[1] === "-" ? -1 : 1);
  } else return null;
  if (u === 0) return null;
  const ggt = (a: number, b: number): number => (b ? ggt(b, a % b) : Math.abs(a) || 1);
  const g = ggt(o, u);
  // „-0“ gibt es nicht.
  return u / g === 1 ? o / g + 0 : `${o / g}/${u / g}`;
}

/** Steht dieses Feld an einem Element, wählt man es bei jedem Wirken neu (0.6.7). */
export const BEIM_WIRKEN = "Beim Wirken wählen";

export type Nachschlagen = (id: string) => Regeleintrag | undefined;

const ANZAHLWORT: Record<string, string> = { skill: "Skills", eigenschaft: "Eigenschaften", kampfkunst: "Kampfkünste", geuebt: "geübten Waffen" };
/** Der Name zu einer Kennung. */
export function nameVon(id: string | undefined, finde: Nachschlagen): string {
  if (!id) return "";
  if (id === "level") return "Level";
  if (id === "level_seit") return "Level seit dem Erhalt";
  if (id.startsWith("anzahl:")) return `Anzahl der ${ANZAHLWORT[id.slice("anzahl:".length)] ?? gross(id.slice("anzahl:".length))}`;
  // In einer Formel zählen von einer Probe die verteilten Punkte.
  if (id.startsWith("probe:")) return `Punkte in ${nameVon(id.slice("probe:".length), finde)}`;
  return finde(id)?.name ?? `„${id}“ (fehlt)`;
}
const gross = (t: string) => t.charAt(0).toLocaleUpperCase("de") + t.slice(1);
export const gruppenname = (g: string | undefined, finde: Nachschlagen) => (g ? (finde(g)?.name ?? gross(g)) : "");

export function zielname(ziel: string | undefined, finde: Nachschlagen): string {
  const [vor, rest] = (ziel ?? "").includes(":") ? [ziel!.slice(0, ziel!.indexOf(":")), ziel!.slice(ziel!.indexOf(":") + 1)] : ["", ziel ?? ""];
  if (vor === "gruppe") return `alle aus „${gruppenname(rest, finde)}“`;
  if (vor === "deckel" && rest === "wahl:grundwert") return "Höchstwert des Grundwerts, der auf diesem Level gewählt wird";
  if (vor === "deckel") return `Höchstwert von ${nameVon(rest, finde)}`;
  if (vor === "punkte") return `Punkte für ${nameVon(rest, finde)}`;
  if (vor === "bonus") return `Sonderzuwachs ${nameVon(rest, finde)}`;
  if (vor === "merkmal") return rest;
  if (vor === "wahl") return WAHLEN[rest] ?? rest;
  if (vor === "geuebt") return `Geübt mit ${nameVon(rest, finde)}`;
  if (vor === "wurf") return `${nameVon(rest, finde)} bei jedem Aufstieg`;
  if (vor === "kampf") return rest === "schild" ? "Schildpunkte" : rest === "bonusschaden" ? "Bonusschaden" : rest;
  if (vor === "gibt" || vor === "bringt") return `„${nameVon(rest, finde)}“`;
  if (vor === "kosten") return `Kosten an ${nameVon(rest, finde)}`;
  if (vor === "aktionsart") return `„${nameVon(rest, finde)}“`;
  if (vor === "waffe") return "Attacke mit einer Waffe";
  return nameVon(rest, finde);
}

export const formelsatz = (formel: Regelglied[] | undefined, finde: Nachschlagen) =>
  (formel ?? [])
    .map((g, i) => {
      const [o] = zaehler(g.faktor);
      const betrag = zahl(g.faktor).replace(/^−/, "");
      const teil = !g.von ? betrag : betrag === "1" ? nameVon(g.von, finde) : `${betrag} × ${nameVon(g.von, finde)}`;
      return i === 0 ? (o < 0 ? `−${teil}` : teil) : `${o < 0 ? "−" : "+"} ${teil}`;
    })
    .join(" ");

/** Eine Wirkung als Satz, etwa „Ab Level 5: Wuchs +2“. */
export function wirkungssatz(w: Regelwirkung, finde: Nachschlagen): string {
  const ziel = zielname(w.ziel, finde);
  const wuerfel = /^w(\d+)$/.exec(w.je ?? "");
  if (wuerfel) return `${gross(w.ab_level ? `ab Level ${w.ab_level}: ` : "")}${ziel} +${zahl(w.wert)}W${wuerfel[1]}`;
  const je = w.je ? ` × ${nameVon(w.je, finde)}` : "";
  const was: Record<string, () => string> = {
    plus: () => `${ziel} ${mitVorzeichen(w.wert)}${je}`,
    mal: () => `${ziel} mal ${zahl(w.wert)}`,
    setzt: () => `${ziel} ${zahl(w.wert)}${je}`,
    mindestens: () => `${ziel} mindestens ${zahl(w.wert)}`,
    fest: () => `${ziel} immer ${zahl(w.wert)}`,
    formel: () => `${ziel} = ${formelsatz(w.glieder, finde)}`,
    statt: () => (w.ziel?.startsWith("aktionsart:") ? `${ziel} als ${aktionsart(w.je ?? "")} statt ${aktionsart(w.statt ?? "")}` : `${ziel}: ${nameVon(w.je, finde)} statt ${nameVon(w.statt, finde)}`),
    vorteil: () => `${zaehler(w.wert)[0] > 1 ? "Doppelter Vorteil" : "Vorteil"} auf ${ziel}`,
    nachteil: () => `Nachteil auf ${ziel}`,
    hat: () => ziel,
  };
  const ab = [w.ab_level ? `Ab Level ${w.ab_level}` : "", w.ab_level_neben !== undefined && w.ab_level_neben !== null ? `als Nebenklasse ab Level ${w.ab_level_neben}` : ""].filter(Boolean).join(", ");
  const wenn: Record<string, string> = { eigenes_element: "beim eigenen Element", anderes_element: "bei jedem anderen Element" };
  const satz = (was[w.art ?? ""] ?? (() => `${ziel} (${w.art})`))() + (w.wenn ? ` ${wenn[w.wenn] ?? `(${w.wenn})`}` : "");
  const nur = w.nur?.length ? `${satz} (nur ${w.nur.map((g) => gruppenname(g, finde)).join(" oder ")})` : satz;
  return ab ? `${gross(ab)}: ${nur}` : nur;
}

/** Eine Voraussetzung, wie man sie liest (0.6.2). */
export function bedingungssatz(b: string, finde: Nachschlagen): string {
  if (b.startsWith("merkmal:")) return `„${b.slice("merkmal:".length)}“`;
  const feld = /^feld:([^=]+)=(.+)$/.exec(b);
  if (feld) return `${feld[1]} „${feld[2]}“`;
  const wert = /^(.+)>=(.+)$/.exec(b);
  if (wert) return `mindestens ${wert[2].trim()} ${nameVon(wert[1], finde)}`;
  if (b.startsWith("liste:")) return `alles aus „${gross(b.slice("liste:".length))}“`;
  return `„${nameVon(b, finde)}“`;
}
export const brauchtsatz = (e: Regeleintrag, finde: Nachschlagen) => (e.braucht?.length ? `Braucht ${e.braucht.map((b) => bedingungssatz(b, finde)).join(" oder ")}.` : "");
export const ausschlusssatz = (e: Regeleintrag, finde: Nachschlagen) => (e.schliesst_aus?.length ? `Schließt aus: ${e.schliesst_aus.map((b) => bedingungssatz(b, finde)).join(", ")}.` : "");

const klein = (t: string) => t.toLocaleLowerCase("de");
/** So viel muss die Regeldatei können, damit in dieser App nichts fehlt. Sie
    selbst sagt es im Eintrag `regelstand` (0.6.4). */
export const REGELSTAND = 6;
export const regelnVeraltet = (eintraege: Regeleintrag[]) => eintraege.length > 0 && Number(eintraege.find((e) => e.id === "regelstand")?.formel?.[0]?.faktor ?? 0) < REGELSTAND;

/** Die Farbe eines Eintrags: die seiner ersten Aktionsart (0.6.5). */
export const ton = (e: { aktionsarten?: string[] }) => (AKTIONSARTEN.some((a) => a.wert === e.aktionsarten?.[0]) ? e.aktionsarten![0] : undefined);
/** Eine Zeile, die sagt, worum es geht: bei Zaubern mit Kosten und Element (0.6.5). */
export function kurzzeile(e: Regeleintrag, finde: Nachschlagen): string {
  if (e.liste === "kombination") return [(e.bezug ?? []).map((id) => nameVon(id, finde)).join(" + "), e.text || Object.entries(e.felder ?? {}).map(([k, w]) => `${k}: ${w}`).join(" · ")].filter(Boolean).join(" · ");
  if (e.liste === "volk" || e.liste === "klasse" || e.liste === "unterklasse") return e.text || Object.entries(e.felder ?? {}).map(([k, w]) => `${k}: ${w}`).join(" · ");
  const vorn = [
    ...(e.aktionsarten ?? []).map(aktionsart),
    e.element ? nameVon(e.element, finde) : "",
    ...(e.kosten ?? []).map((k) => `${zahl(k.menge)} ${nameVon(k.vorrat, finde)}`),
    ...(e.liste === "kampftechnik" ? (e.bezug ?? []).map((id) => nameVon(id, finde)) : []),
  ].filter(Boolean).join(" · ");
  const text = e.text || (e.formel?.length ? formelsatz(e.formel, finde) : "") || Object.entries(e.felder ?? {}).filter(([k]) => !INTERN.has(k)).map(([k, w]) => `${k}: ${w}`).join(" · ");
  return [vorn, text].filter(Boolean).join(" · ");
}
/** Felder, die nur sagen, wie etwas aussieht. */
export const INTERN = new Set(["Farbe", "Farben", "Stichworte", "Kennzeichnung"]);

const BEDINGT: Record<string, string> = { schild: "Mit angelegtem Schild", kampfbeginn: "Zu Beginn eines Kampfes", kampf: "Im Kampf, nur als Hinweis" };
const SCHUTZWORT: Record<string, string> = { resistenz: "Resistenz gegen", immunitaet: "Immunität gegen", schwaeche: "Schwäche gegen" };
/** Alles, was die App für einen Eintrag rechnet, als Sätze (0.6.21). */
export const rechensaetze = (e: Regeleintrag, finde: Nachschlagen): string[] => [
  ...(e.wirkungen ?? []).map((w) => wirkungssatz(w, finde)),
  ...(e.bedingt ?? []).flatMap((b) => (b.wirkungen ?? []).map((w) => [BEDINGT[b.bei ?? ""], wirkungssatz(w, finde)].filter(Boolean).join(": "))),
  ...(e.schutz ?? []).map((s) => {
    const ab = [s.ab_level ? `Ab Level ${s.ab_level}` : "", s.ab_level_neben != null ? `als Nebenklasse ab Level ${s.ab_level_neben}` : "", BEDINGT[s.bei ?? ""] ?? ""].filter(Boolean).join(", ");
    return `${ab ? `${gross(ab)}: ` : ""}${SCHUTZWORT[s.art ?? ""] ?? s.art} ${s.auswahl?.length ? `${(s.anzahl ?? 0) > 1 ? s.anzahl : "eines"} davon, zum Aussuchen: ${s.auswahl.join(", ")}` : s.name}${s.text ? ` (${s.text})` : ""}`;
  }),
];

export type Kennzeichnung = "rechnet die App" | "selbst eintragen" | "gilt am Tisch";
/** Wer sich bei einem Skill um die Wirkung kümmert (0.6.19). „rechnet die App“
    steht nur da, wo die Regeln wirklich etwas rechnen. Das andere sagt das Feld
    „Kennzeichnung“ des Eintrags. `null`: Die Regeln sagen es nicht. */
export function kennzeichnung(e: Regeleintrag | undefined): Kennzeichnung | null {
  if (e?.liste !== "skill") return null;
  const steht = e.felder?.Kennzeichnung?.trim().toLocaleLowerCase("de");
  if (steht === "selbst eintragen") return "selbst eintragen";
  if (e.wirkungen?.length || e.bedingt?.length || e.schutz?.length) return "rechnet die App";
  if (steht === "gilt am tisch") return "gilt am Tisch";
  return e.offen?.length ? "selbst eintragen" : null;
}

/** Dasselbe für eine einzelne Angabe eines Volks oder einer Klasse, etwa „Ab Level 5“ (0.6.21). */
export const feldzeichen = (e: Regeleintrag, feld: string): string | undefined => e.kennzeichen?.[feld];

/** Wie das Regelbuch auf seiner ersten Seite geordnet ist (0.6.5). */
export const KAPITEL: [string, string[]][] = [
  ["Charakter erschaffen", ["ablauf", "volk", "klasse", "kombination", "herkunft", "eigenschaft", "skill"]],
  ["Was ein Charakter kann", ["kampfkunst", "kampftechnik", "zauber", "faehigkeit", "element"]],
  ["Ausrüstung", ["waffe", "ruestung", "schild", "muenze"]],
  ["Werte und Berechnungen", ["grundwert", "wert", "vorrat", "probe", "zahl", "stufe"]],
];
const nackt = (t: string) => klein(t).replace(/\s*\([^)]*\)/g, "").trim();
const ENDUNG = /^(?:n|en|nen|e|er|s)$/;
const mehrzahl = (a: string, b: string) => (b.startsWith(a) && ENDUNG.test(b.slice(a.length))) || (/[^e]e$/.test(a) && b === `${a.slice(0, -1)}en`);
/** Wie gut ein Artikel zu einem Namen passt: genau, ähnlich (Einzahl und
    Mehrzahl, ein Zusatz in Klammern) oder nur als letzter Teil (0.6.6). */
export function namensnaehe(name: string, titel: string): "genau" | "aehnlich" | "teil" | null {
  if (klein(name).trim() === klein(titel).trim()) return "genau";
  const [a, b] = [nackt(name), nackt(titel)];
  if (!a || !b) return null;
  if (a === b || mehrzahl(a, b) || mehrzahl(b, a)) return "aehnlich";
  for (let i = 1; i <= a.length - 4; i++) {
    const rest = a.slice(i);
    if (rest === b || mehrzahl(rest, b)) return "teil";
  }
  return null;
}

/** Was in der Leiste steht (0.6.5). Unterklassen stehen bei ihrer Klasse. */
export const LEISTENLISTEN = [["volk", "Völker"], ["klasse", "Klassen & Unterklassen"], ["kombination", "Klassenkombinationen"], ["skill", "Skills"], ["kampfkunst", "Kampfkünste"], ["zauber", "Zauber"], ["kampftechnik", "Kampftechniken"]] as const;
/** Welche Einträge unter einer Liste stehen. */
export const gehoertIn = (e: Regeleintrag, liste: string) => e.liste === liste || (liste === "klasse" && e.liste === "unterklasse");

/** Alles, wonach man einen Eintrag findet. */
export const suchtext = (e: Regeleintrag) =>
  klein([e.name, ...(e.andere_namen ?? []), e.gruppe, e.text, e.erklaerung, ...Object.entries(e.felder ?? {}).flat(), ...(e.offen ?? [])].filter(Boolean).join(" "));
const alleWoerter = (text: string, wort: string) => klein(wort).split(/\s+/).filter(Boolean).every((w) => text.includes(w));
export const passt = (e: Regeleintrag, wort: string) => alleWoerter(suchtext(e), wort);
/** Die Treffer einer Suche. Eine Kombination findet man auch über ihre Klassen;
    trifft der Name einer Klasse, stört kein Zufallsfund im Text (0.6.6). */
export function sucheRegeln(eintraege: Regeleintrag[], wort: string, finde: Nachschlagen): Regeleintrag[] {
  if (!wort.trim()) return eintraege;
  const nachNamen = new Set(eintraege.filter((e) => e.liste === "kombination" && alleWoerter(klein([e.name, ...(e.bezug ?? []).map((id) => nameVon(id, finde))].join(" ")), wort)).map((e) => e.id));
  return eintraege.filter((e) => (e.liste === "kombination" && nachNamen.size ? nachNamen.has(e.id) : passt(e, wort)));
}
/** Eine Kampfkunst, die jeder lernen kann: Sie gehört zu keinem Volk und keiner Klasse (0.6.6). Ebenso eine Kampftechnik, die an keiner Waffe hängt (0.6.11). */
export const istGenerisch = (e: Regeleintrag) => (e.liste === "kampfkunst" && !e.bezug?.length && !e.felder?.Volk) || (e.liste === "kampftechnik" && !e.bezug?.length);

/** Die Regeln mit dem Entwurf darüber. */
export function mitEntwurf(eintraege: Regeleintrag[], entwurf: Regelentwurf): Regeleintrag[] {
  const neu = new Map(entwurf.eintraege.map((e) => [e.id, e]));
  const weg = new Set(entwurf.entfernt);
  const aus = eintraege.filter((e) => !weg.has(e.id)).map((e) => neu.get(e.id) ?? e);
  const da = new Set(eintraege.map((e) => e.id));
  return [...aus, ...entwurf.eintraege.filter((e) => !da.has(e.id))];
}

/** Eine neue, feste Kennung. Der Name darf sich danach ändern. */
export function neueKennung(liste: string, belegt: (id: string) => boolean): string {
  for (;;) {
    const id = `${liste}-${Array.from(crypto.getRandomValues(new Uint8Array(5)), (b) => b.toString(36).padStart(2, "0")).join("")}`;
    if (!belegt(id)) return id;
  }
}

/** Leere Angaben weg, damit ein unveränderter Eintrag auch so bleibt. */
export function entruempelt(e: Regeleintrag): Regeleintrag {
  const leer = (w: unknown) => w === undefined || w === null || w === "" || w === false || (Array.isArray(w) && w.length === 0) || (typeof w === "object" && w !== null && !Array.isArray(w) && Object.keys(w).length === 0);
  return Object.fromEntries(Object.entries(e).filter(([k, w]) => k === "id" || k === "liste" || k === "name" || !leer(w))) as unknown as Regeleintrag;
}
