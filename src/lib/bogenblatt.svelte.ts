// Ein offener Charakterbogen in einem Fenster (0.6.2). Jede Änderung wird
// sofort gespeichert. Mehrere hintereinander warten aufeinander, und jede
// setzt auf dem auf, was zuletzt wirklich auf der Platte lag.
import { uebertrage } from "./bogen";
import { bogennamen } from "./bogennamen.svelte";
import { fehlertext, hoere, ladeBogenbild, liesBogen, speichereBogen, waehleBogenbild, type Bogen, type OffenerBogen, type Rechnung } from "./kern";
import type { Schritt } from "./verlauf.svelte";

export class Bogenblatt {
  offen = $state.raw<OffenerBogen | null>(null);
  bild = $state<string | null>(null);
  fehler = $state<string | null>(null);
  /** Ließ sich gar nicht öffnen, etwa weil er im Papierkorb liegt. */
  weg = $state(false);
  schreibt = $state(0);
  bogen = $derived<Bogen | null>(this.offen?.bogen ?? null);
  rechnung = $derived<Rechnung | null>(this.offen?.rechnung ?? null);
  #reihe: Promise<unknown> = Promise.resolve();
  #bildname = "";

  constructor(
    readonly id: string,
    private readonly merke?: (s: Schritt) => void,
  ) {}

  #nimm(o: OffenerBogen) {
    this.offen = o;
    this.weg = false;
    bogennamen[this.id] = o.bogen.name;
    const name = o.bogen.bild ?? "";
    if (name === this.#bildname) return;
    this.#bildname = name;
    if (!name) this.bild = null;
    else
      ladeBogenbild(this.id, name).then(
        (b) => this.#bildname === name && (this.bild = b),
        () => {},
      );
  }

  #nacheinander<T>(tu: () => Promise<T>): Promise<T> {
    const p = this.#reihe.then(tu);
    this.#reihe = p.catch(() => {});
    return p;
  }

  lade(): Promise<void> {
    return this.#nacheinander(async () => {
      try {
        this.#nimm(await liesBogen(this.id));
        this.fehler = null;
      } catch (e) {
        this.weg = !this.offen;
        this.fehler = fehlertext(e);
      }
    });
  }

  /** Lädt und hört zu, solange die Seite offen ist. */
  oeffne(): () => void {
    void this.lade();
    let vorbei = false;
    const ab: (() => void)[] = [];
    // Auch neue Regeln ändern die Zahlen auf dem Bogen.
    for (const ereignis of ["boegen", "regelwerk"] as const)
      void Promise.resolve(hoere(ereignis, () => !this.schreibt && void this.lade()))
        .then((f) => (vorbei ? f?.() : f && ab.push(f)))
        .catch(() => {});
    return () => {
      vorbei = true;
      ab.forEach((f) => f());
    };
  }

  /** Ändert und speichert. Mit `name` lässt es sich mit Strg+Z zurücknehmen.
      Wahr, wenn es auf der Platte liegt. */
  aendere(wie: (b: Bogen) => Bogen, name?: string): Promise<boolean> {
    this.schreibt++;
    return this.#nacheinander(async () => {
      try {
        if (!this.offen) throw new Error("Der Bogen ist nicht geladen.");
        const vorher = this.offen.bogen;
        const neu = wie(vorher);
        this.#nimm(await speichereBogen(vorher, neu));
        this.fehler = null;
        if (name) {
          const drehe = async (von: Bogen, nach: Bogen) => {
            if (!(await this.aendere((b) => uebertrage(b, von, nach)))) throw new Error(this.fehler ?? "Das ließ sich nicht speichern.");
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
  }

  waehleBild(gegenstand: string | null = null): Promise<void> {
    return this.#nacheinander(async () => {
      try {
        const o = await waehleBogenbild(this.id, gegenstand);
        if (o) this.#nimm(o);
        this.fehler = null;
      } catch (e) {
        this.fehler = fehlertext(e);
      }
    });
  }
}
