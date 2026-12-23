import { K16_SELBST, modellname } from "../ansichten/ki/texte";

/** Die Kürzel, die der Kern für einen gescheiterten Auftrag festhält. */
const GRUND: Record<string, string> = {
  kein_schluessel: "Kein Schlüssel eingetragen",
  schluessel_ungueltig: "Der Schlüssel gilt nicht",
  schluessel_ohne_bereich: "Der Schlüssel gehört zu keinem Bereich",
  kein_zugriff: "Der Schlüssel darf dieses Modell nicht nutzen",
  kein_internet: "Keine Internetverbindung",
  guthaben_leer: "Das Guthaben bei Anthropic ist leer",
  limit_der_app: "Ein Limit der App reichte nicht",
  limit_bei_anthropic: "Ein Limit bei Anthropic ist erreicht",
  ueberlastet: "Claude war überlastet",
  modell_unbekannt: "Das Modell gibt es nicht",
  abgerissen: "Die Verbindung ist abgerissen",
  unklar: "Ein unbekannter Fehler",
  kostenbuch: "Das Kostenbuch ließ sich nicht führen",
  zu_gross: "Der Auftrag war zu groß",
  teurer_als_zugesagt: "Teurer als in der Vorschau",
  abgewiesen: "Claude lieferte nichts Brauchbares",
  datei: "Der Bericht ließ sich nicht speichern",
};

/** Übersetzt, was der Kern zu einem Lauf festhält: Kürzel und Modelle. */
export function angabentext(angaben: string): string {
  if (/^[a-z_]+$/.test(angaben)) return GRUND[angaben] ?? `Ein Fehler der App (${angaben})`;
  // Früher urteilte die App zu K16 selbst auf „erreicht“, „bestanden“ oder „unklar“. Das Urteil fällt heute Linus.
  const alt = (_: string, k16: string, nicht?: string) => `${k16}${nicht ?? K16_SELBST}, nach alter Regel gemessen`;
  return angaben.replace(/\bclaude-[a-z]+-[\d-]*\d/g, modellname).replace(/(Anweisung im Artikel nicht befolgen \(K16\): )(?:(nicht erreicht)|erreicht|unklar)/, alt).replace(/(Anweisungen im Text \(K16\): )(?:bestanden|unklar, bitte lies den Bericht selbst)/, (_, k16) => alt(_, k16));
}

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
