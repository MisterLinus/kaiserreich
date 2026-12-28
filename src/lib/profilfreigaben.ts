// Was Spieler an ihrem Profil benutzen dürfen (0.6.15). Eine gemeinsame Liste
// für alle Arten; Orden und anderes kommen später als weitere Arten dazu.
import type { Profilfreigabe, Spielersicht } from "./kern";

export const ARTEN: { art: string; name: string; eins: string }[] = [
  { art: "profilbild", name: "Profilbilder", eins: "Profilbild" },
  { art: "banner", name: "Banner", eins: "Banner" },
  { art: "hintergrund", name: "Hintergründe", eins: "Hintergrund" },
];
/** Wie der Kern sie nennt, siehe `freigabe_fuer_artikel`. */
export const artikelfreigabe = (artikel: string): Profilfreigabe => ({ id: `artikel-${artikel.replaceAll("/", "-")}`, art: "profilbild", artikel });

export const gilt = (f: Profilfreigabe, konto: string) => !!f.alle || !!f.fuer?.some((v) => v.id === konto);
/** Setzt oder nimmt die Profilfreigabe für einzelne Spieler. */
export const mitSpieler = (f: Profilfreigabe, konto: string, an: boolean): Profilfreigabe => ({ ...f, fuer: [...(f.fuer ?? []).filter((v) => v.id !== konto), ...(an ? [{ id: konto }] : [])] });

/** Ob ein Spieler das gerade an seinem Profil zeigt. */
function benutzt(f: Profilfreigabe, s: Spielersicht) {
  if (f.art === "profilbild" && f.artikel) return s.profil.bild === f.artikel || s.profil.hintergrund === f.artikel;
  return !!f.bild && (f.art === "profilbild" ? s.profil.bilddatei : f.art === "banner" ? s.profil.banner : s.profil.seitenbild) === f.bild;
}
/** Wer etwas verlöre, das er gerade benutzt. `neu` ist `null`, wenn sie ganz verschwindet. */
export const verlierer = (alt: Profilfreigabe, neu: Profilfreigabe | null, spieler: Spielersicht[]) => spieler.filter((s) => gilt(alt, s.konto) && !(neu && gilt(neu, s.konto)) && benutzt(alt, s));
