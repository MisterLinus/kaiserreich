// Wer beim „Blickwinkel“ (0.5.9) worauf achtet, wie die Urteile heißen und
// wie aus einer Antwort ein Auftrag wird. Die Aufgaben selbst stehen im Kern
// (`kern/src/ki/blickwinkel.rs`).
import type { Kilage, Kistimme, Kiurteil, Kiwunsch } from "../../lib/kern";
import { ohneZiele } from "./texte";

export const ROLLEN: Record<string, string> = {
  "wiki-lektor": "Stimmigkeit",
  "kreativ-lektor": "Text und Wirkung",
  bildarchivar: "Bild und Anschaulichkeit",
  entwicklungsassistent: "Aufbau und Verknüpfung",
};
export const rollenname = (profil: string) => ROLLEN[profil] ?? profil;

/** Das Urteil wählt auch das Bild der Figur. */
export const URTEILE: Record<Kiurteil, { name: string; lage: Kilage }> = {
  traegt: { name: "Trägt", lage: "nichts_gefunden" },
  kleinigkeiten: { name: "Kleinigkeiten", lage: "fertig" },
  bedenken: { name: "Bedenken", lage: "bedenken" },
};

/** Der ausgefüllte Auftrag zu einer Antwort. Er nennt nur, was belegt ist, und
    ohne Beleg die Sätze selbst. Starten muss ihn die Spielleitung wie jeden anderen. */
export function auftragAus(s: Kistimme, artikel: string): Partial<Kiwunsch> {
  const belege = s.belege.map((b) => `- ${b.was} Stelle in „${b.titel}“: „${ohneZiele(b.zitat)}“`);
  const text = [`Aus dem Blickwinkel „${rollenname(s.profil)}“ fiel an diesem Artikel auf:`, ...(belege.length ? belege : [s.saetze.join(" ")]), "", "Prüfe das und schlage Änderungen vor, wo sie nötig sind."];
  return { artikel, art: "eigener", profil: s.profil, text: text.join("\n") };
}
