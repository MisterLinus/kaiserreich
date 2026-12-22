// Was die Testansicht zeigt (E-043): neue Ideen an erfundenen Beispieldaten.
// Kein Versuch liest oder ändert etwas im echten Wiki.
import type { Historikansicht, Historikbalken, Historikmarke, Versuch } from "./kern";

export interface Versuchsplan {
  id: string;
  titel: string;
  frage: string;
  fassungen: { id: string; name: string; text: string }[];
}

export const VERSUCHE: Versuchsplan[] = [
  {
    id: "namen-kurzer-balken",
    titel: "Namen kurzer Balken",
    frage: "Welche Fassung liest sich besser, wenn viele kurze Balken dicht nebeneinander liegen?",
    fassungen: [
      { id: "versetzt", name: "Versetzt übereinander", text: "Jeder Name steht mittig über seinem Balken. Wo es eng wird, rückt er eine Stufe höher." },
      { id: "linie", name: "Mit feiner Linie", text: "Jeder Name steht als Fähnchen an einer Linie, die zu seinem Balken führt. Keine Linie kreuzt einen Namen." },
    ],
  },
];

export const ENTSCHEIDUNGEN: { wert: NonNullable<Versuch["entscheidung"]>; name: string }[] = [
  { wert: "uebernehmen", name: "Übernehmen" },
  { wert: "ueberarbeiten", name: "Überarbeiten" },
  { wert: "zurueckstellen", name: "Zurückstellen" },
  { wert: "verwerfen", name: "Verwerfen" },
];

/** Alles zu einem Versuch als Text, zum Weitergeben an Claude. */
export function versuchAlsText(plan: Versuchsplan, v: Versuch): string {
  const fassung = plan.fassungen.find((f) => f.id === v.fassung) ?? plan.fassungen[0];
  const urteil = ENTSCHEIDUNGEN.find((x) => x.wert === v.entscheidung)?.name ?? "noch keine";
  return [`Versuch: ${plan.titel}`, `Frage: ${plan.frage}`, `Angesehene Fassung: ${fassung.name}`, `Entscheidung: ${urteil}`, `Beobachtung: ${v.beobachtung?.trim() || "keine"}`].join("\n");
}

const JAHR = 365;
const HERRSCHER = [
  "Adalar I.", "Brunhild die Kühne", "Cedrik", "Dagmar von Beispielstein", "Edwin der Kurze", "Frieda", "Gerold II.", "Hedda die Schweigsame", "Isbrand", "Jorun",
  "Konrad der Beispielhafte", "Liutgard", "Meinhard I.", "Notburga", "Ortwin vom Musterwald", "Perchta", "Ragin", "Sieglind die Ältere", "Tankred", "Ulfrun",
];

/** Ein erfundener Historikbaum mit 20 kurzen Balken nebeneinander, dazu lange und Zeichen. */
export function beispielbaum(): Historikansicht {
  const marke = (kennung: string, titel: string, art: Historikmarke["art"], jahr: number, bis: number | null = null): Historikmarke => ({
    kennung, titel, art, tag: jahr * JAHR, bis: bis === null ? null : bis * JAHR, text: `Jahr ${jahr}`, bild: null, bildmitte: null,
  });
  const balken = (id: string, titel: string, reihe: number, von: number, bis: number, marken: Historikmarke[] = []): Historikbalken => ({
    id, titel, reihe, marken, von: von * JAHR, bis: bis * JAHR - 1, ebene: 0, unter: null, artikel: null, farbe: null, offen: false, zeit_text: `Jahr ${von} bis ${bis}`,
    artikel_von: null, artikel_bis: null, eintraege: [], fehlt: false, nur_spielleitung: false,
  });
  const dauern = [6, 3, 9, 4, 1, 7, 5, 2, 8, 4, 6, 3, 5, 2, 7, 4, 3, 6, 2, 5];
  let jahr = 1000;
  const herrscher = HERRSCHER.map((name, i) => {
    const von = jahr;
    jahr += dauern[i];
    const marken = i === 5 ? [marke("m1", "Schlacht am Musterhügel", "krieg", von, von + 6)] : i === 12 ? [marke("m2", "Krönung", "ereignis", von + 1)] : [];
    return balken(`h${i}`, name, 1, von, jahr, marken);
  });
  const zeilen = [
    balken("reich", "Reich der Beispiele", 0, 900, 1140, [marke("m3", "Gründung", "ereignis", 900)]),
    ...herrscher,
    balken("bund", "Bund der Mustermänner", 2, 960, 1060),
    balken("fehde", "Kurze Fehde", 2, 1075, 1077),
  ];
  return {
    kennung: "beispiel", titel: "Herrscher der Beispielwelt", roh: {}, kalender: null, jahreslaenge: JAHR, zeilen, gegenwart: null,
    von: 880 * JAHR, bis: 1160 * JAHR, anfang_text: null, ende_text: null,
    jahre: Array.from({ length: 281 }, (_, i) => ({ tag: (880 + i) * JAHR, jahr: 880 + i, text: String(880 + i) })),
  };
}
