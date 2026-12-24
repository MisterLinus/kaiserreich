/**
 * Ruft `tun`, sobald die Fläche zu sehen ist. In einem verdeckten Tab, etwa
 * nach dem Neustart, hat sie noch keine Größe: Ein Baum würde sonst nach
 * Ersatzmaßen eingepasst und stünde beim Aufdecken falsch da.
 */
export function sobaldSichtbar(f: HTMLElement | null, tun: () => void): void {
  if (!f || typeof ResizeObserver === "undefined" || f.getBoundingClientRect().width > 0) return tun();
  const b = new ResizeObserver(() => {
    if (f.isConnected && f.getBoundingClientRect().width === 0) return;
    b.disconnect();
    if (f.isConnected) tun();
  });
  b.observe(f);
}
