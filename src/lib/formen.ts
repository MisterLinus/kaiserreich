// Fertige Formen aus den Regeln (0.6.22), etwa die eines Volks. Angeboten wird,
// was zum Charakter gehört und er am Level schon hat.
import { neueZeile } from "./bogen";
import { seitenbaustein, zeigeKachel } from "./bogenbausteine";
import type { Bogen, Bogenstufe, Regeleintrag } from "./kern";

export interface Formangebot {
  eintrag: Regeleintrag;
  titel: string;
  form: Bogenstufe;
  /** Steht schon am Bogen. */
  da: boolean;
}

export function formangebote(b: Bogen | null | undefined, eintraege: Regeleintrag[], level: number): Formangebot[] {
  const hat = new Set((b?.wahl ?? []).map((w) => w.vorlage).filter(Boolean));
  const da = new Set((b?.seiten ?? []).filter((s) => s.art === "form").flatMap((s) => (s.stufen ?? []).map((x) => `${x.vorlage}/${x.titel}`)));
  return eintraege
    .filter((e) => e.formen?.length && e.bezug?.some((x) => hat.has(x)))
    .flatMap((e) => e.formen!.filter((f) => f.form && (f.ab_level ?? 0) <= level).map((f) => ({ eintrag: e, titel: f.titel || e.name, form: f.form!, da: da.has(`${e.id}/${f.form!.titel}`) })));
}

/** Legt die Form als eigene Kachel an, noch nicht verwandelt. */
export function nimmForm(b: Bogen, a: Formangebot): Bogen {
  const id = neueZeile();
  const mitId = <T extends object>(x: T): T & { id: string } => ({ ...structuredClone(x), id: neueZeile() });
  const form: Bogenstufe = { ...mitId(a.form), geschafft: false, vorlage: a.eintrag.id, wirkung: a.form.wirkung?.map((w) => ({ ...mitId(w), zeitweilig: true, obendrauf: true })), faehigkeiten: a.form.faehigkeiten?.map((f) => ({ ...mitId(f), art: f.art || "eigen" })) };
  return zeigeKachel({ ...b, seiten: [...(b.seiten ?? []), { id, art: "form", titel: a.titel, stufen: [form] }] }, seitenbaustein(id));
}
