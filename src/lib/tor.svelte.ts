// Die Anmelde-Szene „Graugraben“ (Schritt 8). Sie liegt hinter der
// Anmeldung; nach einer gelungenen Anmeldung öffnet sich das Tor, und erst
// danach erscheint die App. Ohne Szene (etwa wenn sie nicht lädt) meldet die
// Anmeldung wie bisher sofort an.

/** Was das Skript `public/anmeldung/szene.js` zurückgibt. */
export interface Szene {
  audio(an: boolean): void;
  /** Gesamtlautstärke 0 bis 1 (0.4.1). */
  volume?(wert: number): void;
  music(an: boolean): void;
  open(): void;
  reset(): void;
  destroy(): void;
}

export interface SzenenOptionen {
  onBlack?: () => void;
  reduced?: boolean;
  /** Gesamtlautstärke 0 bis 1 (0.4.1). */
  volume?: number;
}

declare global {
  interface Window {
    Graugraben?: (leinwand: HTMLCanvasElement, optionen?: SzenenOptionen) => Promise<Szene>;
  }
}

/** bereit: Die Szene steht hinter der Anmeldung. laeuft: Das Tor öffnet sich gerade. */
export const tor = $state({ bereit: false, laeuft: false });

let szene: Szene | null = null;
let beim_ende: (() => void) | null = null;

export function setzeSzene(neu: Szene | null, ende: (() => void) | null = null) {
  szene = neu;
  beim_ende = ende;
  tor.bereit = neu !== null;
}

/** Öffnet das Tor nach einer gelungenen Anmeldung. Falsch, wenn es keine Szene gibt. */
export function oeffneTor(): boolean {
  if (!szene || tor.laeuft) return false;
  tor.laeuft = true;
  szene.open();
  return true;
}

/** Beendet die Szene, am Ende des Tors oder mit Esc. */
export function beendeTor() {
  if (!tor.laeuft) return;
  szene?.destroy();
  setzeSzene(null);
  tor.laeuft = false;
  beim_ende?.();
}

const TON = "kaiserreich.anmeldung.ton";

/** Der Ton der Szene ist ab Werk an. */
export function tonAn(): boolean {
  try {
    return localStorage.getItem(TON) !== "aus";
  } catch {
    return true;
  }
}

export function merkeTon(an: boolean) {
  try {
    localStorage.setItem(TON, an ? "an" : "aus");
  } catch {
    // Dann gilt beim nächsten Start wieder die Voreinstellung.
  }
}

let laden: Promise<void> | null = null;

/** Lädt das Skript der Szene einmal. */
export function ladeSzenenskript(): Promise<void> {
  if (window.Graugraben) return Promise.resolve();
  laden ??= new Promise<void>((fertig, fehl) => {
    const skript = document.createElement("script");
    skript.src = "/anmeldung/szene.js";
    skript.onload = () => fertig();
    skript.onerror = () => {
      laden = null;
      fehl(new Error("Die Anmelde-Szene ließ sich nicht laden."));
    };
    document.head.append(skript);
  });
  return laden;
}

const LAUTSTAERKE = "kaiserreich.anmeldung.lautstaerke";

/** 0.4.1: Die Lautstärke des Hauptmenüs gilt auch fürs Tor. Vor der
    Anmeldung sind die Einstellungen verschlossen, deshalb merkt sich das
    Gerät den letzten Wert (0 bis 100). */
export function gemerkteLautstaerke(): number {
  try {
    const w = Number(localStorage.getItem(LAUTSTAERKE));
    return localStorage.getItem(LAUTSTAERKE) !== null && Number.isFinite(w) ? Math.min(100, Math.max(0, w)) : 40;
  } catch {
    return 40;
  }
}

export function merkeLautstaerke(wert: number) {
  try {
    localStorage.setItem(LAUTSTAERKE, String(Math.round(wert)));
  } catch {
    // Ohne Speicher gilt beim nächsten Start der Standard.
  }
}
