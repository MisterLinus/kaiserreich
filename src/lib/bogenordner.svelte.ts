// Was die Ordner am Bogen und die Leiste voneinander wissen (0.6.5).
import type { Bogen } from "./kern";
import { inhalt, istNeu, mappen } from "./mappen";

type Zeile = { id: string; titel: string; zahl: number; neu: boolean };
class Bogenordner {
  /** Je offenem Bogen seine Ordner, für die Leiste. */
  ordner = $state<Record<string, Zeile[]>>({});
  /** Was gerade offen ist: Ordner und Eintrag. */
  mappe = $state<Record<string, string>>({});
  seite = $state<Record<string, string | null>>({});
  /** Der Bogen soll seine Ordner zeigen. */
  ruf = $state<{ id: string; nr: number }>({ id: "", nr: 0 });

  melde(b: Bogen, leitung: boolean) {
    const zeile = (id: string, titel: string) => {
      const alles = inhalt(b, id);
      return { id, titel, zahl: alles.length, neu: alles.some((s) => istNeu(b, s, leitung)) };
    };
    const lose = zeile("", "Ohne Ordner");
    this.ordner[b.id] = [...mappen(b).map((m) => zeile(m.id, m.titel || "Ohne Namen")), ...(lose.zahl ? [lose] : [])];
  }
  /** Nach dem Abmelden bleibt nichts im Fenster. */
  vergiss() {
    this.ordner = {};
    this.mappe = {};
    this.seite = {};
  }
  zeige(id: string, mappe: string, seite: string | null = null) {
    this.mappe[id] = mappe;
    this.seite[id] = seite;
    this.ruf = { id, nr: this.ruf.nr + 1 };
  }
}
export const bogenordner = new Bogenordner();
