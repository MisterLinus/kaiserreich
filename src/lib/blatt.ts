// Zeichnen auf einem Blatt (0.6.17). Alle Orte zählen in Zehntausendsteln der
// Blattbreite, auch nach unten: So passt ein Strich in jeder Vergrößerung.
import type { Blattnotiz } from "./kern";

export interface Strich {
  farbe: string;
  dicke: number;
  punkte: [number, number][];
}
/** Die Farben heißen nach dem, was man sieht; ihre Werte stehen im Design. */
export const FARBEN = ["schwarz", "rot", "blau", "gruen"] as const;
export const FARBNAMEN: Record<string, string> = { schwarz: "Schwarz", rot: "Rot", blau: "Blau", gruen: "Grün" };
export const TINTE: Record<string, string> = { schwarz: "var(--tinte-schwarz)", rot: "var(--tinte-rot)", blau: "var(--tinte-blau)", gruen: "var(--tinte-gruen)" };
export const farbe = (f: string | undefined) => ((FARBEN as readonly string[]).includes(f ?? "") ? f! : "schwarz");
/** Eine Notiz nimmt so viele Zeichen auf, danach beginnt die nächste. */
export const NOTIZ_VOLL = 60_000;

export const alsZeile = (s: Strich) => `${s.farbe} ${s.dicke} ${s.punkte.map((p) => p.join(",")).join(" ")}`;
export function leseStriche(text: string | undefined): Strich[] {
  return (text ?? "").split("\n").flatMap((zeile) => {
    const [f, d, ...rest] = zeile.trim().split(" ");
    const punkte = rest.map((p) => p.split(",").map(Number) as [number, number]).filter((p) => p.length === 2 && p.every(Number.isFinite));
    return punkte.length ? [{ farbe: farbe(f), dicke: Math.min(400, Math.max(5, Number(d) || 20)), punkte }] : [];
  });
}
export const alsText = (l: Strich[]) => l.map(alsZeile).join("\n");

/** Der Weg für ein `<path>`: weich durch die Mitten der Punkte. */
export function weg(p: [number, number][]): string {
  if (p.length < 3) return `M${p[0].join(" ")}L${(p[1] ?? [p[0][0] + 1, p[0][1]]).join(" ")}`;
  let d = `M${p[0].join(" ")}`;
  for (let i = 1; i < p.length - 1; i++) d += `Q${p[i].join(" ")} ${(p[i][0] + p[i + 1][0]) / 2} ${(p[i][1] + p[i + 1][1]) / 2}`;
  return `${d}L${p[p.length - 1].join(" ")}`;
}

/** Wie weit ein Ort von einem Strich entfernt ist. */
export function abstand(s: Strich, x: number, y: number): number {
  let best = Infinity;
  s.punkte.forEach(([bx, by], i) => {
    const [ax, ay] = s.punkte[i - 1] ?? [bx, by];
    const [dx, dy] = [bx - ax, by - ay];
    const t = dx || dy ? Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy))) : 0;
    best = Math.min(best, Math.hypot(x - ax - t * dx, y - ay - t * dy));
  });
  return best;
}

/** Nimmt jeden Strich weg, den der Radierer an dieser Stelle berührt. Liefert nur, was sich änderte. */
export function radiere(notizen: Blattnotiz[], x: number, y: number, weite = 90): Blattnotiz[] {
  return notizen.flatMap((n) => {
    const alle = leseStriche(n.striche);
    const rest = alle.filter((s) => abstand(s, x, y) > weite + s.dicke / 2);
    return rest.length < alle.length ? [{ ...n, striche: alsText(rest) }] : [];
  });
}
