<script lang="ts">
  // Das Fenster zu „Zu Charakter hinzufügen“ (0.6.5).
  import { untrack } from "svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { neueZeile, uebertrage } from "../lib/bogen";
  import { bogenliste } from "../lib/bogenliste.svelte";
  import { fehlertext, liesBogen, speichereBogen, type Bogen } from "../lib/kern";
  import { artikelzeile, legeMappeAn, legeSeiteAn, mappen, SPIELLEITUNG } from "../lib/mappen";
  import { zuCharakter } from "../lib/zucharakter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import Fenster from "./bogen/Fenster.svelte";

  const z = holeZustand();
  const NEU = "+";
  const LETZTER = "kaiserreich.letztercharakter";
  const auftrag = untrack(() => zuCharakter.auftrag!);
  $effect(() => bogenliste.oeffne(untrack(() => z.darfRegeln)));
  const karten = $derived((bogenliste.karten ?? []).filter((k) => !k.problem));
  let wahl = $state(auftrag.bogen ?? globalThis.localStorage?.getItem(LETZTER) ?? "");
  const wer = $derived(karten.some((k) => k.id === wahl) ? wahl : (karten[0]?.id ?? ""));
  let bogen = $state.raw<Bogen | null>(null);
  let mappe = $state("");
  let neuerName = $state("");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  $effect(() => {
    const id = wer;
    bogen = null;
    if (!id) return;
    liesBogen(id).then(
      (o) => {
        if (id !== wer) return;
        bogen = o.bogen;
        mappe = mappen(o.bogen)[0]?.id ?? "";
      },
      (e) => (fehler = fehlertext(e)),
    );
  });
  const ziel = (k: string) => `${auftrag.bereich}/${k}`;
  const wohin = $derived(mappe === NEU ? "" : mappe);
  const schon = $derived(auftrag.artikel.filter((a) => (bogen?.seiten ?? []).some((s) => s.ziel === ziel(a.kennung) && s.art === "artikel" && (s.mappe ?? "") === wohin && mappe !== NEU)));
  const neue = $derived(auftrag.artikel.filter((a) => !schon.includes(a)));

  async function lege() {
    laeuft = true;
    fehler = null;
    try {
      const alt = (await liesBogen(wer)).bogen;
      const von = z.darfRegeln && alt.besitzer && alt.besitzer !== SPIELLEITUNG ? SPIELLEITUNG : "";
      let neu = alt;
      let ordner = wohin;
      if (mappe === NEU) neu = legeMappeAn(neu, neuerName.trim() || "Neuer Ordner", (ordner = neueZeile()));
      for (const a of neue) neu = legeSeiteAn(neu, artikelzeile(ziel(a.kennung), a.titel, ordner, von));
      const danach = (await speichereBogen(alt, neu)).bogen;
      // Rückgängig nimmt nur diese Zeilen zurück, nicht was inzwischen dazukam.
      const drehe = async (a: Bogen, b: Bogen) => {
        const jetzt = (await liesBogen(alt.id)).bogen;
        await speichereBogen(jetzt, uebertrage(jetzt, a, b));
      };
      const was = neue.length === 1 ? `„${neue[0].titel}“` : `${neue.length} Artikel`;
      z.verlauf?.merke({ name: `${was} zu ${alt.name || "einem Charakter"} gelegt`, zurueck: () => drehe(danach, alt), wieder: () => drehe(alt, danach) });
      const geheim = von ? (danach.seiten ?? []).filter((s) => s.verdeckt && neue.some((a) => ziel(a.kennung) === s.ziel)).length : 0;
      z.melde(`${was} ${neue.length === 1 ? "liegt" : "liegen"} jetzt bei ${alt.name || "dem Charakter"}.${geheim ? ` ${geheim === 1 ? "Ein Artikel ist" : `${geheim} Artikel sind`} für ${bogenliste.besitzername(alt.besitzer!)} noch geheim und ${geheim === 1 ? "erscheint" : "erscheinen"} dort erst, wenn du ${geheim === 1 ? "ihn" : "sie"} freigibst.` : ""}`);
      globalThis.localStorage?.setItem(LETZTER, wer);
      auftrag.onfertig?.();
      zuCharakter.schliesse();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

<Fenster titel="Zu Charakter hinzufügen" onschliessen={() => zuCharakter.schliesse()}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>{auftrag.artikel.length === 1 ? `„${auftrag.artikel[0].titel}“` : `${auftrag.artikel.length} Artikel`} als Verweis in einen Ordner legen. Der Artikel selbst bleibt im Wiki.</p>
  {#if bogenliste.karten && !karten.length}<p>Es gibt noch keinen Charakter.</p>
  {:else if karten.length}
    <Auswahl beschriftung="Charakter" moeglichkeiten={karten.map((k) => ({ wert: k.id, anzeige: k.name || "Ohne Namen" }))} bind:wert={() => wer, (x) => (wahl = x)} />
    {#if bogen}
      <Auswahl beschriftung="Ordner" moeglichkeiten={[...mappen(bogen).map((m) => ({ wert: m.id, anzeige: m.titel || "Ohne Namen" })), { wert: "", anzeige: "Ohne Ordner" }, { wert: NEU, anzeige: "Neuer Ordner …" }]} bind:wert={mappe} />
      {#if mappe === NEU}<Textfeld beschriftung="Name des Ordners" bind:wert={neuerName} />{/if}
      {#if schon.length}<p class="leise">{neue.length ? `${schon.length} davon ${schon.length === 1 ? "liegt" : "liegen"} schon dort.` : "Liegt schon dort."}</p>{/if}
    {/if}
  {/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={!bogen || laeuft || !neue.length} onclick={lege}>Hinzufügen</Knopf>
    <Knopf art="still" onclick={() => zuCharakter.schliesse()}>Abbrechen</Knopf>
  {/snippet}
</Fenster>
