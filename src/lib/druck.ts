// Ein Bogen als PDF (0.6.26). Die Oberfläche stellt ein helles Blatt ins
// Dokument, das nur beim Drucken zu sehen ist, und der Kern lässt den Browser
// daraus eine Datei machen.
import { mount, tick, unmount } from "svelte";
import Druckbogen from "../ansichten/bogen/Druckbogen.svelte";
import { alsBlock } from "./fliesstext";
import { ladeVorschau, speichereBogenPdf, type Bogen, type Kampf, type Rechnung, type Regeleintrag } from "./kern";

export interface Druckstand {
  bogen: Bogen;
  rechnung: Rechnung;
  kampf: Kampf;
  finde: (id: string) => Regeleintrag | undefined;
}
export interface Druckwunsch {
  notizen: boolean;
  vorgeschichte: boolean;
}

/** Welche Texte mit aufs Papier sollen. Was noch nicht übergeben oder verdeckt ist, nie. */
export const texteFuer = (b: Bogen, w: Druckwunsch) =>
  (b.seiten ?? [])
    .filter((s) => s.text?.trim() && !s.geheim && !s.verdeckt)
    .filter((s) => (s.art === "vorgeschichte" ? w.vorgeschichte : w.notizen && ["notiz", "schriftstueck", "frei", ""].includes(s.art ?? "")))
    .map((s) => ({ titel: s.titel || (s.art === "vorgeschichte" ? "Vorgeschichte" : "Notiz"), text: s.text! }));

const sicher = (t: string) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/\n/g, "<br>");

/** Liefert `false`, wenn der Dialog abgebrochen wurde. */
export async function alsPdf(stand: Druckstand, wunsch: Druckwunsch, mehr: { bild: string | null; zeile: string; welt: string }): Promise<boolean> {
  const roh = texteFuer(stand.bogen, wunsch);
  const html = mehr.welt && roh.length ? await ladeVorschau(mehr.welt, roh.map((t) => alsBlock(t.text))).catch(() => null) : null;
  const texte = roh.map((t, i) => ({ titel: t.titel, html: html?.[i] ?? sicher(t.text) }));
  const blatt = mount(Druckbogen, { target: document.body, props: { stand, bild: mehr.bild, zeile: mehr.zeile, texte } });
  try {
    await tick();
    await Promise.all([...document.querySelectorAll<HTMLImageElement>(".druckbogen img")].map((i) => i.decode?.().catch(() => {})));
    await document.fonts?.ready;
    return await speichereBogenPdf(stand.bogen.name.trim() || "Charakterbogen");
  } finally {
    await unmount(blatt);
  }
}
