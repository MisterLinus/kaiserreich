// Die Lese-Ecke je Arbeitsbereich, einmal geladen und für alle Seiten
// geteilt: Artikelseite, Seitenleiste und die Seite „Lese-Ecke“ zeigen
// denselben Stand. Jede Änderung wird sofort gespeichert und lässt sich mit
// Strg+Z zurücknehmen.
import { anmelderunde, dieseAnmeldung } from "./anmelderunde";
import { nacheinander, UNVERAENDERT } from "./reihe";
import { ladeGrosseLeseEcke, ladeLeseEcke, speichereLeseEcke, type Bereichsecke, type LeseEcke, type Leseansicht } from "./kern";

export const leseecken = $state<Record<string, Leseansicht>>({});
const laufend = new Map<string, Promise<Leseansicht>>();
/** Zählt je Arbeitsbereich jedes Speichern. Eine Antwort von davor ist überholt. */
const gespeichert = new Map<string, number>();
const zahl = (bereich: string) => gespeichert.get(bereich) ?? 0;
function uebernimm(bereich: string, e: Leseansicht) {
  gespeichert.set(bereich, zahl(bereich) + 1);
  leseecken[bereich] = e;
}

export function ladeLeseecke(bereich: string): Promise<Leseansicht> {
  const schon = laufend.get(bereich);
  if (schon) return schon;
  const runde = anmelderunde();
  const stand = zahl(bereich);
  const anfrage: Promise<Leseansicht> = Promise.resolve(ladeLeseEcke(bereich))
    .then((e) => {
      if (runde === anmelderunde() && stand === zahl(bereich)) return (leseecken[bereich] = e);
      // Aus der vorigen Anmeldung oder von vor dem letzten Speichern: neu fragen.
      if (laufend.get(bereich) === anfrage) laufend.delete(bereich);
      return ladeLeseecke(bereich);
    })
    .finally(() => laufend.get(bereich) === anfrage && laufend.delete(bereich));
  laufend.set(bereich, anfrage);
  return anfrage;
}

/** Lädt die Lese-Ecken aller Arbeitsbereiche für die große Lese-Ecke. */
export async function ladeAlleLeseecken(): Promise<Bereichsecke[]> {
  const gilt = dieseAnmeldung();
  const staende = new Map(gespeichert);
  const alle = await ladeGrosseLeseEcke();
  if (gilt())
    for (const b of alle) {
      if (zahl(b.id) === (staende.get(b.id) ?? 0)) leseecken[b.id] = b.ecke;
      else ladeLeseecke(b.id).catch(() => {});
    }
  return alle;
}

/** Vergisst alle Lese-Ecken, wenn die Anmeldung wechselt. Vorher `neueAnmelderunde` rufen. */
export function vergissLeseecken() {
  for (const k of Object.keys(leseecken)) delete leseecken[k];
  laufend.clear();
}

/**
 * Änderungen laufen je Arbeitsbereich nacheinander: Jede baut auf dem
 * gespeicherten Ergebnis der vorigen auf. So überschreiben sich zwei schnelle
 * Änderungen (etwa zwei Notizen kurz hintereinander) nicht gegenseitig.
 */
const inEcke = (bereich: string) => `leseecke:${bereich}`;

/** Bricht eine Änderung ab, die noch zur vorigen Anmeldung gehört. */
function pruefeRunde(runde: number) {
  if (runde !== anmelderunde()) throw { art: "anmeldung_gewechselt", meldung: "Die Anmeldung hat inzwischen gewechselt." };
}

/** Nur die gespeicherten Angaben, ohne die Artikel zur Anzeige. */
export function rohe(e: Leseansicht | undefined): LeseEcke {
  if (!e) return {};
  // eslint-disable-next-line @typescript-eslint/no-unused-vars
  const { artikel: _, praesentationen: __, ...rest } = $state.snapshot(e);
  return rest;
}

/** Zu jedem „Stand davor“ der Stand, den die Änderung hinterließ. */
const danach = new WeakMap<LeseEcke, LeseEcke>();

/** Ändert die Lese-Ecke und speichert sie. Liefert den Stand davor. */
export function aendereLeseecke(bereich: string, aendern: (e: LeseEcke) => LeseEcke): Promise<LeseEcke> {
  const runde = anmelderunde();
  return nacheinander(inEcke(bereich), async () => {
    pruefeRunde(runde);
    const vorher = rohe(leseecken[bereich] ?? (await ladeLeseecke(bereich)));
    pruefeRunde(runde);
    const neu = await speichereLeseEcke(bereich, aendern(structuredClone(vorher)));
    pruefeRunde(runde);
    uebernimm(bereich, neu);
    danach.set(vorher, rohe(leseecken[bereich]));
    return vorher;
  });
}

type Notiz = NonNullable<LeseEcke["notiz"]>[number];

/** Legt eine Notiz an oder ändert sie. Wurde sie inzwischen gelöscht, entsteht sie neu: Geschriebenes geht nicht verloren. */
export function mitNotiz(e: LeseEcke, neu: Notiz): LeseEcke {
  const alle = e.notiz ?? [];
  const da = neu.id !== "" && alle.some((n) => n.id === neu.id);
  return { ...e, notiz: da ? alle.map((n) => (n.id === neu.id ? { ...n, ...neu, geaendert: n.geaendert } : n)) : [...alle, neu] };
}

const gleich = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);

/** Was seit `von` unverändert ist, wird zu `nach`; Späteres bleibt. Nach Schlüssel. */
function liste<T>(jetzt: T[] = [], von: T[] = [], nach: T[] = [], schluessel: (x: T) => string, inhalt: (x: T) => unknown = (x) => x): T[] {
  const alt = new Map(von.map((x) => [schluessel(x), x]));
  const ziel = new Map(nach.map((x) => [schluessel(x), x]));
  const aus: T[] = [];
  const gesehen = new Set<string>();
  for (const x of jetzt) {
    const k = schluessel(x);
    gesehen.add(k);
    const davor = alt.get(k);
    if (davor === undefined || !gleich(inhalt(x), inhalt(davor))) aus.push(x);
    else if (ziel.has(k)) aus.push(ziel.get(k)!);
  }
  for (const [k, x] of ziel) if (!gesehen.has(k) && !alt.has(k)) aus.push(x);
  return aus;
}

/** Der Kern stempelt eine zurückgeholte Notiz neu. Sie ist trotzdem dieselbe. */
const ohneZeit = (n: Notiz) => ({ ...n, geaendert: null });

/**
 * Nimmt genau eine Änderung zurück: Nur was seither niemand angefasst hat,
 * kehrt zum früheren Stand zurück. Spätere Notizen, Ordner und Favoriten bleiben.
 */
export function nimmZurueck(jetzt: LeseEcke, von: LeseEcke, nach: LeseEcke): LeseEcke {
  const namen = new Set([...Object.keys(jetzt.spitznamen ?? {}), ...Object.keys(von.spitznamen ?? {}), ...Object.keys(nach.spitznamen ?? {})]);
  const spitznamen: Record<string, string[]> = {};
  for (const k of namen) {
    const x = gleich(jetzt.spitznamen?.[k], von.spitznamen?.[k]) ? nach.spitznamen?.[k] : jetzt.spitznamen?.[k];
    if (x?.length) spitznamen[k] = x;
  }
  return {
    ...jetzt,
    favoriten: liste(jetzt.favoriten, von.favoriten, nach.favoriten, (k) => k),
    spitznamen,
    ordner: liste(jetzt.ordner, von.ordner, nach.ordner, (o) => o.name),
    notiz: liste(jetzt.notiz, von.notiz, nach.notiz, (n) => n.id || `${n.artikel}|${n.text}`, ohneZeit),
  };
}

/**
 * Bringt die Lese-Ecke von einem Stand zu einem anderen, ohne Späteres
 * anzufassen. Ändert sich dabei nichts, ist das ein Fehler und kein Erfolg.
 */
function wechsle(bereich: string, von: LeseEcke | undefined, nach: LeseEcke): Promise<void> {
  const runde = anmelderunde();
  return nacheinander(inEcke(bereich), async () => {
    pruefeRunde(runde);
    let ziel = nach;
    if (von) {
      const jetzt = rohe(leseecken[bereich] ?? (await ladeLeseecke(bereich)));
      ziel = nimmZurueck(jetzt, von, nach);
      if (gleich(ziel, nimmZurueck(jetzt, jetzt, jetzt))) throw UNVERAENDERT;
    }
    pruefeRunde(runde);
    const neu = await speichereLeseEcke(bereich, ziel);
    pruefeRunde(runde);
    uebernimm(bereich, neu);
  });
}

/**
 * Setzt einen früheren Stand wieder ein (für Strg+Z). Kommt der Stand von
 * `aendereLeseecke`, wird nur diese eine Änderung zurückgenommen.
 */
export const setzeLeseecke = (bereich: string, stand: LeseEcke) => wechsle(bereich, danach.get(stand), stand);

/** Wiederholt die Änderung, vor der `stand` galt. Eine Notiz behält dabei ihre Kennung. */
export const wiederholeLeseecke = (bereich: string, stand: LeseEcke) => wechsle(bereich, stand, danach.get(stand) ?? stand);
