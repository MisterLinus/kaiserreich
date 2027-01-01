// Was sich an einer Kampagne ändern lässt (0.6.8). Jede Funktion liefert eine
// neue Fassung und lässt die alte, wie sie ist.
import { neueZeile } from "./bogen";
import type { Fraktion, Fraktionsziel, Kampagne, Kampagnenblock, Kampagnenplatz, Regeleintrag, Regelwirkung, Sichtbar, Sympathie } from "./kern";

export const STAENDE = [
  { wert: "vorbereitung", anzeige: "In Vorbereitung" },
  { wert: "laeuft", anzeige: "Läuft" },
  { wert: "pausiert", anzeige: "Pausiert" },
  { wert: "beendet", anzeige: "Beendet" },
];
export const standname = (stand: string) => STAENDE.find((s) => s.wert === stand)?.anzeige ?? "In Vorbereitung";
export const SICHTBAR: { wert: Sichtbar; anzeige: string }[] = [
  { wert: "", anzeige: "Nur ich" },
  { wert: "zugeordnet", anzeige: "Zugeordnete Spieler" },
  { wert: "alle", anzeige: "Alle in der Kampagne" },
];
export const ZIELSTAENDE = [
  { wert: "offen", anzeige: "Offen" },
  { wert: "teilweise", anzeige: "Teilweise erreicht" },
  { wert: "erreicht", anzeige: "Erreicht" },
  { wert: "gescheitert", anzeige: "Gescheitert" },
];
export const ZIELARTEN = [
  { wert: "haupt", anzeige: "Hauptziel" },
  { wert: "neben", anzeige: "Nebenziel" },
];
export const nameAus = (liste: { wert: string; anzeige: string }[], wert: string | undefined) => liste.find((x) => x.wert === wert)?.anzeige ?? liste[0].anzeige;

/** −3 bis +3, immer auch als Wort. */
const SYMPATHIEN = ["verfeindet", "feindselig", "misstrauisch", "neutral", "freundlich", "verbunden", "verbündet"];
export const sympathiewort = (n: number) => SYMPATHIEN[Math.max(-3, Math.min(3, n)) + 3];
export const zahlwort = (n: number) => (n > 0 ? `+${n}` : n < 0 ? `−${-n}` : "0");

export const BLOCKARTEN: { art: string; name: string; hilfe: string }[] = [
  { art: "text", name: "Text", hilfe: "Freier Text, etwa eine Einleitung." },
  { art: "bild", name: "Bild", hilfe: "Ein Bild in voller Breite." },
  { art: "artikel", name: "Wikiartikel", hilfe: "Führt zu einem Artikel. Wer ihn im Wiki nicht sehen darf, sieht auch diesen Block nicht." },
  { art: "mitspieler", name: "Mitspieler", hilfe: "Wer mitspielt: Name, Bild, Volk, Klasse und Level." },
  { art: "fraktionen", name: "Fraktionen", hilfe: "Zeigt, was du an den Fraktionen freigegeben hast." },
  { art: "quests", name: "Quests", hilfe: "Zeigt jedem Spieler die Quests, die für ihn freigegeben sind." },
];
export const blockname = (art: string | undefined) => BLOCKARTEN.find((b) => b.art === art)?.name ?? "Block";

export const ABSAGEN: Record<string, string> = {
  vergeben: "Den Platz hat gerade schon jemand anderes bekommen. Such dir einen anderen aus.",
  schon_dabei: "Du hast in dieser Kampagne schon einen Platz.",
  nicht_eingeladen: "Für diese Kampagne bist du gerade nicht eingeladen.",
  weg: "Diesen Platz gibt es nicht mehr. Such dir einen anderen aus.",
  spielt_noch: "Dein Charakter spielt noch in einer laufenden Kampagne. Herausholen kann ihn nur deine Spielleitung.",
};

type Liste = "plaetze" | "bloecke" | "fraktionen" | "kapitel" | "sitzungen" | "ereignisse" | "quests" | "ablage" | "termine" | "figuren" | "gegner";
type Zeile<L extends Liste> = NonNullable<Kampagne[L]>[number];
export const zeilen = <L extends Liste>(k: Kampagne, liste: L) => (k[liste] ?? []) as Zeile<L>[];
export const lege = <L extends Liste>(k: Kampagne, liste: L, z: Zeile<L>): Kampagne => ({ ...k, [liste]: [...zeilen(k, liste), z] });
export const aendere = <L extends Liste>(k: Kampagne, liste: L, id: string, neu: Partial<Zeile<L>>): Kampagne => ({ ...k, [liste]: zeilen(k, liste).map((z) => (z.id === id ? { ...z, ...neu } : z)) });
export const nimm = <L extends Liste>(k: Kampagne, liste: L, id: string): Kampagne => ({ ...k, [liste]: zeilen(k, liste).filter((z) => z.id !== id) });

/** Schaltet eine Kennung in einer Liste an oder aus. */
export const schalte = (liste: { id: string }[] | undefined, id: string, an: boolean) => [...(liste ?? []).filter((x) => x.id !== id), ...(an ? [{ id }] : [])];

export const neuerPlatz = (): Kampagnenplatz => ({ id: neueZeile() });
export const neuerBlock = (art: string): Kampagnenblock => ({ id: neueZeile(), art });
export const neueFraktion = (): Fraktion => ({ id: neueZeile(), name: "Neue Fraktion" });
export const neuesZiel = (art: string): Fraktionsziel => ({ id: neueZeile(), art, stand: "offen", text: "" });

/** Eine Fraktion geht mit allem, was andere über sie sagen. */
export const loescheFraktion = (k: Kampagne, id: string): Kampagne => ({
  ...k,
  fraktionen: zeilen(k, "fraktionen").filter((f) => f.id !== id).map((f) => (f.sympathien?.some((s) => s.id === id) ? { ...f, sympathien: f.sympathien.filter((s) => s.id !== id) } : f)),
});

export const sympathie = (f: Fraktion, zu: string): Sympathie => f.sympathien?.find((s) => s.id === zu) ?? { id: zu, wert: 0 };
export function setzeSympathie(f: Fraktion, zu: string, neu: Partial<Sympathie>, am = Date.now(), sitzung = ""): Fraktion {
  const alt = sympathie(f, zu);
  const danach = { ...alt, ...neu };
  // Ein Schritt in der Zahl kommt in den Verlauf, zusammen mit dem Grund, der bis dahin galt.
  if ((alt.wert ?? 0) !== (danach.wert ?? 0)) danach.spruenge = [...(alt.spruenge ?? []), { id: neueZeile(), am, wert: alt.wert ?? 0, grund: alt.grund ?? "", ...(sitzung && { sitzung }) }].slice(-50);
  const da = f.sympathien?.some((s) => s.id === zu);
  return { ...f, sympathien: da ? f.sympathien!.map((s) => (s.id === zu ? danach : s)) : [...(f.sympathien ?? []), danach] };
}
export function setzeZiel(f: Fraktion, id: string, neu: Partial<Fraktionsziel>, am = Date.now(), sitzung = ""): Fraktion {
  const setze = (z: Fraktionsziel): Fraktionsziel => {
    const danach = { ...z, ...neu };
    // Auch der Stand eines Ziels merkt sich, was vorher galt (0.6.9).
    if ((z.stand || "offen") !== (danach.stand || "offen")) danach.spruenge = [...(z.spruenge ?? []), { id: neueZeile(), am, stand: z.stand || "offen", ...(sitzung && { sitzung }) }].slice(-50);
    return danach;
  };
  return { ...f, ziele: (f.ziele ?? []).map((z) => (z.id === id ? setze(z) : z)) };
}

/** Kennung der Kampagne und des Platzes, um den ein Bogen bittet oder den er hat. */
export function wunsch(kampagnen: string[] | undefined): { kampagne: string; platz: string } | null {
  const [kampagne, platz = ""] = (kampagnen?.[0] ?? "").split("/");
  return kampagne ? { kampagne, platz } : null;
}
/** Sitzt er schon in einer Kampagne und will in eine andere, steht das an zweiter Stelle (0.6.26). */
export const wechselwunsch = (kampagnen: string[] | undefined) => wunsch(kampagnen?.slice(1));

/** Der Code zum Verschicken. Er öffnet die Kampagne nur bei Eingeladenen. */
export const alsCode = (id: string) => `KAMPAGNE-${id}`;
export const ausCode = (text: string) => /KAMPAGNE-([0-9a-z]{4,40})/i.exec(text)?.[1].toLowerCase() ?? null;

/** Was es sonst nicht gibt: diese Einträge lassen sich je Kampagne freischalten. */
export const nurUeberKampagne = (eintraege: Regeleintrag[]) => eintraege.filter((e) => e.nicht_waehlbar && ["volk", "klasse", "unterklasse", "eigenschaft", "skill", "kampfkunst", "herkunft"].includes(e.liste));

/** Wie gut sich zwei Farben unterscheiden, nach WCAG. */
export function kontrast(a: string, b: string): number {
  const hell = (h: string) => {
    const [r, g, bl] = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [x, y] = [hell(a), hell(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
}

/** Die Grundregeln mit den eigenen Regeln einer Kampagne darüber (0.6.12), wie
    `Regelwerk::mit_schicht` im Kern: Gleiche Kennung ersetzt, `ersetzt:<Liste>`
    nimmt die ganze Liste heraus. */
/** Eine Wirkung, die sich als „Ziel Wert“ schreiben lässt: ein fester Zuschlag. */
const einfach = (w: Regelwirkung) => (w.art ?? "plus") === "plus" && !w.je && !w.statt && !w.glieder?.length && (w.ab_level_neben === undefined || w.ab_level_neben === null);

/** Was eine Zeile der Leveltabelle rechnet, je Zeile „Ziel Wert“ (0.6.12). */
export function wirkungenAlsText(e: Regeleintrag): string {
  return (e.wirkungen ?? []).filter(einfach).map((w) => `${w.ziel ?? ""} ${Number(w.wert) >= 0 ? "+" : ""}${w.wert ?? 0}`).join("\n");
}

/** Wie viele Wirkungen einer Zeile zu verwickelt für das Textfeld sind. Sie bleiben stehen. */
export const festeWirkungen = (e: Regeleintrag) => (e.wirkungen ?? []).filter((w) => !einfach(w)).length;

/** Liest das Textfeld zurück. Was nicht passt, steht in `fehler`, und die Zeile bleibt weg. */
export function wirkungenAusText(e: Regeleintrag, text: string, level: number): { wirkungen: Regelwirkung[]; fehler: string[] } {
  const fehler: string[] = [];
  const neu: Regelwirkung[] = [];
  for (const roh of text.split("\n").map((z) => z.trim()).filter(Boolean)) {
    const m = /^(\S+)\s+([+-]?\d+(?:[.,]\d+)?|[+-]?\d+\/\d+)$/.exec(roh);
    if (!m) {
      fehler.push(`„${roh}“ verstehe ich nicht. Schreib ein Ziel und eine Zahl, etwa „leben +5“.`);
      continue;
    }
    const wert = m[2].includes("/") ? m[2].replace(/^\+/, "") : Number(m[2].replace(",", "."));
    neu.push({ ...(level > 0 ? { ab_level: level } : {}), ziel: m[1], art: "plus", wert });
  }
  return { wirkungen: [...(e.wirkungen ?? []).filter((w) => !einfach(w)), ...neu], fehler };
}

export function mitSchicht(grund: Regeleintrag[], schicht: Regeleintrag[]): Regeleintrag[] {
  if (!schicht.length) return grund;
  const weg = new Set(schicht.filter((e) => e.liste === "ersetzt").map((e) => e.id.replace(/^ersetzt:/, "")));
  const eigene = new Set(schicht.map((e) => e.id));
  return [...grund.filter((e) => !weg.has(e.liste) && !eigene.has(e.id)), ...schicht.filter((e) => e.liste !== "ersetzt" && e.liste !== "entfaellt")];
}

/** Die Regeln, wie sie für einen Charakter dieser Kampagne gelten: Was sie
    freigibt, lässt sich wählen, und nur ihre Völker stehen zur Wahl. */
export function regelnFuer(grund: Regeleintrag[], k: { nurVoelker: boolean; voelker: string[]; freigaben: string[]; schicht?: Regeleintrag[] } | null): Regeleintrag[] {
  const eintraege = mitSchicht(grund, k?.schicht ?? []);
  if (!k || (!k.nurVoelker && !k.freigaben.length)) return eintraege;
  return eintraege.map((e) => {
    const frei = e.nicht_waehlbar && k.freigaben.includes(e.id);
    const zu = e.liste === "volk" && k.nurVoelker && !k.voelker.includes(e.id);
    if (zu) return { ...e, nicht_waehlbar: true };
    if (!frei) return e;
    // Das Volk an einer Kampfkunst sagt nur, wem sie sonst gehört.
    const { Volk: _, ...felder } = e.felder ?? {};
    return { ...e, nicht_waehlbar: false, felder };
  });
}
