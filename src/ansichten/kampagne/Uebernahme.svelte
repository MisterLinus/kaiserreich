<script lang="ts">
  // Ein Ereignis ins Wiki übernehmen (0.6.9): in einen vorhandenen Artikel
  // oder als neuen. Geschrieben wird erst im Editor, wenn man dort speichert.
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { hakeAb } from "../../lib/ereignismerker";
  import { fehlertext, ladeWikiuebersicht, legeArtikelAn, type Ereignis, type Kategorieinfo } from "../../lib/kern";
  import { bringeMit } from "../../lib/mitbringsel.svelte";
  import { artikelnamen as namen } from "../../lib/artikelnamen.svelte";
  import { alsAbsatz } from "../../lib/sitzungen";
  import { bearbeitungsseite, ladeUebersicht, stosseLesenAn } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Artikelwahl from "../Artikelwahl.svelte";
  import Fenster from "../bogen/Fenster.svelte";

  let { kampagne, ereignis: e, onschliessen }: { kampagne: string; ereignis: Ereignis; onschliessen: () => void } = $props();
  const z = holeZustand();
  const welt = $derived(z.bereiche?.find((x) => x.art === "welt" && x.id)?.id ?? "");
  let art = $state<"vorhanden" | "neu">("vorhanden");
  let titel = $state("");
  let typ = $state("");
  let geheim = $state(true);
  let kategorien = $state.raw<Kategorieinfo[]>([]);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  $effect(() => {
    if (welt) ladeWikiuebersicht(welt).then((u) => ((kategorien = u.kategorien.filter((k) => !k.ausgeblendet)), (typ ||= kategorien[0]?.kennung ?? "")), (f) => (fehler = fehlertext(f)));
  });

  /** Hält fest, wo das Ereignis jetzt steht. Die Kampagne kann inzwischen zu sein. */
  const merke = (ziel: string, id = kampagne, ereignis = e.id) => async () => {
    // Das Fenster ist dann längst zu, und mit ihm seine Angaben.
    const f = await hakeAb(id, ereignis, ziel);
    z.melde(f === null ? "Gespeichert. Das Ereignis steht jetzt unter „Im Wiki“." : `Der Artikel ist gespeichert, aber das Ereignis ließ sich nicht abhaken: ${f}`, null, f === null ? "erfolg" : "fehler");
  };
  function oeffne(kennung: string, neu: boolean) {
    const seite = bearbeitungsseite(welt, kennung);
    bringeMit(seite, { text: alsAbsatz(e), geheim, neu, onfertig: merke(`${welt}/${kennung}`), aus: { kampagne, ereignis: e.id } });
    onschliessen();
    z.flaeche.zeige(seite);
  }
  async function lege() {
    laeuft = true;
    fehler = null;
    try {
      const kennung = await legeArtikelAn(welt, titel.trim(), typ, null);
      stosseLesenAn(welt);
      await ladeUebersicht(welt).catch(() => {});
      oeffne(kennung, true);
    } catch (f) {
      fehler = fehlertext(f);
    }
    laeuft = false;
  }
</script>

<Fenster titel="Ins Wiki übernehmen" {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <blockquote>{e.text}</blockquote>
  {#if !welt}<p>Dafür braucht es ein Wiki in diesem Datenordner.</p>
  {:else}
    <Auswahl nebenbei beschriftung="Wohin" moeglichkeiten={[{ wert: "vorhanden", anzeige: "In einen vorhandenen Artikel" }, { wert: "neu", anzeige: "In einen neuen Artikel" }]} bind:wert={() => art, (x) => (art = x as typeof art)} />
    <Schalter beschriftung={art === "neu" ? "Artikel erst nur für mich sichtbar" : "Absatz erst nur für mich sichtbar"} bind:an={geheim} />
    {#if art === "neu"}
      <Textfeld beschriftung="Titel" bind:wert={titel} />
      <Auswahl nebenbei beschriftung="Kategorie" moeglichkeiten={kategorien.map((k) => ({ wert: k.kennung, anzeige: k.name }))} bind:wert={typ} />
    {:else}
      {#if e.artikel?.length}<p class="leise">Am Ereignis vermerkt:</p>
        <div class="zeile">{#each e.artikel as a (a.id)}<Knopf onclick={() => oeffne(a.id.split("/")[1], false)}>{namen.name(a.id)}</Knopf>{/each}</div>{/if}
      <Artikelwahl bereich={welt} beschriftung="Artikel, an den es angehängt wird" onwahl={(a) => oeffne(a.kennung, false)} />
    {/if}
    <p class="leise">Danach öffnet sich der Editor mit dem Text darin. Im Wiki steht er erst, wenn du dort speicherst.</p>
  {/if}
  {#snippet fuss()}
    {#if art === "neu"}<Knopf art="haupt" disabled={laeuft || !titel.trim() || !typ || !welt} onclick={lege}>Artikel anlegen und öffnen</Knopf>{/if}
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
  {/snippet}
</Fenster>

<style>
  p,
  blockquote {
    margin: 0;
  }
  blockquote {
    padding-left: var(--abstand-3);
    border-left: 3px solid var(--bogen-linie, var(--rand));
    white-space: pre-wrap;
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
