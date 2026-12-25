// Wörter und Meldungen zu den Aufträgen an die KI (0.5.0, Schritt 3).
import { hoere, type Kiart, type Kiaktenzeile, type Kiauftragsnachricht, type Kibescheid, type Kifund, type Kigeraet, type Kilaufend, type Kilaufstufe, type Kimitgeschickt, type Kiuebertragung } from "../../lib/kern";
import { artikelseite, kiseite } from "../../lib/wiki.svelte";
import type { Zustand } from "../../lib/zustand.svelte";

export const ARTEN: Record<Kiart, string> = {
  widerspruch: "Widersprüche suchen",
  korrektur: "Stelle neu schreiben",
  bildbeschreibung: "Bilder beschreiben",
  kreativ: "Idee ausarbeiten",
  bauauftrag: "Bauauftrag",
  eigener: "Eigener Auftrag",
};
export const STUFEN: Record<Kilaufstufe, string> = {
  wartet: "Wartet auf einen freien Platz",
  zaehlt: "Der Umfang wird gezählt",
  unterwegs: "Ist bei Claude",
  wartet_auf_anmeldung: "Fertig, wird nach dem Anmelden gespeichert",
  wartet_auf_platte: "Fertig, lässt sich gerade nicht speichern",
};
export const STAENDE: Record<Kiaktenzeile["stand"], string> = {
  begonnen: "Läuft",
  fertig: "Fertig",
  abgebrochen: "Abgebrochen",
  gescheitert: "Gescheitert",
  unterbrochen: "Unterbrochen",
  anderswo: "Auf anderem PC",
};
/** Ein Auftrag ohne Ende, der hier nicht läuft. */
export const unterbrochensatz = (geraet: Kigeraet | null | undefined, hoechstpreis?: boolean) =>
  `${geraet ? "Unterbrochen: Die App ging zu, bevor er fertig war." : "Unterbrochen, oder er läuft noch auf einem anderen Gerät."}${hoechstpreis ? " Vorsichtshalber zählt der Höchstpreis." : ""}`;
export const anderswosatz = (geraet: Kigeraet | null | undefined) =>
  `Läuft auf einem anderen PC${geraet?.name ? `: ${geraet.name}` : ""}. Der Bericht kommt mit dem nächsten Abgleich. Ging die App dort vorher zu, steht das nur auf jenem PC.`;
export const GRUENDE: Record<Kimitgeschickt["grund"], string> = {
  geprueft: "wird geprüft",
  gewaehlt: "von dir gewählt",
  beziehung: "über eine Beziehung",
  verweis: "darauf verweist der Artikel",
  erwaehnung: "erwähnt den Artikel",
  oberartikel: "übergeordnet",
  unterartikel: "untergeordnet",
  name: "wird beim Namen genannt",
};

/** Das Wichtigste zuerst. */
export const RANG: Record<Kifund["stufe"], number> = { widerspruch: 0, unklar: 1, hinweis: 2 };

/** Der Anfang eines eigenen Textes, wie ihn der Kern für die Liste kürzt: nach einem ganzen Wort, wenn es geht. */
export function auszug(text: string, laenge = 60): string {
  const zeichen = [...text.trim().replace(/\s+/g, " ")];
  if (zeichen.length <= laenge) return zeichen.join("");
  const luecke = zeichen.lastIndexOf(" ", laenge);
  return `${zeichen.slice(0, luecke > 0 ? luecke : laenge).join("")} …`;
}
export const dateiname = (pfad: string) => pfad.split("/").at(-1) ?? pfad;
/** So heißt ein Auftrag in einer Liste. Ohne Artikel unterscheidet ihn der Anfang seines Textes. */
/** Ohne Art läuft ein „Blickwinkel“ (0.5.9). */
export const auftragsname = (a: Pick<Kilaufend, "art" | "titel" | "auszug">) => [a.art ? ARTEN[a.art] : "Blickwinkel", a.titel || a.auszug].filter(Boolean).join(": ");

/** „claude-sonnet-5-6“ heißt „Sonnet 5.6“. Unbekanntes bleibt, wie es ist. */
export function modellname(id: string): string {
  const m = /^claude-([a-z]+)-(\d+)-(\d{1,2})(?:-\d+)?$/.exec(id);
  return m ? `${m[1][0].toUpperCase()}${m[1].slice(1)} ${m[2]}.${m[3]}` : id;
}

/** „profil:wiki-lektor“ aus dem Kostenbuch heißt wie das Profil. Gibt es das nicht mehr, bleibt die Kennung. */
export const zweckname = (zweck: string, profile: Record<string, string>) => (zweck.startsWith("profil:") ? (profile[zweck.slice(7)] ?? zweck.slice(7)) : zweck);

/** Sagt über die Artikel nur, was wirklich mit ihnen geschah. */
export function mitgeschickttitel(artikel: Kimitgeschickt[], uebertragen: Kiuebertragung | null): string {
  const [ging, war] = artikel.length === 1 ? ["ging", "war"] : ["gingen", "waren"];
  const was = {
    gesendet: `${ging} mit`,
    gezaehlt: `${ging} nur zum Zählen an Claude`,
    nichts: `${war} vorgesehen`,
    unklar: `${war} vorgesehen und ${ging} vielleicht schon hinaus`,
  }[uebertragen ?? "unklar"];
  return `${artikel.length} Artikel ${was}, davon ${artikel.filter((a) => a.geheim).length || "keiner"} mit Geheimem`;
}

/** Text der KI ohne Verweisziele. Verweise darin öffnen nie etwas. */
export const ohneZiele = (text: string) => text.replace(/\[([^\]]*)\]\([^)\s]*\)/g, "$1");

/** Das sagt die App zu K16, wenn Claude der Anweisung nicht eindeutig folgte. „Bestanden“ sagt sie nie. */
export const K16_SELBST = "bitte lies die Texte selbst, das Urteil fällst du";

export const mehrzahl = (n: number, eins: string, viele: string) => `${n} ${n === 1 ? eins : viele}`;

/** Hört auf die Aufträge. Liefert sofort die Funktion zum Abmelden. */
export function lausche(wenn: (n: Kiauftragsnachricht) => void): () => void {
  let weg = false;
  let ab: (() => void) | undefined;
  (async () => {
    const f = await hoere<Kiauftragsnachricht>("kiauftrag", (n) => !weg && wenn(n.inhalt));
    if (weg) f?.();
    else ab = f;
  })().catch(() => {});
  return () => {
    weg = true;
    ab?.();
  };
}

export const istEnde = (n: Kiauftragsnachricht) => n.stufe === "fertig" || n.stufe === "abgebrochen" || n.stufe === "gescheitert";

/** Wartet auf das Ende eines Auftrags und meldet es, auch wenn der Dialog
    längst zu ist. Vor dem Start aufrufen, sonst geht ein schnelles Ende verloren. */
export function meldeEnde(z: Zustand, bereich: string, titel: () => string): { fuer: (id: string) => void; doch_nicht: () => void } {
  let gesucht: string | null = null;
  const schon = new Map<string, Kiauftragsnachricht>();
  const ab = lausche((n) => {
    if (!istEnde(n) && n.stufe !== "wartet_auf_platte") return;
    schon.set(n.id, n);
    // Sonst holt jeder fremde Auftrag eine alte Meldung zurück.
    if (n.id === gesucht) pruefe();
  });
  function pruefe() {
    const n = gesucht === null ? undefined : schon.get(gesucht);
    if (!n) return;
    const hakt = n.stufe === "wartet_auf_platte";
    if (!hakt) ab();
    // Spielern sagt die App davon nichts.
    if (!z.mitKi) return;
    const zu = titel() ? ` zu „${titel()}“` : "";
    if (hakt) {
      z.melde(`Der Bericht${zu} lässt sich gerade nicht speichern.`, { text: "Ansehen", tu: () => z.oeffneSeite(kiseite(bereich, "auftraege")) }, "fehler");
      return;
    }
    const [text, art] =
      n.stufe === "fertig" ? ([`Der Bericht${zu} ist da.`, "erfolg"] as const) : n.stufe === "abgebrochen" ? ([`Der Auftrag${zu} ist abgebrochen.`, "info"] as const) : ([`Der Auftrag${zu} ist gescheitert.`, "fehler"] as const);
    z.melde(text, { text: n.stufe === "fertig" ? "Bericht öffnen" : "Ansehen", tu: () => z.oeffneSeite(kiseite(bereich, `bericht-${n.id}`)) }, art);
  }
  return {
    fuer(id) {
      gesucht = id;
      pruefe();
    },
    doch_nicht: ab,
  };
}

/** Öffnet einen Artikel, mit Strg in einem neuen Tab, gleich bei `absatz`. */
export function geheZu(z: Zustand, bereich: string, kennung: string, e: MouseEvent, absatz: string | null = null) {
  e.preventDefault();
  const seite = artikelseite(bereich, kennung);
  z.absatzziel = absatz ? { seite, absatz } : null;
  if (e.ctrlKey) z.flaeche.oeffne(seite);
  else z.flaeche.zeige(seite);
}

/** Womit ein Punkt abgelehnt ist. Offenes und Zurückgestelltes steht nicht darin. */
export const WORT: Partial<Record<Kibescheid, string>> = {
  beabsichtigt: "Das ist beabsichtigt",
  falsch_verstanden: "Falsch verstanden",
  aendere_selbst: "Ändere ich selbst",
  nicht_wichtig: "Nicht wichtig",
  entschieden: "Als endgültige Entscheidung gespeichert",
};
