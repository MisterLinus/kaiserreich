// Das Postfach der Spielleitung (0.5.3): Feedback, Notizen und Kommentare
// der Spieler als eine Liste mit denselben drei Zuständen. Ein Kommentar ist
// erledigt, sobald über seine neueste Fassung entschieden ist.
import { lesbar } from "./notiztext";
import type { Bogenpost, Feedbackeingang, Feedbackstatus, Kommentarpost, Notizpost, Postfach } from "./kern";

export type Postart = "feedback" | "notiz" | "kommentar" | "bogen";
interface Kopf {
  schluessel: string;
  name: string;
  text: string;
  /** Sekunden seit 1970. */
  zeit: number;
  status: Feedbackstatus;
}
export type Post = Kopf & ({ art: "feedback"; feedback: Feedbackeingang } | { art: "notiz"; notiz: Notizpost } | { art: "kommentar"; kommentar: Kommentarpost } | { art: "bogen"; bogen: Bogenpost });

const kommentarstatus = (k: Kommentarpost): Feedbackstatus => (k.stand !== "wartet" ? "erledigt" : k.gelesen ? "gelesen" : "neu");

/** „Tinka: 2 Stellen passen nicht zu den Regeln“ (0.6.4). */
export function bogensatz(b: Bogenpost): string {
  const n = b.punkte.filter((p) => !p.bewusst && !p.passt).length;
  const was = n ? `${n === 1 ? "Eine Stelle passt" : `${n} Stellen passen`} nicht zu den Regeln` : b.punkte.some((p) => p.passt) ? "alles abgehakt" : "nur bewusste Abweichungen";
  return `${b.charakter || "Ohne Namen"}: ${was}`;
}

/** Alles in einer Liste, das Neueste zuerst. */
export function alsListe(p: Postfach): Post[] {
  const alle: Post[] = [
    ...p.feedback.map((f): Post => ({ art: "feedback", schluessel: `f-${f.id}`, name: f.name, text: f.text, zeit: f.zeit, status: f.status, feedback: f })),
    ...p.notizen.map((n): Post => ({
      art: "notiz",
      schluessel: `n-${n.konto}-${n.bereich}-${n.notiz.id}`,
      name: n.name,
      text: lesbar(n.notiz.text),
      zeit: Date.parse(n.notiz.geaendert) / 1000,
      status: n.status,
      notiz: n,
    })),
    ...p.kommentare.map((k): Post => ({ art: "kommentar", schluessel: `k-${k.id}`, name: k.name, text: k.text, zeit: k.zeit, status: kommentarstatus(k), kommentar: k })),
    ...(p.boegen ?? []).map((b): Post => ({ art: "bogen", schluessel: `b-${b.id}`, name: b.name, text: bogensatz(b), zeit: b.zeit, status: b.status, bogen: b })),
  ];
  return alle.sort((a, b) => b.zeit - a.zeit || a.schluessel.localeCompare(b.schluessel));
}

export const zaehleNeues = (p: Postfach) => alsListe(p).filter((e) => e.status === "neu").length;
