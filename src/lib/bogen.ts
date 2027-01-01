// Änderungen an einem Charakterbogen (0.6.2). Jede Funktion liefert einen
// neuen Bogen und lässt den alten, wie er war. Gerechnet wird im Kern.
import { regelziele } from "./besonderheit";
import type { Bogen, Bogenaenderung, Bogenaufstieg, Bogenwahl, Bogenzeile, Regeleintrag, Rechenteil, Rechnung } from "./kern";
import { gruppenname, nameVon, zahl, zielname, type Nachschlagen } from "./regelwerk";

export const neueZeile = () => Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => (b % 36).toString(36)).join("");

/** Alles, was unter einer Art gewählt ist. */
export const gewaehlt = (b: Bogen, art: string): string[] => (b.wahl ?? []).filter((w) => w.art === art && w.vorlage).map((w) => w.vorlage!);

/** Das Erste je Art. Was die Regeln nicht kennen, trägt seinen Namen mit `=` davor (0.6.4). */
export function erstes(b: Bogen, art: string): string {
  const w = (b.wahl ?? []).find((w) => w.art === art);
  return w ? w.vorlage || `=${w.name ?? ""}` : "";
}
/** Der Name dazu, `als` übersetzt eine Kennung aus den Regeln. */
export const wahlwort = (id: string, als: (id: string) => string) => (id.startsWith("=") ? id.slice(1) : als(id));

/** Was die Spielleitung von Hand geben kann: je Liste der Regeln, als was es am
    Bogen steht (0.6.4). Volk, Unterklasse und Herkunft gibt es nur einmal. */
export const VON_HAND: Record<string, { art: string; titel: string; einmal?: boolean; ding?: boolean }> = {
  volk: { art: "volk", titel: "Volk", einmal: true },
  unterklasse: { art: "unterklasse", titel: "Unterklasse", einmal: true },
  herkunft: { art: "herkunft", titel: "Herkunft", einmal: true },
  eigenschaft: { art: "eigenschaft", titel: "Eigenschaft" },
  skill: { art: "skill", titel: "Skill" },
  kampfkunst: { art: "kampfkunst", titel: "Kampfkunst" },
  element: { art: "element", titel: "Element" },
  waffe: { art: "geuebt", titel: "Geübte Waffe" },
  zauber: { art: "zauber", titel: "Zauber" },
  ruestung: { art: "ruestung", titel: "Rüstung", ding: true },
  schild: { art: "schild", titel: "Schild", ding: true },
};
/** Gibt einen Eintrag der Regeln, auch gegen Regeln und Grenzen. */
export function gibVonHand(b: Bogen, e: Regeleintrag, grund: string, level = 0): Bogen {
  const v = VON_HAND[e.liste];
  if (!v) return b;
  if (v.ding) return { ...b, gegenstaende: [...(b.gegenstaende ?? []), { id: neueZeile(), art: v.art, vorlage: e.id, name: e.name, anzahl: 1, ...obendrauf(b, e) }] };
  if (e.liste === "zauber") return { ...b, faehigkeiten: [...(b.faehigkeiten ?? []), { id: neueZeile(), art: "zauber", vorlage: e.id }] };
  const rest = (b.wahl ?? []).filter((w) => !(w.art === v.art && (v.einmal || w.vorlage === e.id)) && !(e.liste === "unterklasse" && w.art === "klasse"));
  return { ...b, wahl: [...rest, { id: `${v.art}-${e.id}`, art: v.art, vorlage: e.id, von_hand: true, ...(level > 0 ? { seit_level: level } : {}), ...(grund.trim() ? { text: grund.trim() } : {}) }] };
}
/** Ob bei der Attacke ohne Waffe die alte Zahl oder die Formel der Klasse gilt (0.6.22). */
export const entscheideFormel = (b: Bogen, was: "alt" | "formel"): Bogen => ({ ...b, uebernommen: was === "formel" ? (b.uebernommen ?? []).filter((u) => u.ziel !== "at") : (b.uebernommen ?? []).map((u) => (u.ziel === "at" ? { ...u, bleibt: true } : u)) });
/** Was die Regeln zu einem neuen Gegenstand sagen, steckt in keiner Zahl aus dem alten Bogen: Es kommt obendrauf (0.6.22). */
const obendrauf = (b: Bogen, e: Regeleintrag | undefined): { regeln_obendrauf?: string[] } => {
  const ziele = regelziele(b, e);
  return ziele.length ? { regeln_obendrauf: ziele } : {};
};
export const nimmVonHand = (b: Bogen, zeile: string): Bogen => ({ ...b, wahl: (b.wahl ?? []).filter((w) => w.id !== zeile) });

/** Genau eines je Art: Volk, Unterklasse, Herkunft. `null` nimmt es weg. */
export function setzeWahl(b: Bogen, art: string, vorlage: string | null): Bogen {
  const rest = (b.wahl ?? []).filter((w) => w.art !== art);
  return { ...b, wahl: vorlage ? [...rest, { id: `${art}-${vorlage}`, art, vorlage }] : rest };
}
/** Was er selbst gewählt hat, ohne das aus Besonderheiten (0.6.21). */
export const selbstGewaehlt = (b: Bogen, art: string): string[] => (b.wahl ?? []).filter((w) => w.art === art && !w.besonderheit && w.vorlage).map((w) => w.vorlage!);
/** Mehrere je Art: Eigenschaften, Skills, geübte Waffen. */
export function schalteWahl(b: Bogen, art: string, vorlage: string): Bogen {
  // Was eine Besonderheit gibt, gehört zu ihr und bleibt (0.6.21).
  const diese = (w: Bogenwahl) => w.art === art && w.vorlage === vorlage && !w.besonderheit;
  const da = (b.wahl ?? []).some(diese);
  return { ...b, wahl: da ? (b.wahl ?? []).filter((w) => !diese(w)) : [...(b.wahl ?? []), { id: `${art}-${vorlage}`, art, vorlage }] };
}

export function setzePunkte(b: Bogen, liste: "grundwerte" | "proben", id: string, punkte: number): Bogen {
  const zeilen = b[liste] ?? [];
  const da = zeilen.some((z) => z.id === id);
  const neu = da ? zeilen.map((z) => (z.id === id ? { ...z, punkte } : z)) : [...zeilen, { id, punkte }];
  return { ...b, [liste]: neu.filter((z) => z.punkte) };
}

/** Dreht zurück oder wieder vor, was `von` und `nach` unterscheidet, und nur
    das: Andere Zeilen, die seither dazukamen, bleiben stehen. */
export function uebertrage(b: Bogen, von: Bogen, nach: Bogen): Bogen {
  const aus: Bogen = { ...b };
  for (const k of new Set([...Object.keys(von), ...Object.keys(nach)])) {
    // Ein Wurf bleibt im Buch, auch wenn man ihn zurücknimmt (0.6.5).
    if (k === "buch" || k === "ersetzt" || k === "wurfbuch" || von[k] === nach[k]) continue;
    const [alt, neu] = [von[k], nach[k]];
    // Die Startseite einer Kampagne (0.6.14): Was seither an ihr dazukam, bleibt.
    if (k === "start") {
      aus[k] = uebertrage((b[k] || {}) as Bogen, (alt || {}) as Bogen, (neu || {}) as Bogen);
      continue;
    }
    // Auch an der Landkarte (0.6.20): zurück geht nur, was dieser Schritt änderte.
    if (k === "karten") {
      const [a, n] = [(alt ?? []) as Bogenzeile[], (neu ?? []) as Bogenzeile[]];
      const jetzt = (b[k] ?? []) as Bogenzeile[];
      const bleibt = jetzt.filter((x) => !a.some((y) => y.id === x.id) || n.some((y) => y.id === x.id));
      const mit = bleibt.map((x) => {
        const [va, vn] = [a.find((y) => y.id === x.id), n.find((y) => y.id === x.id)];
        return va && vn ? (uebertrage(x as unknown as Bogen, va as unknown as Bogen, vn as unknown as Bogen) as unknown as Bogenzeile) : (vn ?? x);
      });
      aus[k] = [...mit, ...n.filter((x) => !a.some((y) => y.id === x.id) && !jetzt.some((y) => y.id === x.id))];
      continue;
    }
    if (!Array.isArray(alt ?? neu)) {
      // Fehlte es vorher, gilt wieder „aus“ oder „null“, nie leerer Text.
      aus[k] = neu ?? (typeof alt === "boolean" ? false : typeof alt === "number" ? 0 : "");
      continue;
    }
    const zeilen = (l: unknown) => new Map(((l as Bogenzeile[] | undefined) ?? []).map((z) => [z.id, z]));
    const [a, n] = [zeilen(alt), zeilen(neu)];
    let liste = [...((b[k] as Bogenzeile[] | undefined) ?? [])];
    for (const id of new Set([...a.keys(), ...n.keys()])) {
      if (JSON.stringify(a.get(id)) === JSON.stringify(n.get(id))) continue;
      const z = n.get(id);
      if (!z) liste = liste.filter((x) => x.id !== id);
      else if (liste.some((x) => x.id === id)) liste = liste.map((x) => (x.id === id ? z : x));
      else {
        // Zurück an ihren alten Platz: hinter die nächste Zeile davor, die noch da ist.
        const folge = [...n.keys()];
        const davor = folge.slice(0, folge.indexOf(id)).reverse().find((x) => liste.some((y) => y.id === x));
        liste.splice(davor === undefined ? 0 : liste.findIndex((x) => x.id === davor) + 1, 0, z);
      }
    }
    // Wurde nur umsortiert, gilt wieder die andere Reihenfolge. Fremde Zeilen behalten ihren Platz.
    const beide = [...n.keys()].filter((id) => a.has(id));
    if (beide.join("\n") !== [...a.keys()].filter((id) => n.has(id)).join("\n")) {
      const soll = [...n.keys()].filter((id) => liste.some((x) => x.id === id));
      const nachId = new Map(liste.map((x) => [x.id, x]));
      let i = 0;
      liste = liste.map((x) => (n.has(x.id) ? nachId.get(soll[i++])! : x));
    }
    aus[k] = liste;
  }
  return aus;
}

function aendereStufe(b: Bogen, level: number, wie: (a: Bogenaufstieg) => Bogenaufstieg): Bogen {
  const alle = b.aufstiege ?? [];
  // Level 0 schreibt der Kern ohne Zahl.
  const da = alle.find((a) => (a.level ?? 0) === level) ?? { id: `stufe-${level}`, level };
  const neu = wie(da);
  return { ...b, aufstiege: alle.includes(da) ? alle.map((a) => (a === da ? neu : a)) : [...alle, neu].sort((x, y) => (x.level ?? 0) - (y.level ?? 0)) };
}

/** Alle freien Wahlen mit diesem Anfang, etwa `vorteil:`. */
export const freieWahlen = (b: Bogen, vorsatz: string) =>
  (b.aufstiege ?? []).flatMap((a) => (a.gewaehlt ?? []).filter((g) => g.startsWith(vorsatz)).map((g) => ({ level: a.level ?? 0, was: g, welches: g.slice(vorsatz.length) })));
export const waehleFrei = (b: Bogen, was: string, level = 0): Bogen => aendereStufe(b, level, (a) => ({ ...a, gewaehlt: [...(a.gewaehlt ?? []), was] }));
export function nimmFrei(b: Bogen, was: string, level: number): Bogen {
  return aendereStufe(b, level, (a) => {
    const g = [...(a.gewaehlt ?? [])];
    const i = g.indexOf(was);
    if (i >= 0) g.splice(i, 1);
    return { ...a, gewaehlt: g };
  });
}
export const setzeWurf = (b: Bogen, wofuer: string, ergebnis: number | null, level = 0): Bogen =>
  aendereStufe(b, level, (a) => {
    const rest = (a.wuerfe ?? []).filter((w) => w.wofuer !== wofuer);
    return { ...a, wuerfe: ergebnis === null ? rest : [...rest, { wofuer, ergebnis }] };
  });

/** Merkt einen Wurf für die Spielleitung, auch wenn er gleich ersetzt wird (0.6.5). */
export const merkeWurf = (b: Bogen, wofuer: string, wuerfel: number, zahl: number, von_hand: boolean): Bogen => ({ ...b, wurfbuch: [...(b.wurfbuch ?? []), { id: neueZeile(), wofuer, wuerfel, zahl, am: Date.now(), ...(von_hand ? { von_hand } : {}) }] });
/** Ein Satz je Wert: „Leben: 4 Mal gewürfelt, zuletzt 8“. */
export function wurfsaetze(b: Bogen, finde: Nachschlagen): { satz: string; wuerfe: string[] }[] {
  const arten = [...new Set((b.wurfbuch ?? []).map((w) => w.wofuer ?? ""))];
  return arten.map((wofuer) => {
    const w = (b.wurfbuch ?? []).filter((x) => (x.wofuer ?? "") === wofuer).sort((x, y) => (x.am ?? 0) - (y.am ?? 0));
    const hand = w.filter((x) => x.von_hand).length;
    const n = w.length - hand;
    const teile = [n ? `${n} Mal gewürfelt` : "", hand ? `${hand} Mal von Hand eingetragen` : ""].filter(Boolean).join(", ");
    return {
      satz: `${nameVon(wofuer.split(":").at(-1), finde)}: ${teile}, zuletzt ${w.at(-1)!.zahl}`,
      wuerfe: w.map((x) => `${new Date(x.am ?? 0).toLocaleString("de-DE", { dateStyle: "short", timeStyle: "medium" })}: ${x.zahl} auf 1W${x.wuerfel}${x.von_hand ? ", von Hand eingetragen" : ""}`),
    };
  });
}

/** Waffe, Rüstung oder Schild, mit dem der Charakter beginnt. */
export function setzeAusruestung(b: Bogen, art: string, vorlage: string | null, name: string, e?: Regeleintrag): Bogen {
  const id = `start-${art}`;
  const rest = (b.gegenstaende ?? []).filter((g) => g.id !== id);
  return { ...b, gegenstaende: vorlage ? [...rest, { id, art, vorlage, name, angelegt: true, ...obendrauf(b, e) }] : rest };
}
/** Ausrüsten oder ablegen: Es bleibt im Besitz. Von Rüstung und Schild trägt man nur eines. */
export const legeAn = (b: Bogen, id: string): Bogen => {
  const g = b.gegenstaende?.find((x) => x.id === id);
  const einzeln = g?.art === "ruestung" || g?.art === "schild";
  return { ...b, gegenstaende: (b.gegenstaende ?? []).map((x) => (x.id === id ? { ...x, angelegt: !x.angelegt } : einzeln && !g.angelegt && x.art === g.art ? { ...x, angelegt: false } : x)) };
};
export const ausruestung = (b: Bogen, art: string) => (b.gegenstaende ?? []).find((g) => g.art === art && g.angelegt);

export const seitentext = (b: Bogen, id: string) => (b.seiten ?? []).find((s) => s.id === id)?.text ?? "";
export function setzeSeitentext(b: Bogen, id: string, titel: string, text: string): Bogen {
  const alle = b.seiten ?? [];
  const da = alle.some((s) => s.id === id);
  return { ...b, seiten: da ? alle.map((s) => (s.id === id ? { ...s, text } : s)) : [...alle, { id, art: "frei", titel, text }] };
}

/** Ein Würfel mit so vielen Seiten, ohne Schlagseite. */
export function wuerfle(seiten: number): number {
  const grenze = Math.floor(2 ** 32 / seiten) * seiten;
  for (;;) {
    const n = crypto.getRandomValues(new Uint32Array(1))[0];
    if (n < grenze) return (n % seiten) + 1;
  }
}

export const teilsatz = (t: Rechenteil) => [t.quelle, t.text].filter(Boolean).join(": ");
export const vorteilswort = (n: number) => (n > 1 ? "doppelter Vorteil" : n === 1 ? "Vorteil" : n < -1 ? "doppelter Nachteil" : n < 0 ? "Nachteil" : "");
export const prozent = (promille: number) => `${String(promille / 10).replace(".", ",")} %`;

export const abweichungssatz = (a: { art?: string; wert?: unknown }) => {
  const w = zahl(a.wert as never);
  if (a.art === "vorteil" || a.art === "nachteil") return `${Number(a.wert) > 1 ? "doppelter " : ""}${a.art === "vorteil" ? "Vorteil" : "Nachteil"}`;
  return a.art === "setzt" ? `= ${w}` : a.art === "mal" ? `× ${w}` : w.startsWith("−") ? w : `+${w}`;
};

/** Die Arten von `schutz` am Bogen (0.6.6). */
export const SCHUTZ = [
  { wert: "resistenz", anzeige: "Resistenz", mehrere: "Resistenzen" },
  { wert: "immunitaet", anzeige: "Immunität", mehrere: "Immunitäten" },
  { wert: "schwaeche", anzeige: "Schwäche", mehrere: "Schwächen" },
];

// ---------- Verlauf ----------

const LISTEN: Record<string, string> = { wahl: "Auswahl", grundwerte: "Grundwert", proben: "Probe", aufstiege: "Level", gegenstaende: "Ausrüstung", abweichungen: "Freier Eintrag", seiten: "Text", mappen: "Ordner", wurfbuch: "Wurf", schutz: "Schutz", pruefliste: "Zu klären", faehigkeiten: "Fähigkeit", vorraete: "Vorrat", beute: "Beute", verbraucht: "Eingesetzt", uebernommen: "Übernommener Wert", bausteine: "Baustein", begleiter: "Begleiter", ausgeschaltet: "Ausgeschaltet", lebenslauf: "Lebenslauf", anhaenge: "PDF" };
const FELDER: Record<string, string> = { name: "Name", titel: "Titel", bild: "Bild", stil: "Stil", art: "Ablage", besitzer: "Besitzer", anordnung: "Anordnung" };
const ARTEN: Record<string, string> = { volk: "Volk", klasse: "Klasse", unterklasse: "Unterklasse", herkunft: "Herkunft", eigenschaft: "Eigenschaft", skill: "Skill", geuebt: "Geübte Waffe", nebenklasse: "Nebenklasse", nebenunterklasse: "Nebenklasse", kampfkunst: "Kampfkunst", element: "Element" };
const VORRATNAMEN: Record<string, string> = { "kampf:schild": "Schildpunkte", "kampf:zaehler": "Zähler für Parade und Ausweichen" };
const FREI: Record<string, string> = { vorteil: "Vorteil auf", grundwert: "Punkt in", grundwert_minus: "Abzug bei", kampfwert: "Punkt in", kampfkunsttausch: "Getauscht gegen", skilltausch: "Getauscht gegen", grundwertvorteil: "Vorteil auf", punkte: "Probenpunkte für", offen: "Frühere Punkte für", wurf: "Wurf für", wahlpunkte: "zusätzliche Punkte für", zuwachs: "Zuwachs für", bonus: "Sonderzuwachs für", start: "Anfangswurf für" };
export function freiname(was: string, finde: Nachschlagen): string {
  const [vor, ...rest] = was.split(":");
  return `${FREI[vor] ?? vor} ${nameVon(rest.join(":"), finde)}`;
}

function wertsatz(liste: string, w: unknown, finde: Nachschlagen): string {
  if (w === undefined || w === null) return "nichts";
  if (typeof w !== "object") return w === "" ? "leer" : String(w);
  const o = w as Record<string, unknown>;
  if (liste === "grundwerte" || liste === "proben") return `${o.punkte ?? 0}`;
  if (liste === "wahl") return (nameVon(o.vorlage as string, finde) || String(o.name ?? "")) + (o.besonderheit ? " (aus einer Besonderheit)" : o.von_hand ? " (von Hand gegeben)" : "");
  if (liste === "ausgeschaltet") {
    const x = (o.wahl ?? o.faehigkeit ?? o.schutz ?? {}) as Record<string, unknown>;
    return String(x.name || nameVon(x.vorlage as string, finde));
  }
  if (liste === "gegenstaende") return `${(o.name as string) || nameVon(o.vorlage as string, finde)}${o.angelegt ? "" : " (abgelegt)"}`;
  if (liste === "faehigkeiten") return (o.name as string) || nameVon(o.vorlage as string, finde);
  if (liste === "vorraete") return `${o.aktuell ?? 0}`;
  if (liste === "verbraucht") return `${o.anzahl ?? 0}×`;
  if (liste === "beute") return [o.was, ...Object.entries((o.geld ?? {}) as Record<string, number>).map(([m, n]) => `${n} ${nameVon(m, finde)}`)].filter(Boolean).join(", ");
  if (liste === "abweichungen") return `${zielname(o.ziel as string, finde)} ${abweichungssatz(o)}, ${o.grund || "ohne Grund"}${o.ruht ? " (ruht)" : ""}`;
  if (liste === "bausteine") return o.aus ? "ausgeblendet" : (({ kopf: "oben", links: "links", reiter: "in den Reitern", mitte: "darunter", rechts: "rechts" }) as Record<string, string>)[o.ort as string] ?? "am gewohnten Platz";
  if (liste === "begleiter") return (o.name as string) || "ohne Namen";
  if (liste === "seiten") return (o.text as string) || (o.ziel ? "Wikiartikel" : (o.stufen ?? o.zeilen) ? "Inhalt" : "leer");
  if (liste === "schutz") return `${o.name ?? ""}${o.text ? ` (${o.text})` : ""}`;
  if (liste === "pruefliste") return String(o.name ?? "");
  if (liste === "mappen") return (o.titel as string) || "ohne Namen";
  if (liste === "wurfbuch") return `${o.zahl ?? 0} auf 1W${o.wuerfel ?? 0}${o.von_hand ? ", von Hand eingetragen" : ""}`;
  if (liste === "aufstiege") {
    const a = o as unknown as Bogenaufstieg;
    const teile = [...(a.gewaehlt ?? []).map((g) => freiname(g, finde)), ...(a.wuerfe ?? []).map((x) => `${freiname(x.wofuer ?? "", finde)}: ${x.ergebnis}`)];
    return teile.join(", ") || "nichts gewählt";
  }
  return JSON.stringify(w);
}

/** Eine Zeile des Verlaufs: worum es geht, vorher und nachher. */
export function verlaufszeile(a: Bogenaenderung, finde: Nachschlagen): { was: string; alt: string; neu: string } {
  if (!a.ort) return { was: "Charakter angelegt", alt: "", neu: "" };
  const [liste, zeile = ""] = a.ort.split("/");
  const id = zeile.replace(/^=/, "").replace(/%23/g, "#").replace(/%3D/g, "=").replace(/%2F/g, "/").replace(/%25/g, "%");
  const o = (a.neu ?? a.alt ?? {}) as Record<string, unknown>;
  let was = LISTEN[liste] ?? FELDER[liste] ?? liste;
  if (liste === "wahl") was = ARTEN[o.art as string] ?? was;
  else if (liste === "grundwerte" || liste === "proben") was = `${nameVon(id, finde)} (Punkte)`;
  else if (liste === "aufstiege") was = `Level ${o.level ?? 0}`;
  else if (liste === "schutz") was = SCHUTZ.find((s) => s.wert === o.art)?.anzeige ?? was;
  else if (liste === "seiten") was = (o.titel as string) || was;
  else if (liste === "vorraete") was = VORRATNAMEN[id] ?? (id.startsWith("geldfrei:") ? String(o.name ?? "Geld") : nameVon(id.replace(/^geld:/, ""), finde));
  else if (liste === "verbraucht") was = `${finde(id.split("@")[0])?.name ?? "Fähigkeit"} eingesetzt`;
  if (liste === "bild") return { was, alt: a.alt ? "ein Bild" : "keins", neu: a.neu ? "ein anderes Bild" : "keins" };
  const punkte = liste === "grundwerte" || liste === "proben";
  return { was, alt: punkte && a.alt === undefined ? "0" : wertsatz(liste, a.alt, finde), neu: punkte && a.neu === undefined ? "0" : wertsatz(liste, a.neu, finde) };
}

/** „KK 11 · CH 9“: worauf eine Probe würfelt, mit den Kürzeln aus den Regeln. */
export const probenzeile = (werte: [string, number][], eintraege: Regeleintrag[]) =>
  werte.map(([n, w]) => `${eintraege.find((e) => (e.liste === "grundwert" || e.liste === "wert") && e.name === n)?.andere_namen?.[0] ?? n} ${w}`).join(" · ");

/** Klasse und Unterklasse in einem Namen. */
export function klassenname(unterklasse: string | undefined, finde: Nachschlagen): string {
  const u = unterklasse ? finde(unterklasse) : undefined;
  if (!u) return "";
  return [nameVon(u.bezug?.[0], finde), u.name].filter(Boolean).join(" · ");
}

/** Ob ihn jemand beim Bauen wählen kann, wie `ist_waehlbar` im Kern: Eine
    Kampfkunst für ein Volk, das es in den Regeln nicht gibt, gehört niemandem (0.6.4). */
export const istWaehlbar = (e: Regeleintrag) => !e.nicht_waehlbar && !(e.liste === "kampfkunst" && !e.bezug?.length && e.felder?.Volk !== undefined);
/** Einträge zum Aussuchen, in der Folge der Regeln. */
export const zurWahl = (eintraege: Regeleintrag[], liste: string, ausser: string[] = []) => eintraege.filter((e) => e.liste === liste && (istWaehlbar(e) || ausser.includes(e.id)));

/** Wie viele aus welcher Gruppe erlaubt sind und schon gewählt, aus den Regeln
    selbst: `hoechstens_<art>_<gruppe>` und `unterschied_<art>_<a>_<b>` (0.6.4). */
export function gruppensatz(b: Bogen, eintraege: Regeleintrag[], art: string): { satz: string; falsch: boolean } {
  const klein = (t = "") => t.toLocaleLowerCase("de");
  const zahlVon = (id: string) => eintraege.find((e) => e.id === id && e.liste === "zahl")?.formel?.[0]?.faktor;
  const da = (b.wahl ?? []).filter((w) => w.art === art && !w.von_hand).map((w) => eintraege.find((e) => e.id === w.vorlage));
  const anzahl = (g: string) => da.filter((e) => klein(e?.gruppe) === g).length;
  let falsch = false;
  const teile = [...new Set(eintraege.filter((e) => e.liste === art).map((e) => e.gruppe ?? ""))].flatMap((g) => {
    const n = zahlVon(`hoechstens_${art}_${klein(g)}`);
    if (!g || n === undefined) return [];
    falsch ||= anzahl(klein(g)) > Number(n);
    return `${gruppenname(g, (id) => eintraege.find((e) => e.id === id))} ${anzahl(klein(g))} von ${Number(n)}`;
  });
  const gleich = eintraege.filter((e) => e.liste === "zahl" && e.id.startsWith(`unterschied_${art}_`)).map((e) => {
    const [x, y] = e.id.slice(`unterschied_${art}_`.length).split("_");
    const erlaubt = Number(zahlVon(e.id) ?? 0);
    falsch ||= Math.abs(anzahl(x) - anzahl(y)) > erlaubt;
    return erlaubt ? `${x} und ${y} höchstens ${erlaubt} auseinander` : `${x} und ${y} immer gleich viele`;
  });
  return { satz: [teile.join(", "), gleich.join(", ")].filter(Boolean).join("; "), falsch };
}

/** Was Rüstung, Schild oder Waffe bringt, in einer Zeile (0.6.4). */
export function wertzeile(e: Regeleintrag, finde: Nachschlagen): string {
  const plus = (e.wirkungen ?? []).filter((w) => w.art === "plus" && !w.ab_level).map((w) => `${zielname(w.ziel, finde)} ${zahl(w.wert).startsWith("−") ? "" : "+"}${zahl(w.wert)}`);
  const felder = Object.entries(e.felder ?? {}).map(([k, w]) => `${k} ${w}`);
  // Was man damit kann, zuerst.
  const technik = felder.filter((f) => f.startsWith("Kampftechnik"));
  return [...technik, ...plus, ...felder.filter((f) => !technik.includes(f)), ...(plus.length ? [] : [e.text ?? ""])].filter(Boolean).join(" · ");
}

// ---------- Assistent ----------

export const SCHRITTE = [
  { id: "volk", titel: "Volk" },
  { id: "klasse", titel: "Klasse" },
  { id: "herkunft", titel: "Herkunft & Skills" },
  { id: "grundwerte", titel: "Grundwerte" },
  { id: "proben", titel: "Proben" },
  { id: "eigenschaften", titel: "Eigenschaften" },
  { id: "kampfkuenste", titel: "Kampfkünste" },
  { id: "ausruestung", titel: "Ausrüstung" },
  { id: "name", titel: "Name und Bild" },
] as const;
export type Schrittkennung = (typeof SCHRITTE)[number]["id"];

/** Welche freie Wahl in welchem Schritt getroffen wird. */
export const WAHLSCHRITT: Record<string, Schrittkennung> = { skill: "herkunft", grundwert: "eigenschaften", grundwert_minus: "eigenschaften", grundwertvorteil: "grundwerte", kampfwert: "grundwerte", vorteil: "proben", punkte: "proben", geuebt: "ausruestung", kampfkunst: "kampfkuenste", element: "klasse", nebenunterklasse: "klasse" };

/** Wo im Assistenten sich etwas ändern lässt, `null`: dort gar nicht. */
export function schrittZu(stelle: string): Schrittkennung | null {
  const [art, was] = stelle.split(":");
  if (art === "wahl") {
    if (was === "volk") return "volk";
    if (was === "klasse" || was === "unterklasse") return "klasse";
    if (was === "herkunft") return "herkunft";
    if (was === "eigenschaft") return "eigenschaften";
    return WAHLSCHRITT[was] ?? null;
  }
  if (art === "budget") return was === "kaufpunkte" ? "grundwerte" : "proben";
  if (art === "grundwert") return "grundwerte";
  if (art === "wurf" && was === "start") return "eigenschaften";
  if (art === "probe" || (art === "level" && was === "0")) return "proben";
  return art === "gegenstand" ? "ausruestung" : null;
}

const mal = (n: number, eins: string, viele: string) => (n === 1 ? eins : `${n} ${viele}`);
/** Was je Schritt noch offen oder zu viel ist. Das sperrt nichts. */
export function offenes(b: Bogen, r: Rechnung): Record<Schrittkennung, string[]> {
  const aus: Record<Schrittkennung, string[]> = { volk: [], klasse: [], herkunft: [], grundwerte: [], proben: [], eigenschaften: [], kampfkuenste: [], ausruestung: [], name: [] };
  // Ein alter Bogen ist fertig: Woraus seine Zahlen entstanden, weiß niemand mehr (0.6.4).
  if (b.uebernommen?.length) return aus;
  if (!gewaehlt(b, "volk").length) aus.volk.push("Noch kein Volk gewählt");
  if (!gewaehlt(b, "unterklasse").length) aus.klasse.push(gewaehlt(b, "klasse").length ? "Noch keine Unterklasse gewählt" : "Noch keine Klasse gewählt");
  if (!gewaehlt(b, "herkunft").length) aus.herkunft.push("Noch keine Herkunft gewählt");
  for (const x of r.budgets) {
    const rest = x.hat - x.ausgegeben;
    const wo = x.id === "kaufpunkte" ? "grundwerte" : "proben";
    const bei = x.id === "kaufpunkte" ? "" : ` für ${x.name}`;
    if (rest > 0) aus[wo].push(`Noch ${mal(rest, "1 Punkt", "Punkte")}${bei}`);
    else if (rest < 0) aus[wo].push(`${mal(-rest, "1 Punkt", "Punkte")}${bei} zu viel`);
  }
  for (const w of r.wahlen) {
    const rest = w.hat - w.ausgegeben;
    // Tauschen darf man, muss man nicht.
    if (rest < 0 || (rest && !w.id.endsWith("tausch"))) aus[WAHLSCHRITT[w.id] ?? "eigenschaften"].push(`${wahltitel(w.id)}: ${rest > 0 ? `noch ${rest}` : `${-rest} zu viel`}`);
  }
  for (const s of r.startwuerfe) if (s.ergebnis === null) aus.eigenschaften.push(`Anfangswurf für ${s.name} fehlt`);
  if (!ausruestung(b, "waffe")) aus.ausruestung.push("Noch keine Waffe");
  if (!b.name.trim()) aus.name.push("Noch kein Name");
  return aus;
}
export const wahltitel = (id: string) => ({ skill: "Skills", kampfkunst: "Kampfkünste", buff: "Eigener Buff", element: "Eigenes Element", kampfkunsttausch: "Tausch einer Kampfkunst", skilltausch: "Tausch eines Skills", geuebt: "Geübte Waffen", grundwert: "Grundwert nach Wahl", grundwert_minus: "Abzug nach Wahl", grundwertvorteil: "Vorteil auf einen Grundwert", kampfwert: "Kampfwert nach Wahl", vorteil: "Vorteile auf Proben", punkte: "Zusätzliche Punkte", nebenunterklasse: "Zweite Klasse", nebenunterklasse3: "Dritte Klasse", nebenunterklasse4: "Vierte Klasse", kombination1: "Bonus 1 eines Klassenpaars", kombination2: "Bonus 2 eines Klassenpaars" })[id] ?? id;

/** Wie es um einen Schritt des Assistenten steht (0.6.18). */
export type Schrittstand = "unbegonnen" | "offen" | "freiwillig" | "fertig";
export const STANDWORT: Record<Schrittstand, string> = { unbegonnen: "noch nicht begonnen", offen: "offen", freiwillig: "freiwillig", fertig: "fertig" };
/** Ob in einem Schritt schon irgendetwas gewählt, verteilt oder geschrieben ist. */
function begonnen(b: Bogen): Record<Schrittkennung, boolean> {
  const wahl = (...arten: string[]) => arten.some((a) => gewaehlt(b, a).length > 0);
  const frei = (...arten: string[]) => arten.some((a) => freieWahlen(b, `${a}:`).length > 0);
  return {
    volk: wahl("volk"),
    klasse: wahl("klasse", "unterklasse", "nebenunterklasse", "element"),
    herkunft: wahl("herkunft", "skill"),
    grundwerte: !!b.grundwerte?.length || frei("grundwertvorteil", "kampfwert"),
    proben: !!b.proben?.length || frei("vorteil", "punkte", "wahlpunkte"),
    eigenschaften: wahl("eigenschaft") || frei("grundwert", "grundwert_minus") || (b.aufstiege ?? []).some((a) => a.wuerfe?.some((w) => w.ergebnis !== null)),
    kampfkuenste: wahl("kampfkunst") || (b.faehigkeiten ?? []).some((f) => f.art === "kampfkunst"),
    ausruestung: wahl("geuebt") || ["waffe", "ruestung", "schild"].some((a) => ausruestung(b, a)),
    name: !!(b.name.trim() || b.titel?.trim() || b.bild || seitentext(b, "hintergrund").trim()),
  };
}
/** Der Stand jedes Schritts, dazu, wie viel dort zu viel verteilt oder gewählt
    ist (0.6.18). Einen Haken gibt es nur, wo wirklich etwas getan und nichts
    mehr offen ist. `unstimmig`: Schritte, an denen sonst etwas nicht passt. */
export function schrittstaende(b: Bogen, r: Rechnung, unstimmig: Schrittkennung[] = []): Record<Schrittkennung, { stand: Schrittstand; zuviel: number }> {
  const [fehlt, da] = [offenes(b, r), begonnen(b)];
  const alt = !!b.uebernommen?.length;
  // Erst mit Volk und Klasse steht fest, was es überall zu holen gibt.
  const bekannt = da.volk && gewaehlt(b, "unterklasse").length > 0;
  const mehr: Partial<Record<Schrittkennung, number>> = {};
  const zaehle = (s: Schrittkennung, x: { hat: number; ausgegeben: number }) => (mehr[s] = (mehr[s] ?? 0) + Math.max(0, x.ausgegeben - x.hat));
  if (!alt) {
    for (const x of r.budgets) zaehle(x.id === "kaufpunkte" ? "grundwerte" : "proben", x);
    for (const w of r.wahlen) zaehle(WAHLSCHRITT[w.id] ?? "eigenschaften", w);
  }
  const stand = (s: Schrittkennung): Schrittstand => {
    if (alt) return "fertig";
    if (mehr[s] || unstimmig.includes(s)) return "offen";
    if (da[s]) return fehlt[s].length ? "offen" : "fertig";
    return bekannt && !fehlt[s].length ? "freiwillig" : "unbegonnen";
  };
  return Object.fromEntries(SCHRITTE.map(({ id }) => [id, { stand: stand(id), zuviel: mehr[id] ?? 0 }])) as Record<Schrittkennung, { stand: Schrittstand; zuviel: number }>;
}

/** Wie ein Charakter in der Leiste heißt: Ohne Namen stehen dort Volk und
    Klasse, bei der Spielleitung dazu, wem er gehört (0.6.18). */
export function leistenname(k: { name: string; volk: string; klasse?: string; unterklasse: string }, finde: Nachschlagen, besitzer = ""): string {
  if (k.name.trim()) return k.name;
  const als = (id = "") => (id ? wahlwort(id, (x) => nameVon(x, finde)) : "");
  return [als(k.volk), als(k.unterklasse || k.klasse), "Entwurf", besitzer].filter(Boolean).join(" · ");
}

/** Die Werte, die im Assistenten rechts stehen. */
export const kurzwerte = (r: Rechnung, finde: Nachschlagen) =>
  r.werte.filter((w) => w.id === "leben" || w.id === "mana" || finde(w.id)?.liste === "grundwert" || (w.gruppe === "kampfwert" && w.id !== "waffenangriff"));

/** Wie weit die Regeln reichen (0.6.4). */
export const hoechstesLevel = (eintraege: Regeleintrag[]) =>
  Math.max(1, ...eintraege.filter((e) => e.liste === "stufe").flatMap((e) => [Number(/^stufe-(\d+)$/.exec(e.id)?.[1] ?? 0), ...(e.wirkungen ?? []).map((w) => w.ab_level ?? 0)]));

/** Wozu ein Grundwert gut ist, aus den Regeln selbst gelesen. */
export function wozu(id: string, eintraege: Regeleintrag[]): string {
  const werte = eintraege.filter((e) => e.liste === "wert" && !e.id.startsWith("regeneration") && e.formel?.some((g) => g.von === id && !String(g.faktor).startsWith("-"))).map((e) => e.name);
  const proben = eintraege.filter((e) => e.liste === "probe" && e.bezug?.includes(id)).length;
  const teile = [werte.length ? `Zählt für ${werte.join(", ")}` : "", proben ? `${werte.length ? "und wird" : "Wird"} bei ${mal(proben, "einer Probe", "Proben")} gewürfelt` : ""].filter(Boolean);
  return teile.length ? `${teile.join(" ")}.` : "";
}
/** Was nur von selbst kommt, lässt sich nicht aussuchen. */
const vonSelbst = (eintraege: Regeleintrag[]) => new Set(eintraege.flatMap((e) => e.wirkungen ?? []).filter((w) => w.ziel?.startsWith("gibt:")).map((w) => w.ziel!.slice("gibt:".length)));
/** Kampfkünste, die diesem Charakter offenstehen: die allgemeinen und die seines Volkes und seiner Klassen,
    dazu `fremde`, die eine Wahl ausdrücklich zulässt (0.6.21). */
export function waehlbareKampfkuenste(eintraege: Regeleintrag[], b: Bogen, fremde: string[] = []): Regeleintrag[] {
  const [selbst, meine] = [vonSelbst(eintraege), new Set((b.wahl ?? []).map((w) => w.vorlage))];
  return zurWahl(eintraege, "kampfkunst", gewaehlt(b, "kampfkunst")).filter((e) => meine.has(e.id) || fremde.includes(e.id) || (!selbst.has(e.id) && (!e.bezug?.length || e.bezug.some((x) => meine.has(x)))));
}
/** Was noch ein zweites Mal gewählt werden darf (0.6.11): wie oft, und welche Einträge. In den Regeln steht es als `doppelt:<art>`. */
export function doppeltFrei(eintraege: Regeleintrag[], b: Bogen, art: string): { frei: number; darf: (e: Regeleintrag) => boolean } {
  const meine = (b.wahl ?? []).filter((w) => !w.entfallen);
  const erlaubt = meine.flatMap((w) => eintraege.find((e) => e.id === w.vorlage)?.wirkungen ?? []).filter((w) => w.ziel === `doppelt:${art}` && w.art === "plus" && !w.ab_level);
  const gruppen = erlaubt.flatMap((w) => w.nur ?? []).map((g) => g.toLocaleLowerCase("de"));
  const da = meine.filter((w) => w.art === art && w.vorlage).map((w) => w.vorlage!);
  return {
    frei: erlaubt.reduce((s, w) => s + Number(w.wert ?? 0), 0) - (da.length - new Set(da).size),
    darf: (e) => erlaubt.length > 0 && (!gruppen.length || gruppen.includes((e.gruppe ?? "").toLocaleLowerCase("de"))),
  };
}

/** Eigenschaften, die mit dieser Nebenklasse nicht mehr gelten (0.6.11): Beide
    halten denselben Wert fest. Dazu, was die Eigenschaft an freien Wahlen gab. */
export function verdraengt(eintraege: Regeleintrag[], b: Bogen, neben: string): { wahl: Bogenwahl; eintrag: Regeleintrag; gab: { was: string; anzahl: number }[] }[] {
  const fest = (eintraege.find((e) => e.id === neben)?.wirkungen ?? []).filter((w) => w.art === "fest" && w.ab_level_neben != null);
  if (!fest.length) return [];
  return (b.wahl ?? []).filter((w) => w.art === "eigenschaft" && !w.entfallen && !w.von_hand).flatMap((wahl) => {
    const eintrag = eintraege.find((e) => e.id === wahl.vorlage);
    const gleich = eintrag?.wirkungen?.some((y) => y.art === "fest" && fest.some((x) => x.ziel === y.ziel && String(x.wert) === String(y.wert)));
    if (!eintrag || !gleich) return [];
    const gab = (eintrag.wirkungen ?? []).filter((w) => w.art === "plus" && w.ziel?.startsWith("wahl:")).map((w) => ({ was: w.ziel!.slice("wahl:".length), anzahl: Number(w.wert ?? 0) }));
    return [{ wahl, eintrag, gab }];
  });
}

/** Was einem Eintrag noch fehlt, bevor man ihn wählen kann (0.6.11), oder `null`. Eines aus `braucht` genügt. */
export function fehltDafuer(e: Regeleintrag, b: Bogen, r: Rechnung | null | undefined, finde: Nachschlagen): string | null {
  if (!e.braucht?.length || !r) return null;
  const meine = (b.wahl ?? []).map((w) => w.vorlage);
  const woerter: string[] = [];
  for (const x of e.braucht) {
    const [wert, soll] = x.split(">=");
    if (x.startsWith("merkmal:")) {
      if (r.merkmale.some((m) => m.name === x.slice(8))) return null;
      woerter.push(`„${x.slice(8)}“`);
    } else if (x.startsWith("feld:")) {
      const [feld, was] = x.slice(5).split("=");
      if (meine.some((id) => finde(id ?? "")?.felder?.[feld] === was)) return null;
      woerter.push(`${feld} „${was}“`);
    } else if (soll !== undefined) {
      if ((r.werte.find((w) => w.id === wert)?.zahl ?? 0) >= Number(soll)) return null;
      woerter.push(`mindestens ${soll.trim()} ${nameVon(wert, finde)}`);
    } else {
      if (meine.includes(x)) return null;
      woerter.push(`„${nameVon(x, finde)}“`);
    }
  }
  return `Braucht ${woerter.join(" oder ")}.`;
}

/** Gewählte Skills, die bei diesem Ziel je Level seit der Wahl etwas dazugeben (0.6.19). */
export const jeLevelSeitWahl = (b: Bogen | null | undefined, ziel: string, finde: Nachschlagen): string[] =>
  [...new Set(gewaehlt(b ?? ({} as Bogen), "skill"))].flatMap((id) => {
    const e = finde(id);
    return e?.wirkungen?.some((w) => w.ziel === ziel && w.art === "plus" && w.je === "level_seit") ? [e.name] : [];
  });
/** Ob eine Wahl, die nur aus bestimmten Einträgen oder Gruppen geht, diesen zulässt (0.6.19). */
export function erlaubtAus(nur: string[] | undefined, e: Regeleintrag): boolean {
  const klein = (t = "") => t.toLocaleLowerCase("de");
  return !nur?.length || nur.some((n) => n === e.id || (!!e.gruppe && klein(n) === klein(e.gruppe)));
}
/** Schließt etwas Gewähltes diesen Eintrag aus oder er etwas Gewähltes (0.6.19)? Von Hand Gegebenes zählt nicht. */
export function vertraegtSich(b: Bogen, e: Regeleintrag, finde: Nachschlagen): boolean {
  return (b.wahl ?? []).filter((w) => !w.von_hand && !w.entfallen && w.art !== "geuebt" && w.vorlage !== e.id).every((w) => !finde(w.vorlage ?? "")?.schliesst_aus?.includes(e.id) && !e.schliesst_aus?.includes(w.vorlage ?? ""));
}
/** Skills, von denen es manche erst als zweiten oder später gibt. Gewählte bleiben stehen. */
export function waehlbareSkills(eintraege: Regeleintrag[], b: Bogen, level: number): Regeleintrag[] {
  const da = selbstGewaehlt(b, "skill");
  const ab = (e: Regeleintrag) => Number(eintraege.find((z) => z.id === `fruehestens_skill_${(e.gruppe ?? "").toLocaleLowerCase("de")}`)?.formel?.[0]?.faktor ?? 1);
  return zurWahl(eintraege, "skill", da).filter((e) => da.includes(e.id) || ab(e) <= 1 || (level > 0 && da.length + 1 >= ab(e)));
}
/** Warum die Grenze je Art diesen Eintrag gerade nicht zulässt (0.6.21), sonst `null`.
    `frei` sind Einträge, die dafür ihren Platz räumen, etwa beim Tauschen. */
export function grenzeVoll(r: Rechnung | null | undefined, art: string, e: Regeleintrag, frei: (Regeleintrag | undefined)[] = []): string | null {
  const klein = (t = "") => t.toLocaleLowerCase("de");
  const g = r?.grenzen?.find((x) => x.art === art && klein(x.gruppe) === klein(e.gruppe));
  if (!g || g.hat - frei.filter((x) => klein(x?.gruppe) === klein(g.gruppe)).length < g.hoechstens) return null;
  return `${g.gruppe}: ${g.hat} von ${g.hoechstens} gewählt, mehr erlauben die Regeln nicht.`;
}
/** „Beet 1 von 1, Tisch 0 von 2“ (0.6.21). */
export const grenzensatz = (r: Rechnung | null | undefined, art: string) => (r?.grenzen ?? []).filter((g) => g.art === art).map((g) => `${g.gruppe} ${g.hat} von ${g.hoechstens}`).join(", ");
/** Was dieser Charakter jetzt noch aussuchen darf, und nur das (0.6.4). */
export function zurzeitWaehlbar(b: Bogen, r: Rechnung, eintraege: Regeleintrag[]): { titel: string; schritt: Schrittkennung; rest: number; eintraege: Regeleintrag[] }[] {
  const aus: ReturnType<typeof zurzeitWaehlbar> = [];
  const dazu = (titel: string, schritt: Schrittkennung, rest: number, art: string, liste: Regeleintrag[]) => {
    const da = new Set(gewaehlt(b, art));
    const neu = liste.filter((e) => !da.has(e.id));
    if (neu.length) aus.push({ titel, schritt, rest, eintraege: neu });
  };
  const finde = (id: string) => eintraege.find((e) => e.id === id);
  if (!gewaehlt(b, "volk").length) dazu("Volk", "volk", 0, "volk", zurWahl(eintraege, "volk"));
  if (!gewaehlt(b, "unterklasse").length) {
    const k = gewaehlt(b, "klasse")[0];
    if (k) dazu("Unterklasse", "klasse", 0, "unterklasse", zurWahl(eintraege, "unterklasse").filter((e) => e.bezug?.includes(k) && vertraegtSich(b, e, finde)));
    else dazu("Klasse", "klasse", 0, "klasse", zurWahl(eintraege, "klasse"));
  }
  if (!gewaehlt(b, "herkunft").length) dazu("Herkunft", "herkunft", 0, "herkunft", zurWahl(eintraege, "herkunft"));
  const LISTEN: Record<string, () => Regeleintrag[]> = {
    skill: () => waehlbareSkills(eintraege, b, r.level),
    kampfkunst: () => waehlbareKampfkuenste(eintraege, b, r.fremde),
    element: () => eintraege.filter((e) => e.liste === "element"),
    geuebt: () => zurWahl(eintraege, "waffe"),
  };
  for (const w of r.wahlen) if (LISTEN[w.id] && w.hat > w.ausgegeben) dazu(wahltitel(w.id), WAHLSCHRITT[w.id] ?? "herkunft", w.hat - w.ausgegeben, w.id, LISTEN[w.id]().filter((e) => (w.id === "kampfkunst" && w.nur?.length ? !!r.fremde?.includes(e.id) : erlaubtAus(w.nur, e)) && !grenzeVoll(r, w.id, e)));
  return aus;
}
/** Hebt oder senkt ein Eintrag diesen Grundwert? Eine freie Wahl zählt für jeden. */
export function aendertGrundwert(e: Regeleintrag, grundwert: string, wie: "" | "hoch" | "runter"): boolean {
  return (e.wirkungen ?? []).some((w) => {
    if (w.ziel === "wahl:grundwert") return wie !== "runter";
    if (w.ziel === "wahl:grundwert_minus") return wie !== "hoch";
    if (w.ziel !== grundwert || !["plus", "mal", "setzt", "mindestens", "fest"].includes(w.art ?? "")) return false;
    const runter = w.art === "plus" && zahl(w.wert).startsWith("−");
    return !wie || (w.art === "plus" && runter === (wie === "runter"));
  });
}
/** Was ein Volk am Anfang mitbringt, in einer Zeile. */
export function startzeile(e: Regeleintrag, finde: Nachschlagen): string {
  return (e.wirkungen ?? [])
    .filter((w) => w.art === "setzt" && !w.ab_level && w.ziel && !w.ziel.includes(":"))
    .map((w) => `${finde(w.ziel!)?.andere_namen?.[0] ?? nameVon(w.ziel, finde)} ${zahl(w.wert)}`)
    .join(" · ");
}
