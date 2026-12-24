// Der Ton einer langen Fassung (0.5.4). Der Film selbst bleibt stumm; seine
// Spuren laufen über Web Audio im Takt des Films, dazu einzelne Geräusche.
// `schliesse` beendet alles, auch was noch lädt.

type Stimme = { quelle: AudioBufferSourceNode; regler: GainNode };

/** So weit dürfen Ton und Film auseinanderlaufen, in Sekunden. */
const ABWEICHUNG = 0.086;

export class Filmklang {
  private ctx: AudioContext | null = null;
  private aus: GainNode | null = null;
  private puffer = new Map<string, AudioBuffer>();
  private spuren: { beginn: number; stelle: number; stimmen: Stimme[] } | null = null;
  private geraeusche = new Set<Stimme>();
  private bereit = false;
  private zu = false;
  private pegel = 0;

  constructor(
    private readonly film: HTMLVideoElement,
    private readonly dauer: number,
    private readonly dateien: { spuren: string[]; geraeusche: string[] },
    private readonly adresse: (datei: string) => string,
  ) {}

  /** 0 bis 1. Bei 0 lädt und spielt nichts. */
  lautstaerke(wert: number) {
    if (this.zu) return;
    this.pegel = wert;
    if (wert > 0 && !this.ctx) void this.lade();
    if (this.ctx && this.aus) this.aus.gain.setTargetAtTime(wert, this.ctx.currentTime, 0.024);
    if (wert === 0) this.halt();
  }

  private async lade() {
    if (typeof AudioContext === "undefined") return;
    const ctx = new AudioContext();
    this.ctx = ctx;
    this.aus = ctx.createGain();
    this.aus.gain.value = this.pegel;
    const grenze = ctx.createDynamicsCompressor();
    grenze.threshold.value = -4;
    grenze.knee.value = 3;
    grenze.ratio.value = 12;
    grenze.attack.value = 0.003;
    grenze.release.value = 0.24;
    this.aus.connect(grenze).connect(ctx.destination);
    // Fehlt eine Datei, bleibt nur sie still.
    await Promise.all(
      [...new Set([...this.dateien.spuren, ...this.dateien.geraeusche])].map(async (datei) => {
        try {
          const antwort = await fetch(this.adresse(datei));
          if (!antwort.ok || this.zu) return;
          const klang = await ctx.decodeAudioData(await antwort.arrayBuffer());
          if (!this.zu) this.puffer.set(datei, klang);
        } catch {
          // siehe oben
        }
      }),
    );
    if (this.zu) return;
    this.bereit = true;
    this.folge();
  }

  /** Ob der Ton gerade zu hören ist. Falsch auch, solange der Browser auf einen Klick wartet. */
  get laeuft() {
    return this.spuren !== null;
  }

  /** Nach einem Klick: Jetzt darf der Browser Ton abspielen. */
  wecke() {
    if (this.ctx?.state === "suspended" && this.pegel > 0) void this.ctx.resume().catch(() => {});
  }

  /** Hält die Spuren im Takt des Films. Mit jedem Bild aufrufen. */
  folge() {
    const { ctx, film } = this;
    if (!ctx || !this.bereit || this.pegel === 0 || film.paused || film.seeking || film.readyState < 2 || ctx.state !== "running") return;
    const jetzt = ctx.currentTime;
    if (this.spuren) {
      const soll = jetzt - this.spuren.beginn + this.spuren.stelle;
      const ab = soll - film.currentTime - this.dauer * Math.round((soll - film.currentTime) / this.dauer);
      if (Math.abs(ab) < ABWEICHUNG) return;
      this.halt();
    }
    const stelle = film.currentTime;
    const stimmen = this.dateien.spuren.flatMap((datei) => {
      const klang = this.puffer.get(datei);
      if (!klang) return [];
      const quelle = ctx.createBufferSource();
      const regler = ctx.createGain();
      quelle.buffer = klang;
      quelle.loop = true;
      quelle.loopEnd = Math.min(this.dauer, klang.duration);
      quelle.connect(regler).connect(this.aus!);
      regler.gain.value = 0;
      regler.gain.setTargetAtTime(1, jetzt, 0.014);
      quelle.start(jetzt, stelle % this.dauer);
      return [{ quelle, regler }];
    });
    this.spuren = { beginn: jetzt, stelle, stimmen };
  }

  geraeusch(datei: string | null | undefined, staerke = 1, vorlauf = 0) {
    const klang = datei ? this.puffer.get(datei) : undefined;
    if (!klang || !this.ctx || !this.spuren || this.film.paused) return;
    const stimme = { quelle: this.ctx.createBufferSource(), regler: this.ctx.createGain() };
    stimme.quelle.buffer = klang;
    stimme.regler.gain.value = staerke;
    stimme.quelle.connect(stimme.regler).connect(this.aus!);
    stimme.quelle.onended = () => this.geraeusche.delete(stimme);
    this.geraeusche.add(stimme);
    stimme.quelle.start(this.ctx.currentTime + vorlauf);
  }

  /** Lässt alles kurz ausklingen. `folge` beginnt wieder an der Stelle des Films. */
  halt() {
    if (!this.ctx) return;
    const t = this.ctx.currentTime;
    for (const { quelle, regler } of [...(this.spuren?.stimmen ?? []), ...this.geraeusche]) {
      regler.gain.cancelScheduledValues(t);
      regler.gain.setTargetAtTime(0, t, 0.01);
      quelle.stop(t + 0.05);
    }
    this.spuren = null;
    this.geraeusche.clear();
  }

  schliesse() {
    this.zu = true;
    this.halt();
    this.puffer.clear();
    const ctx = this.ctx;
    this.ctx = null;
    this.aus = null;
    // Erst ausklingen lassen, dann schließen.
    if (ctx) setTimeout(() => void ctx.close().catch(() => {}), 80);
  }
}
