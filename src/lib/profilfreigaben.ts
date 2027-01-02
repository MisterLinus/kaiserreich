// Was Spieler an ihrem Profil benutzen dürfen (0.6.15). Eine gemeinsame Liste
// für alle Arten; Orden und anderes kommen später als weitere Arten dazu.
import { ERST_FREIGEBEN, FARBWELTEN, RABEN } from "../design/aussehen";
import { BOGENSTILE } from "./bogenstil";
import type { Menuehintergrund, Profilfreigabe, Spielersicht } from "./kern";
import { hintergrundname } from "./menue";

export const ARTEN: { art: string; name: string; eins: string }[] = [
  { art: "profilbild", name: "Profilbilder", eins: "Profilbild" },
  { art: "banner", name: "Banner", eins: "Banner" },
  { art: "hintergrund", name: "Hintergründe", eins: "Hintergrund" },
  { art: "rahmen", name: "Rahmen", eins: "Rahmen" },
];
/** Aussehen (0.6.27). Hier kommt nichts dazu, die App kennt schon alles. */
export const AUSSEHENSARTEN: { art: string; name: string; eins: string }[] = [
  { art: "menue", name: "Hauptmenü-Hintergründe", eins: "Hauptmenü-Hintergrund" },
  { art: "design", name: "App-Designs", eins: "App-Design" },
  { art: "bogenstil", name: "Bogenstile", eins: "Bogenstil" },
];
export const istAussehen = (art: string) => AUSSEHENSARTEN.some((a) => a.art === art);
/** Ab Werk immer für jeden frei sind „Wie Windows“, „Hell“ und „Dunkel“, dazu die Kaiserliche Akte und „Schlicht“. */
const FREIGEBBAR = { design: FARBWELTEN.filter((f) => f.wert !== RABEN).map((f) => [f.wert, f.anzeige]), bogenstil: BOGENSTILE.filter(([k]) => k !== "akte" && k !== "schlicht").map(([k, name]) => [k, name]) };
/** Dieselbe Regel wie `kennung` in `aussehensfreigaben.rs`. */
export const aussehenskennung = (art: string, name: string) => `${art}-${[...name.trim().normalize("NFC").toLowerCase()].map((c) => (/[a-z0-9]/.test(c) ? c : `_${c.codePointAt(0)!.toString(16)}_`)).join("")}`;
/** Alles, was sich am Aussehen freigeben lässt. Was noch nie jemand gesperrt hat, ist für alle frei, außer den drei besonderen Designs aus 0.6.29. */
export function aussehensfreigaben(da: Profilfreigabe[], hintergruende: Menuehintergrund[]): Profilfreigabe[] {
  const eine = (art: string, name: string) => da.find((f) => f.art === art && aussehenskennung(art, f.name ?? "") === aussehenskennung(art, name)) ?? { id: aussehenskennung(art, name), art, name, alle: art === "menue" || !ERST_FREIGEBEN.includes(name) };
  return [...hintergruende.map((h) => eine("menue", hintergrundname(h.pfad))), ...Object.entries(FREIGEBBAR).flatMap(([art, l]) => l.map(([k]) => eine(art, k)))];
}
/** Wie etwas vom Aussehen für Menschen heißt. */
export const aussehensname = (f: Profilfreigabe) => (f.art === "menue" ? (f.name ?? "").replace(/\.[^.]+$/, "") : ((f.art === "design" ? FREIGEBBAR.design : FREIGEBBAR.bogenstil).find(([k]) => k === f.name)?.[1] ?? f.name ?? ""));
/** Wie der Kern sie nennt, siehe `freigabe_fuer_artikel`. */
export const artikelfreigabe = (artikel: string): Profilfreigabe => ({ id: `artikel-${artikel.replaceAll("/", "-")}`, art: "profilbild", artikel });

export const gilt = (f: Profilfreigabe, konto: string) => !!f.alle || !!f.fuer?.some((v) => v.id === konto);
/** Setzt oder nimmt die Profilfreigabe für einzelne Spieler. */
export const mitSpieler = (f: Profilfreigabe, konto: string, an: boolean): Profilfreigabe => ({ ...f, fuer: [...(f.fuer ?? []).filter((v) => v.id !== konto), ...(an ? [{ id: konto }] : [])] });

/** Nach Sets geordnet (0.6.27). Was keins nennt, steht unter „Ohne Set“ am Ende. */
export function nachSets<T extends { set?: string }>(liste: T[]): [string, T[]][] {
  const namen = [...new Set(liste.map((x) => x.set?.trim() ?? ""))];
  return [...namen.filter(Boolean), ...namen.filter((n) => !n)].map((n) => [n || "Ohne Set", liste.filter((x) => (x.set?.trim() ?? "") === n)]);
}

/** Ob ein Spieler das gerade an seinem Profil zeigt. */
export function benutzt(f: Profilfreigabe, s: Spielersicht) {
  if (f.art === "profilbild" && f.artikel) return s.profil.bild === f.artikel || s.profil.hintergrund === f.artikel;
  return !!f.bild && (f.art === "profilbild" ? s.profil.bilddatei : f.art === "banner" ? s.profil.banner : f.art === "rahmen" ? s.profil.rahmen : s.profil.seitenbild) === f.bild;
}
/** Wer den Zugang verlöre, ob er es benutzt oder nicht. */
export const ausgesperrte = (alt: Profilfreigabe, neu: Profilfreigabe | null, spieler: Spielersicht[]) => spieler.filter((s) => gilt(alt, s.konto) && !(neu && gilt(neu, s.konto)));
/** Wer etwas verlöre, das er gerade benutzt. `neu` ist `null`, wenn sie ganz verschwindet. */
export const verlierer = (alt: Profilfreigabe, neu: Profilfreigabe | null, spieler: Spielersicht[]) => spieler.filter((s) => gilt(alt, s.konto) && !(neu && gilt(neu, s.konto)) && benutzt(alt, s));
