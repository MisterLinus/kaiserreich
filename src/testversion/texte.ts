/** „22.12.2026, 16:40“ in der Zeit dieses Geräts. */
export function zeitpunkt(iso: string): string {
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? iso : d.toLocaleString("de-DE", { day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit" });
}

/** Bytes in Worten, wie Windows sie rechnet. */
export function groesse(bytes: number): string {
  const stufen: [number, string][] = [
    [1024 ** 3, "GB"],
    [1024 ** 2, "MB"],
    [1024, "KB"],
  ];
  const [teiler, name] = stufen.find(([t]) => bytes >= t) ?? [1, "Byte"];
  return `${(bytes / teiler).toLocaleString("de-DE", { maximumFractionDigits: teiler >= 1024 ** 3 ? 1 : 0 })} ${name}`;
}
