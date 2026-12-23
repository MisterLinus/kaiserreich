<script lang="ts">
  // Das Werkzeug für Bildausschnitte: Die Bilder kommen der Reihe nach.
  // Ein Klick ins Bild setzt die Mitte, der Regler den Zoom, Enter speichert
  // und zeigt das nächste, S überspringt, Z nimmt den letzten Schritt
  // zurück. Rechts steht gleich, wie Kachel und Steckbrief aussehen.
  import Ausschnittwahl from "../ansichten/Ausschnittwahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { VORGABE } from "../lib/bildlage";
  import { fehlertext, ladeBilderliste, setzeBildmitte, type Bildmitte, type Kurz } from "../lib/kern";
  import { bildausschnitt, kategoriename, ladeUebersicht, uebersichten, zahl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import { istVorn } from "../lib/tasten";

  /** `kennung`: gleich beim Bild dieses Artikels anfangen (vom Artikel aus, 0.4.1). */
  let { bereich, kennung }: { bereich: string; kennung?: string } = $props();
  const z = holeZustand();
  const seite = $derived(bildausschnitt(bereich, kennung));

  let bilder = $state<Kurz[]>([]);
  let geladen = $state(false);
  let fehler = $state<string | null>(null);
  let nurOffene = $state(true);
  let stelle = $state(0);
  let punkt = $state<Bildmitte | null>(null);
  let schritte = $state<{ stelle: number; kennung: string; vorher: Bildmitte | null }[]>([]);

  $effect(() => {
    if (!uebersichten[bereich]) ladeUebersicht(bereich).catch(() => {});
  });

  $effect(() => {
    Promise.resolve(ladeBilderliste(bereich))
      .then((liste) => {
        bilder = liste ?? [];
        geladen = true;
        // Vom Artikel aus: genau sein Bild, auch wenn es schon einen
        // Ausschnitt hat. Sonst weiter, wo es aufgehört hat.
        const gesucht = kennung ? bilder.findIndex((b) => b.kennung === kennung) : -1;
        if (gesucht >= 0) nurOffene = false;
        const offen = bilder.findIndex((b) => !b.bildmitte);
        stelle = gesucht >= 0 ? gesucht : offen >= 0 ? offen : 0;
      })
      .catch((e) => (fehler = fehlertext(e)));
  });

  const aktuell = $derived(bilder[stelle] ?? null);
  const fertig = $derived(bilder.filter((b) => b.bildmitte).length);

  $effect(() => {
    void aktuell;
    punkt = null;
  });

  function naechste(ab: number): number {
    for (let i = ab; i < bilder.length; i++) if (!nurOffene || !bilder[i].bildmitte) return i;
    return bilder.length;
  }

  /** Solange gespeichert wird, wechselt das Bild nicht, auch bei gehaltenem Enter. */
  let speichert = false;

  async function speichere() {
    if (!aktuell || speichert) return;
    const bild = aktuell;
    const hier = stelle;
    const mitte = punkt ?? bild.bildmitte ?? VORGABE;
    speichert = true;
    try {
      await setzeBildmitte(bereich, bild.kennung, mitte);
      schritte = [...schritte, { stelle: hier, kennung: bild.kennung, vorher: bild.bildmitte }];
      bilder[hier] = { ...bild, bildmitte: mitte };
      fehler = null;
      stelle = naechste(hier + 1);
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      speichert = false;
    }
  }

  function ueberspringe() {
    if (!aktuell || speichert) return;
    schritte = [...schritte, { stelle, kennung: aktuell.kennung, vorher: aktuell.bildmitte }];
    stelle = naechste(stelle + 1);
  }

  async function zurueck() {
    const letzter = schritte.at(-1);
    if (!letzter || speichert) return;
    const bild = bilder[letzter.stelle];
    speichert = true;
    try {
      if (bild && bild.bildmitte !== letzter.vorher) {
        await setzeBildmitte(bereich, letzter.kennung, letzter.vorher);
        bilder[letzter.stelle] = { ...bild, bildmitte: letzter.vorher };
      }
      schritte = schritte.slice(0, -1);
      stelle = letzter.stelle;
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      speichert = false;
    }
  }

  let anker = $state<HTMLElement | null>(null);
  function taste(ereignis: KeyboardEvent) {
    if (z.flaeche.aktiveSeite !== seite || !istVorn(anker) || ereignis.ctrlKey || ereignis.altKey || ereignis.metaKey) return;
    const ziel = ereignis.target as HTMLElement | null;
    // Die Zoomknöpfe behalten nach dem Klick den Fokus; Enter speichert trotzdem.
    if (!ziel?.closest?.("[data-zoom]") && ziel?.closest?.("input, textarea, select, button")) return;
    const k = ereignis.key.toLowerCase();
    if (k === "enter") speichere();
    else if (k === "s") ueberspringe();
    else if (k === "z") zurueck();
    else return;
    ereignis.preventDefault();
  }
</script>

<svelte:window onkeydown={taste} />
<span bind:this={anker} style="display: none"></span>

<h2>Bildausschnitte</h2>

{#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

{#if !geladen}
  <p class="leise">Lade …</p>
{:else if bilder.length === 0}
  <p class="leise">In diesem Arbeitsbereich hat noch kein Artikel ein Bild.</p>
{:else}
  <div class="stand">
    <p><strong>{zahl(fertig)}</strong> von {zahl(bilder.length)} Bildern haben einen Ausschnitt.</p>
    <Schalter beschriftung="Nur Bilder ohne Ausschnitt zeigen" bind:an={nurOffene} />
  </div>

  {#if aktuell}
    <Ausschnittwahl
      bild={aktuell.bild ?? ""}
      titel={aktuell.titel}
      mitte={punkt ?? aktuell.bildmitte}
      hinweis={punkt ? "" : aktuell.bildmitte ? " (gespeichert)" : " (Vorgabe)"}
      onwahl={(m) => (punkt = m)}
    >
      {#snippet unterschrift()}
        <strong>{aktuell.titel}</strong>
        <span class="leise klein">{kategoriename(bereich, aktuell.typ)}{aktuell.unter ? ` › ${aktuell.unter}` : ""} · Bild {stelle + 1} von {bilder.length}</span>
      {/snippet}
    </Ausschnittwahl>
    <div class="knoepfe">
      <Knopf art="haupt" onclick={speichere}>Speichern und weiter (Enter)</Knopf>
      <Knopf onclick={ueberspringe}>Überspringen (S)</Knopf>
      <Knopf art="still" disabled={schritte.length === 0} onclick={zurueck}>Rückgängig (Z)</Knopf>
    </div>
  {:else}
    <Hinweis art="erfolg">Fertig: Alle Bilder dieser Reihe sind durchgesehen.</Hinweis>
    <div class="knoepfe">
      <Knopf onclick={() => (stelle = naechste(0))}>Von vorn beginnen</Knopf>
      <Knopf art="still" disabled={schritte.length === 0} onclick={zurueck}>Rückgängig (Z)</Knopf>
    </div>
  {/if}
{/if}

<style>
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
  }
  .stand {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  .stand p {
    margin: 0;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
