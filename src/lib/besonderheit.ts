// Besonderheiten (0.6.6): eigene Änderungen an einem Charakter, mehrere unter
// einem Grund. Gespeichert sind sie als Abweichungen mit gemeinsamer Kennung,
// damit auch eine ältere App sie richtig rechnet.
import { neueZeile } from "./bogen";
import type { Bogen, Bogenabweichung, Regeleintrag, Rechnung } from "./kern";
import { gruppenname, liesZahl, nameVon, zahl, type Nachschlagen } from "./regelwerk";

export interface Besonderheit {
  id: string;
  grund: string;
  ruht: boolean;
  teile: Bogenabweichung[];
}

const kennung = (a: Bogenabweichung) => a.besonderheit || a.id;

/** Jeder freie Eintrag steht dabei, auch einer, der allein an einem Wert hängt. */
export function besonderheiten(b: Bogen): Besonderheit[] {
  const aus = new Map<string, Besonderheit>();
  for (const a of b.abweichungen ?? []) {
    const k = kennung(a);
    const da = aus.get(k) ?? { id: k, grund: a.grund ?? "", ruht: true, teile: [] };
    da.teile.push(a);
    da.ruht &&= !!a.ruht;
    aus.set(k, da);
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
  art: "plus" | "minus" | "setzt" | "mal";
  zahl: string;
  /** Woraus sie entstanden ist, samt allem, was hier niemand ändert. */
  aus?: Bogenabweichung;
}
export function zeileAus(a: Bogenabweichung): Zeile {
  const t = zahl(a.wert ?? 0);
  const weg = (a.art ?? "plus") === "plus" && t.startsWith("−");
  return { ziel: a.ziel ?? "", art: weg ? "minus" : ((a.art as Zeile["art"]) ?? "plus"), zahl: weg ? t.slice(1) : t, aus: a };
}
export const wertDer = (z: Zeile) => liesZahl(z.art === "minus" ? `-${z.zahl.trim().replace(/^[-−+]/, "")}` : z.zahl);

/** Aus den bearbeiteten Zeilen wieder Abweichungen, etwa für eine Form oder einen Begleiter (0.6.7). */
export const wirkungAus = (zeilen: Zeile[]): Bogenabweichung[] => zeilen.map((z) => ({ ...(z.aus ?? { id: neueZeile() }), ziel: z.ziel, art: z.art === "minus" ? "plus" : z.art, wert: wertDer(z) ?? 0 }));

/** Legt eine Besonderheit an oder ersetzt sie an ihrer Stelle. */
export function setzeBesonderheit(b: Bogen, id: string, grund: string, zeilen: Zeile[], von = ""): Bogen {
  const alle = b.abweichungen ?? [];
  const alt = alle.filter((a) => kennung(a) === id);
  const ruht = alt.length > 0 && alt.every((a) => a.ruht);
  const neu = zeilen.map((z) => ({ ...(z.aus ?? { id: neueZeile(), ...(von ? { von } : {}) }), ziel: z.ziel, art: z.art === "minus" ? "plus" : z.art, wert: wertDer(z) ?? 0, grund: grund.trim(), besonderheit: id, ...(ruht ? { ruht } : z.aus ? { ruht: z.aus.ruht } : {}) }));
  const stelle = alle.findIndex((a) => kennung(a) === id);
  const rest = alle.filter((a) => kennung(a) !== id);
  const vor = stelle < 0 ? rest.length : alle.slice(0, stelle).filter((a) => kennung(a) !== id).length;
  return { ...b, abweichungen: [...rest.slice(0, vor), ...neu, ...rest.slice(vor)] };
}
export const schalteBesonderheit = (b: Bogen, id: string, ruht: boolean): Bogen => ({ ...b, abweichungen: (b.abweichungen ?? []).map((a) => (kennung(a) === id ? { ...a, ruht } : a)) });
export const nimmBesonderheit = (b: Bogen, id: string): Bogen => ({ ...b, abweichungen: (b.abweichungen ?? []).filter((a) => kennung(a) !== id) });
