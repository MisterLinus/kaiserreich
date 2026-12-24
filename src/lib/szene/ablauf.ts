// Eine lange Fassung eines Hintergrundvideos (0.5.4): Über dem Film liegen
// eine Mappe mit wechselnden Blättern, Gesichter auf einer Maske und Wetter.
// Namen, Texte, Bilder und Klänge kommen aus `szene.json` im Datenordner;
// hier steht nur, wie sie laufen.

/** Der Rahmen, in dem alle Orte angegeben sind. */
export const RAHMEN = { breite: 1672, hoehe: 941 };

export type Blatteffekt = "wirbel" | "glut" | "schnee" | "blitz" | "regen" | "wurf" | "feuer";
export type Wetterart = "nebel" | "wind" | "funken" | "schnuppe" | "leuchten" | "glanz" | "schwarm";

export interface Blatt {
  name: string;
  gewicht: number;
  /** Stelle auf den Bilderbögen, je drei Bilder nebeneinander. */
  bild: number;
  ort: string;
  titel: string;
  zeilen: string[];
  farbe: string;
  lichter: [number, number][];
  effekt?: Blatteffekt | null;
  klang?: string | null;
}
export interface Gesicht {
  gewicht: number;
  farbe: string;
  /** Höhe der Augen im Bild. Fehlt sie, ist es nur ein Blick ohne Gesicht. */
  augen?: number;
}
export interface Wetter {
  art: Wetterart;
  gewicht: number;
  dauer: number;
  klang?: string | null;
  vorlauf?: number;
}
export interface Szene {
  format: number;
  /** Länge des Films in Sekunden. */
  dauer: number;
  /** Wann es im Film dunkler wird, wann wieder heller, und wann nichts Neues beginnt. */
  licht?: { an: [number, number]; aus: [number, number]; ruhe: [number, number] };
  mappe?: { bilder: string[]; blaetter: Blatt[]; papier?: string | null };
  gesichter?: { bild: string; klang?: string | null; liste: Gesicht[] };
  wetter?: Wetter[];
  /** Klänge, die im Takt des Films mitlaufen. */
  spuren?: string[];
}

/** Ob die App diese Szene versteht. Sonst läuft nur der Film. */
export function szeneBrauchbar(s: unknown): s is Szene {
  const x = s as Szene | null;
  if (!x || typeof x !== "object" || x.format !== 1 || !(x.dauer > 1)) return false;
  const gewichte = (l: { gewicht: number }[]) => Array.isArray(l) && l.length > 0 && l.every((e) => e.gewicht >= 0) && l.some((e) => e.gewicht > 0);
  if (x.licht && ![x.licht.an, x.licht.aus, x.licht.ruhe].every((p) => Array.isArray(p) && p.length === 2)) return false;
  if (x.mappe && !(gewichte(x.mappe.blaetter) && x.mappe.blaetter.every((b) => Array.isArray(b.lichter) && Array.isArray(b.zeilen) && b.bild >= 0 && b.bild < 3 * x.mappe!.bilder.length))) return false;
  if (x.gesichter && !gewichte(x.gesichter.liste)) return false;
  return !x.wetter || gewichte(x.wetter);
}

/** Zieht eine Stelle nach Gewicht. */
export function waehle(liste: readonly { gewicht: number }[], zufall: () => number = Math.random): number {
  let rest = zufall() * liste.reduce((s, e) => s + e.gewicht, 0);
  for (let i = 0; i < liste.length; i++) {
    rest -= liste[i].gewicht;
    if (rest < 0) return i;
  }
  return liste.length - 1;
}

export const klemme = (x: number) => Math.max(0, Math.min(1, x));
export const weich = (x: number) => klemme(x) ** 2 * (3 - 2 * klemme(x));
/** Blendet am Anfang ein und am Ende aus; `u` läuft von 0 bis 1. */
export const blende = (u: number, auf = 0.21, ab = 0.29) => weich(u / auf) * weich((1 - u) / ab);

/** Wie stark der Film gerade verdunkelt ist, 0 bis 1. */
export function dunkel(s: Szene, t: number): number {
  if (!s.licht) return 0;
  const { an, aus } = s.licht;
  return weich((t - an[0]) / (an[1] - an[0])) * (1 - weich((t - aus[0]) / (aus[1] - aus[0])));
}
export const ruht = (s: Szene, t: number) => !!s.licht && t > s.licht.ruhe[0] && t < s.licht.ruhe[1];

/** Wo die Mappe zur Zeit `t` liegt: Versatz zur Mitte im Rahmen und Maßstab. */
export function mappenlage(t: number, dauer: number): { x: number; y: number; massstab: number } {
  const co = Math.cos((t * 2 * Math.PI) / dauer);
  const massstab = 1 / (1 - (0.031 * (1 - co)) / 3.8);
  return {
    x: ((-294 + (1410 * 0.045 * co) / 3.8) * massstab - 2.7 * co) * 1.021,
    y: 447 + 15.3 * massstab - RAHMEN.hoehe / 2,
    massstab,
  };
}

/**
 * Der Platz des ganzen 16:9-Bilds in einem Fenster, das randvoll sein soll:
 * Was übersteht, wird abgeschnitten. Film und alles darüber teilen ihn sich.
 */
export function ausschnitt(breite: number, hoehe: number): { breite: number; hoehe: number; links: number; oben: number } {
  const b = Math.max(breite, (hoehe * 16) / 9);
  const h = (b * 9) / 16;
  return { breite: b, hoehe: h, links: (breite - b) / 2, oben: (hoehe - h) / 2 };
}

/** So lange dauert das Umblättern. */
export const UMBLAETTERN = 1.25;

/** Welches Blatt offen liegt und wann umgeblättert wird. */
export class Mappenlauf {
  stelle: number;
  naechste: number | null = null;
  vergangen = 0;
  dauer: number;
  private haelt = false;

  constructor(
    private readonly blaetter: readonly Blatt[],
    private readonly zufall: () => number = Math.random,
  ) {
    this.stelle = waehle(blaetter, zufall);
    this.dauer = this.frist();
  }

  private frist() {
    return 6 + 9 * this.zufall();
  }

  /** Solange jemand liest, bleibt das Blatt offen. Ein begonnenes Umblättern läuft zu Ende. */
  halte(an: boolean) {
    if (this.haelt && !an && this.naechste === null) this.dauer = Math.max(this.dauer, this.vergangen + this.frist());
    this.haelt = an;
  }

  /** Rückt vor. Wahr, wenn gerade ein Umblättern beginnt. */
  rueckeVor(sekunden: number): boolean {
    this.vergangen += sekunden;
    if (this.naechste === null) {
      if (this.haelt || this.vergangen < this.dauer) return false;
      this.dauer = this.vergangen;
      this.naechste = waehle(this.blaetter, this.zufall);
      return true;
    }
    if (this.vergangen >= this.dauer + UMBLAETTERN) {
      this.stelle = this.naechste;
      this.naechste = null;
      this.vergangen = 0;
      this.dauer = this.frist();
    }
    return false;
  }
}

/** Ereignisse, die von Zeit zu Zeit kommen: Gesichter oder Wetter. */
export class Ereignislauf {
  stelle = -1;
  private beginn = 0;
  private uhr = 0;
  private laenge = 1;

  constructor(
    private readonly liste: readonly { gewicht: number }[],
    private readonly dauer: (i: number) => number,
    private readonly pause: () => number,
    private naechstes: number,
    private readonly zufall: () => number = Math.random,
  ) {}

  /** Rückt vor. Liefert die Stelle, wenn gerade ein Ereignis beginnt. */
  rueckeVor(sekunden: number, ruhe: boolean): number | null {
    this.uhr += sekunden;
    if (ruhe || this.uhr < this.naechstes) return null;
    this.stelle = waehle(this.liste, this.zufall);
    this.beginn = this.uhr;
    this.laenge = this.dauer(this.stelle);
    this.naechstes = this.uhr + this.laenge + this.pause();
    return this.stelle;
  }

  /** Wie weit das Ereignis ist, 0 bis 1. `null`, wenn gerade keins läuft. */
  get lauf(): number | null {
    const u = (this.uhr - this.beginn) / this.laenge;
    return this.stelle < 0 || u >= 1 ? null : u;
  }
}
