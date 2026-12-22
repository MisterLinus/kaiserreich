// Verzeichnis der Seiten, die in einem Tab stehen können. Eine Seite hat
// einen kurzen Namen wie "start" oder "bereich:<Kennung>". Mit dem Wiki
// kommen Namen wie "artikel:<Bereich>:<Kennung>" dazu (siehe wiki.svelte.ts).
import type { Arbeitsbereich } from "./kern";
import { artikeltitel, kategoriename, leseeckenseite, leseWikiseite, praesentationenseite, praesentationsnamen, raetselseite, statistikseite, suchseite } from "./wiki.svelte";

export const START = "start";
export const EINSTELLUNGEN = "einstellungen";
export const GESICHERTES = "gesichertes";
export const PAPIERKORB = "papierkorb";
export const GROSSE_LESEECKE = "lese-ecke";
/** Schritt 12g: das Feedback der Spieler, nur für die Spielleitung. */
export const FEEDBACK = "feedback";
/** 0.4.5: neue Ideen an Beispieldaten ausprobieren, nur für die Spielleitung. */
export const TESTANSICHT = "testansicht";

export const bereichsseite = (bereich: Arbeitsbereich): string | null => (bereich.id ? `bereich:${bereich.id}` : null);

/** Findet den Arbeitsbereich, den eine Seite zeigt. */
export function bereichVon(seite: string, bereiche: Arbeitsbereich[]): Arbeitsbereich | null {
  if (!seite.startsWith("bereich:")) return null;
  return bereiche.find((b) => b.id === seite.slice("bereich:".length)) ?? null;
}

/** Überschrift einer Seite, wie sie im Tab und in der Fensterleiste steht. */
export function seitentitel(seite: string, bereiche: Arbeitsbereich[]): string {
  if (seite === START) return "Übersicht";
  if (seite === EINSTELLUNGEN) return "Einstellungen";
  if (seite === GESICHERTES) return "Gesichertes";
  if (seite === PAPIERKORB) return "Papierkorb";
  if (seite === GROSSE_LESEECKE) return "Große Lese-Ecke";
  if (seite === FEEDBACK) return "Feedback";
  if (seite === TESTANSICHT) return "Testansicht";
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
  if (w?.art === "leseecke") return "Lese-Ecke";
  if (w?.art === "statistik") return "Statistiken";
  if (w?.art === "raetsel") return "Kaiserreich-dle";
  if (w?.art === "praesentationen") return "Präsentationen";
  if (w?.art === "praesentation") return praesentationsnamen[w.kennung] ?? "Präsentation";
  if (w?.art === "sprecher") return `Sprecheransicht: ${praesentationsnamen[w.kennung] ?? "Präsentation"}`;
  if (w?.art === "bildausschnitt") return "Bildausschnitte";
  if (w?.art === "doppel") return "Doppeltes aufräumen";
  if (w?.art === "kankaabgleich") return "Kanka-Abgleich";
  if (w?.art === "suche") return w.text ? `Suche: ${w.text}` : "Suche";
  return "Unbekannte Seite";
}

/** Platzhalter für die Liste der Stammbäume einer Welt. Wo sie liegt, hängt
    davon ab, unter welcher Kategorie die Unter-Kategorie „Stammbäume“ steht;
    das klärt erst das Öffnen (siehe Zustand.fuehreAus). */
export const stammbaeumeziel = (bereich: string) => `stammbaeume:${bereich}`;
/** Ebenso für die Historikbäume einer Welt; fehlt die Unter-Kategorie, legt die Spielleitung sie an. */
export const historikziel = (bereich: string) => `historikbaeume:${bereich}`;

/** Alle Seiten, die man derzeit direkt ansteuern kann. */
export function alleSeiten(bereiche: Arbeitsbereich[]): { seite: string; titel: string }[] {
  return [
    { seite: START, titel: "Übersicht" },
    { seite: EINSTELLUNGEN, titel: "Einstellungen" },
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
        ...(b.einstellungen?.wiki?.raetsel === false ? [] : [{ seite: raetselseite(b.id), titel: `Kaiserreich-dle ${b.name}` }]),
        { seite: stammbaeumeziel(b.id), titel: `Stammbäume ${b.name}` },
        { seite: historikziel(b.id), titel: `Historikbäume ${b.name}` },
      ];
    }),
  ];
}
