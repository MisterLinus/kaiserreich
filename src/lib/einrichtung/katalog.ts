// Der Schrittkatalog des Einrichtungsassistenten (Schritt 15) und alles, was
// sich daraus ohne App rechnen lässt: welche Schritte eine Stufe zeigt, in
// welcher Reihenfolge, was sie empfehlen und was nach einem Update neu ist.
//
// Ein neuer Schritt ist ein neuer Eintrag in `katalog.json`, nichts sonst.
// Kennungen werden nie umbenannt; muss ein Schritt umziehen, steht unter
// „umzuege“ die alte Kennung mit der neuen, damit Anpassungen mitwandern.
import type { Einrichtungsanpassung, Einrichtungsfortschritt } from "../kern";
import roh from "./katalog.json";

export type Stufe = "klein" | "gross" | "voll";
export type Rolle = "admin" | "spieler";
export const STUFEN: Stufe[] = ["klein", "gross", "voll"];
/** So viele Haken hat eine Spalte der Anpassung. */
export const HAKEN = 5;

export interface Wahl {
  wert: unknown;
  anzeige: string;
}

export interface Empfehlungsvorgabe {
  /** text: nur eine Begründung; schalter, wahl, werte: ein Wert, den die App setzen kann. */
  art: "text" | "schalter" | "wahl" | "werte";
  wert?: unknown;
  anzeige?: string;
  warum: string;
  optionen?: Wahl[];
}

export interface Eintrag {
  kennung: string;
  titel: string;
  text: string;
  gruppe: string;
  rang: number;
  /** In welcher Stufe der Schritt ab Werk steht, je Rolle. Fehlt die Rolle, gibt es ihn für sie nicht. */
  stufe: Partial<Record<Rolle, Stufe>>;
  /** Pflicht: immer dabei, nicht zu überspringen, Klein-Haken fest. */
  pflicht?: boolean;
  karte: string;
  sekunden: number;
  seit: string;
  bedingung?: "server" | "bereich";
  /** Welche Einstellungen der Schritt einstellt (für den Wächter-Test im Kern). */
  deckt: string[];
  empfehlung: Empfehlungsvorgabe | null;
}

export interface Katalog {
  stand: string;
  gruppen: { id: string; name: string }[];
  eintraege: Eintrag[];
  nicht_im_assistenten: Record<string, string>;
  umzuege: Record<string, string>;
}

export const KATALOG = roh as Katalog;

/** Was der Rechner und die App gerade bieten. */
export interface Umgebung {
  /** Ein Server ist eingerichtet (Spielleitung) bzw. das Konto läuft über einen (Spieler). */
  server: boolean;
  /** Es gibt mindestens einen Arbeitsbereich. */
  bereich: boolean;
  /** Der Bildschirm ist eher klein (unter 1600 Pixel breit). */
  kleinerBildschirm: boolean;
  /** Die App läuft vom Stick. */
  stick: boolean;
}

export const OHNE_UMGEBUNG: Umgebung = { server: true, bereich: true, kleinerBildschirm: false, stick: false };

/** Alle Schritte für eine Rolle, nach Rang. */
export function fuer(rolle: Rolle, katalog: Katalog = KATALOG): Eintrag[] {
  return katalog.eintraege.filter((e) => e.stufe[rolle]).sort((a, b) => a.rang - b.rang);
}

/** Wie der Katalog eine alte Kennung heute nennt. */
export function umgezogen(kennung: string, katalog: Katalog = KATALOG): string {
  let k = kennung;
  // Mehrere Umzüge hintereinander folgen, aber nie im Kreis.
  for (let i = 0; i < 10 && katalog.umzuege[k]; i++) k = katalog.umzuege[k];
  return k;
}

function liste(kennungen: string[] | null | undefined, bekannt: Set<string>, katalog: Katalog): string[] | null {
  if (!kennungen) return null;
  const aus: string[] = [];
  for (const k of kennungen.map((k) => umgezogen(k, katalog))) if (bekannt.has(k) && !aus.includes(k)) aus.push(k);
  return aus;
}

/** Eine Anpassung mit den heutigen Kennungen; Unbekanntes fällt weg. */
export function wendeUmzuegeAn(anpassung: Einrichtungsanpassung, katalog: Katalog = KATALOG): Einrichtungsanpassung {
  const bekannt = new Set(katalog.eintraege.map((e) => e.kennung));
  const umbenannt = <T,>(m: Record<string, T> | undefined) => {
    const aus: Record<string, T> = {};
    for (const [k, v] of Object.entries(m ?? {})) {
      const neu = umgezogen(k, katalog);
      if (bekannt.has(neu)) aus[neu] = v;
    }
    return aus;
  };
  return {
    ...anpassung,
    klein: liste(anpassung.klein, bekannt, katalog),
    gross: liste(anpassung.gross, bekannt, katalog),
    reihenfolge: liste(anpassung.reihenfolge, bekannt, katalog),
    empfehlungen: umbenannt(anpassung.empfehlungen),
    hinweise: umbenannt(anpassung.hinweise),
  };
}

/** Die Haken ab Werk. */
export function werkshaken(rolle: Rolle, katalog: Katalog = KATALOG): { klein: string[]; gross: string[] } {
  const alle = fuer(rolle, katalog);
  return {
    klein: alle.filter((e) => e.stufe[rolle] === "klein").map((e) => e.kennung),
    gross: alle.filter((e) => e.stufe[rolle] === "gross").map((e) => e.kennung),
  };
}

/** Die Haken, wie sie gelten: angepasst oder ab Werk. Pflicht-Schritte haben immer den Klein-Haken. */
export function haken(rolle: Rolle, anpassung: Einrichtungsanpassung, katalog: Katalog = KATALOG): { klein: string[]; gross: string[] } {
  const a = wendeUmzuegeAn(anpassung, katalog);
  const werk = werkshaken(rolle, katalog);
  const eigene = new Set(fuer(rolle, katalog).map((e) => e.kennung));
  const pflicht = fuer(rolle, katalog)
    .filter((e) => e.pflicht)
    .map((e) => e.kennung);
  const klein = [...new Set([...pflicht, ...(a.klein ?? werk.klein)])].filter((k) => eigene.has(k));
  const gross = (a.gross ?? werk.gross).filter((k) => eigene.has(k) && !klein.includes(k));
  return { klein, gross };
}

/** Alle Schritte einer Rolle in der gültigen Reihenfolge. Neue Schritte, die die
    Anpassung noch nicht kennt, stehen an der Stelle ihres Rangs: hinter dem
    Schritt, der ihnen im Rang vorausgeht. */
export function geordnet(rolle: Rolle, anpassung: Einrichtungsanpassung, katalog: Katalog = KATALOG): Eintrag[] {
  const alle = fuer(rolle, katalog);
  const reihe = wendeUmzuegeAn(anpassung, katalog).reihenfolge;
  if (!reihe) return alle;
  const nach = new Map(alle.map((e) => [e.kennung, e]));
  const aus: Eintrag[] = reihe.map((k) => nach.get(k)).filter((e): e is Eintrag => !!e);
  // Ein neuer Schritt folgt dem Schritt, der ihm im Rang vorausgeht; hat er
  // keinen Vorgänger, steht er vorn.
  for (const neu of alle.filter((e) => !reihe.includes(e.kennung))) {
    let vorgaenger = -1;
    aus.forEach((e, i) => {
      if (e.rang <= neu.rang && (vorgaenger < 0 || e.rang >= aus[vorgaenger].rang)) vorgaenger = i;
    });
    aus.splice(vorgaenger + 1, 0, neu);
  }
  return aus;
}

/** Ob ein Schritt hier passt. */
export function erfuellt(eintrag: Eintrag, umgebung: Umgebung): boolean {
  if (eintrag.bedingung === "server") return umgebung.server;
  if (eintrag.bedingung === "bereich") return umgebung.bereich;
  return true;
}

/** Die Schritte einer Stufe, wie der Assistent sie zeigt. Groß zeigt Klein und
    Groß, Vollständig alles nach Gruppen. Pflicht-Schritte kommen zuerst. */
export function schritte(
  rolle: Rolle,
  anpassung: Einrichtungsanpassung,
  stufe: Stufe,
  umgebung: Umgebung = OHNE_UMGEBUNG,
  katalog: Katalog = KATALOG,
): Eintrag[] {
  const reihe = geordnet(rolle, anpassung, katalog);
  const h = haken(rolle, anpassung, katalog);
  let aus: Eintrag[];
  if (stufe === "voll") {
    const gruppe = (e: Eintrag) => {
      const i = katalog.gruppen.findIndex((g) => g.id === e.gruppe);
      return i < 0 ? katalog.gruppen.length : i;
    };
    aus = reihe
      .map((e, i) => ({ e, i }))
      .sort((a, b) => gruppe(a.e) - gruppe(b.e) || a.i - b.i)
      .map((x) => x.e);
  } else {
    const drin = new Set(stufe === "klein" ? h.klein : [...h.klein, ...h.gross]);
    aus = reihe.filter((e) => drin.has(e.kennung));
  }
  aus = aus.filter((e) => erfuellt(e, umgebung));
  return [...aus.filter((e) => e.pflicht), ...aus.filter((e) => !e.pflicht)];
}

/** Die Stufen, die zur Wahl stehen: jede, die mehr zeigt als die davor. */
export function angebot(rolle: Rolle, anpassung: Einrichtungsanpassung, umgebung: Umgebung = OHNE_UMGEBUNG, katalog: Katalog = KATALOG): Stufe[] {
  let bisher = 0;
  return STUFEN.filter((s, i) => {
    const zahl = schritte(rolle, anpassung, s, umgebung, katalog).length;
    if (i > 0 && zahl <= bisher) return false;
    bisher = zahl;
    return true;
  });
}

/** Die Schritte einer Gruppe, für „nur diese Gruppe einrichten“. */
export function gruppenschritte(rolle: Rolle, anpassung: Einrichtungsanpassung, gruppe: string, umgebung: Umgebung = OHNE_UMGEBUNG, katalog: Katalog = KATALOG): Eintrag[] {
  return geordnet(rolle, anpassung, katalog).filter((e) => e.gruppe === gruppe && erfuellt(e, umgebung));
}

/** Geschätzte Dauer in Minuten, aufgerundet, mindestens eine. */
export function dauer(liste: Eintrag[]): number {
  return Math.max(1, Math.ceil(liste.reduce((s, e) => s + e.sekunden, 0) / 60));
}

export function dauertext(liste: Eintrag[]): string {
  const m = dauer(liste);
  return m === 1 ? "ca. 1 Minute" : `ca. ${m} Minuten`;
}

/** Die Empfehlung eines Schritts, wie sie gilt: angepasst, vom Rechner abhängig oder ab Werk. Null: keine. */
export function empfehlung(eintrag: Eintrag, anpassung: Einrichtungsanpassung, umgebung: Umgebung = OHNE_UMGEBUNG): Empfehlungsvorgabe | null {
  const vorgabe = eintrag.empfehlung;
  if (!vorgabe) return null;
  const eigen = anpassung.empfehlungen?.[eintrag.kennung];
  if (eigen?.aus) return null;
  const aus: Empfehlungsvorgabe = { ...vorgabe };
  // Vom Rechner abhängig, solange die Spielleitung nichts anderes festlegt.
  if (eintrag.kennung === "fenster.modus" && umgebung.kleinerBildschirm) {
    aus.wert = "randlos";
    aus.anzeige = "Randlos";
    aus.warum = "Dein Bildschirm ist eher klein. Randlos nutzt ihn ganz, und die Taskleiste bleibt sichtbar.";
  }
  if (eintrag.kennung === "sicherung.automatisch" && umgebung.stick) {
    aus.warum = "Die App läuft vom Stick: Lege die Sicherungen auf ein anderes Laufwerk, damit ein verlorener Stick nicht alles mitnimmt.";
  }
  if (eigen?.wert !== undefined && eigen.wert !== null && vorgabe.art !== "text") {
    const wert = eintrag.kennung === "leistung.sparmodus" ? alsBewegung(eigen.wert) : eigen.wert;
    aus.wert = wert;
    aus.anzeige = vorgabe.optionen?.find((o) => o.wert === wert)?.anzeige ?? anzeigeVon(wert);
  }
  if (eigen?.text) aus.warum = eigen.text;
  return aus;
}

/** Bis 0.5.5 war dieser Schritt der Sparmodus, an oder aus. */
export function alsBewegung(wert: unknown): "normal" | "ruhig" | "aus" {
  return wert === true || wert === "aus" ? "aus" : wert === "ruhig" ? "ruhig" : "normal";
}

function anzeigeVon(wert: unknown): string {
  if (wert === true) return "An";
  if (wert === false) return "Aus";
  return String(wert);
}

/** Vergleicht zwei Versionen „a.b.c“. */
export function vergleiche(a: string, b: string): number {
  const x = a.split(".").map((n) => Number(n) || 0);
  const y = b.split(".").map((n) => Number(n) || 0);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (x[i] ?? 0) - (y[i] ?? 0);
    if (d !== 0) return Math.sign(d);
  }
  return 0;
}

/** Was seit dem zuletzt gesehenen Katalog neu ist, gefiltert nach der zuletzt
    gewählten Stufe. Kennt das Gerät noch keinen Stand, ist nichts neu: Der
    Nachtrag gilt für Updates, nicht für den ersten Start. */
export function neueSchritte(
  rolle: Rolle,
  anpassung: Einrichtungsanpassung,
  fortschritt: Einrichtungsfortschritt,
  umgebung: Umgebung = OHNE_UMGEBUNG,
  katalog: Katalog = KATALOG,
): Eintrag[] {
  const gesehenerStand = fortschritt.katalog;
  if (!gesehenerStand) return [];
  const gesehen = new Set(fortschritt.gesehen ?? []);
  const stufe = (STUFEN.includes(fortschritt.stufe as Stufe) ? fortschritt.stufe : "klein") as Stufe;
  const inStufe = new Set(schritte(rolle, anpassung, stufe, umgebung, katalog).map((e) => e.kennung));
  // Auch was ab Werk in eine gewählte Stufe gehört, aber in der Anpassung noch keinen Haken hat.
  const rangStufe = (s: Stufe | undefined) => (s ? STUFEN.indexOf(s) : 99);
  return fuer(rolle, katalog).filter(
    (e) =>
      vergleiche(e.seit, gesehenerStand) > 0 &&
      !gesehen.has(e.kennung) &&
      erfuellt(e, umgebung) &&
      (inStufe.has(e.kennung) || rangStufe(e.stufe[rolle]) <= STUFEN.indexOf(stufe)),
  );
}

/** Welche Schritte für die Anpassungsliste „neu“ sind: neuer als der Stand, an dem zuletzt angepasst wurde. */
export function istNeu(eintrag: Eintrag, anpassung: Einrichtungsanpassung): boolean {
  const stand = typeof anpassung.katalog === "string" ? anpassung.katalog : null;
  return !!stand && vergleiche(eintrag.seit, stand) > 0;
}

export function gruppenname(id: string, katalog: Katalog = KATALOG): string {
  return katalog.gruppen.find((g) => g.id === id)?.name ?? id;
}
