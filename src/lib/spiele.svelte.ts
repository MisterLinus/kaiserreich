// Was die Spielseiten gemeinsam haben (0.6.24): Laden, Abgleich mit dem
// Server, der Wechsel um Mitternacht deutscher Zeit und die Kartenbilder.
import { fehlertext, gleicheSpieleAb, hoere, ladeKartenbild, type Spielergebnisse, type Vorratslage } from "./kern";

// Die Kopfbilder der Spiele. Fehlt eines noch, steht das gemeinsame da.
const bilder = import.meta.glob<string>("../design/wiki/spiele/*.webp", { eager: true, import: "default" });
const spielbild = (name: string) => bilder[`../design/wiki/spiele/${name}.webp`] ?? bilder["../design/wiki/spiele/spiele.webp"];
export const SPIELBILD = { wettlauf: spielbild("wettlauf"), jahr: spielbild("jahr"), vierer: spielbild("vierergruppen") };

const berlin = new Intl.DateTimeFormat("sv-SE", { timeZone: "Europe/Berlin" });
export const heutigerTag = () => berlin.format(new Date());

const tagform = new Intl.DateTimeFormat("de-DE", { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" });
export const tagInWorten = (tag: string) => tagform.format(new Date(`${tag}T00:00:00Z`));

/** Wie lange der Vorrat an Rätseln reicht, in Worten. */
export function reichtBis(v: Vorratslage): string {
  if (!v.bis) return "noch keine Rätsel eingelesen.";
  if (!v.tage) return `aufgebraucht, das letzte Rätsel war am ${tagInWorten(v.bis)}.`;
  return `reicht bis ${tagInWorten(v.bis)} (${v.tage} ${v.tage === 1 ? "Tag" : "Tage"}).`;
}

/**
 * Meldet, wenn sich die Welt geändert hat, etwa nach einem Abgleich: Ein
 * Artikel, der geheim wurde, muss auch aus einem offenen Spiel verschwinden.
 * Liefert das Aufräumen.
 */
export function beiNeuerWelt(tu: () => void): () => void {
  let vorbei = false;
  let ab: (() => void) | undefined;
  Promise.resolve()
    .then(() => hoere("arbeitsbereiche", () => !vorbei && tu()))
    .then(
      (f) => (vorbei ? f?.() : (ab = f)),
      () => {},
    );
  return () => {
    vorbei = true;
    ab?.();
  };
}

/** Ein Spiel des Tages: der eigene Stand und die Ergebnisse der anderen. */
export class Tagesspiel<S extends { tag: string }> {
  seite = $state.raw<S | null>(null);
  fehler = $state<string | null>(null);
  /** Wer heute fertig ist; `null`, solange der Server nicht geantwortet hat. */
  andere = $state.raw<Spielergebnisse | null>(null);
  ohneServer = $state(false);
  laeuft = $state(false);
  /** Zählt jede Anfrage: Eine ältere Antwort überschreibt keine neuere. */
  #lauf = 0;
  /** Die Welt hat sich während eines Zuges geändert: danach neu laden. */
  #nochmal = false;

  constructor(
    private bereich: string,
    private hole: () => Promise<S>,
  ) {}

  async #gleicheAb() {
    const n = ++this.#lauf;
    try {
      const andere = await gleicheSpieleAb(this.bereich);
      if (n !== this.#lauf) return;
      this.andere = andere;
      this.ohneServer = andere === null;
      // Was auf einem anderen PC schon gespielt ist, kam gerade dazu.
      if (andere) {
        const seite = await this.hole();
        if (n === this.#lauf) this.seite = seite;
      }
    } catch {
      if (n === this.#lauf) this.ohneServer = true;
    }
  }

  async lade() {
    const n = ++this.#lauf;
    try {
      const seite = await this.hole();
      if (n !== this.#lauf) return;
      this.seite = seite;
      this.fehler = null;
      void this.#gleicheAb();
    } catch (f) {
      if (n === this.#lauf) this.fehler = fehlertext(f);
    }
  }

  /** Ein Zug. Liefert, warum er nicht ging; dann ist der Stand neu geladen. */
  async zug(tu: () => Promise<S>, abgleich = true): Promise<string | null> {
    if (this.laeuft) return null;
    this.laeuft = true;
    this.#lauf++;
    try {
      this.seite = await tu();
      if (abgleich) void this.#gleicheAb();
      return null;
    } catch (f) {
      await this.lade();
      return fehlertext(f);
    } finally {
      this.laeuft = false;
      if (this.#nochmal) {
        this.#nochmal = false;
        void this.lade();
      }
    }
  }

  /** Lädt neu, sobald ein neuer Tag beginnt oder sich die Welt ändert. Liefert das Aufräumen. */
  wache() {
    const uhr = setInterval(() => {
      if (this.seite && heutigerTag() !== this.seite.tag) void this.lade();
    }, 30_000);
    const ab = beiNeuerWelt(() => {
      if (this.laeuft) this.#nochmal = true;
      else void this.lade();
    });
    return () => {
      clearInterval(uhr);
      ab();
    };
  }
}

// ---------- Bilder ----------

/** Macht aus den Bytes des Kerns eine Adresse, die nichts verrät. `null`: Das Bild fehlt hier. */
export async function alsAdresse(bytes: Promise<ArrayBuffer>): Promise<string | null> {
  const b = await bytes;
  return b?.byteLength ? URL.createObjectURL(new Blob([b])) : null;
}

const HOECHSTENS = 150;
const karten = new Map<string, Promise<string | null>>();
/** Das Bild einer Karte, die ihren Namen schon nennt. Die letzten bleiben im Speicher. */
export function kartenbild(bereich: string, kennung: string): Promise<string | null> {
  const k = `${bereich}/${kennung}`;
  const da = karten.get(k);
  if (da) {
    karten.delete(k);
    karten.set(k, da);
    return da;
  }
  const neu = alsAdresse(ladeKartenbild(bereich, kennung)).catch(() => null);
  karten.set(k, neu);
  if (karten.size > HOECHSTENS) {
    const [alt, adresse] = karten.entries().next().value!;
    karten.delete(alt);
    void adresse.then((a) => a && URL.revokeObjectURL(a));
  }
  return neu;
}
