// Rückgängig und Wiederholen. Der Verlauf merkt sich die letzten Schritte
// eines Fensters, solange die App läuft. Jeder Schritt weiß selbst, wie er
// sich zurücknimmt und wie er sich erneut ausführt. Mit dem Wiki kommen
// hier die Änderungen an Artikeln dazu.

export interface Schritt {
  /** Was geschehen ist, etwa „Arbeitsbereich „Novel“ gelöscht“. */
  name: string;
  zurueck: () => Promise<unknown>;
  wieder: () => Promise<unknown>;
  /** Fragt vor dem Zurücknehmen nach (0.6.23). Bei „Nein“ bleibt alles, auch der Schritt. */
  fragt?: () => Promise<boolean>;
}

/** So viele Schritte lassen sich zurücknehmen. */
export const SCHRITTE_MAX = 20;

export class Verlauf {
  /** Was sich zurücknehmen lässt, das Neueste zuletzt. */
  getan = $state<Schritt[]>([]);
  /** Was zurückgenommen wurde und sich wiederholen lässt. */
  zurueckgenommen = $state<Schritt[]>([]);
  /** Wahr, solange gerade ein Schritt zurückgenommen oder wiederholt wird. */
  arbeitet = $state(false);
  /** Zählt jedes Vergessen: Ein Schritt, der dabei noch lief, kommt nicht zurück. */
  #neu = 0;

  get naechsterZurueck(): Schritt | null {
    return this.getan.at(-1) ?? null;
  }

  get naechsterWieder(): Schritt | null {
    return this.zurueckgenommen.at(-1) ?? null;
  }

  /** Hält einen neuen Schritt fest. Was zurückgenommen war, verfällt damit. */
  merke(schritt: Schritt) {
    this.getan = [...this.getan, schritt].slice(-SCHRITTE_MAX);
    this.zurueckgenommen = [];
  }

  /** Nimmt den letzten Schritt zurück. Liefert ihn, oder null, wenn es
      keinen gibt. Klappt es nicht, verfällt der Schritt und der Fehler
      geht an den Aufrufer. */
  async zurueck(): Promise<Schritt | null> {
    const schritt = this.naechsterZurueck;
    if (!schritt || this.arbeitet) return null;
    this.arbeitet = true;
    const neu = this.#neu;
    try {
      if (schritt.fragt && !(await schritt.fragt())) return null;
      this.getan = this.getan.filter((s) => s !== schritt);
      await schritt.zurueck();
      if (neu !== this.#neu) return null;
      this.zurueckgenommen = [...this.zurueckgenommen, schritt];
      return schritt;
    } finally {
      this.arbeitet = false;
    }
  }

  /** Führt den zuletzt zurückgenommenen Schritt erneut aus. */
  async wieder(): Promise<Schritt | null> {
    const schritt = this.naechsterWieder;
    if (!schritt || this.arbeitet) return null;
    this.arbeitet = true;
    this.zurueckgenommen = this.zurueckgenommen.slice(0, -1);
    const neu = this.#neu;
    try {
      await schritt.wieder();
      if (neu !== this.#neu) return null;
      this.getan = [...this.getan, schritt].slice(-SCHRITTE_MAX);
      return schritt;
    } finally {
      this.arbeitet = false;
    }
  }

  /** Vergisst alles, etwa nach dem Wechsel des Datenordners. */
  leere() {
    this.#neu++;
    this.getan = [];
    this.zurueckgenommen = [];
  }
}
