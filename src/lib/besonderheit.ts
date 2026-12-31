// Besonderheiten (0.6.6): eigene Änderungen an einem Charakter, mehrere unter
// einem Grund. Gespeichert sind sie als Abweichungen mit gemeinsamer Kennung,
// damit auch eine ältere App sie richtig rechnet. Skills darin (0.6.21) stehen
// aus demselben Grund in der Wahl, wie von Hand gegeben. Schaltet man sie aus,
// warten sie in `ausgeschaltet`.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenabweichung, Bogenwahl, Regeleintrag, Rechnung } from "./kern";
import { gruppenname, liesZahl, nameVon, zahl, type Nachschlagen } from "./regelwerk";

export interface Besonderheit {
  id: string;
  grund: string;
  ruht: boolean;
  teile: Bogenabweichung[];
  skills: Bogenwahl[];
}
/** Die Skills aller Besonderheiten, auch die ausgeschalteten. */
const skillzeilen = (b: Bogen) => [...(b.wahl ?? []).map((w) => ({ w, an: true })), ...(b.ausgeschaltet ?? []).flatMap((a) => (a.wahl ? [{ w: a.wahl, an: false }] : []))].filter((x) => x.w.besonderheit);
const ohneSkills = (b: Bogen, id: string): Bogen => ({ ...b, wahl: b.wahl?.filter((w) => w.besonderheit !== id), ausgeschaltet: b.ausgeschaltet?.filter((a) => a.wahl?.besonderheit !== id) });
const mitSkills = (b: Bogen, wahl: Bogenwahl[], ruht: boolean, genullt: boolean): Bogen =>
  !wahl.length ? b : ruht ? { ...b, ausgeschaltet: [...(b.ausgeschaltet ?? []), ...wahl.map((w) => ({ id: `wahl-${w.id}`, wahl: w, ...(genullt ? {} : { selbst: true }) }))] } : { ...b, wahl: [...(b.wahl ?? []), ...wahl] };

const kennung = (a: Bogenabweichung) => a.besonderheit || a.id;

/** Jeder freie Eintrag steht dabei, auch einer, der allein an einem Wert hängt. */
export function besonderheiten(b: Bogen): Besonderheit[] {
  const aus = new Map<string, Besonderheit>();
  for (const a of b.abweichungen ?? []) {
    const k = kennung(a);
    const da = aus.get(k) ?? { id: k, grund: a.grund ?? "", ruht: true, teile: [], skills: [] };
    da.teile.push(a);
    da.ruht &&= !!a.ruht;
    aus.set(k, da);
  }
  for (const { w, an } of skillzeilen(b)) {
    const da = aus.get(w.besonderheit!) ?? { id: w.besonderheit!, grund: w.text ?? "", ruht: true, teile: [], skills: [] };
    da.skills.push(w);
    da.ruht &&= !an;
    aus.set(da.id, da);
  }
  return [...aus.values()];
}

export const WERTGRUPPEN = [
  { id: "grundwert", titel: "Grundwert" },
  { id: "kampfwert", titel: "Kampfwert" },
  { id: "probe", titel: "Probe" },
  { id: "sonstiges", titel: "Sonstiges" },
] as const;
export type Wertgruppe = (typeof WERTGRUPPEN)[number]["id"];
export interface Ziel {
  id: string;
  name: string;
  /** Was gerade gilt. */
  jetzt: string;
  /** Überschrift in der Liste. */
  gruppe: string;
}

/** Was sich in einer Gruppe ändern lässt, auch was der Charakter bisher nicht hat, etwa ein Rüstungswert. */
export function zieleIn(gruppe: Wertgruppe, r: Rechnung, eintraege: Regeleintrag[]): Ziel[] {
  const finde = (id: string) => eintraege.find((e) => e.id === id);
  if (gruppe === "probe") return r.proben.map((p) => ({ id: p.id, name: p.name, jetzt: String(p.punkte), gruppe: gruppenname(finde(p.id)?.gruppe, finde) }));
  const wo = (w: { gruppe?: string }, e: Regeleintrag | undefined): Wertgruppe => (e?.liste === "grundwert" || w.gruppe === "Glück" ? "grundwert" : w.gruppe === "kampfwert" ? "kampfwert" : "sonstiges");
  const da = r.werte
    .filter((w) => (!w.id.includes(":") || w.id.startsWith("waffe:")) && wo(w, finde(w.id)) === gruppe)
    .map((w) => ({ id: w.id, name: w.name, jetzt: `${w.zahl}${finde(w.id)?.felder?.Einheit ? ` ${finde(w.id)!.felder!.Einheit}` : ""}`, gruppe: "" }));
  const fehlt = eintraege
    .filter((e) => (e.liste === "wert" || e.liste === "vorrat") && !e.nicht_waehlbar && !r.werte.some((w) => w.id === e.id) && wo(e, e) === gruppe)
    .map((e) => ({ id: e.id, name: e.name, jetzt: e.id === "waffenangriff" ? "alle Waffen" : "0", gruppe: "" }));
  return [...da, ...fehlt];
}

/** Der Name eines Ziels, bei einer Waffe ihr eigener. */
export const zielVon = (id: string | undefined, r: Rechnung | null | undefined, finde: Nachschlagen) => r?.werte.find((w) => w.id === id)?.name ?? nameVon(id, finde);

/** Eine Zeile, wie sie gerade bearbeitet wird. */
export interface Zeile {
  ziel: string;
  /** Vorteil und Nachteil gibt es seit 0.6.22. */
  art: "plus" | "minus" | "setzt" | "mal" | "vorteil" | "nachteil";
  zahl: string;
  /** Steckt schon in der Zahl aus dem alten Bogen (0.6.22). */
  drin?: boolean;
  /** Woraus sie entstanden ist, samt allem, was hier niemand ändert. */
  aus?: Bogenabweichung;
}
export function zeileAus(a: Bogenabweichung): Zeile {
  const t = zahl(a.wert ?? 0);
  const weg = (a.art ?? "plus") === "plus" && t.startsWith("−");
  return { ziel: a.ziel ?? "", art: weg ? "minus" : ((a.art as Zeile["art"]) ?? "plus"), zahl: weg ? t.slice(1) : t, aus: a, drin: !a.obendrauf };
}
export const istVorteil = (art: string | undefined) => art === "vorteil" || art === "nachteil";
/** Einfach oder doppelt. Leer heißt einfach. */
export const wertDer = (z: Zeile) => istVorteil(z.art) ? Math.min(2, Math.max(1, Math.round(Number(z.zahl)) || 1)) : liesZahl(z.art === "minus" ? `-${z.zahl.trim().replace(/^[-−+]/, "")}` : z.zahl);

/** Aus den bearbeiteten Zeilen wieder Abweichungen, etwa für eine Form oder einen Begleiter (0.6.7). */
export const wirkungAus = (zeilen: Zeile[]): Bogenabweichung[] => zeilen.map((z) => ({ ...(z.aus ?? { id: neueZeile() }), ziel: z.ziel, art: z.art === "minus" ? "plus" : z.art, wert: wertDer(z) ?? 0, ...(istVorteil(z.art) ? {} : { obendrauf: !z.drin }) }));

/** Kommt dieses Ziel an diesem Bogen aus einer alten Tabelle? */
export const istUebernommen = (b: Bogen | null | undefined, ziel: string) => !!b?.uebernommen?.some((u) => u.ziel === ziel || (ziel === "waffenangriff" && u.ziel?.startsWith("waffe:")) || (istSchlaf(ziel) && u.ziel === ziel.replace("regeneration_", "schlaf:")));
/** Prozente beim Schlaf. An einem alten Bogen ändern sie die Zahl „Leben bei Schlaf“ (0.6.22). */
export const istSchlaf = (ziel: string) => ziel.startsWith("regeneration_");
/** Werte aus einer alten Tabelle, die eine Vorlage aus den Regeln ändert, etwa ein Schild (0.6.22). */
export const regelziele = (b: Bogen | null | undefined, e: Regeleintrag | undefined): string[] =>
  [...new Set([...(e?.wirkungen ?? []), ...(e?.bedingt ?? []).filter((x) => x.bei === "immer").flatMap((x) => x.wirkungen ?? [])].map((w) => w.ziel ?? ""))].filter((z) => z !== "waffenangriff" && istUebernommen(b, z));

/** Legt eine Besonderheit an oder ersetzt sie an ihrer Stelle. */
export function setzeBesonderheit(b: Bogen, id: string, grund: string, zeilen: Zeile[], von = "", skills: string[] = [], level = 0): Bogen {
  const alle = b.abweichungen ?? [];
  const alt = alle.filter((a) => kennung(a) === id);
  const altSkills = skillzeilen(b).filter((x) => x.w.besonderheit === id);
  const ruht = alt.length + altSkills.length > 0 && alt.every((a) => a.ruht) && altSkills.every((x) => !x.an);
  const genullt = ruht && alt.every((a) => a.genullt) && altSkills.every((x) => !b.ausgeschaltet?.find((a) => a.wahl === x.w)?.selbst);
  const wahl = [...new Set(skills)].map((s): Bogenwahl => ({ ...(altSkills.find((x) => x.w.vorlage === s)?.w ?? { id: `besonderheit-${id}-${s}`, art: "skill", vorlage: s, von_hand: true, besonderheit: id, ...(level > 0 ? { seit_level: level } : {}) }), text: grund.trim() }));
  const neu = zeilen.map((z) => ({ ...(z.aus ?? { id: neueZeile(), ...(von ? { von } : {}) }), ziel: z.ziel, art: z.art === "minus" ? "plus" : z.art, wert: wertDer(z) ?? 0, ...(istSchlaf(z.ziel) && !istVorteil(z.art) ? { obendrauf: !z.drin } : {}), grund: grund.trim(), besonderheit: id, ...(ruht ? { ruht, ...(genullt ? { genullt: true } : {}) } : z.aus ? { ruht: z.aus.ruht } : {}) }));
  const stelle = alle.findIndex((a) => kennung(a) === id);
  const rest = alle.filter((a) => kennung(a) !== id);
  const vor = stelle < 0 ? rest.length : alle.slice(0, stelle).filter((a) => kennung(a) !== id).length;
  return mitSkills(ohneSkills({ ...b, abweichungen: [...rest.slice(0, vor), ...neu, ...rest.slice(vor)] }, id), wahl, ruht, genullt);
}
export const schalteBesonderheit = (b: Bogen, id: string, ruht: boolean): Bogen => mitSkills(ohneSkills({ ...b, abweichungen: (b.abweichungen ?? []).map((a) => (kennung(a) === id ? { ...a, ruht, ...(a.genullt ? { genullt: false } : {}) } : a)) }, id), skillzeilen(b).filter((x) => x.w.besonderheit === id).map((x) => x.w), ruht, false);
export const nimmBesonderheit = (b: Bogen, id: string): Bogen => ohneSkills({ ...b, abweichungen: (b.abweichungen ?? []).filter((a) => kennung(a) !== id) }, id);
