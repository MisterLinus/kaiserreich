// Was in diesem Fenster noch nicht gespeichert ist. Seiten, auf denen man
// schreibt, melden sich hier mit einem Wächter an. Bevor ein Tab seine Seite
// verliert oder das Fenster schließt, fragt die Arbeitsfläche hier nach:
// Artikel werden still gespeichert, bei Präsentationen fragt die App (0.4.7).

export interface Waechter {
  /** Wie die Rückfrage das Stück nennt. */
  name: () => string;
  offen: () => boolean;
  /** Speichert und liefert, ob es geklappt hat. */
  sichere: () => Promise<boolean>;
  /** Ohne Rückfrage speichern, wie der Editor es ohnehin von selbst tut. */
  still?: boolean;
}

export type Antwort = "speichern" | "verwerfen" | "bleiben";

export interface Frage {
  namen: string[];
  /** Das Speichern hat gerade nicht geklappt. */
  misslungen: boolean;
  antworte: (a: Antwort) => void;
}

class Ungespeichert {
  // Die Listen selbst sind kein Zustand von Svelte: Beim Abbau einer Seite
  // liest Svelte noch den Stand von vorher. Meldet sich im selben Zug schon
  // die nächste Seite an, ginge sie sonst beim Abmelden der alten verloren.
  #waechter: { tab: number; w: Waechter }[] = [];
  /** Wächter, deren Änderungen verworfen werden dürfen. */
  #verworfen: Waechter[] = [];
  #zaehler = 0;
  /** Sagt der Oberfläche, dass sich die Listen geändert haben. */
  #stand = $state(0);
  #geaendert() {
    this.#stand = ++this.#zaehler;
  }
  frage = $state<Frage | null>(null);
  #laeuft: Promise<unknown> = Promise.resolve();

  /** Meldet eine Seite an. Liefert das Abmelden. */
  melde(tab: number, w: Waechter): () => void {
    this.#waechter = [...this.#waechter, { tab, w }];
    this.#geaendert();
    return () => {
      this.#waechter = this.#waechter.filter((x) => x.w !== w);
      this.#verworfen = this.#verworfen.filter((x) => x !== w);
      this.#geaendert();
    };
  }

  /** Was offen ist: in diesen Tabs oder, ohne Angabe, im ganzen Fenster. */
  offen(tabs: number[] | null = null): Waechter[] {
    void this.#stand;
    return this.#waechter.filter((x) => (!tabs || tabs.includes(x.tab)) && !this.#verworfen.includes(x.w) && x.w.offen()).map((x) => x.w);
  }

  /** Speichert oder fragt. Wahr heißt: Es geht nichts Ungefragtes verloren. */
  pruefe(tabs: number[] | null = null): Promise<boolean> {
    // Eine Frage nach der anderen, auch wenn schnell geklickt wird.
    const lauf = this.#laeuft.then(() => this.#pruefe(tabs));
    this.#laeuft = lauf.catch(() => {});
    return lauf;
  }

  async #pruefe(tabs: number[] | null): Promise<boolean> {
    for (const w of this.offen(tabs).filter((x) => x.still)) await w.sichere().catch(() => false);
    let misslungen = false;
    for (;;) {
      const rest = this.offen(tabs);
      if (rest.length === 0) return true;
      const antwort = await new Promise<Antwort>((antworte) => {
        this.frage = { namen: rest.map((w) => w.name()), misslungen: misslungen || rest.some((w) => w.still), antworte };
      });
      this.frage = null;
      if (antwort === "bleiben") return false;
      if (antwort === "verwerfen") {
        this.#verworfen = [...this.#verworfen, ...rest];
        this.#geaendert();
        return true;
      }
      for (const w of rest) await w.sichere().catch(() => false);
      misslungen = true;
    }
  }

  /** Das Verlassen kam doch nicht zustande: Alles gilt wieder als offen. */
  behalteAlles() {
    this.#verworfen = [];
    this.#geaendert();
  }
}

export const ungespeichert = new Ungespeichert();
