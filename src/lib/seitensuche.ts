// Suche auf der Seite (Strg+F) und Suchen und Ersetzen im Editor (Strg+H).
// Die Suche liest nur, was auf der Seite steht; sie ändert keine Datei.
// Was der Betrachter nicht sehen darf, steht gar nicht erst auf der Seite.
//
// Regeln: Groß- und Kleinschreibung ist egal, der Wortanfang reicht („Rabe“
// findet „Raben“ und „Rabenkopf“). Mehrere Wörter: Absätze, in denen alle
// vorkommen. In Anführungszeichen: genau diese Wortgruppe.

export interface Suchbegriff {
  text: string;
  muster: RegExp;
}

const ANFUEHRUNG = /["„“”»«](.+?)["„“”»«]/g;

function escape(t: string) {
  return t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** Zerlegt die Eingabe in Begriffe. Leer bei leerer Eingabe. */
export function begriffe(eingabe: string): Suchbegriff[] {
  const aus: Suchbegriff[] = [];
  const rest = eingabe.replace(ANFUEHRUNG, (_, gruppe: string) => {
    const t = gruppe.trim();
    if (t) aus.push({ text: t, muster: new RegExp(`(?<![\\p{L}\\p{N}])${t.split(/\s+/).map(escape).join("\\s+")}`, "giu") });
    return " ";
  });
  for (const wort of rest.split(/\s+/)) {
    const t = wort.replace(/["„“”»«]/g, "").trim();
    if (t) aus.push({ text: t, muster: new RegExp(`(?<![\\p{L}\\p{N}])${escape(t)}`, "giu") });
  }
  return aus;
}

/** Die Stellen aller Begriffe in einem Text, sortiert und ohne Überlappung;
    leer, wenn nicht alle Begriffe vorkommen. */
export function fundstellen(text: string, liste: Suchbegriff[]): [number, number][] {
  if (liste.length === 0) return [];
  const alle: [number, number][] = [];
  for (const b of liste) {
    b.muster.lastIndex = 0;
    const eigene = [...text.matchAll(b.muster)].map((m) => [m.index!, m.index! + m[0].length] as [number, number]);
    if (eigene.length === 0) return [];
    alle.push(...eigene);
  }
  alle.sort((a, b) => a[0] - b[0] || b[1] - a[1]);
  const aus: [number, number][] = [];
  for (const s of alle) if (!aus.length || s[0] >= aus[aus.length - 1][1]) aus.push(s);
  return aus;
}

// ---------- Auf der Seite ----------

/** Was als ein Absatz zählt. Ein Absatz in einem anderen zählt für sich,
    außer in einem Listeneintrag oder einer Kachel: Die zählen als Ganzes. */
export const EINHEITEN = "p, li, h1, h2, h3, h4, h5, h6, td, th, dt, dd, blockquote, figcaption, summary, .platz";
const GANZ = "li, .platz";

export interface Seitentreffer {
  einheit: HTMLElement;
  range: Range;
}

/** Die kleinsten Absätze unter einer Wurzel, in der Reihenfolge der Seite. */
export function einheiten(wurzel: HTMLElement): HTMLElement[] {
  const alle = [...wurzel.querySelectorAll<HTMLElement>(EINHEITEN)];
  return alle.filter((e) => {
    if (e.closest("[data-seitensuche-aus]")) return false;
    const darueber = e.parentElement?.closest(GANZ);
    if (darueber && wurzel.contains(darueber)) return false;
    return e.matches(GANZ) || !e.querySelector(EINHEITEN);
  });
}

/** Text eines Elements mit den Textknoten und ihrem Anfang darin. */
function textMitKnoten(e: HTMLElement): { text: string; knoten: { k: Text; ab: number }[] } {
  const knoten: { k: Text; ab: number }[] = [];
  let text = "";
  const gang = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
  for (let n = gang.nextNode(); n; n = gang.nextNode()) {
    knoten.push({ k: n as Text, ab: text.length });
    text += (n as Text).data;
  }
  return { text, knoten };
}

function stelle(knoten: { k: Text; ab: number }[], pos: number, ende: boolean): [Text, number] {
  for (let i = knoten.length - 1; i >= 0; i--) {
    const { k, ab } = knoten[i];
    if (pos > ab || (pos === ab && !ende)) return [k, Math.min(pos - ab, k.data.length)];
  }
  return [knoten[0].k, 0];
}

/** Alle Treffer unter der Wurzel. */
export function sucheAufSeite(wurzel: HTMLElement, eingabe: string): Seitentreffer[] {
  const liste = begriffe(eingabe);
  if (!liste.length) return [];
  const aus: Seitentreffer[] = [];
  for (const einheit of einheiten(wurzel)) {
    const { text, knoten } = textMitKnoten(einheit);
    if (!knoten.length) continue;
    for (const [von, bis] of fundstellen(text, liste)) {
      const range = document.createRange();
      const [ak, ao] = stelle(knoten, von, false);
      const [ek, eo] = stelle(knoten, bis, true);
      range.setStart(ak, ao);
      range.setEnd(ek, eo);
      aus.push({ einheit, range });
    }
  }
  return aus;
}

/** Ebene einer Überschrift, sonst 0. */
function ebene(e: HTMLElement): number {
  const m = /^H([1-6])$/.exec(e.tagName);
  return m ? Number(m[1]) : 0;
}

/** Für „Nur Treffer zeigen“: die Absätze, die stehen bleiben. Das sind die
    Treffer und die Überschriften der Abschnitte, in denen sie stehen. */
export function bleibende(wurzel: HTMLElement, treffer: Seitentreffer[]): Set<HTMLElement> {
  const mit = new Set(treffer.map((t) => t.einheit));
  const bleibt = new Set<HTMLElement>(mit);
  const stapel: HTMLElement[] = [];
  for (const e of einheiten(wurzel)) {
    const n = ebene(e);
    if (n) {
      while (stapel.length && ebene(stapel[stapel.length - 1]) >= n) stapel.pop();
      stapel.push(e);
    }
    if (mit.has(e)) for (const u of stapel) bleibt.add(u);
  }
  return bleibt;
}

/** Rollt eine Stelle in die Mitte des Fensters (0.6.16). Der Absatz drumherum
    kann länger sein als das Fenster, seine Mitte genügt also nicht. */
export function rolleZuStelle(t: Seitentreffer, weich = true) {
  const r = t.range.getBoundingClientRect?.();
  let feld = t.einheit.parentElement;
  while (feld && !(feld.scrollHeight > feld.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(feld).overflowY))) feld = feld.parentElement;
  if (!r || (!r.height && !r.width) || !feld) return (t.range.startContainer.parentElement ?? t.einheit).scrollIntoView?.({ block: "center", behavior: weich ? "smooth" : "auto" });
  const oben = feld === document.documentElement ? 0 : feld.getBoundingClientRect().top;
  feld.scrollBy({ top: r.top + r.height / 2 - oben - feld.clientHeight / 2, behavior: weich ? "smooth" : "auto" });
}

/** Die erste Stelle auf der Seite zu dem, was jemand im Wiki gesucht hat.
    Stehen die Wörter in verschiedenen Absätzen, zählt das erste, das vorkommt. */
export function ersteStelle(wurzel: HTMLElement, eingabe: string): Seitentreffer | null {
  return sucheAufSeite(wurzel, eingabe)[0] ?? begriffe(eingabe).map((b) => sucheAufSeite(wurzel, b.text)[0]).find(Boolean) ?? null;
}

// ---------- Im Editor ----------

export interface Ersetzstelle {
  /** Stelle des Absatzes. */
  absatz: number;
  start: number;
  ende: number;
}

/** Verweisziele wie `](artikel:abc)` werden nie ersetzt. */
function geschuetzt(text: string): [number, number][] {
  return [...text.matchAll(/\]\([^)\s]*\)/g)].map((m) => [m.index!, m.index! + m[0].length]);
}

/** Alle Stellen des Suchtexts in den Absätzen, Groß- und Kleinschreibung egal. */
export function ersetzstellen(texte: string[], suche: string): Ersetzstelle[] {
  if (!suche) return [];
  const muster = new RegExp(escape(suche), "giu");
  const aus: Ersetzstelle[] = [];
  texte.forEach((t, absatz) => {
    const schutz = geschuetzt(t);
    for (const m of t.matchAll(muster)) {
      const start = m.index!;
      const ende = start + m[0].length;
      if (!schutz.some(([a, b]) => start < b && ende > a)) aus.push({ absatz, start, ende });
    }
  });
  return aus;
}

/** Ersetzt alle Stellen. Liefert die neuen Texte. */
export function ersetzeAlle(texte: string[], stellen: Ersetzstelle[], durch: string): string[] {
  const neu = [...texte];
  for (const s of [...stellen].sort((a, b) => b.absatz - a.absatz || b.start - a.start)) {
    neu[s.absatz] = neu[s.absatz].slice(0, s.start) + durch + neu[s.absatz].slice(s.ende);
  }
  return neu;
}
