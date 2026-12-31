// Speicherplätze für die eigene Anordnung (0.6.11). Ein Platz gehört dem Konto
// und gilt für alle seine Charaktere. Er merkt sich, wo jeder Baustein steht,
// dazu die eigenen Kacheln mit ihrem Aufbau und die angepinnten Seiten. Was
// ein Charakter darin stehen hat (Zählerstände, Haken, Notiztexte, Zeilen
// einer Liste), merkt er sich nicht. Beim Anwenden entsteht Fehlendes neu,
// gelöscht oder überschrieben wird am Ziel nichts.
import { neueZeile } from "./bogen";
import { ordne, plaetze, seitenbaustein, seiteVon } from "./bogenbausteine";
import type { Bogen, Bogenbaustein, Bogenseite, Bogenstufe, Kachelzeile } from "./kern";
import { KACHELSEITEN } from "./mappen";

export const PLAETZE = 10;
export const NAME_MAX = 60;
const KACHEL = "kachel:";

/** Der Aufbau einer Kachel oder angepinnten Seite, ohne ihren Inhalt. */
export interface Kachelvorlage {
  art: string;
  titel: string;
  /** Bei einem Wikiartikel: `Arbeitsbereich/Kennung`. */
  ziel?: string;
  spalten?: string[];
  stufen?: Pick<Bogenstufe, "titel" | "text" | "anforderung" | "wirkung" | "faehigkeiten" | "deckel_plus" | "kosten_mal" | "nach_schlaf_voll" | "leben_dazu" | "begrenzungen" | "vorlage">[];
  zeilen?: Pick<Kachelzeile, "name" | "hoechstens">[];
}
export interface Platzinhalt {
  v: 1;
  /** In der Folge, in der sie stehen. Eine Kachel heißt hier `kachel:<Stelle in kacheln>`. */
  bausteine: Bogenbaustein[];
  kacheln: Kachelvorlage[];
}
export interface Bogenplatz {
  name: string;
  inhalt: string;
}

const ohneLeeres = <T extends object>(o: T): T => Object.fromEntries(Object.entries(o).filter(([, w]) => w !== undefined && w !== null && w !== "" && !(Array.isArray(w) && !w.length))) as T;

function vorlage(s: Bogenseite): Kachelvorlage {
  const kachel = KACHELSEITEN.includes(s.art ?? "");
  return ohneLeeres({
    art: s.art ?? "frei",
    titel: s.titel ?? "",
    ziel: s.art === "artikel" ? s.ziel : undefined,
    spalten: kachel ? s.spalten : undefined,
    stufen: kachel ? s.stufen?.filter((x) => !x.verdeckt).map((x) => ohneLeeres({ titel: x.titel, text: x.text, anforderung: x.anforderung, wirkung: x.wirkung, faehigkeiten: x.faehigkeiten, deckel_plus: x.deckel_plus || undefined, kosten_mal: x.kosten_mal, nach_schlaf_voll: x.nach_schlaf_voll, leben_dazu: x.leben_dazu || undefined, begrenzungen: x.begrenzungen, vorlage: x.vorlage })) : undefined,
    // Bei einem Zähler gehören Name und Höchstwert zum Aufbau, der Stand nicht. Die Zeilen einer Liste sind Inhalt.
    zeilen: s.art === "zaehler" ? s.zeilen?.map((x) => ohneLeeres({ name: x.name, hoechstens: x.hoechstens })) : undefined,
  });
}

/** Hält fest, wie dieser Bogen gerade angeordnet ist. */
export function erfasse(b: Bogen): Platzinhalt {
  const kacheln: Kachelvorlage[] = [];
  const bausteine: Bogenbaustein[] = [];
  for (const p of plaetze(b)) {
    const s = seiteVon(b, p.id);
    if (s && (s.geheim || s.verdeckt)) continue;
    const id = s ? KACHEL + (kacheln.push(vorlage(s)) - 1) : p.id;
    bausteine.push(ohneLeeres({ id, ort: p.ort, aus: p.aus || undefined, hochkant: p.hochkant || undefined }));
  }
  // Die Folge der Zähler im Vorratsblock.
  for (const z of b.bausteine ?? []) if (z.id.startsWith("vorrat:")) bausteine.push(ohneLeeres({ id: z.id, aus: z.aus || undefined }));
  return { v: 1, bausteine, kacheln };
}

export function lies(p: Bogenplatz): Platzinhalt | null {
  try {
    const i = JSON.parse(p.inhalt) as Platzinhalt;
    return i && i.v === 1 && Array.isArray(i.bausteine) && Array.isArray(i.kacheln) ? i : null;
  } catch {
    return null;
  }
}

const gleich = (s: Bogenseite, k: Kachelvorlage) => (s.art ?? "frei") === k.art && (s.titel ?? "") === k.titel && (k.art !== "artikel" || s.ziel === k.ziel);
function neueSeite(k: Kachelvorlage): Bogenseite {
  const s = ohneLeeres<Bogenseite>({
    id: neueZeile(),
    art: k.art,
    titel: k.titel,
    ziel: k.ziel,
    spalten: k.spalten,
    stufen: k.stufen?.map((x) => ({ ...structuredClone(x), id: neueZeile(), faehigkeiten: x.faehigkeiten?.map((f) => ({ ...structuredClone(f), id: neueZeile() })), wirkung: x.wirkung?.map((w) => ({ ...structuredClone(w), id: neueZeile() })) })),
    zeilen: k.zeilen?.map((x) => ({ ...x, id: neueZeile() })),
  });
  // Eine Liste beginnt leer, wie eine neu angelegte.
  return k.art === "liste" ? { ...s, zeilen: [] } : s;
}

/** Stellt einen Bogen so auf wie der Platz. Was dem Bogen fehlt, kommt leer dazu; was er sonst hat, bleibt und steht am Ende. */
export function wendeAn(b: Bogen, inhalt: Platzinhalt): { bogen: Bogen; neu: string[] } {
  const seiten = [...(b.seiten ?? [])];
  const vergeben = new Set<string>();
  const neu: string[] = [];
  const ids = inhalt.kacheln.map((k) => {
    let s = seiten.find((x) => !vergeben.has(x.id) && gleich(x, k));
    if (!s) {
      s = neueSeite(k);
      seiten.push(s);
      neu.push(k.titel || "Ohne Titel");
    }
    vergeben.add(s.id);
    return seitenbaustein(s.id);
  });
  const liste = inhalt.bausteine.flatMap((z) => {
    if (!z.id.startsWith(KACHEL)) return [z];
    const id = ids[Number(z.id.slice(KACHEL.length))];
    return id ? [{ ...z, id }] : [];
  });
  return { bogen: ordne({ ...b, seiten }, liste), neu };
}

/** Legt einen Platz an oder überschreibt den an dieser Stelle. */
export function mitPlatz(plaetze: Bogenplatz[], name: string, b: Bogen, stelle = plaetze.length): Bogenplatz[] {
  const p = { name: name.trim().slice(0, NAME_MAX), inhalt: JSON.stringify(erfasse(b)) };
  return stelle < plaetze.length ? plaetze.map((x, i) => (i === stelle ? p : x)) : [...plaetze, p].slice(0, PLAETZE);
}
