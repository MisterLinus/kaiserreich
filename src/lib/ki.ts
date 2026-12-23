// Beträge der KI. Der Kern rechnet in Milliardstel Dollar.
const DOLLAR = 1_000_000_000;

/** „0,0042 $“ oder „12,50 $“, kleine Beträge genauer. Wird aufgerundet, bei
    `ab` abgerundet, damit weder Kosten noch Freies schöner aussehen als sie sind. */
export function inDollar(betrag: number, ab = false): string {
  const stellen = betrag !== 0 && betrag < DOLLAR / 10 ? 4 : 2;
  const teile = 10 ** stellen;
  const gerundet = (ab ? Math.floor : Math.ceil)((betrag / DOLLAR) * teile - (ab ? -1e-6 : 1e-6)) / teile;
  return `${Math.max(0, gerundet).toLocaleString("de-DE", { minimumFractionDigits: stellen, maximumFractionDigits: stellen })}\u00a0$`;
}

/** „0,01“, „5“ oder „5 $“. Alles andere ergibt null. */
export function ausDollar(text: string): number | null {
  const t = text.trim().replace(/\s*\$$/, "").replace(",", ".");
  return /^\d{1,4}(\.\d{1,4})?$/.test(t) ? Math.round(Number(t) * DOLLAR) : null;
}
