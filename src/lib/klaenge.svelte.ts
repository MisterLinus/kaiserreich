// Leise Klänge der Werkzeuge einer Kampagne (0.6.12): das Öffnen der
// Sternkarte, die Wahl eines Sterns, das Entfachen, ein gesetztes Siegel und
// ein Griff in die Lederrolle. Jeder Klang entsteht hier aus wenigen Tönen,
// es gibt keine Klangdateien. Schalter und Lautstärke merkt sich das Gerät.

const ORT = "kaiserreich.werkzeugklang";
export type Klang = "karte" | "stern" | "entfachen" | "siegel" | "fach";
type Ton = { ab: number; hz: number; bis?: number; dauer: number; laut: number; form?: OscillatorType };

/** Die Töne je Klang: Beginn in Sekunden, Tonhöhe, Dauer und Anteil der Lautstärke. */
const TOENE: Record<Klang, Ton[]> = {
  karte: [
    { ab: 0, hz: 196, dauer: 1.6, laut: 0.5 },
    { ab: 0.25, hz: 293.7, dauer: 1.5, laut: 0.4 },
    { ab: 0.5, hz: 440, dauer: 1.6, laut: 0.3 },
  ],
  stern: [{ ab: 0, hz: 880, dauer: 0.35, laut: 0.45 }, { ab: 0.02, hz: 1318.5, dauer: 0.3, laut: 0.2 }],
  entfachen: [
    { ab: 0, hz: 392, bis: 784, dauer: 0.9, laut: 0.5 },
    { ab: 0.3, hz: 1174.7, dauer: 1.1, laut: 0.3 },
    { ab: 0.5, hz: 1568, dauer: 1.3, laut: 0.22 },
  ],
  siegel: [{ ab: 0, hz: 150, bis: 55, dauer: 0.22, laut: 1 }, { ab: 0.01, hz: 90, bis: 45, dauer: 0.3, laut: 0.7, form: "triangle" }],
  fach: [{ ab: 0, hz: 320, bis: 210, dauer: 0.12, laut: 0.4, form: "triangle" }],
};

/** Der Klangteppich unter der Sternkarte (0.6.17): tiefe, ruhige Töne, die langsam an- und abschwellen. */
const TEPPICH = [
  { hz: 98, laut: 0.5, atem: 0.031 },
  { hz: 98.6, laut: 0.4, atem: 0.023 },
  { hz: 146.8, laut: 0.35, atem: 0.041 },
  { hz: 220, laut: 0.16, atem: 0.053 },
  { hz: 293.7, laut: 0.08, atem: 0.037 },
];

function gemerkt(): { an: boolean; laut: number; teppich: boolean } {
  try {
    const w = JSON.parse(localStorage.getItem(ORT) ?? "null");
    if (w && typeof w.an === "boolean" && Number.isFinite(w.laut)) return { an: w.an, laut: Math.min(100, Math.max(0, w.laut)), teppich: typeof w.teppich === "boolean" ? w.teppich : w.an };
  } catch {
    // Ohne Speicher gilt die Vorgabe.
  }
  return { an: true, laut: 35, teppich: true };
}

class Klaenge {
  an = $state(true);
  /** 0 bis 100 */
  laut = $state(35);
  /** Der Klangteppich der Sternkarte, unabhängig von den anderen Klängen. */
  teppich = $state(true);
  private ctx: AudioContext | null = null;

  constructor() {
    ({ an: this.an, laut: this.laut, teppich: this.teppich } = gemerkt());
  }

  stelle(wert: { an?: boolean; laut?: number; teppich?: boolean }) {
    if (wert.teppich !== undefined) this.teppich = wert.teppich;
    if (wert.an !== undefined) this.an = wert.an;
    if (wert.laut !== undefined) this.laut = Math.min(100, Math.max(0, Math.round(wert.laut)));
    try {
      localStorage.setItem(ORT, JSON.stringify({ an: this.an, laut: this.laut, teppich: this.teppich }));
    } catch {
      // Dann gilt die Einstellung nur bis zum Schließen.
    }
  }

  /** Legt den Klangteppich aus und liefert, womit er verklingt. */
  legeTeppich(): () => void {
    if (!this.teppich || this.laut <= 0 || typeof AudioContext === "undefined") return () => {};
    try {
      const ctx = (this.ctx ??= new AudioContext());
      if (ctx.state === "suspended") void ctx.resume();
      const [summe, filter] = [ctx.createGain(), ctx.createBiquadFilter()];
      filter.type = "lowpass";
      filter.frequency.value = 420;
      summe.gain.setValueAtTime(0.0001, ctx.currentTime);
      // Sehr leise: höchstens ein Sechzehntel dessen, was das Gerät kann.
      summe.gain.linearRampToValueAtTime((this.laut / 100) * 0.06, ctx.currentTime + 4);
      filter.connect(summe).connect(ctx.destination);
      const laeuft = TEPPICH.flatMap((t) => {
        const [ton, laut, atem, hub] = [ctx.createOscillator(), ctx.createGain(), ctx.createOscillator(), ctx.createGain()];
        ton.frequency.value = t.hz;
        laut.gain.value = t.laut * 0.6;
        atem.frequency.value = t.atem;
        hub.gain.value = t.laut * 0.4;
        atem.connect(hub).connect(laut.gain);
        ton.connect(laut).connect(filter);
        ton.start();
        atem.start();
        return [ton, atem];
      });
      return () => {
        const jetzt = ctx.currentTime;
        summe.gain.cancelScheduledValues(jetzt);
        summe.gain.setTargetAtTime(0, jetzt, 0.25);
        for (const o of laeuft) o.stop(jetzt + 1.5);
      };
    } catch {
      return () => {};
    }
  }

  /** Spielt einen Klang. Ist der Ton aus oder kann das Gerät keinen, geschieht nichts. */
  spiele(klang: Klang) {
    if (!this.an || this.laut <= 0 || typeof AudioContext === "undefined") return;
    try {
      const ctx = (this.ctx ??= new AudioContext());
      if (ctx.state === "suspended") void ctx.resume();
      // Leise gehalten: Die volle Lautstärke ist ein Fünftel dessen, was das Gerät kann.
      const voll = (this.laut / 100) * 0.2;
      for (const t of TOENE[klang]) {
        const [o, g, ab] = [ctx.createOscillator(), ctx.createGain(), ctx.currentTime + t.ab];
        o.type = t.form ?? "sine";
        o.frequency.setValueAtTime(t.hz, ab);
        if (t.bis) o.frequency.exponentialRampToValueAtTime(t.bis, ab + t.dauer);
        g.gain.setValueAtTime(0.0001, ab);
        g.gain.exponentialRampToValueAtTime(Math.max(0.0002, voll * t.laut), ab + 0.02);
        g.gain.exponentialRampToValueAtTime(0.0001, ab + t.dauer);
        o.connect(g).connect(ctx.destination);
        o.start(ab);
        o.stop(ab + t.dauer + 0.05);
      }
    } catch {
      // Ein Klang, der nicht geht, darf nichts aufhalten.
    }
  }
}

export const klaenge = new Klaenge();
