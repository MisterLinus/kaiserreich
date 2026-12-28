// Text, der von außen eingefügt wird (etwa aus einem Chat mit Claude oder
// aus Kanka), wird für den Editor aufbereitet.

/** Kanka-Verweise wie [race:6976428|Dunkelelfenarmee] oder [location:4534877]. */
const KANKA = /\[([a-z_]+):(\d+)(?:\|([^\]\n]*))?\]/g;

/**
 * Wandelt Kanka-Verweise in Verweise auf die eingelesenen Artikel um. Ohne
 * eigenen Text gilt der bekannte Titel, sonst die Kanka-Art.
 */
export function wandleKankaUm(text: string, titel: (kennung: string) => string | null = () => null): string {
  return text.replace(KANKA, (_ganz, art: string, nummer: string, name?: string) => {
    const kennung = `kanka${nummer}`;
    const anzeige = name?.trim() || titel(kennung) || art;
    return `[${anzeige.replace(/[[\]]/g, "")}](artikel:${kennung})`;
  });
}

/** Ob sich das Umwandeln lohnt: mehrere Absätze oder Kanka-Verweise. */
export function lohntUmwandeln(text: string): boolean {
  KANKA.lastIndex = 0;
  return /\n\s*\n/.test(text) || KANKA.test(text);
}

/** Einheitliche Zeilenenden, keine Leerzeichen am Zeilenende, höchstens eine Leerzeile. */
export function glaette(text: string): string {
  return text
    .replace(/\r\n?/g, "\n")
    .replace(/[ \t]+$/gm, "")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}

export interface Fundstelle {
  absatz: number;
  start: number;
  ende: number;
  text: string;
  ziele: { kennung: string }[];
}

/**
 * Wählt aus den Verweis-Vorschlägen die, die gesetzt werden: je Artikel nur
 * die erste Stelle, nur eindeutige, nur in den gewünschten Absätzen und nicht,
 * wenn der Text schon auf den Artikel verweist.
 */
export function ersteFundstellen<T extends Fundstelle>(vorschlaege: T[], absaetze: Set<number>, schonVerlinkt: string[]): T[] {
  const gesehen = new Set(schonVerlinkt);
  const sortiert = [...vorschlaege].sort((a, b) => a.absatz - b.absatz || a.start - b.start);
  const nimm: T[] = [];
  for (const v of sortiert) {
    if (v.ziele.length !== 1) continue;
    const k = v.ziele[0].kennung;
    if (gesehen.has(k)) continue;
    gesehen.add(k);
    if (absaetze.has(v.absatz)) nimm.push(v);
  }
  return nimm;
}

// ---------- Aufbau beim Einfügen (Schritt 12d+) ----------

const LISTENZEILE = /^\s*([-*+]|\d+[.)])\s+\S/;
const UEBERSCHRIFT = /^#{1,6}\s+\S/;
const LINIE = /^\s*(-{3,}|\*{3,}|_{3,})\s*$/;
const ZAUN = /^ {0,3}(`{3,}|~{3,})/;

/** Ob reiner Text schon Markdown trägt (Überschriften, Trennlinien, Hervorhebungen, Listen). */
export function istMarkdown(text: string): boolean {
  return text.split(/\r?\n/).some((z) => UEBERSCHRIFT.test(z) || LINIE.test(z) || LISTENZEILE.test(z) || /\*\*[^*\n]+\*\*/.test(z) || ZAUN.test(z));
}

/** Längste Zeile, die noch als Vers gilt. Von Hand umbrochener Fließtext ist länger. */
const VERSLAENGE = 60;

/**
 * Hält kurze Zeilen beisammen und getrennt (0.5.8): Ein Gedicht behält beim
 * Einfügen seine Zeilen, jede endet mit „\\“, die letzte nicht.
 */
function versbloecke(text: string): string {
  let zaun = false;
  return text
    .split(/\n{2,}/)
    .map((block) => {
      const zeilen = block.split("\n");
      const imCode = zaun || zeilen.some((z) => ZAUN.test(z));
      if (zeilen.filter((z) => ZAUN.test(z)).length % 2) zaun = !zaun;
      const schlicht = (z: string) => z.length <= VERSLAENGE && !/^\s*[|>]/.test(z) && !z.endsWith("\\") && !UEBERSCHRIFT.test(z) && !LINIE.test(z) && !LISTENZEILE.test(z);
      return !imCode && zeilen.length > 1 && zeilen.every(schlicht) ? zeilen.map((z) => z.trim()).join("\\\n") : block;
    })
    .join("\n\n");
}

/**
 * Bringt eingefügten reinen Text in Absätze: Überschriften und Trennlinien
 * stehen für sich, und hat der Text gar keine Leerzeilen, wird jede Zeile ein
 * Absatz (zusammenhängende Listen und Codeblöcke bleiben beisammen). Ab drei
 * durchweg kurzen Zeilen ist es ein Gedicht und bleibt ein Absatz.
 */
export function ordneAbsaetze(text: string): string {
  const zeilen = glaette(text).split("\n");
  const gedicht = zeilen.length > 2 && versbloecke(zeilen.join("\n")) !== zeilen.join("\n");
  const ohneLeerzeilen = !gedicht && !zeilen.some((z) => z === "");
  const aus: string[] = [];
  let zaun: string | null = null;
  const leer = () => {
    if (aus.length && aus[aus.length - 1] !== "") aus.push("");
  };
  for (const zeile of zeilen) {
    if (zaun) {
      aus.push(zeile);
      if (zeile.trim().startsWith(zaun)) zaun = null;
      continue;
    }
    const z = ZAUN.exec(zeile);
    if (z) {
      leer();
      zaun = z[1];
      aus.push(zeile);
      continue;
    }
    if (zeile === "") {
      leer();
      continue;
    }
    const vorher = aus.length ? aus[aus.length - 1] : "";
    const fuerSich = UEBERSCHRIFT.test(zeile) || LINIE.test(zeile);
    const vorherFuerSich = UEBERSCHRIFT.test(vorher) || LINIE.test(vorher);
    const listeWeiter = LISTENZEILE.test(zeile) && LISTENZEILE.test(vorher);
    if (vorher !== "" && (fuerSich || vorherFuerSich || (ohneLeerzeilen && !listeWeiter))) leer();
    aus.push(zeile);
  }
  return versbloecke(aus.join("\n").trim());
}

/** Wandelt eingefügten reinen Text für den Editor um: Absätze, Kanka-Verweise. */
export function bereiteVor(text: string, titel: (kennung: string) => string | null = () => null): string {
  return wandleKankaUm(ordneAbsaetze(text), titel);
}

/** Lohnt sich das Umwandeln beim Einfügen in einen Absatz: mehrere Zeilen oder Kanka-Verweise. */
export function lohntAufbau(text: string): boolean {
  KANKA.lastIndex = 0;
  return /\n/.test(text.trim()) || KANKA.test(text);
}

const AUFBAU = "h1,h2,h3,h4,h5,h6,p,li,hr,blockquote,pre,strong,b,em,i,table";

/**
 * Wandelt die formatierte Fassung aus der Zwischenablage (HTML, etwa aus der
 * Chat-Ansicht) in Markdown um. `null`, wenn sie keinen Aufbau trägt.
 * Überschrift 1 und 2 werden „##“, 3 wird „###“, tiefere „####“: Die oberste
 * Stufe im Artikel ist sein Titel.
 */
export function htmlZuMarkdown(html: string): string | null {
  if (!html.trim() || typeof DOMParser === "undefined") return null;
  const doc = new DOMParser().parseFromString(html, "text/html");
  doc.querySelectorAll("script, style, meta, link, title, head").forEach((n) => n.remove());
  if (!doc.body.querySelector(AUFBAU)) return null;
  const bloecke: string[] = [];
  bloeckeAus(doc.body, bloecke);
  const text = bloecke
    .map((b) => b.trim())
    .filter((b) => b !== "")
    .join("\n\n");
  return text || null;
}

const BLOCK = new Set(["P", "DIV", "SECTION", "ARTICLE", "MAIN", "HEADER", "FOOTER", "H1", "H2", "H3", "H4", "H5", "H6", "UL", "OL", "LI", "HR", "BLOCKQUOTE", "PRE", "TABLE", "FIGURE"]);

function istBlock(n: Node): boolean {
  return n.nodeType === 1 && BLOCK.has((n as Element).tagName);
}

function bloeckeAus(el: Element, aus: string[]) {
  let inline: Node[] = [];
  const schliesse = () => {
    const t = inlineText(inline).trim();
    if (t) aus.push(t);
    inline = [];
  };
  for (const n of Array.from(el.childNodes)) {
    if (!istBlock(n)) {
      inline.push(n);
      continue;
    }
    schliesse();
    const e = n as Element;
    const tag = e.tagName;
    if (/^H[1-6]$/.test(tag)) {
      const stufe = Number(tag[1]);
      const t = inlineText(Array.from(e.childNodes)).replace(/\s+/g, " ").trim();
      if (t) aus.push(`${"#".repeat(stufe <= 2 ? 2 : stufe === 3 ? 3 : 4)} ${t}`);
    } else if (tag === "HR") {
      aus.push("---");
    } else if (tag === "UL" || tag === "OL") {
      aus.push(liste(e, 0));
    } else if (tag === "BLOCKQUOTE") {
      const innen: string[] = [];
      bloeckeAus(e, innen);
      aus.push(
        innen
          .join("\n\n")
          .split("\n")
          .map((z) => (z ? `> ${z}` : ">"))
          .join("\n"),
      );
    } else if (tag === "PRE") {
      aus.push("```\n" + (e.textContent ?? "").replace(/\n$/, "") + "\n```");
    } else if (tag === "TABLE") {
      const zeilen = Array.from(e.querySelectorAll("tr")).map((tr) =>
        Array.from(tr.children)
          .map((c) => inlineText(Array.from(c.childNodes)).replace(/\s+/g, " ").trim())
          .join(" | "),
      );
      aus.push(zeilen.filter(Boolean).join("\n"));
    } else if (tag === "LI") {
      aus.push(`- ${inlineText(Array.from(e.childNodes)).trim()}`);
    } else {
      bloeckeAus(e, aus);
    }
  }
  schliesse();
}

function liste(e: Element, tiefe: number): string {
  const geordnet = e.tagName === "OL";
  const zeilen: string[] = [];
  let nr = 1;
  for (const li of Array.from(e.children)) {
    if (li.tagName !== "LI") continue;
    const eigen = Array.from(li.childNodes).filter((n) => !(n.nodeType === 1 && ["UL", "OL"].includes((n as Element).tagName)));
    const text = inlineText(eigen).replace(/\s+/g, " ").trim();
    zeilen.push(`${"  ".repeat(tiefe)}${geordnet ? `${nr++}.` : "-"} ${text}`);
    for (const unter of Array.from(li.children).filter((c) => c.tagName === "UL" || c.tagName === "OL")) zeilen.push(liste(unter, tiefe + 1));
  }
  return zeilen.join("\n");
}

/** Text mit Hervorhebungen und Links; Zeilenumbrüche nur aus <br>. */
function inlineText(knoten: Node[]): string {
  let aus = "";
  for (const n of knoten) {
    if (n.nodeType === 3) {
      aus += (n.textContent ?? "").replace(/\s+/g, " ");
      continue;
    }
    if (n.nodeType !== 1) continue;
    const e = n as HTMLElement;
    const tag = e.tagName;
    if (tag === "BR") {
      aus += "\n";
      continue;
    }
    if (istBlock(e)) {
      // Ein Block mitten im Text (etwa ein <p> in einem <li>): als eigene Zeile.
      const innen = inlineText(Array.from(e.childNodes)).trim();
      if (innen) aus += (aus && !aus.endsWith("\n") ? "\n" : "") + innen;
      continue;
    }
    const innen = inlineText(Array.from(e.childNodes));
    const stil = e.getAttribute("style") ?? "";
    const fett = tag === "STRONG" || tag === "B" || /font-weight:\s*(bold|[6-9]00)/.test(stil);
    const kursiv = tag === "EM" || tag === "I" || /font-style:\s*italic/.test(stil);
    if (tag === "A") {
      const href = e.getAttribute("href") ?? "";
      aus += /^https?:\/\//i.test(href) && innen.trim() ? `[${innen.trim()}](${href})` : innen;
    } else if (tag === "CODE") {
      aus += innen.trim() ? `\`${innen}\`` : innen;
    } else {
      aus += umschliesse(innen, fett && kursiv ? "***" : fett ? "**" : kursiv ? "*" : "");
    }
  }
  return aus;
}

/** Setzt Hervorhebungszeichen um den Text, Leerzeichen am Rand bleiben draußen. */
function umschliesse(text: string, zeichen: string): string {
  if (!zeichen || !text.trim()) return text;
  const vorn = text.match(/^\s*/)![0];
  const hinten = text.match(/\s*$/)![0];
  return `${vorn}${zeichen}${text.trim()}${zeichen}${hinten}`;
}

/** Zeichen, die im reinen Text nur stehen, wenn er wirklich Markdown ist. Eine
    Zeile wie „1. Der Aufbruch“ gehört nicht dazu: So beginnt auch eine Überschrift. */
function istSicherMarkdown(text: string): boolean {
  return text.split(/\r?\n/).some((z) => UEBERSCHRIFT.test(z) || LINIE.test(z) || /\*\*[^*\n]+\*\*/.test(z) || ZAUN.test(z));
}

/**
 * Was beim Einfügen ankommt: Trägt der reine Text schon Markdown (aus einer
 * .md-Datei), gilt er. Sonst die formatierte Fassung, wenn sie Aufbau hat.
 * Sieht der reine Text nur nach einer Liste aus, entscheidet die formatierte
 * Fassung, sobald sie Überschriften oder Trennlinien trägt (0.6.12): Sonst
 * gingen die verloren, weil eine Überschrift mit „1.“ beginnt.
 */
export function einfuegetext(text: string, html: string | null | undefined): string {
  if (text && istSicherMarkdown(text)) return text;
  const umgewandelt = html ? htmlZuMarkdown(html) : null;
  if (umgewandelt && umgewandelt.split("\n").some((z) => UEBERSCHRIFT.test(z) || LINIE.test(z))) return umgewandelt;
  if (text && istMarkdown(text)) return text;
  return umgewandelt ?? text;
}
