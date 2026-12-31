// Alle Kampagnen, die man sehen darf (0.6.8): bei der Spielleitung die ganzen,
// bei einem Spieler seine Sicht darauf. Dazu eine offene zum Bearbeiten.
import { dieseAnmeldung } from "./anmelderunde";
import { beutefenster } from "./beute.svelte";
import { uebertrage } from "./bogen";
import { kampagnennamen } from "./bogennamen.svelte";
import { fehlertext, hoere, ladeKampagnen, ladeKampagnendatei, speichereKampagne, type Bogen, type Kampagne, type Kampagnenstand, type Regeleintrag } from "./kern";
import { neues } from "./neues.svelte";
import type { Schritt } from "./verlauf.svelte";

class Kampagnen {
  stand = $state.raw<Kampagnenstand | null>(null);
  fehler = $state<string | null>(null);
  /** Bilder und Schriften als Text, unter `<Kampagne>/<Name>`. */
  dateien = $state.raw<Record<string, string>>({});
  #laedt = new Set<string>();
  #offen = 0;
  #ab: (() => void)[] = [];

  async lade() {
    // Was erst nach dem Abmelden ankommt, gehört nicht mehr hierher (0.6.11).
    const gilt = dieseAnmeldung();
    const schauer = neues.schauer;
    try {
      const neu = (await ladeKampagnen()) ?? null;
      if (!gilt()) return;
      if (schauer === neues.schauer) neues.grundlage(neu?.sichten ?? []);
      this.stand = neu;
      this.fehler = null;
      for (const k of [...(this.stand?.kampagnen ?? []), ...(this.stand?.sichten ?? [])]) kampagnennamen[k.id] = k.name;
    } catch (e) {
      if (gilt()) this.fehler = fehlertext(e);
    }
  }
  oeffne(): () => void {
    void this.lade();
    if (this.#offen++ === 0)
      for (const ereignis of ["kampagnen", "boegen"] as const)
        void Promise.resolve(hoere(ereignis, () => void this.lade()))
          .then((f) => (this.#offen ? f && this.#ab.push(f) : f?.()))
          .catch(() => {});
    return () => {
      if (--this.#offen) return;
      this.#ab.forEach((f) => f());
      this.#ab = [];
    };
  }
  /** Holt eine Datei, wenn sie noch fehlt. Beim Spieler kommt sie manchmal erst nach. */
  hole(id: string, name: string | undefined) {
    const s = `${id}/${name}`;
    if (!name || this.dateien[s] || this.#laedt.has(s)) return;
    this.#laedt.add(s);
    const gilt = dieseAnmeldung();
    ladeKampagnendatei(id, name)
      .then((d) => d && gilt() && (this.dateien = { ...this.dateien, [s]: d }), () => {})
      .finally(() => this.#laedt.delete(s));
  }
  datei = (id: string, name: string | undefined): string | null => (name ? (this.dateien[`${id}/${name}`] ?? null) : null);

  /** Was die Kampagne eines Bogens erlaubt. Eine eigene Auswahl seines Platzes geht vor. `null` ohne Kampagne. */
  regeln(kampagnen: string[] | undefined): { id: string; name: string; nurVoelker: boolean; voelker: string[]; freigaben: string[]; schicht: Regeleintrag[]; levelBis: number } | null {
    const [id, platz] = kampagnen?.[0]?.split("/") ?? [];
    if (!id) return null;
    const seine = (p: { eigene_voelker?: boolean; voelker?: string[] } | undefined) => (p?.eigene_voelker && p.voelker?.length ? { nurVoelker: true, voelker: p.voelker } : {});
    const k = this.stand?.kampagnen.find((x) => x.id === id);
    if (k) return { id, name: k.name, nurVoelker: !!k.nur_voelker, voelker: (k.voelker ?? []).map((v) => v.id), freigaben: (k.freigaben ?? []).map((v) => v.id), schicht: k.regeln ?? [], levelBis: k.level_bis ?? 0, ...seine(((p) => p && { ...p, voelker: p.voelker?.map((v) => v.id) })(k.plaetze?.find((p) => p.id === platz))) };
    const s = this.stand?.sichten.find((x) => x.id === id);
    return s ? { id, name: s.name, nurVoelker: s.nur_voelker, voelker: s.voelker, freigaben: s.freigaben, schicht: s.regeln ?? [], levelBis: s.level_bis ?? 0, ...seine(s.plaetze.find((p) => p.id === platz)) } : null;
  }

  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    beutefenster.vergiss();
    this.stand = null;
    this.dateien = {};
    this.fehler = null;
  }
}
export const kampagnen = new Kampagnen();

/** Fehlende Schalter und Gruppen heißen „aus“ und „leer“, nie leerer Text. */
const ganz = (k: Kampagne): Kampagne => ({ ...k, aussehen: k.aussehen || {}, nur_voelker: !!k.nur_voelker, mit_fraktionen: !!k.mit_fraktionen, start: k.start || {}, antraege: !!k.antraege });

/** Eine offene Kampagne. Gebaut wie `Bogenblatt`: Jede Änderung liegt sofort auf der Platte. */
export class Kampagnenblatt {
  kampagne = $state.raw<Kampagne | null>(null);
  fehler = $state<string | null>(null);
  schreibt = $state(0);
  #reihe: Promise<unknown> = Promise.resolve();
  constructor(
    readonly id: string,
    private readonly merke?: (s: Schritt) => void,
  ) {}
  /** Für die Ordner und Notizen, die wie am Bogen gebaut sind. */
  get bogen(): Bogen | null {
    return this.kampagne as unknown as Bogen | null;
  }
  /** Übernimmt, was auf der Platte liegt, solange hier niemand schreibt. */
  nimm(k: Kampagne | undefined) {
    if (!this.schreibt) this.kampagne = k ? ganz(k) : null;
  }
  aendere(wie: (k: Kampagne) => Kampagne, name?: string): Promise<boolean> {
    this.schreibt++;
    const p = this.#reihe.then(async () => {
      try {
        if (!this.kampagne) throw new Error("Die Kampagne ist nicht geladen.");
        const vorher = this.kampagne;
        const neu = ganz(wie(vorher));
        this.kampagne = ganz(await speichereKampagne(vorher, neu));
        this.fehler = null;
        if (name) {
          const drehe = async (von: Kampagne, nach: Kampagne) => {
            // Wer auf welchem Platz sitzt, ändert nur „Platz geben“ und „Freigeben“.
            const mit = (k: Kampagne) => ganz(uebertrage(k as unknown as Bogen, von as unknown as Bogen, nach as unknown as Bogen) as unknown as Kampagne);
            if (!(await this.aendere(mit))) throw new Error(this.fehler ?? "Das ließ sich nicht speichern.");
          };
          this.merke?.({ name, zurueck: () => drehe(neu, vorher), wieder: () => drehe(vorher, neu) });
        }
        return true;
      } catch (e) {
        this.fehler = fehlertext(e);
        return false;
      } finally {
        this.schreibt--;
      }
    });
    this.#reihe = p.catch(() => {});
    return p;
  }
}
