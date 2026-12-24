// Die Verbindung zu DeckCraft, dem Präsentations-Editor, der in einem
// eingebetteten Rahmen läuft (public/deckcraft). Er spricht über Nachrichten
// mit der Seite (`deckcraft:ready`, `deckcraft:open`, `deckcraft:save`,
// `deckcraft:dirty`) und bietet unter `window.deckcraft` seine Befehle an.

/** Die Adresse des Editors. `host=parent` lässt ihn über diese Seite öffnen und speichern. */
export const DECKCRAFT_ADRESSE = "/deckcraft/index.html?host=parent&author=Spielleitung";

/** Was DeckCraft im Rahmen unter `window.deckcraft` anbietet (nur der genutzte Teil). */
export interface DeckcraftApi {
  execute(befehl: string, angaben?: Record<string, unknown>): Promise<any>;
  docInspect(angaben?: Record<string, unknown>): Promise<any>;
  uiInspect(angaben?: Record<string, unknown>): Promise<any>;
}

export interface Foliendaten {
  titel: string;
  notizen: string;
  versteckt: boolean;
}

/** Was die Seite vom Editor wissen will, gerade jetzt. */
export interface Lage {
  /** Die gewählte Folie im Editor oder die gezeigte in der Vorführung, ab 0. */
  folie: number;
  /** Läuft gerade eine Vorführung? */
  vorfuehrung: boolean;
  /** Wo die Folie im Rahmen liegt: links, oben, rechts, unten in Pixeln. */
  folienfeld: [number, number, number, number] | null;
}

export interface Ereignisse {
  bereit?: () => void;
  gespeichert?: (name: string, daten: ArrayBuffer, alsNeu: boolean) => void;
  geaendert?: (ungespeichert: boolean) => void;
  fehlgeschlagen?: (grund: string) => void;
}

/** Hört auf die Nachrichten eines Rahmens. Liefert eine Funktion zum Aufhören. */
export function lausche(rahmen: () => HTMLIFrameElement | null | undefined, e: Ereignisse): () => void {
  const hoerer = (nachricht: MessageEvent) => {
    const f = rahmen();
    if (!f || nachricht.source !== f.contentWindow) return;
    const d = nachricht.data ?? {};
    if (d.type === "deckcraft:ready") e.bereit?.();
    else if (d.type === "deckcraft:save") e.gespeichert?.(String(d.name ?? ""), d.bytes as ArrayBuffer, !!d.saveAs);
    else if (d.type === "deckcraft:dirty") e.geaendert?.(!!d.dirty);
    else if (d.type === "deckcraft:failed") e.fehlgeschlagen?.(String(d.error ?? ""));
  };
  addEventListener("message", hoerer);
  return () => removeEventListener("message", hoerer);
}

/** Gibt dem Editor eine Datei zum Öffnen. Die Bytes wandern dabei hinüber. */
export function oeffne(rahmen: HTMLIFrameElement, name: string, daten: ArrayBuffer) {
  rahmen.contentWindow?.postMessage({ type: "deckcraft:open", name, bytes: daten }, location.origin, [daten]);
}

export function api(rahmen: HTMLIFrameElement | null | undefined): DeckcraftApi | null {
  try {
    return ((rahmen?.contentWindow as unknown as { deckcraft?: DeckcraftApi } | null)?.deckcraft ?? null) as DeckcraftApi | null;
  } catch {
    return null;
  }
}

/**
 * Wo der Editor gerade steht. `rahmen` ist die Größe des Rahmens, `mass` die
 * Foliengröße aus `foliengroesse`: In der Vorführung füllt die Folie den
 * Rahmen, DeckCraft meldet dann aber noch das Feld aus dem Editor.
 */
export async function lage(d: DeckcraftApi, rahmen: { breite: number; hoehe: number }, mass: [number, number] | null): Promise<Lage> {
  const ui = await d.uiInspect();
  const zeigt = ui?.showing && !ui.showing.ended;
  let folie = 0;
  if (zeigt) folie = Number(ui.showing.slide ?? 0);
  else folie = Number((await d.docInspect())?.selection?.slide ?? 0);
  // DeckCraft liefert die Folie als [links, oben, Breite, Höhe].
  const r = ui?.slideRect;
  let feld: Lage["folienfeld"] = Array.isArray(r) && r.length === 4 ? [r[0], r[1], r[0] + r[2], r[1] + r[3]] : null;
  if (zeigt) feld = mass ? eingepasst(rahmen.breite, rahmen.hoehe, mass[0], mass[1]) : null;
  return { folie, vorfuehrung: !!zeigt, folienfeld: feld };
}

/** Das Seitenmaß der Folien (Breite, Höhe in Punkt). */
export async function foliengroesse(d: DeckcraftApi): Promise<[number, number] | null> {
  const m = (await d.docInspect())?.slideSize;
  return Array.isArray(m) && m[0] > 0 && m[1] > 0 ? [m[0], m[1]] : null;
}

/** Eine Folie mit dem Seitenverhältnis b:h, mittig in eine Fläche eingepasst. */
export function eingepasst(breite: number, hoehe: number, b: number, h: number): [number, number, number, number] {
  const massstab = Math.min(breite / b, hoehe / h);
  const w = b * massstab;
  const v = h * massstab;
  const l = (breite - w) / 2;
  const o = (hoehe - v) / 2;
  return [l, o, l + w, o + v];
}

/** Titel und Notizen aller Folien. */
export async function folien(d: DeckcraftApi): Promise<Foliendaten[]> {
  const doc = await d.docInspect();
  return ((doc?.slides ?? []) as { title?: string; notes?: string; hidden?: boolean }[]).map((s, i) => ({
    titel: s.title?.trim() || `Folie ${i + 1}`,
    notizen: s.notes ?? "",
    versteckt: !!s.hidden,
  }));
}

/** Eine Folie als PNG (Base64). */
export async function folienbild(d: DeckcraftApi, folie: number, massstab = 0.5): Promise<string> {
  const r = await d.execute("file.render", { slide: folie, scale: massstab });
  return String(r?.png ?? "");
}

/**
 * Druckt die Folien als Bilder, ohne ausgeblendete Folien und ohne Notizen
 * (Schritt 11). Im Druckfenster wählt man „Als PDF speichern“ oder
 * „Microsoft Print to PDF“. Liefert, wie viele Folien gedruckt wurden.
 */
export async function druckeFolien(d: DeckcraftApi, titel: string): Promise<number> {
  const liste = await folien(d);
  const bilder: string[] = [];
  for (const [i, f] of liste.entries()) {
    if (f.versteckt) continue;
    const png = await folienbild(d, i, 1);
    if (png) bilder.push(png);
  }
  if (bilder.length === 0) return 0;
  const rahmen = document.createElement("iframe");
  rahmen.setAttribute("aria-hidden", "true");
  rahmen.title = "Druck";
  rahmen.style.cssText = "position:fixed;width:0;height:0;border:0;visibility:hidden";
  document.body.append(rahmen);
  const doc = rahmen.contentDocument;
  const fenster = rahmen.contentWindow;
  if (!doc || !fenster) {
    rahmen.remove();
    return 0;
  }
  doc.title = titel;
  const stil = doc.createElement("style");
  stil.textContent = "@page{size:landscape;margin:0}body{margin:0}img{display:block;width:100%;height:auto;page-break-after:always;break-after:page}img:last-child{page-break-after:auto;break-after:auto}";
  doc.head.append(stil);
  for (const png of bilder) {
    const img = doc.createElement("img");
    img.src = `data:image/png;base64,${png}`;
    img.alt = "";
    doc.body.append(img);
  }
  await Promise.all([...doc.images].map((i) => (i.complete ? null : new Promise((fertig) => ((i.onload = fertig), (i.onerror = fertig))))));
  fenster.focus();
  fenster.print();
  // Erst nach dem Druckfenster aufräumen; manche Umgebungen kehren sofort zurück.
  setTimeout(() => rahmen.remove(), 60_000);
  return bilder.length;
}

/** Startet die Vorführung ab einer Folie, ohne DeckCrafts eigenes Sprecherfenster. */
export async function fuehreVor(d: DeckcraftApi, ab: number) {
  await d.execute("show.presenter", { on: false });
  await d.execute("show.start", { from: ab });
}

/** Gibt dem Editor die Tastatur, damit Pfeiltasten und Leertaste blättern. */
export function fokussiere(rahmen: HTMLIFrameElement | null | undefined) {
  rahmen?.focus();
  try {
    (rahmen?.contentDocument?.getElementById("deckcraft_canvas") as HTMLElement | null)?.focus();
  } catch {
    // Fremder Inhalt im Rahmen: dann eben nur der Rahmen.
  }
}

/** Rechnet einen Klick im Rahmen in Prozent der Folie um; außerhalb ist null. */
export function aufFolie(feld: [number, number, number, number] | null, x: number, y: number): { x: number; y: number } | null {
  if (!feld) return null;
  const [l, o, r, u] = feld;
  if (r <= l || u <= o || x < l || x > r || y < o || y > u) return null;
  return { x: Math.round(((x - l) / (r - l)) * 1000) / 10, y: Math.round(((y - o) / (u - o)) * 1000) / 10 };
}

// ---------- Verweise im Folientext ----------

/**
 * So beginnt die Adresse eines Text-Verweises. Sie steckt als gewöhnlicher
 * Link in der PPTX und wandert mit dem Text. Die Endung .invalid führt
 * nirgendwohin, auch wenn die Datei in PowerPoint geöffnet wird.
 */
export const VERWEIS_ADRESSE = "https://kaiserreich.invalid/artikel/";

export const verweisAdresse = (kennung: string) => VERWEIS_ADRESSE + encodeURIComponent(kennung);

/** Die Artikel-Kennung aus einer Link-Adresse, oder null bei anderen Links. */
export function kennungAus(adresse: string): string | null {
  if (!adresse.startsWith(VERWEIS_ADRESSE)) return null;
  const rest = decodeURIComponent(adresse.slice(VERWEIS_ADRESSE.length).split(/[?#/]/)[0]);
  return rest || null;
}

/** Eine markierte Textstelle im Editor. Stellen sind [Absatz, Zeichen]. */
export interface Textstelle {
  form: number;
  /** Bei einer Tabelle die Zelle: [Zeile, Spalte]. */
  zelle?: [number, number];
  von: [number, number];
  bis: [number, number];
  text: string;
}

/** Ein Text-Verweis auf einer Folie. */
export interface Textverweis extends Textstelle {
  kennung: string;
  /** Der Artikeltitel beim Setzen (steht als Hinweis im Link). */
  titel: string;
}

type Lauf = { text?: string; props?: { link?: { action?: { kind?: string; url?: string }; tooltip?: string } | null } };
type Absatz = { runs?: Lauf[] };

const frueher = (a: [number, number], b: [number, number]) => a[0] < b[0] || (a[0] === b[0] && a[1] <= b[1]);

/** Der Text einer Form zwischen zwei Stellen. */
function textZwischen(absaetze: Absatz[], von: [number, number], bis: [number, number]): string {
  const zeilen = absaetze.map((a) => (a.runs ?? []).map((l) => l.text ?? "").join(""));
  if (von[0] === bis[0]) return (zeilen[von[0]] ?? "").slice(von[1], bis[1]);
  const teile = [(zeilen[von[0]] ?? "").slice(von[1])];
  for (let i = von[0] + 1; i < bis[0]; i++) teile.push(zeilen[i] ?? "");
  teile.push((zeilen[bis[0]] ?? "").slice(0, bis[1]));
  return teile.join("\n");
}

async function absaetze(d: DeckcraftApi, form: number, zelle?: [number, number]): Promise<Absatz[]> {
  const s = (await d.execute("shape.inspect", { id: form }))?.shape;
  const text = zelle ? s?.kind?.rows?.[zelle[0]]?.cells?.[zelle[1]]?.text : s?.text;
  return (text?.paragraphs ?? []) as Absatz[];
}

/** Die markierte Textstelle im Editor, oder null, wenn kein Text markiert ist. */
export async function markierterText(d: DeckcraftApi): Promise<Textstelle | null> {
  const t = (await d.docInspect())?.selection?.text;
  if (!t || t.notes || !Array.isArray(t.anchor) || !Array.isArray(t.caret)) return null;
  const a = t.anchor as [number, number];
  const c = t.caret as [number, number];
  if (a[0] === c[0] && a[1] === c[1]) return null;
  const [von, bis] = frueher(a, c) ? [a, c] : [c, a];
  const zelle = Array.isArray(t.cell) ? (t.cell as [number, number]) : undefined;
  const text = textZwischen(await absaetze(d, t.shape, zelle), von, bis);
  return text.trim() ? { form: Number(t.shape), ...(zelle ? { zelle } : {}), von, bis, text } : null;
}

/** Markiert eine Textstelle im Editor. */
async function markiere(d: DeckcraftApi, s: Textstelle) {
  await d.execute("text.edit", { id: s.form, ...(s.zelle ? { cell: s.zelle } : {}), at: s.von });
  await d.execute("text.select", { anchor: s.von, caret: s.bis });
}

/** Legt einen Verweis auf die Textstelle. */
export async function verlinke(d: DeckcraftApi, s: Textstelle, kennung: string, titel: string) {
  await markiere(d, s);
  await d.execute("insert.hyperlink", { url: verweisAdresse(kennung), tooltip: titel });
  await d.execute("text.exit", {});
}

/**
 * Nimmt den Verweis von einer Textstelle. DeckCraft kennt kein „Link
 * entfernen“; die Stelle wird deshalb mit demselben Text neu geschrieben.
 */
export async function entlinke(d: DeckcraftApi, s: Textstelle) {
  await markiere(d, s);
  await d.execute("text.insert", { text: s.text });
  await d.execute("text.exit", {});
}

/** Ein Textfeld einer Folie: eine Form oder eine Zelle einer Tabelle. */
interface Textfeld {
  form: number;
  zelle?: [number, number];
  absaetze: Absatz[];
}

type Formangabe = { id: number; children?: Formangabe[] };

/** Alle Textfelder der gezeigten Folie, auch in Gruppen und Tabellen. */
async function textfelder(d: DeckcraftApi, folie: number): Promise<Textfeld[]> {
  const formen = ((await d.execute("slide.inspect", { index: folie }))?.shapes ?? []) as Formangabe[];
  const felder: Textfeld[] = [];
  const nimm = async (f: Formangabe) => {
    if (f.children) {
      for (const k of f.children) await nimm(k);
      return;
    }
    let form;
    try {
      form = (await d.execute("shape.inspect", { id: f.id }))?.shape;
    } catch {
      return;
    }
    if (form?.text?.paragraphs) felder.push({ form: f.id, absaetze: form.text.paragraphs });
    ((form?.kind?.rows ?? []) as { cells?: { text?: { paragraphs?: Absatz[] } }[] }[]).forEach((r, y) =>
      (r.cells ?? []).forEach((c, x) => c.text?.paragraphs && felder.push({ form: f.id, zelle: [y, x], absaetze: c.text.paragraphs })),
    );
  };
  for (const f of formen) await nimm(f);
  return felder;
}

/** Alle Text-Verweise der gezeigten Folie, in der Reihenfolge der Formen. */
export async function textverweise(d: DeckcraftApi, folie: number): Promise<Textverweis[]> {
  return verweiseIn(await textfelder(d, folie));
}

function verweiseIn(felder: Textfeld[]): Textverweis[] {
  const liste: Textverweis[] = [];
  for (const f of felder) {
    f.absaetze.forEach((a, ai) => {
      let stelle = 0;
      let offen = null as Textverweis | null;
      for (const l of a.runs ?? []) {
        const text = l.text ?? "";
        const kennung = kennungAus(l.props?.link?.action?.url ?? "");
        if (kennung && offen?.kennung === kennung && offen.bis[1] === stelle) {
          offen.bis = [ai, stelle + text.length];
          offen.text += text;
        } else if (kennung) {
          offen = { form: f.form, ...(f.zelle ? { zelle: f.zelle } : {}), von: [ai, stelle], bis: [ai, stelle + text.length], text, kennung, titel: l.props?.link?.tooltip ?? "" };
          liste.push(offen);
        } else offen = null;
        stelle += text.length;
      }
    });
  }
  return liste;
}

/** Ein Absatz einer Folie. */
export interface Folienabsatz {
  form: number;
  zelle?: [number, number];
  absatz: number;
  text: string;
  /** Der Text gleicher Länge, mit Leerzeichen, wo schon ein Link liegt. */
  frei: string;
}

/**
 * Zeigt die Folie im Editor (nur von der gezeigten gibt er die Texte heraus)
 * und liefert ihre Absätze und die Artikel, auf die sie schon verweist.
 */
export async function folientexte(d: DeckcraftApi, folie: number): Promise<{ absaetze: Folienabsatz[]; verlinkt: string[] }> {
  await d.execute("slide.go", { index: folie });
  const felder = await textfelder(d, folie);
  const absaetze = felder.flatMap((f) =>
    f.absaetze.map((a, absatz) => {
      const laeufe = a.runs ?? [];
      return {
        form: f.form,
        ...(f.zelle ? { zelle: f.zelle } : {}),
        absatz,
        text: laeufe.map((l) => l.text ?? "").join(""),
        // Zeilenumbrüche im Absatz zählen wie Leerzeichen.
        frei: laeufe.map((l) => (l.props?.link ? " ".repeat((l.text ?? "").length) : (l.text ?? "").replace(/[\n\r\v]/g, " "))).join(""),
      };
    }),
  );
  return { absaetze: absaetze.filter((a) => a.frei.trim()), verlinkt: [...new Set(verweiseIn(felder).map((v) => v.kennung))] };
}

/** Dieses Ereignis am Fenster heißt: Im Editor wird gearbeitet. */
export const REGUNG = "kaiserreich:regung";

/** Maus und Tasten im Rahmen kommen auf der Seite nicht an. Hier werden sie
    weitergesagt, damit der Bildschirmschoner nicht mitten in der Arbeit kommt. */
export function meldeRegung(rahmen: HTMLIFrameElement) {
  const fenster = rahmen.contentWindow;
  let zuletzt = 0;
  const sage = () => {
    if (Date.now() - zuletzt < 500) return;
    zuletzt = Date.now();
    window.dispatchEvent(new Event(REGUNG));
  };
  for (const art of ["pointermove", "pointerdown", "wheel", "keydown", "touchstart"]) fenster?.addEventListener(art, sage, { capture: true, passive: true });
}

/**
 * Fängt Links ab, die DeckCraft öffnen will (Klick in der Vorführung oder
 * im Editor). Verweise gehen an `artikel`, alles andere an `sonst`.
 */
export function fangeLinks(rahmen: HTMLIFrameElement, artikel: (kennung: string) => void, sonst: (adresse: string) => void) {
  const fenster = rahmen.contentWindow as (Window & { open: typeof window.open }) | null;
  if (!fenster) return;
  fenster.open = ((adresse?: string | URL) => {
    const a = String(adresse ?? "");
    const kennung = kennungAus(a);
    if (kennung) artikel(kennung);
    else if (a) sonst(a);
    return null;
  }) as typeof window.open;
}

/** Woran sich erkennen lässt, ob eine Datei noch dieselbe ist (FNV-1a über alle Bytes, dazu die Länge). */
export function abdruck(daten: ArrayBuffer): string {
  let h = 0x811c9dc5;
  const bytes = new Uint8Array(daten);
  for (let i = 0; i < bytes.length; i++) h = Math.imul(h ^ bytes[i], 0x01000193);
  return `${bytes.length}:${h >>> 0}`;
}
