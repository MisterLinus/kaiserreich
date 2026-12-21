// Die Kacheln der Statistik-Seite (Schritt 13): welche es gibt, welche ab
// Werk zu sehen sind und welche nur die Spielleitung bekommt (E-130).

export interface Kachelart {
  id: string;
  name: string;
  /** Werkstatt-Zahlen: Spieler sehen sie nie. */
  nurSpielleitung?: boolean;
  /** Vorerst für niemanden (0.4.1): kommt später überarbeitet wieder. */
  vorerstAus?: boolean;
  /** Breite Kachel: nimmt eine ganze Reihe ein. */
  breit?: boolean;
}

export const KACHELN: Kachelart[] = [
  { id: "kategorien", name: "Artikel je Kategorie", breit: true },
  { id: "woerter", name: "Wörter und längste Artikel" },
  { id: "meistverlinkt", name: "Meistverlinkte Artikel" },
  { id: "verwaist", name: "Verwaiste Artikel", nurSpielleitung: true },
  { id: "zuletzt", name: "Zuletzt geändert" },
  { id: "meistgelesen", name: "Meistgelesen (von dir)" },
  { id: "nutzung", name: "Deine Nutzungszeit" },
  // 0.4.1: Bilder, Verweise und Lebendig/tot nur noch für die Spielleitung;
  // die Zeitdaten kommen später nach eigenen Epochen geordnet wieder.
  { id: "bilder", name: "Bilder", nurSpielleitung: true },
  { id: "lebewesen", name: "Lebendig, tot, unbekannt", nurSpielleitung: true },
  { id: "netz", name: "Verweise", nurSpielleitung: true },
  { id: "zeit", name: "Zeitdaten und Abschnitte der Welt", vorerstAus: true },
  { id: "staende", name: "Bearbeitungsstände", nurSpielleitung: true },
  { id: "geheim", name: "Geheimnisstufen", nurSpielleitung: true },
  { id: "verlauf", name: "Artikelzahl über die Zeit", nurSpielleitung: true, breit: true },
  { id: "wochen", name: "Neu und geändert je Woche", nurSpielleitung: true },
];

/** Ab Werk zu sehen (E-130, Antwort 3). */
export const AB_WERK = ["kategorien", "woerter", "meistverlinkt", "verwaist", "zuletzt"];

const darf = (id: string, spielleitung: boolean) => {
  const k = KACHELN.find((k) => k.id === id);
  return !!k && !k.vorerstAus && (spielleitung || !k.nurSpielleitung);
};

/** Die Kacheln, die zu sehen sind, in ihrer Reihenfolge. Unbekannte Namen
    fallen weg; Werkstatt-Kacheln nur für die Spielleitung. */
export function sichtbareKacheln(gespeichert: string[] | null | undefined, spielleitung: boolean): string[] {
  const liste = gespeichert ?? AB_WERK;
  return liste.filter((id, i) => liste.indexOf(id) === i && darf(id, spielleitung));
}

/** Die Kacheln, die man noch dazuschalten kann. */
export function weitereKacheln(sichtbar: string[], spielleitung: boolean): Kachelart[] {
  return KACHELN.filter((k) => !sichtbar.includes(k.id) && darf(k.id, spielleitung));
}

/** Rückt eine Kachel um eine Stelle vor (-1) oder zurück (+1). */
export function verschiebe(liste: string[], id: string, richtung: -1 | 1): string[] {
  const i = liste.indexOf(id);
  const j = i + richtung;
  if (i < 0 || j < 0 || j >= liste.length) return liste;
  const neu = [...liste];
  [neu[i], neu[j]] = [neu[j], neu[i]];
  return neu;
}

/** Schreibt eine neue Auswahl so, dass Werkstatt-Kacheln, die ein Spieler
    nicht sieht, an ihrer Stelle erhalten bleiben (die Einstellung reist mit
    der persönlichen Cloud und gilt auch in der Spieleransicht). */
export function mitVerborgenen(gespeichert: string[] | null | undefined, neu: string[], spielleitung: boolean): string[] {
  if (spielleitung) return neu;
  const verborgen = (gespeichert ?? AB_WERK).filter((id) => !darf(id, false) && KACHELN.some((k) => k.id === id && !k.vorerstAus));
  return [...neu, ...verborgen.filter((id) => !neu.includes(id))];
}

/** Aus Sekunden wird „3 Std. 12 Min.“. */
export function dauer(sekunden: number): string {
  const minuten = Math.floor(sekunden / 60);
  if (minuten < 1) return sekunden > 0 ? "unter 1 Min." : "0 Min.";
  const stunden = Math.floor(minuten / 60);
  return stunden > 0 ? `${stunden} Std. ${minuten % 60} Min.` : `${minuten} Min.`;
}

const zahlform = new Intl.NumberFormat("de-DE");
export const zahl = (n: number) => zahlform.format(n);

/** Anteil in Prozent, auf eine Stelle. */
export const anteil = (teil: number, ganz: number) => (ganz > 0 ? `${(Math.round((teil * 1000) / ganz) / 10).toLocaleString("de-DE")} %` : "–");
