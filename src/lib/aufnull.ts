// Was seit „Auf Null“ ausgeschaltet ist (0.6.19): alles, was jemand von Hand
// eingetragen hat. Es bleibt am Bogen, wirkt aber erst wieder, wenn man es
// einschaltet. Was vorher schon ruhte, zählt hier nicht dazu.
import { abweichungssatz, VON_HAND } from "./bogen";
import { zielVon } from "./besonderheit";
import type { Bogen, Bogenabweichung, Rechnung } from "./kern";
import { nameVon, type Nachschlagen } from "./regelwerk";

export interface Ausgeschaltetes {
  /** Eindeutig, etwa `abweichung:<Kennung>`. */
  id: string;
  art: string;
  name: string;
  satz: string;
  /** Von Hand gegeben: Das schaltet nur die Spielleitung. */
  nurLeitung?: boolean;
}

const gruppe = (a: Bogenabweichung) => a.besonderheit || a.id;
const wartet = (x: { ruht?: boolean; genullt?: boolean }) => !!x.ruht && !!x.genullt;

export function ausgeschaltete(b: Bogen, r: Rechnung | null | undefined, finde: Nachschlagen): Ausgeschaltetes[] {
  const frei = new Map<string, Ausgeschaltetes>();
  for (const a of (b.abweichungen ?? []).filter(wartet)) {
    const id = `abweichung:${gruppe(a)}`;
    const satz = `${zielVon(a.ziel, r, finde)} ${abweichungssatz(a)}`;
    const da = frei.get(id);
    if (da) da.satz += `, ${satz}`;
    else frei.set(id, { id, art: "Freier Eintrag", name: a.grund || "Ohne Grund", satz });
  }
  // Skills einer Besonderheit gehören zu ihr, auch beim Einschalten (0.6.21).
  const zeilen = (b.ausgeschaltet ?? []).filter((a) => !a.selbst);
  for (const w of zeilen.flatMap((a) => (a.wahl?.besonderheit ? [a.wahl] : []))) {
    const id = `abweichung:${w.besonderheit}`;
    const satz = `Skill „${nameVon(w.vorlage, finde)}“`;
    const da = frei.get(id);
    if (da) da.satz += `, ${satz}`;
    else frei.set(id, { id, art: "Freier Eintrag", name: w.text || "Ohne Grund", satz });
  }
  return [
    ...frei.values(),
    ...(b.formeln ?? []).filter(wartet).map((f) => ({ id: `formel:${f.id}`, art: "Eigene Formel", name: f.grund || "Ohne Grund", satz: zielVon(f.ziel, r, finde) })),
    ...(b.seiten ?? []).flatMap((s) => (s.stufen ?? []).filter((x) => x.genullt && !x.geschafft).map((x) => ({ id: `stufe:${x.id}`, art: s.titel || "Kachel", name: x.titel || "Ohne Titel", satz: x.text ?? "" }))),
    ...zeilen.filter((a) => !a.wahl?.besonderheit).map((a) => {
      const w: { name?: string; text?: string; vorlage?: string } = a.wahl ?? a.faehigkeit ?? a.schutz ?? {};
      const art = a.wahl ? "Von Hand gegeben" : a.faehigkeit ? "Eigene Fähigkeit" : "Schutz";
      return { id: `zeile:${a.id}`, art, name: w.name || nameVon(w.vorlage, finde) || "Ohne Namen", satz: w.text ?? "", ...(a.wahl ? { nurLeitung: true } : {}) };
    }),
  ];
}

/** Was jemand selbst ausgeschaltet hat, wartet nicht und hat hier keine Kennung. */
const zeilenkennung = (a: NonNullable<Bogen["ausgeschaltet"]>[number]) => (a.selbst ? "" : a.wahl?.besonderheit ? `abweichung:${a.wahl.besonderheit}` : `zeile:${a.id}`);
const EINMAL = new Set(Object.values(VON_HAND).filter((v) => v.einmal).map((v) => v.art));

/** Schaltet diese Einträge wieder ein. Von Hand Gegebenes, das es nur einmal gibt, ersetzt, was dort inzwischen steht. */
export function schalteEin(b: Bogen, ids: string[]): Bogen {
  const an = new Set(ids);
  const wach = <T extends { ruht?: boolean; genullt?: boolean }>(x: T): T => ({ ...x, ruht: false, genullt: false });
  const zurueck = (b.ausgeschaltet ?? []).filter((a) => an.has(zeilenkennung(a)));
  const wahl = zurueck.flatMap((a) => (a.wahl ? [a.wahl] : []));
  const stehtNoch = (w: { id: string; art?: string }) => !wahl.some((n) => n.id === w.id || (n.art === w.art && EINMAL.has(n.art ?? "")) || (n.art === "unterklasse" && w.art === "klasse"));
  const dazu = <T extends { id: string }>(da: T[] | undefined, neu: T[]) => (neu.length ? [...(da ?? []).filter((x) => !neu.some((n) => n.id === x.id)), ...neu] : da);
  return {
    ...b,
    abweichungen: b.abweichungen?.map((a) => (wartet(a) && an.has(`abweichung:${gruppe(a)}`) ? wach(a) : a)),
    formeln: b.formeln?.map((f) => (wartet(f) && an.has(`formel:${f.id}`) ? wach(f) : f)),
    seiten: b.seiten?.map((s) => (s.stufen?.some((x) => x.genullt && an.has(`stufe:${x.id}`)) ? { ...s, stufen: s.stufen.map((x) => (x.genullt && an.has(`stufe:${x.id}`) ? { ...x, geschafft: true, genullt: false } : x)) } : s)),
    wahl: wahl.length ? [...(b.wahl ?? []).filter(stehtNoch), ...wahl] : b.wahl,
    faehigkeiten: dazu(b.faehigkeiten, zurueck.flatMap((a) => (a.faehigkeit ? [a.faehigkeit] : []))),
    schutz: dazu(b.schutz, zurueck.flatMap((a) => (a.schutz ? [a.schutz] : []))),
    ausgeschaltet: b.ausgeschaltet?.filter((a) => !zurueck.includes(a)),
  };
}

/** Nimmt einen Eintrag ganz weg. Eine Stufe bleibt, sie gilt nur nicht mehr als wartend. */
export function verwirf(b: Bogen, id: string): Bogen {
  return {
    ...b,
    abweichungen: b.abweichungen?.filter((a) => !(wartet(a) && id === `abweichung:${gruppe(a)}`)),
    formeln: b.formeln?.filter((f) => !(wartet(f) && id === `formel:${f.id}`)),
    seiten: b.seiten?.map((s) => (s.stufen?.some((x) => id === `stufe:${x.id}`) ? { ...s, stufen: s.stufen.map((x) => (id === `stufe:${x.id}` ? { ...x, genullt: false } : x)) } : s)),
    ausgeschaltet: b.ausgeschaltet?.filter((a) => id !== zeilenkennung(a)),
  };
}
