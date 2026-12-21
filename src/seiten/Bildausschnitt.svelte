<script lang="ts">
  // Das Werkzeug für Bildausschnitte: Die Bilder kommen der Reihe nach.
  // Ein Klick ins Bild setzt die Mitte des Ausschnitts, Enter speichert
  // und zeigt das nächste, S überspringt, Z nimmt den letzten Schritt
  // zurück. Rechts steht gleich, wie Kachel und Steckbrief aussehen.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { dateiUrl, fehlertext, ladeBilderliste, setzeBildmitte, type Bildmitte, type Kurz } from "../lib/kern";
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
  const lage = $derived(punkt ?? aktuell?.bildmitte ?? { x: 50, y: 30 });
  const position = $derived(`${lage.x}% ${lage.y}%`);

  $effect(() => {
    void aktuell;
    punkt = null;
  });

  function naechste(ab: number): number {
    for (let i = ab; i < bilder.length; i++) if (!nurOffene || !bilder[i].bildmitte) return i;
    return bilder.length;
  }

  function klick(ereignis: MouseEvent) {
    const bild = ereignis.currentTarget as HTMLImageElement;
    const r = bild.getBoundingClientRect();
    // Das Bild ist eingepasst: Nur der Teil zählt, wo es wirklich zu sehen ist.
    const massstab = Math.min(r.width / bild.naturalWidth, r.height / bild.naturalHeight);
    const breite = bild.naturalWidth * massstab;
    const hoehe = bild.naturalHeight * massstab;
    const links = r.left + (r.width - breite) / 2;
    const oben = r.top + (r.height - hoehe) / 2;
    const x = ((ereignis.clientX - links) / breite) * 100;
    const y = ((ereignis.clientY - oben) / hoehe) * 100;
    if (x < 0 || x > 100 || y < 0 || y > 100) return;
    punkt = { x: Math.round(x), y: Math.round(y) };
  }

  async function speichere() {
    if (!aktuell) return;
    const mitte = punkt ?? aktuell.bildmitte ?? { x: 50, y: 30 };
    try {
      await setzeBildmitte(bereich, aktuell.kennung, mitte);
      schritte = [...schritte, { stelle, kennung: aktuell.kennung, vorher: aktuell.bildmitte }];
      bilder[stelle] = { ...aktuell, bildmitte: mitte };
      fehler = null;
      stelle = naechste(stelle + 1);
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  function ueberspringe() {
    if (!aktuell) return;
    schritte = [...schritte, { stelle, kennung: aktuell.kennung, vorher: aktuell.bildmitte }];
    stelle = naechste(stelle + 1);
  }

  async function zurueck() {
    const letzter = schritte.at(-1);
    if (!letzter) return;
    const bild = bilder[letzter.stelle];
    try {
      if (bild && bild.bildmitte !== letzter.vorher) {
        await setzeBildmitte(bereich, letzter.kennung, letzter.vorher);
        bilder[letzter.stelle] = { ...bild, bildmitte: letzter.vorher };
      }
      schritte = schritte.slice(0, -1);
      stelle = letzter.stelle;
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  let anker = $state<HTMLElement | null>(null);
  function taste(ereignis: KeyboardEvent) {
    if (z.flaeche.aktiveSeite !== seite || !istVorn(anker) || ereignis.ctrlKey || ereignis.altKey || ereignis.metaKey) return;
    if ((ereignis.target as HTMLElement | null)?.closest?.("input, textarea, select, button")) return;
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
    <div class="werkbank">
      <figure class="gross">
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
        <img src={dateiUrl(aktuell.bild ?? "")} alt={aktuell.titel} onclick={klick} />
        <figcaption>
          <strong>{aktuell.titel}</strong>
          <span class="leise klein">{kategoriename(bereich, aktuell.typ)}{aktuell.unter ? ` › ${aktuell.unter}` : ""} · Bild {stelle + 1} von {bilder.length}</span>
        </figcaption>
      </figure>
      <div class="vorschau">
        <p class="klein leise">Kachel</p>
        <div class="kachel"><img src={dateiUrl(aktuell.bild ?? "")} alt="" style:object-position={position} /></div>
        <p class="klein leise">Steckbrief</p>
        <div class="portraet"><img src={dateiUrl(aktuell.bild ?? "")} alt="" style:object-position={position} /></div>
        <p class="klein leise">Mitte: {Math.round(lage.x)} %, {Math.round(lage.y)} %{punkt ? "" : aktuell.bildmitte ? " (gespeichert)" : " (Vorgabe)"}</p>
      </div>
    </div>
    <div class="knoepfe">
      <Knopf art="haupt" onclick={speichere}>Speichern und weiter (Enter)</Knopf>
      <Knopf onclick={ueberspringe}>Überspringen (S)</Knopf>
      <Knopf art="still" disabled={schritte.length === 0} onclick={zurueck}>Rückgängig (Z)</Knopf>
    </div>
    <p class="leise klein">Klicke ins Bild auf die Stelle, die in der Mitte stehen soll, etwa ein Gesicht.</p>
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
  .werkbank {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 12rem;
    gap: var(--abstand-5);
    align-items: start;
  }
  .gross {
    margin: 0;
  }
  .gross img {
    display: block;
    width: 100%;
    height: min(36rem, 62vh);
    object-fit: contain;
    background: var(--flaeche-3);
    border-radius: var(--ecke-2);
    cursor: crosshair;
  }
  figcaption {
    display: flex;
    flex-direction: column;
    margin-top: var(--abstand-2);
  }
  .vorschau p {
    margin: var(--abstand-2) 0 var(--abstand-1);
  }
  .kachel,
  .portraet {
    position: relative;
    overflow: hidden;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-3);
  }
  .kachel {
    aspect-ratio: 1;
  }
  .portraet {
    aspect-ratio: 4 / 5;
    width: 75%;
  }
  .vorschau img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  @media (max-width: 50rem) {
    .werkbank {
      grid-template-columns: 1fr;
    }
  }
</style>
