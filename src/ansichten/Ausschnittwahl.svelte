<script lang="ts">
  // Den Bildausschnitt wählen (0.4.8): Ein Klick ins Bild setzt die Mitte,
  // der Regler holt sie näher heran. Rechts steht gleich, wie Kachel und
  // Steckbrief aussehen. Dient im Werkzeug „Bildausschnitte“ und beim
  // Bearbeiten eines Artikels.
  import Knopf from "../design/Knopf.svelte";
  import { bildlage, istQuadratisch, HOECHSTER_ZOOM, VORGABE, zoomVon } from "../lib/bildlage";
  import { dateiUrl, type Bildmitte } from "../lib/kern";
  import type { Snippet } from "svelte";

  type Props = { bild: string; titel: string; mitte: Bildmitte | null; hinweis?: string; onwahl: (mitte: Bildmitte) => void; unterschrift?: Snippet };
  let { bild, titel, mitte, hinweis = "", onwahl, unterschrift }: Props = $props();

  const lage = $derived(mitte ?? VORGABE);
  const zoom = $derived(zoomVon(mitte));

  // Der Rahmen erscheint mit dem Bild und gleich in seiner Form.
  let geladen = $state.raw<{ bild: string; mass: [number, number] | null } | null>(null);
  const mass = $derived(geladen?.bild === bild ? geladen.mass : undefined);

  function miss(ereignis: Event) {
    const { naturalWidth, naturalHeight } = ereignis.currentTarget as HTMLImageElement;
    geladen = { bild, mass: [naturalWidth, naturalHeight] };
  }

  function waehle(x: number, y: number, z: number) {
    const rund = Math.round(Math.min(HOECHSTER_ZOOM, Math.max(1, z)) * 100) / 100;
    onwahl(rund > 1 ? { x, y, zoom: rund } : { x, y });
  }

  function klick(ereignis: MouseEvent) {
    const flaeche = ereignis.currentTarget as HTMLImageElement;
    const r = flaeche.getBoundingClientRect();
    // Das Bild ist eingepasst: Nur der Teil zählt, wo es wirklich zu sehen ist.
    const massstab = Math.min(r.width / flaeche.naturalWidth, r.height / flaeche.naturalHeight);
    const breite = flaeche.naturalWidth * massstab;
    const hoehe = flaeche.naturalHeight * massstab;
    const links = r.left + (r.width - breite) / 2;
    const oben = r.top + (r.height - hoehe) / 2;
    const x = ((ereignis.clientX - links) / breite) * 100;
    const y = ((ereignis.clientY - oben) / hoehe) * 100;
    if (x < 0 || x > 100 || y < 0 || y > 100) return;
    waehle(Math.round(x), Math.round(y), zoom);
  }
</script>

<div class="werkbank">
  <figure class="gross">
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
    <img src={dateiUrl(bild)} alt={titel} onclick={klick} onload={miss} onerror={() => (geladen = { bild, mass: null })} />
    {#if unterschrift}<figcaption>{@render unterschrift()}</figcaption>{/if}
  </figure>
  <div class="vorschau">
    <p class="klein leise">Kachel</p>
    <div class="kachel"><img src={dateiUrl(bild)} alt="" style={bildlage(lage)} /></div>
    <p class="klein leise">Steckbrief</p>
    <div class="portraetplatz">
      <div class="portraet" class:quadrat={istQuadratisch(mass)} class:wartet={mass === undefined}><img src={dateiUrl(bild)} alt="" style={bildlage(lage)} /></div>
    </div>
    <div class="zoom" data-zoom>
      <Knopf art="still" aria-label="Herauszoomen" disabled={zoom <= 1} onclick={() => waehle(lage.x, lage.y, zoom - 0.25)}>−</Knopf>
      <input type="range" aria-label="Zoom" min="1" max={HOECHSTER_ZOOM} step="0.05" value={zoom} oninput={(e) => waehle(lage.x, lage.y, Number(e.currentTarget.value))} />
      <Knopf art="still" aria-label="Hineinzoomen" disabled={zoom >= HOECHSTER_ZOOM} onclick={() => waehle(lage.x, lage.y, zoom + 0.25)}>+</Knopf>
    </div>
    <p class="klein leise">Mitte: {Math.round(lage.x)} %, {Math.round(lage.y)} %, Zoom: {Math.round(zoom * 100)} %{hinweis}</p>
  </div>
</div>
<p class="leise klein">Klicke ins Bild auf die Stelle, die in der Mitte stehen soll, etwa ein Gesicht. Der Regler zoomt hinein und heraus.</p>

<style>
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
  /* Der Platz ist immer gleich hoch, damit der Regler darunter nicht springt. */
  .portraetplatz {
    aspect-ratio: 4 / 5;
    width: 75%;
  }
  .portraet {
    aspect-ratio: 4 / 5;
  }
  .portraet.quadrat {
    aspect-ratio: 1;
  }
  .portraet.wartet {
    visibility: hidden;
  }
  .vorschau img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .zoom {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    margin-top: var(--abstand-2);
  }
  .zoom input {
    flex: 1;
    min-width: 0;
    accent-color: var(--akzent);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  @media (max-width: 50rem) {
    .werkbank {
      grid-template-columns: 1fr;
    }
  }
</style>
