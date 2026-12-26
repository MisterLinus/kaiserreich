// Wer etwas Geheimes außer der Spielleitung sehen darf (Schritt 9): die
// Liste der Spieler und Gruppen für die Freigabewahl. Sie wird einmal
// geladen und neu geholt, wenn sich die Konten ändern. Nur die Spielleitung
// bekommt sie; für alle anderen bleibt sie leer.
import { dieseAnmeldung } from "./anmelderunde";
import { hoere, ladeKonten, type Freigabe, type Kontenstand } from "./kern";

export interface Empfaenger {
  kennung: string;
  name: string;
  /** „spieler“ für ein Konto (auch das der Spielleitung), „gruppe“ für eine Gruppe. */
  art: "spieler" | "gruppe";
  /** Bei einem Spieler: in welchen Gruppen er ist. */
  gruppen?: string[];
  /** Das Konto der Spielleitung selbst. */
  leitung?: boolean;
}

export const freigabeliste = $state<{ spieler: Empfaenger[]; gruppen: Empfaenger[]; geladen: boolean }>({ spieler: [], gruppen: [], geladen: false });

let laeuft: Promise<void> | null = null;
let gehoert = false;

/** Übernimmt einen Kontenstand, etwa nach einer Änderung in der Kontenübersicht. */
export function uebernimmKonten(stand: Kontenstand) {
  const spieler: Empfaenger[] = stand.konten.filter((k) => k.geloescht === null).map((k) => ({ kennung: k.kennung, name: k.anzeigename, art: "spieler", gruppen: k.gruppen }));
  const sl = stand.spielleitung;
  if (sl?.kennung) spieler.unshift({ kennung: sl.kennung, name: `${sl.anzeigename} (Spielleitung)`, art: "spieler", leitung: true });
  freigabeliste.spieler = spieler;
  freigabeliste.gruppen = stand.gruppen.map((g) => ({ kennung: g.kennung, name: g.name, art: "gruppe" }));
  freigabeliste.geladen = true;
}

/** Lädt die Liste, falls nötig. Ein Fehler (etwa ohne Admin-Schutz) lässt sie leer. */
export function ladeFreigabeliste(neu = false): Promise<void> {
  if (!gehoert) {
    gehoert = true;
    hoere<null>("konten", () => void ladeFreigabeliste(true))?.catch(() => {});
  }
  if (freigabeliste.geladen && !neu) return Promise.resolve();
  if (laeuft) return laeuft;
  const gilt = dieseAnmeldung();
  const anfrage: Promise<void> = ladeKonten()
    // Eine Antwort aus der vorigen Anmeldung zählt nicht: neu fragen.
    .then((stand) => (gilt() ? uebernimmKonten(stand) : ladeFreigabeliste()))
    .catch(() => {
      if (gilt()) freigabeliste.geladen = true;
    })
    .finally(() => {
      if (laeuft === anfrage) laeuft = null;
    });
  laeuft = anfrage;
  return anfrage;
}

/** Vergisst Spieler und Gruppen, wenn die Anmeldung wechselt. Vorher `neueAnmelderunde` rufen. */
export function vergissFreigaben() {
  freigabeliste.spieler = [];
  freigabeliste.gruppen = [];
  freigabeliste.geladen = false;
  laeuft = null;
}

/** Wie viele Spieler und Gruppen eine Freigabe nennt. */
export const anzahl = (f: Freigabe | null | undefined) => (f ? f.spieler.length + f.gruppen.length : 0);

/** Die Namen einer Freigabe, für einen Hinweis. Unbekannte Kennungen zählen als „unbekannt“. */
export function namenVon(f: Freigabe | null | undefined): string[] {
  if (!f) return [];
  const name = (liste: Empfaenger[], k: string) => liste.find((e) => e.kennung === k)?.name ?? "unbekannt";
  return [...f.spieler.map((k) => name(freigabeliste.spieler, k)), ...f.gruppen.map((k) => `Gruppe ${name(freigabeliste.gruppen, k)}`)];
}

/** Liest eine Freigabe aus einer rohen Sicht (`"spielleiter"`, `"alle"` oder `{ spieler, gruppen }`). */
export function alsFreigabe(sicht: unknown): Freigabe | null {
  if (!sicht || typeof sicht !== "object") return null;
  const s = sicht as Partial<Freigabe>;
  return { spieler: Array.isArray(s.spieler) ? s.spieler : [], gruppen: Array.isArray(s.gruppen) ? s.gruppen : [] };
}

/** Die rohe Sicht zu einer Freigabe: geheim, und für die Genannten sichtbar. */
export const ausFreigabe = (f: Freigabe | null): "spielleiter" | Freigabe => (f && anzahl(f) > 0 ? { spieler: f.spieler, gruppen: f.gruppen } : "spielleiter");
