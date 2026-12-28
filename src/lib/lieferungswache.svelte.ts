// Neue Lieferungen eines Kampagnenprojekts (0.6.12): Die App sieht selbst in
// den Ordner „Eingang“. Liegt dort etwas Neues, sagt sie es der Spielleitung
// einmal, wo immer sie gerade ist.
import { hoere, ladeKampagnentexte } from "./kern";

/** Welche Lieferungen noch nicht gemeldet wurden. `gemeldet` wird ergänzt. */
export function neueLieferungen(eingang: readonly { ordner: string; name: string }[] | undefined, gemeldet: Set<string>): string[] {
  const neu = (eingang ?? []).filter((e) => !gemeldet.has(e.ordner));
  neu.forEach((e) => gemeldet.add(e.ordner));
  // Was nicht mehr im Eingang liegt oder abgehakt ist, darf sich später wieder melden.
  for (const o of [...gemeldet]) if (!(eingang ?? []).some((e) => e.ordner === o)) gemeldet.delete(o);
  return neu.map((e) => e.name);
}

export function lieferungssatz(namen: readonly string[]): string {
  if (!namen.length) return "";
  const was = namen.length === 1 ? `Neue Lieferung vom Kampagnenprojekt: „${namen[0]}“.` : `${namen.length} neue Lieferungen vom Kampagnenprojekt: ${namen.map((n) => `„${n}“`).join(", ")}.`;
  return `${was} Ansehen kannst du sie in der Kampagne unter „Für KI“. Übernommen ist noch nichts.`;
}

/** Hört mit, solange die Spielleitung angemeldet ist. Liefert das Abmelden. */
export function wacheUeberLieferungen(melde: (satz: string) => void): () => void {
  const gemeldet = new Set<string>();
  let vorbei = false;
  let ab: (() => void) | undefined;
  const sieh = () =>
    void ladeKampagnentexte().then(
      (s) => {
        const satz = lieferungssatz(neueLieferungen(s?.kampagnen.length ? s.eingang : [], gemeldet));
        if (satz && !vorbei) melde(satz);
      },
      () => {},
    );
  sieh();
  Promise.resolve(hoere("kampagnentexte", sieh)).then((f) => (vorbei ? f?.() : (ab = f)), () => {});
  return () => ((vorbei = true), ab?.());
}
