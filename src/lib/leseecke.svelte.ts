// Die Lese-Ecke je Arbeitsbereich, einmal geladen und für alle Seiten
// geteilt: Artikelseite, Seitenleiste und die Seite „Lese-Ecke“ zeigen
// denselben Stand. Jede Änderung wird sofort gespeichert und lässt sich mit
// Strg+Z zurücknehmen.
import { anmelderunde } from "./anmelderunde";
import { ladeLeseEcke, speichereLeseEcke, type LeseEcke, type Leseansicht } from "./kern";

export const leseecken = $state<Record<string, Leseansicht>>({});
const laufend = new Map<string, Promise<Leseansicht>>();

export function ladeLeseecke(bereich: string): Promise<Leseansicht> {
  const schon = laufend.get(bereich);
  if (schon) return schon;
  const runde = anmelderunde();
  const anfrage: Promise<Leseansicht> = Promise.resolve(ladeLeseEcke(bereich))
    // Eine Antwort aus der vorigen Anmeldung zählt nicht: neu fragen.
    .then((e) => (runde === anmelderunde() ? (leseecken[bereich] = e) : ladeLeseecke(bereich)))
    .finally(() => laufend.get(bereich) === anfrage && laufend.delete(bereich));
  laufend.set(bereich, anfrage);
  return anfrage;
}

/** Vergisst alle Lese-Ecken, wenn die Anmeldung wechselt. Vorher `neueAnmelderunde` rufen. */
export function vergissLeseecken() {
  for (const k of Object.keys(leseecken)) delete leseecken[k];
  laufend.clear();
  warteschlange.clear();
}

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

/**
 * Änderungen laufen je Arbeitsbereich nacheinander: Jede baut auf dem
 * gespeicherten Ergebnis der vorigen auf. So überschreiben sich zwei schnelle
 * Änderungen (etwa zwei Notizen kurz hintereinander) nicht gegenseitig.
 */
const warteschlange = new Map<string, Promise<unknown>>();
function nacheinander<T>(bereich: string, arbeit: () => Promise<T>): Promise<T> {
  const davor = warteschlange.get(bereich) ?? Promise.resolve();
  const diese = davor.catch(() => {}).then(arbeit);
  warteschlange.set(bereich, diese);
  diese.finally(() => warteschlange.get(bereich) === diese && warteschlange.delete(bereich)).catch(() => {});
  return diese;
}

/** Zu jedem „Stand davor“ der Stand, den die Änderung hinterließ. */
const danach = new WeakMap<LeseEcke, LeseEcke>();

/** Ändert die Lese-Ecke und speichert sie. Liefert den Stand davor. */
export function aendereLeseecke(bereich: string, aendern: (e: LeseEcke) => LeseEcke): Promise<LeseEcke> {
  const runde = anmelderunde();
  return nacheinander(bereich, async () => {
    pruefeRunde(runde);
    const vorher = rohe(leseecken[bereich] ?? (await ladeLeseecke(bereich)));
    pruefeRunde(runde);
    const gespeichert = await speichereLeseEcke(bereich, aendern(structuredClone(vorher)));
    pruefeRunde(runde);
    leseecken[bereich] = gespeichert;
    danach.set(vorher, rohe(leseecken[bereich]));
    return vorher;
  });
}

const gleich = (a: unknown, b: unknown) => JSON.stringify(a ?? null) === JSON.stringify(b ?? null);

/** Was seit `von` unverändert ist, wird zu `nach`; Späteres bleibt. Nach Schlüssel. */
function liste<T>(jetzt: T[] = [], von: T[] = [], nach: T[] = [], schluessel: (x: T) => string): T[] {
  const alt = new Map(von.map((x) => [schluessel(x), x]));
  const ziel = new Map(nach.map((x) => [schluessel(x), x]));
  const aus: T[] = [];
  const gesehen = new Set<string>();
  for (const x of jetzt) {
    const k = schluessel(x);
    gesehen.add(k);
    if (!gleich(x, alt.get(k))) aus.push(x);
    else if (ziel.has(k)) aus.push(ziel.get(k)!);
  }
  for (const [k, x] of ziel) if (!gesehen.has(k) && !alt.has(k)) aus.push(x);
  return aus;
}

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
    notiz: liste(jetzt.notiz, von.notiz, nach.notiz, (n) => n.id || `${n.artikel}|${n.text}`),
  };
}

/**
 * Setzt einen früheren Stand wieder ein (für Strg+Z). Kommt der Stand von
 * `aendereLeseecke`, wird nur diese eine Änderung zurückgenommen.
 */
export function setzeLeseecke(bereich: string, stand: LeseEcke): Promise<void> {
  const runde = anmelderunde();
  return nacheinander(bereich, async () => {
    pruefeRunde(runde);
    const nach = danach.get(stand);
    const ziel = nach ? nimmZurueck(rohe(leseecken[bereich] ?? (await ladeLeseecke(bereich))), nach, stand) : stand;
    pruefeRunde(runde);
    const gespeichert = await speichereLeseEcke(bereich, ziel);
    pruefeRunde(runde);
    leseecken[bereich] = gespeichert;
  });
}
