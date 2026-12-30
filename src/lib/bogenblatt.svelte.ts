// Ein offener Charakterbogen in einem Fenster (0.6.2). Jede Änderung wird
// sofort gespeichert. Mehrere hintereinander warten aufeinander, und jede
// setzt auf dem auf, was zuletzt wirklich auf der Platte lag.
import { uebertrage } from "./bogen";
import { bogennamen } from "./bogennamen.svelte";
import { fehlertext, hoere, ladeBogenbild, liesBogen, setzeBogenAufNull, speichereBogen, waehleBogenbild, type Bogen, type OffenerBogen, type Rechnung } from "./kern";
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
  /** Derselbe Bogen kann zweimal offen sein, als Bogen und als Notiz im eigenen Tab (0.6.19).
      Beide speichern nacheinander und haben sofort denselben Stand. */
  static readonly #offene = new Set<Bogenblatt>();
  static readonly #reihen = new Map<string, Promise<unknown>>();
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
    const p = (Bogenblatt.#reihen.get(this.id) ?? Promise.resolve()).then(tu);
    const danach = p.catch(() => {}).then(() => void (Bogenblatt.#reihen.get(this.id) === danach && Bogenblatt.#reihen.delete(this.id)));
    Bogenblatt.#reihen.set(this.id, danach);
    return p;
  }

  /** Nimmt, was eben gespeichert wurde, für jeden, der diesen Bogen offen hat. */
  #verteile(o: OffenerBogen) {
    this.#nimm(o);
    for (const x of Bogenblatt.#offene) if (x !== this && x.id === this.id) x.#nimm(o);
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
    Bogenblatt.#offene.add(this);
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
      Bogenblatt.#offene.delete(this);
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
        this.#verteile(await speichereBogen(vorher, neu));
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

  /** Beginnt den Charakter von vorn (0.6.19). Zurücknehmen lässt es sich nicht. */
  aufNull(): Promise<boolean> {
    this.schreibt++;
    return this.#nacheinander(async () => {
      try {
        this.#verteile(await setzeBogenAufNull(this.id, new Date().toLocaleDateString("de-DE", { dateStyle: "medium" })));
        this.fehler = null;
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
        if (o) this.#verteile(o);
        this.fehler = null;
      } catch (e) {
        this.fehler = fehlertext(e);
      }
    });
  }
}
