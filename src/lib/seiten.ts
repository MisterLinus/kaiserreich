// Verzeichnis der Seiten, die in einem Tab stehen können. Eine Seite hat
// einen kurzen Namen wie "start" oder "bereich:<Kennung>". Mit dem Wiki
// kommen Namen wie "artikel:<Bereich>:<Kennung>" dazu (siehe wiki.svelte.ts).
import { ausSeite } from "./teilen";
import type { Arbeitsbereich } from "./kern";
import { bogennamen, kampagnennamen, notiznamen, spielernamen } from "./bogennamen.svelte";
import { artikeltitel, kategoriename, leseeckenseite, leseWikiseite, praesentationenseite, praesentationsnamen, profilnamen, raetselseite, SPIELE, spieleseite, statistikseite, suchseite } from "./wiki.svelte";

export const START = "start";
export const EINSTELLUNGEN = "einstellungen";
export const GESICHERTES = "gesichertes";
export const PAPIERKORB = "papierkorb";
export const GROSSE_LESEECKE = "lese-ecke";
/** Schritt 12g: das Feedback der Spieler, nur für die Spielleitung. */
export const FEEDBACK = "feedback";
/** 0.6.0: die Schritte für eine neue Version, nur für die Spielleitung. */
export const UPDATE = "update";
/** 0.6.29: was in jeder Version neu war, auch für Spieler. */
export const PATCHNOTES = "patchnotes";
/** 0.4.5: neue Ideen an Beispieldaten ausprobieren, nur für die Spielleitung. */
export const TESTANSICHT = "testansicht";

/** 0.6.1: der Arbeitsbereich „Pen & Paper“. */
export const REGELWERK = "regelwerk";
export const REGELPROBE = "regelwerk-probe";
export const REGELVERWALTUNG = "regelwerk-aendern";
/** 0.6.16: Charaktere, Völker und Klassen nebeneinander, nur für die Spielleitung. */
export const VERGLEICH = "regelwerk-vergleich";
/** 0.6.2: alle Charaktere, ein Bogen und der Assistent dazu. */
export const CHARAKTERE = "charaktere";
/** 0.6.6: was nach dem Einlesen alter Bögen noch zu klären ist. */
export const ABARBEITUNG = "abarbeitungsliste";
export const bogenseite = (id: string) => `bogen:${id}`;
export const assistentseite = (id: string, schritt = "") => `bogenassistent:${id}${schritt ? `:${schritt}` : ""}`;
export function leseBogenseite(seite: string): { art: "bogen" | "assistent"; id: string; schritt: string } | null {
  const [art, id, schritt = ""] = seite.split(":");
  return id && (art === "bogen" || art === "bogenassistent") ? { art: art === "bogen" ? "bogen" : "assistent", id, schritt } : null;
}
/** 0.6.19: eine Notiz aus den Ordnern eines Charakters. */
export const notizseite = (bogen: string, notiz: string) => `notiz:${bogen}:${notiz}`;
/** 0.6.8: alle Kampagnen und eine davon. */
export const KAMPAGNEN = "kampagnen";
export const kampagnenseite = (id: string) => `kampagne:${id}`;
export const leseKampagnenseite = (seite: string): string | null => (seite.startsWith("kampagne:") ? seite.slice("kampagne:".length) || null : null);
/** 0.6.9: die schmale Ansicht für den Spieltisch und ein Blog (`mein` ist der eigene). */
export const tischseite = (kampagne: string, sitzung: string) => `sitzung:${kampagne}:${sitzung}`;
export const blogseite = (kampagne: string, blog: string) => `blog:${kampagne}:${blog}`;
const zuZweit = (art: string, seite: string) => {
  const [a, kampagne, id] = seite.split(":");
  return a === art && kampagne && id ? { kampagne, id } : null;
};
export const leseTischseite = (seite: string) => zuZweit("sitzung", seite);
export const leseBlogseite = (seite: string) => zuZweit("blog", seite);
export function leseNotizseite(seite: string): { bogen: string; notiz: string } | null {
  const [art, bogen, notiz] = seite.split(":");
  return art === "notiz" && bogen && notiz ? { bogen, notiz } : null;
}
/** 0.6.13: alle Spieler, ihr Profil, ihr Friedhof, eine feste Fassung und die Akten der Spielleitung. */
export const SPIELER = "spieler";
export const AKTEN = "akten";
/** 0.6.22: wann am Tisch gespielt wird. Nicht der Kalender der Spielwelt. */
export const SPIELTERMINE = "spieltermine";
export const profilseite = (konto: string) => `profil:${konto}`;
export const friedhofseite = (konto: string) => `friedhof:${konto}`;
/** 0.6.17: die Gedenkseite eines besonderen Grabs. */
export const gedenkseite = (konto: string, grab: string) => `gedenken:${konto}:${grab}`;
export const festseite = (bogen: string, fassung: string, datei = "") => `fest:${bogen}:${fassung}:${datei}`;
export function leseWeltseite(seite: string): { art: "profil" | "friedhof" | "gedenken" | "fest"; id: string; fassung: string; datei: string } | null {
  const [art, id = "", fassung = "", datei = ""] = seite.split(":");
  return (art === "profil" || art === "friedhof" || (art === "gedenken" && fassung)) && id ? { art, id, fassung, datei } : art === "fest" && (fassung || datei) ? { art, id, fassung, datei } : null;
}
/** 0.6.4: was ein Spieler von den Regeln sieht. */
export const SPIELERREGELN = "spielregeln";
/** Nur für die Spielleitung. */
export const istRegelseite = (seite: string) => seite === REGELPROBE || seite === VERGLEICH || seite === REGELVERWALTUNG || seite === AKTEN;
export const istPenPaper = (seite: string) => seite === SPIELERREGELN || seite === REGELWERK || seite === REGELPROBE || seite === VERGLEICH || seite === REGELVERWALTUNG || seite === CHARAKTERE || seite === ABARBEITUNG || seite === SPIELER || seite === SPIELTERMINE || seite === AKTEN || leseWeltseite(seite) !== null || seite === KAMPAGNEN || leseTischseite(seite) !== null || leseBlogseite(seite) !== null || leseKampagnenseite(seite) !== null || leseNotizseite(seite) !== null || leseBogenseite(seite) !== null;

export const bereichsseite = (bereich: Arbeitsbereich): string | null => (bereich.id ? `bereich:${bereich.id}` : null);

/** Findet den Arbeitsbereich, den eine Seite zeigt. */
export function bereichVon(seite: string, bereiche: Arbeitsbereich[]): Arbeitsbereich | null {
  if (!seite.startsWith("bereich:")) return null;
  return bereiche.find((b) => b.id === seite.slice("bereich:".length)) ?? null;
}

/** Die Unterseiten der KI (0.5.0). Leer ist die Übersicht. */
const KISEITEN: Record<string, string> = { "": "KI-Übersicht", posteingang: "KI-Posteingang", entscheidungen: "KI-Entscheidungen", verlauf: "KI-Verlauf", bildangaben: "KI-Bildangaben" };

/** Überschrift einer Seite, wie sie im Tab und in der Fensterleiste steht. */
export function seitentitel(seite: string, bereiche: Arbeitsbereich[], mitKi = true): string {
  if (seite === START) return "Übersicht";
  if (seite === EINSTELLUNGEN) return "Einstellungen";
  if (seite === GESICHERTES) return "Gesichertes";
  if (seite === PAPIERKORB) return "Papierkorb";
  if (seite === GROSSE_LESEECKE) return "Große Lese-Ecke";
  if (seite === FEEDBACK) return "Postfach";
  if (seite === UPDATE) return "Update";
  if (seite === PATCHNOTES) return "Patch-Notes";
  if (seite === TESTANSICHT) return "Testansicht";
  if (seite === SPIELERREGELN) return "Meine Regeln";
  if (seite === REGELWERK) return "Regelbuch";
  if (seite === REGELPROBE) return "Rechenprobe";
  if (seite === VERGLEICH) return "Vergleichen";
  if (seite === REGELVERWALTUNG) return "Regeln ändern";
  if (seite === CHARAKTERE) return "Charaktere";
  if (seite === ABARBEITUNG) return "Abarbeitungsliste";
  if (seite === KAMPAGNEN) return "Kampagnen";
  if (seite === SPIELER) return "Spieler";
  if (seite === AKTEN) return "Akten";
  if (seite === SPIELTERMINE) return "Spieltermine";
  const ws = leseWeltseite(seite);
  if (ws) return ws.art === "fest" ? "Fester Bogen" : ws.art === "gedenken" ? "Gedenken" : `${ws.art === "profil" ? "Profil" : "Friedhof"}${spielernamen[ws.id] ? `: ${spielernamen[ws.id]}` : ""}`;
  const k = leseKampagnenseite(seite);
  if (k) return kampagnennamen[k] || "Kampagne";
  const t = leseTischseite(seite);
  if (t) return `Spielleiterschirm: ${kampagnennamen[t.kampagne] || "Sitzung"}`;
  const blog = leseBlogseite(seite);
  if (blog) return `Blog: ${kampagnennamen[blog.kampagne] || "Kampagne"}`;
  if (leseNotizseite(seite)) return notiznamen[seite] ?? "Notiz";
  const b = leseBogenseite(seite);
  // Solange der Name nicht geladen ist, steht nur „Charakter“ da.
  if (b) return b.art === "bogen" ? (bogennamen[b.id] ?? "Charakter") || "Charakter ohne Namen" : `Assistent: ${bogennamen[b.id] || "neuer Charakter"}`;
  if (seite.startsWith("bereich:")) return bereichVon(seite, bereiche)?.name ?? "Unbekannter Arbeitsbereich";
  const w = leseWikiseite(seite);
  if (w?.art === "artikel") return artikeltitel[seite] ?? "Artikel";
  if (w?.art === "bearbeiten") return `Bearbeiten: ${artikeltitel[`artikel:${w.bereich}:${w.kennung}`] ?? "Artikel"}`;
  if (w?.art === "kategorie") return w.unter ?? kategoriename(w.bereich, w.kategorie);
  if (w?.art === "wikieinstellungen") return "Wiki-Einstellungen";
  if (w?.art === "aufbau") return "Kategorien und Felder";
  if (w?.art === "verlinkung") return "Verlinkung";
  if (w?.art === "listen") return "Listen";
  if (w?.art === "stammbaum") return `Stammbaum: ${artikeltitel[`artikel:${w.bereich}:${w.kennung}`] ?? "…"}`;
  if (w?.art === "historik") return `Historikbaum: ${artikeltitel[`artikel:${w.bereich}:${w.kennung}`] ?? "…"}`;
  if (w?.art === "kalender") return `Kalender bearbeiten: ${artikeltitel[`artikel:${w.bereich}:${w.kennung}`] ?? "…"}`;
  if (w?.art === "kalenderansicht") return `Kalender: ${artikeltitel[`artikel:${w.bereich}:${w.kennung}`] ?? "…"}`;
  if (w?.art === "leseecke") return w.ordner && !w.ordner.startsWith(":") ? w.ordner : (ausSeite(w.ordner) ?? "Lese-Ecke");
  if (w?.art === "statistik") return "Statistiken";
  if (w?.art === "raetsel") return "Kaiserle";
  if (w?.art === "spiele") return w.spiel ? SPIELE[w.spiel] : "Spiele";
  if (w?.art === "praesentationen") return "Präsentationen";
  if (w?.art === "praesentation") return praesentationsnamen[w.kennung] ?? "Präsentation";
  if (w?.art === "sprecher") return `Sprecheransicht: ${praesentationsnamen[w.kennung] ?? "Präsentation"}`;
  if (w?.art === "bildausschnitt") return "Bildausschnitte";
  if (w?.art === "doppel") return "Doppeltes aufräumen";
  if (w?.art === "kankaabgleich") return "Kanka-Abgleich";
  // Wer die KI nicht hat, liest auch in einem gemerkten Tab nichts von ihr.
  if (w?.art === "ki" && !mitKi) return "Unbekannte Seite";
  if (w?.art === "ki" && w.unter?.startsWith("profil-")) {
    const name = profilnamen[w.unter.slice("profil-".length)];
    return name ? `KI-Profil: ${name}` : "KI-Profil";
  }
  if (w?.art === "ki") return w.unter?.startsWith("bericht-") ? "KI-Bericht" : (KISEITEN[w.unter ?? ""] ?? "KI-Aufträge");
  if (w?.art === "suche") return w.text ? `Suche: ${w.text}` : "Suche";
  return "Unbekannte Seite";
}

/** Platzhalter für die Liste der Stammbäume einer Welt. Wo sie liegt, hängt
    davon ab, unter welcher Kategorie die Unter-Kategorie „Stammbäume“ steht;
    das klärt erst das Öffnen (siehe Zustand.fuehreAus). */
export const stammbaeumeziel = (bereich: string) => `stammbaeume:${bereich}`;
/** Ebenso für die Historikbäume einer Welt; fehlt die Unter-Kategorie, legt die Spielleitung sie an. */
export const historikziel = (bereich: string) => `historikbaeume:${bereich}`;

/** Alle Seiten, die man derzeit direkt ansteuern kann. Die zur KI fehlt mit
    Absicht: Sonst stünde sie Spielern in den Tastenkürzeln offen. */
export function alleSeiten(bereiche: Arbeitsbereich[]): { seite: string; titel: string }[] {
  return [
    { seite: START, titel: "Übersicht" },
    { seite: EINSTELLUNGEN, titel: "Einstellungen" },
    { seite: PATCHNOTES, titel: "Patch-Notes" },
    { seite: GESICHERTES, titel: "Gesichertes" },
    { seite: PAPIERKORB, titel: "Papierkorb" },
    { seite: GROSSE_LESEECKE, titel: "Große Lese-Ecke" },
    ...bereiche.flatMap((b) => {
      const seite = bereichsseite(b);
      if (!seite) return [];
      if (b.art !== "welt" || !b.id) return [{ seite, titel: b.name }];
      // In Welten kommen die Seiten dazu, die man oft braucht.
      return [
        { seite, titel: `Dashboard ${b.name}` },
        { seite: suchseite(b.id), titel: `Suche ${b.name}` },
        { seite: leseeckenseite(b.id), titel: `Lese-Ecke ${b.name}` },
        { seite: praesentationenseite(b.id), titel: `Präsentationen ${b.name}` },
        { seite: statistikseite(b.id), titel: `Statistiken ${b.name}` },
        ...(b.einstellungen?.wiki?.raetsel === false ? [] : [{ seite: spieleseite(b.id), titel: `Spiele ${b.name}` }, { seite: raetselseite(b.id), titel: `Kaiserle ${b.name}` }]),
        { seite: stammbaeumeziel(b.id), titel: `Stammbäume ${b.name}` },
        { seite: historikziel(b.id), titel: `Historikbäume ${b.name}` },
      ];
    }),
  ];
}
