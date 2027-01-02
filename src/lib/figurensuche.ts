// Jeder Charakter für das Profil der Spielleitung (0.6.29): Figuren aus dem
// Wiki, dazu Bögen und Akten ohne Artikel. Wer im Wiki und als Bogen dasteht,
// erscheint nur einmal. Nur mit dem Admin-Konto.
import { LEERE_SUCHE, sucheImWiki, type Karteikarte, type Kurz, type Spielersicht } from "./kern";

/** Unter-Kategorien von „Lebewesen“, in denen Figuren stehen und keine Völker oder Arten. */
const FIGUREN = ["NPC", "Spieler Charakter", "Gottheit", "Tiefenwesen", "Drache"];

/** `kennung` ist ein Artikel als `<Welt>/<Artikel>`, ein Bogen oder eine Akte. */
export type Figurtreffer = Kurz & { /** Der Artikel dahinter. */ ziel: string; /** Eine eigene Figur ohne Artikel: Ob sie geheim ist, weiß die App nicht. */ ungewiss?: boolean };

export async function sucheFiguren(text: string, bereich: string, karten: Karteikarte[], spieler: Spielersicht[], leitung: string): Promise<Figurtreffer[]> {
  const wort = text.trim().toLocaleLowerCase("de");
  if (!wort) return [];
  const ausWiki = bereich ? (await sucheImWiki(bereich, { ...LEERE_SUCHE, text, umfang: "nur_titel", kategorie: "lebewesen", anzahl: 200 }, true)).treffer : [];
  const treffer: Figurtreffer[] = ausWiki
    .filter((t) => FIGUREN.includes(t.artikel.unter ?? ""))
    .map((t) => ({ ...t.artikel, kennung: `${t.bereich}/${t.artikel.kennung}`, ziel: `${t.bereich}/${t.artikel.kennung}` }));
  const nimm = (kennung: string, titel: string, unter: string, ziel = "", ungewiss = false) => {
    if (!titel.toLocaleLowerCase("de").includes(wort)) return;
    if (treffer.some((t) => t.kennung === kennung || (ziel && t.ziel === ziel))) return;
    treffer.push({ kennung, titel, unter, ziel, ungewiss } as Figurtreffer);
  };
  const vonWem = (konto: string) => spieler.find((s) => s.konto === konto)?.name;
  for (const k of karten) if (k.art === "charakter" && !k.problem && k.name) nimm(k.id, k.name, k.besitzer === leitung ? "Eigener Bogen" : `Bogen von ${vonWem(k.besitzer) ?? "einem Spieler"}`, k.artikel ?? "", k.besitzer === leitung && !k.artikel);
  for (const s of spieler) {
    for (const g of s.graeber) nimm(g.bogen || g.id, g.name, `Friedhof von ${s.name}`, g.artikel);
    for (const l of s.lebende) nimm(l.person.bogen, l.person.name, `Tafel von ${s.name}`, l.artikel);
  }
  // Wer so anfängt, steht vorn.
  const rang = (t: Figurtreffer) => (t.titel.toLocaleLowerCase("de").startsWith(wort) ? 0 : 1);
  return treffer.sort((a, b) => rang(a) - rang(b)).slice(0, 12);
}
