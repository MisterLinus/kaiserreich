// Setzt den empfohlenen Wert eines Schritts (Schritt 15). Jeder Schritt mit
// einem setzbaren Wert steht hier; Schritte, die nur begründen („text“),
// setzen nichts. Gesetzt wird über dieselben Wege wie in den Einstellungen.
import {
  ladeAussehen,
  ladeHauptmenue,
  ladeSicherung,
  setzeHinweisdauer,
  speichereAussehen,
  stelleSicherungEin,
  stelleUpdateEin,
  type Aussehen,
  type Fenstermodus,
  type Menueeinstellung,
  type Sicherungseinstellung,
  type Startseite,
} from "../kern";
import { bewegungVon } from "../../design/aussehen";
import { alsBewegung } from "./katalog";
import type { holeZustand } from "../zustand.svelte";

type Zustand = ReturnType<typeof holeZustand>;
const alsObjekt = (wert: unknown) => (wert && typeof wert === "object" ? (wert as Record<string, unknown>) : {});

async function aussehen(z: Zustand, teil: Partial<Aussehen>) {
  const jetzt = z.aussehen?.aussehen ?? (await ladeAussehen()).aussehen;
  z.uebernimmAussehen(await speichereAussehen({ ...jetzt, ...teil }));
}

const SETZEN: Record<string, (z: Zustand, wert: unknown) => Promise<unknown>> = {
  "sicherung.automatisch": async (_z, wert) => {
    const stand = await ladeSicherung();
    await stelleSicherungEin({ ...stand.einstellung, ...alsObjekt(wert) } as Sicherungseinstellung);
  },
  "darstellung.aussehen": (z, wert) => aussehen(z, alsObjekt(wert) as Partial<Aussehen>),
  "leistung.sparmodus": async (z, wert) => {
    const jetzt = (z.aussehen ?? (await ladeAussehen())).aussehen;
    await aussehen(z, { sparmodus: false, gestaltung: { ...jetzt.gestaltung, bewegung: alsBewegung(wert) } });
  },
  "updates.start": (_z, wert) => stelleUpdateEin(wert === true),
  "hinweise.dauer": async (z, wert) => {
    const neu = await setzeHinweisdauer(Number(wert));
    z.hinweisdauer = neu.hinweisdauer ?? Number(wert);
  },
  "fenster.modus": (z, wert) => z.setzeModus(wert as Fenstermodus),
  "hauptmenue.musik": async (z, wert) => {
    const jetzt = z.menue?.einstellung ?? (await ladeHauptmenue()).einstellung;
    await z.speichereMenue({ ...jetzt, ...alsObjekt(wert) } as Menueeinstellung);
  },
  "allgemein.startseite": (z, wert) => z.setzeStartseite(wert as Startseite),
  "allgemein.rueckfrage": (z, wert) => z.setzeRueckfrageLaden(wert === true),
  "debug.fehlerhinweis": (z, wert) => z.setzeFehlerhinweis(wert === true),
};

/** Ob sich der Wert dieses Schritts setzen lässt. */
export const laesstSichSetzen = (kennung: string) => kennung in SETZEN;

/** Setzt den Wert. Liefert false, wenn es für diesen Schritt nichts zu setzen gibt. */
export async function setze(z: Zustand, kennung: string, wert: unknown): Promise<boolean> {
  const tat = SETZEN[kennung];
  if (!tat || wert === undefined) return false;
  await tat(z, wert);
  return true;
}

/** Was gerade eingestellt ist, kurz für die Zusammenfassung. Null: Das weiß nur die Karte selbst. */
export function jetzigerWert(z: Zustand, kennung: string): string | null {
  const a = z.aussehen?.aussehen;
  const design: Record<string, string> = { dunkel: "Dunkel (Foliant)", hell: "Hell", system: "Wie Windows" };
  switch (kennung) {
    case "darstellung.aussehen":
      return a ? `${a.design === "dunkel" && a.farbwelt === "tiefenwald" ? "Tiefenwald" : (design[a.design] ?? a.design)}, ${a.schriftgrad} %` : null;
    case "leistung.sparmodus":
      return a ? { normal: "Normal", ruhig: "Ruhig", aus: "Aus" }[bewegungVon(a)] : null;
    case "fenster.modus":
      return { fenster: "Fenster", randlos: "Randlos", vollbild: "Vollbild" }[z.modus] ?? z.modus;
    case "allgemein.startseite":
      return { hauptmenue: "Hauptmenü", wiki: "Wiki", leseecke: "Lese-Ecke", tabs: "Tabs vom letzten Mal" }[z.startseite] ?? z.startseite;
    case "hinweise.dauer":
      return z.hinweisdauer === 0 ? "Bleibt stehen" : `${z.hinweisdauer} Sekunden`;
    case "hauptmenue.musik": {
      const m = z.menue?.einstellung;
      return m ? `Musik ${m.musik ? `an ${m.lautstaerke} %` : "aus"}, Wechsel ${m.wechsel ? "an" : "aus"}` : null;
    }
    case "allgemein.rueckfrage":
      return z.rueckfrageLaden ? "An" : "Aus";
    case "debug.fehlerhinweis":
      return z.fehlerhinweis ? "An" : "Aus";
    case "daten.ordner":
      return z.ort?.pfad ?? null;
    default:
      return null;
  }
}
