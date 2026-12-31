// „Neu in deiner Kampagne“ (0.6.23): Quests, Dateien und Zusammenfassungen,
// die seit dem letzten Besuch dazukamen. Gerechnet wird nur mit dem, was bei
// diesem Spieler ankommt, Verdecktes ist also nie dabei. Was er schon kennt,
// merkt sich das Gerät, je Konto. Beim ersten Mal gilt alles als gesehen.
import type { Ablagedatei, Kampagnensicht, Questsicht, Sitzungssicht } from "./kern";
import { nameAus } from "./kampagne";
import { QUESTSTAENDE, sitzungsname } from "./sitzungen";

const SPEICHER = "kaiserreich.kampagnenneues";
export type Teil = "quests" | "dateien" | "sitzungen";
export interface Neues {
  /** `quests:<Kennung>` und so weiter. */
  schluessel: string;
  teil: Teil;
  titel: string;
  /** Was daran neu ist. */
  was: string;
  /** Woran man merkt, dass es sich geändert hat. */
  stand: string;
}
type Bekannt = Record<string, string>;
type Sicht = Pick<Kampagnensicht, "id" | "quests" | "ablage" | "sitzungen">;

// Ein ausgebesserter Tippfehler ändert den Stand nicht, ein neuer oder erledigter Schritt schon.
const queststand = (q: Questsicht) => [q.stand || "offen", q.belohnung ? "b" : "", ...q.schritte.map((s) => `${s.id}${s.fertig ? "+" : ""}`).sort()].join("|");
const datei = (d: Pick<Ablagedatei, "id" | "name" | "datei">): Neues => ({ schluessel: `dateien:${d.id}`, teil: "dateien", titel: d.name || "Datei", was: "Neue Datei", stand: d.datei ?? "" });
const sitzung = (s: Sitzungssicht): Neues => ({ schluessel: `sitzungen:${s.id}`, teil: "sitzungen", titel: sitzungsname(s), was: "Neue Zusammenfassung", stand: "da" });

/** Alles, was ein Block nennen könnte. */
export const alles = (k: Sicht): Neues[] => [
  ...(k.quests ?? []).map((q): Neues => ({ schluessel: `quests:${q.id}`, teil: "quests", titel: q.titel || "Ohne Titel", was: `Quest, ${nameAus(QUESTSTAENDE, q.stand)}`, stand: queststand(q) })),
  ...(k.sitzungen ?? []).map(sitzung),
  ...(k.ablage ?? []).map(datei),
];

function lies(): Record<string, Bekannt> {
  try {
    return JSON.parse(localStorage.getItem(SPEICHER) ?? "{}") ?? {};
  } catch {
    return {};
  }
}

class Neuigkeiten {
  /** Je Konto und Kampagne, was schon bekannt ist. */
  #bekannt = $state.raw<Record<string, Bekannt>>(lies());
  /** Wer gerade schaut, auch „Ansehen als …“. Leer: niemand. */
  schauer = $state("");
  #ort = (kampagne: string) => `${this.schauer}/${kampagne}`;

  #merke(kampagne: string, neu: Bekannt) {
    // Ein zweites Fenster kann inzwischen etwas geschrieben haben.
    const da = lies();
    const ort = this.#ort(kampagne);
    this.#bekannt = { ...da, [ort]: { ...(da[ort] ?? this.#bekannt[ort]), ...neu } };
    try {
      localStorage.setItem(SPEICHER, JSON.stringify(this.#bekannt));
    } catch {
      // Ohne Speicher gilt es bis zum Schließen der App.
    }
  }
  /** Beim ersten Mal ist nichts neu, sonst stünde nach dem Update alles da. */
  grundlage(sichten: Sicht[]) {
    if (!this.schauer) return;
    for (const k of sichten) if (!this.#bekannt[this.#ort(k.id)] && !lies()[this.#ort(k.id)]) this.#merke(k.id, Object.fromEntries(alles(k).map((n) => [n.schluessel, n.stand])));
  }
  in(k: Sicht): Neues[] {
    const da = this.#bekannt[this.#ort(k.id)];
    if (!this.schauer || !da) return [];
    return alles(k).filter((n) => da[n.schluessel] !== n.stand).map((n) => (n.teil === "quests" && !(n.schluessel in da) ? { ...n, was: "Neue Quest" } : n));
  }
  gesehen(kampagne: string, was: Neues[]) {
    if (this.schauer && was.length) this.#merke(kampagne, Object.fromEntries(was.map((n) => [n.schluessel, n.stand])));
  }
}
export const neues = new Neuigkeiten();
